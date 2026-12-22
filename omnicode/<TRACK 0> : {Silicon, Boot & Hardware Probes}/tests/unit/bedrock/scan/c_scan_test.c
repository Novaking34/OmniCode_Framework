// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 2B Scanner Probe (C99..C++23) | [Z:+1] META|| [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 0x00..0x1F DAG, Leaves 0..4 Flight Cards.| || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Floor 2B probe brief.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/tests/unit/bedrock/scan/c_scan_test.c              | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.tests.unit.bedrock.c_scan                                                        | || [M.2] ID        ||
// || | @group         track0.tests.unit                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 0 Floor 2B Verification - Standalone C/C++ Staged 5-Leaf Scanner Gate                      | || [M.2] LAYER     ||
// || | @archetype     standalone_c_driver | c_probe | floor2b_scan_verification                                        | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <hosted_probe> [ c_probe ] | Option A 143+1 LF = 144 B | Floor 2B Standalone Driver     | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-27                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-16                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Bedrock Scanner ABI Probe                                                       | || [M.4] SYSTEM    ||
// || | @role          Verify Floor 0 prelude.h + Staged Floor 2B scan.h (0x00..0x1F), Hub & Leaves 0..4 Flight Cards   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (+1:STANDARD = 143+1 LF = 144 B; 6-Standard C/C++ CTest Matrix Verified)         | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | C99, C11, C17, C23, C++20, C++23 Standalone Binaries (-Werror -Wpedantic)            | || [M.5] PROFILE   ||
// || | @scale         O(N) stack-only verification across 6 stages, Leaves 0..4 Flight Cards & 4 DAR suites (B.1..B.4) | || [M.5] SCALE     ||
// || | @wx_safe       false                                                                                            | || [M.5] WX_SAFE   ||
// || | @format        c_probe | reentrant_dag_stage_probe | 4x4_dar_audit                                              | || [EXT] FORMAT    ||
// || | @width_ladder  Strict 143-col Option A default (legacy 100-col width rejected with OMNI_SCAN_ERR_BOUNDS)        | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT=0xF3 | TRAP_BOUNDS=0xF9 | TRAP_PARITY=0xFB | 0x00..0x1F leaves | 0x01..0x1F batons     | || [EXT] ENVELOPE  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: bedrock/prelude.h, bedrock/scan/scan.h | out: CMake CTest + tests/common/mod.rs + scan.rs    | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | || [M.6] INVAR 1   ||
// || |                2. Standalone Floor 2B Boundary: NEVER includes bedrock.h or any reader header.                  | || [M.6] INVAR 2   ||
// || |                3. Stages 0x00..0x1F & exercises Leaves 0..4 + Hub 8B/20B Twin-Rail Flight Cards.                | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Amos 9:9                                                                                       : || [KJV 0] ANCHOR  ||
// ||   :   "For, lo, I will command, and I will sift the house of Israel among all nations, like as corn is sifted in" : || [Z:-1] ANCHOR+  ||
// ||   :   "a sieve, yet shall not the least grain fall upon the earth." [C92.148[0+000]]                              : || [Z:-1] ANCHOR++ ||
// ||   : @scripture_web Acts 9:18                                                                                      : || [WEB +1] LIGHT  ||
// ||   :   "Immediately something like scales fell from his eyes, and he received his sight.  He arose and was"        : || [Z:-1] LIGHT+   ||
// ||   :   "baptized." [C112.18[--+--]]                                                                                : || [Z:-1] LIGHT++  ||
// ||   : @principle     Staged Floor 2B leaves sift every wall, span, and radix cleanly across six C and C++ gates     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:6c22593bb14592108d8a3d05:932eea8bfe7eccbc24bb8977c503c1fd9cfc0a161dd88748      : || [SEAL] V2:OPEN  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Proves each scanner piece (types, parsers, vault, identity, and path/URI lexers)     : || [M.8] HUMAN     ||
// ||   :     loads step by step and rejects bad inputs without touching caller memory across six C and C++ compilers.  : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: External SOUND witness staging scan.h (0x00..0x1F) and verifying      : || [M.8] ENGINE    ||
// ||   :     Leaves 0..4 Rev 5 8B/20B Flight Cards, execute() gates, eval helpers & atomic non-mutation canaries.      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_probe | modules=10 | tags=25 | seal=V2 | wx_safe=false | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, standalone Floor 2B probe posture & ALGO-02 V2 witness locked cleanly; yielding Static Hemisphere X.: || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Staged Floor 2B Intakes 0x00..0x1F| [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Staged DAG | [O.2] Firewall | [O.3] Pins | [O.4] Verdict | [O.5..O.6] Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 2B Probe Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_probe : Standalone C99..C++23 Floor 2B probe (prelude.h + scan/scan.h + <stdio.h>; zero readers).  | || [O.0] HOST_CLS  ||
// || | - [O.1]    6-Stage Monotonic DAG   : Steps scan.h 0x00->0x1F & captures ACTIVE_MASK, TIP_MASK & SEALED 0->1.    | || [O.0] ITEM_1    ||
// || | - [O.2]    Hosted Test Firewall    : Mounts <stdio.h> strictly inside test driver; never mounts readers/bedrock.| || [O.0] ITEM_2    ||
// || | - [O.3]    Rev 5 & Vector Pins     : Hoists all numeric test constants, canaries & expected counts into O.3.    | || [O.0] ITEM_3    ||
// || | - [O.4]    T4 Verdict Ontology     : Defines omnicode_c_scan_verdict (+1/0/-1/-2) matching Track 0 T4 rails.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate: Everyday/Systems lens & @intake_posture contract yielding to Block 3.      | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Staged Monotonic Scanner Inclusion Sequence (0x00 -> 0x01 -> 0x03 -> 0x07 -> 0x0F -> 0x1F) | Z=0 ]-----+ || [O.1] STAGES    ||
// || | DOC: WHAT - Steps scan.h monotonically through all 6 coherent masks and records MASK, TIP & SEALED at each.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Proves re-entrant Floor 2B leaf loading advances single-tip frontier 0x00..0x10 and seals at 0x1F.  | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Mounts prelude.h first, then steps NEED_NONE..NEED_IDENTITY before bare scan.h mounts 0x1F.         | || [O.1] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.1] PRELUDE   ||
#define OMNI_SCAN_NEED_NONE 1                                                                                        // | || [O.1] NEED_NONE ||
#include "bedrock/scan/scan.h"                                                                                       // | || [O.1] PASS_00   ||
enum { OMNI_CSCN_S0_MASK = (unsigned)OMNI_SCAN_ACTIVE_MASK };                                                        // | || [O.1] CAPT_00   ||
enum { OMNI_CSCN_S0_TIP = (unsigned)OMNI_SCAN_TIP_MASK };                                                            // | || [O.1] TIP_00    ||
enum { OMNI_CSCN_S0_SEALED = (unsigned)OMNI_SCAN_SEALED };                                                           // | || [O.1] SEAL_00   ||
#define OMNI_SCAN_NEED_TYPES 1                                                                                       // | || [O.1] NEED_TYP  ||
#include "bedrock/scan/scan.h"                                                                                       // | || [O.1] PASS_01   ||
enum { OMNI_CSCN_S1_MASK = (unsigned)OMNI_SCAN_ACTIVE_MASK };                                                        // | || [O.1] CAPT_01   ||
enum { OMNI_CSCN_S1_TIP = (unsigned)OMNI_SCAN_TIP_MASK };                                                            // | || [O.1] TIP_01    ||
enum { OMNI_CSCN_S1_SEALED = (unsigned)OMNI_SCAN_SEALED };                                                           // | || [O.1] SEAL_01   ||
#define OMNI_SCAN_NEED_PARSE 1                                                                                       // | || [O.1] NEED_PRS  ||
#include "bedrock/scan/scan.h"                                                                                       // | || [O.1] PASS_03   ||
enum { OMNI_CSCN_S2_MASK = (unsigned)OMNI_SCAN_ACTIVE_MASK };                                                        // | || [O.1] CAPT_03   ||
enum { OMNI_CSCN_S2_TIP = (unsigned)OMNI_SCAN_TIP_MASK };                                                            // | || [O.1] TIP_03    ||
enum { OMNI_CSCN_S2_SEALED = (unsigned)OMNI_SCAN_SEALED };                                                           // | || [O.1] SEAL_03   ||
#define OMNI_SCAN_NEED_VAULT 1                                                                                       // | || [O.1] NEED_VLT  ||
#include "bedrock/scan/scan.h"                                                                                       // | || [O.1] PASS_07   ||
enum { OMNI_CSCN_S3_MASK = (unsigned)OMNI_SCAN_ACTIVE_MASK };                                                        // | || [O.1] CAPT_07   ||
enum { OMNI_CSCN_S3_TIP = (unsigned)OMNI_SCAN_TIP_MASK };                                                            // | || [O.1] TIP_07    ||
enum { OMNI_CSCN_S3_SEALED = (unsigned)OMNI_SCAN_SEALED };                                                           // | || [O.1] SEAL_07   ||
#define OMNI_SCAN_NEED_IDENTITY 1                                                                                    // | || [O.1] NEED_IDN  ||
#include "bedrock/scan/scan.h"                                                                                       // | || [O.1] PASS_0F   ||
enum { OMNI_CSCN_S4_MASK = (unsigned)OMNI_SCAN_ACTIVE_MASK };                                                        // | || [O.1] CAPT_0F   ||
enum { OMNI_CSCN_S4_TIP = (unsigned)OMNI_SCAN_TIP_MASK };                                                            // | || [O.1] TIP_0F    ||
enum { OMNI_CSCN_S4_SEALED = (unsigned)OMNI_SCAN_SEALED };                                                           // | || [O.1] SEAL_0F   ||
#include "bedrock/scan/scan.h"                                                                                       // | || [O.1] PASS_1F   ||
enum { OMNI_CSCN_S5_MASK = (unsigned)OMNI_SCAN_ACTIVE_MASK };                                                        // | || [O.1] CAPT_1F   ||
enum { OMNI_CSCN_S5_TIP = (unsigned)OMNI_SCAN_TIP_MASK };                                                            // | || [O.1] TIP_1F    ||
enum { OMNI_CSCN_S5_SEALED = (unsigned)OMNI_SCAN_SEALED };                                                           // | || [O.1] SEAL_1F   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Hosted Verification Firewall & Console Output Header | Z=0 FIREWALL ]----------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Includes hosted <stdio.h> strictly after 0x1F bare scan.h finishes mounting freestanding headers.   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Floor 2B headers 100% freestanding while letting CTest read TRACK0_C_SCAN_OK cleanly.         | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Imports <stdio.h> inside test driver only; never includes bedrock.h or any Floor 5 reader header.   | || [O.2] DOC_HOW   ||
#include <stdio.h>                                                                                                   // | || [O.2] STDIO_H   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Standalone Floor 2B Expected Bounds, Canaries & Test Vectors | Z=0 AXIOMS ]----------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Hoists all test vector constants, canary stamps, mask counts & buffer widths out of Block 3 code.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates magic literals in Block 3 and keeps all 6 C/C++ compiler checks strictly self-documenting| || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Pins Rev 5, 143-col geometry, 3 traps, 4-row tablet buffer, radix vectors & Leaf 0..3 test probes.  | || [O.3] DOC_HOW   ||
/** @brief Standalone Floor 2B scanner driver ABI revision pin (Rev 5). */                                           // | || [O.3] DOC_REV   ||
#define OMNI_C_SCAN_TEST_REV OMNI_U_CONST(5)                                                                         // | || [PIN] REV=5     ||
/** @brief Expected Option A vault column width (143). */                                                            // | || [O.3] DOC_COLS  ||
#define OMNI_C_SCAN_EXP_VAULT_COLS OMNI_U_CONST(143)                                                                 // | || [PIN] COLS=143  ||
/** @brief Expected trap sentinel count reported on TRACK0_C_SCAN_OK banner (3). */                                  // | || [O.3] DOC_TRAP  ||
#define OMNI_C_SCAN_EXP_TRAPS OMNI_U_CONST(3)                                                                        // | || [PIN] TRAPS=3   ||
/** @brief 4-row Option A synthetic tablet buffer size (4 * 144 = 576 B). */                                         // | || [O.3] DOC_TB576 ||
#define OMNI_CSCN_TAB_BUF_BYTES OMNI_U_CONST(576)                                                                    // | || [O.3] TAB_576   ||
/** @brief Synthetic row inner wall offsets (left=3, right=120, text_start=5, max_text=114). */                      // | || [O.3] DOC_ROFF  ||
#define OMNI_CSCN_WALL_L_IDX OMNI_U_CONST(3)                                                                         // | || [O.3] WALL_L3   ||
#define OMNI_CSCN_WALL_R_IDX OMNI_U_CONST(120)                                                                       // | || [O.3] WALL_R120 ||
#define OMNI_CSCN_TEXT_OFF OMNI_U_CONST(5)                                                                           // | || [O.3] TXT_OFF5  ||
#define OMNI_CSCN_TEXT_MAX OMNI_U_CONST(114)                                                                         // | || [O.3] TXT_MAX   ||
/** @brief Expected nominal radix test values (u8, i16, i32, i64, hex16, hex32). */                                  // | || [O.3] DOC_RAD   ||
#define OMNI_CSCN_EXP_U8 ((uint8_t)OMNI_U_CONST(255))                                                                // | || [O.3] EXP_U8    ||
#define OMNI_CSCN_EXP_I16 ((int16_t)(-32768))                                                                        // | || [O.3] EXP_I16   ||
#define OMNI_CSCN_EXP_I32 ((int32_t)(-2147483647 - 1))                                                               // | || [O.3] EXP_I32   ||
#define OMNI_CSCN_EXP_I64 ((int64_t)(-9223372036854775807LL - 1LL))                                                  // | || [O.3] EXP_I64   ||
#define OMNI_CSCN_EXP_HEX16 ((uint16_t)OMNI_U_CONST(0xABCD))                                                         // | || [O.3] EXP_H16   ||
#define OMNI_CSCN_EXP_HEX32 ((uint32_t)OMNI_U_CONST(0xDEADBEEF))                                                     // | || [O.3] EXP_H32   ||
/** @brief Expected coherent Floor 2B mask count (6 of 32) & sample bad masks. */                                    // | || [O.3] DOC_MSK   ||
#define OMNI_CSCN_MASK_SPACE OMNI_U_CONST(32)                                                                        // | || [O.3] MSK_32    ||
#define OMNI_CSCN_COHERENT_CNT OMNI_U_CONST(6)                                                                       // | || [O.3] COH_6     ||
#define OMNI_CSCN_BAD_M02 OMNI_U_CONST(0x02)                                                                         // | || [O.3] BAD_02    ||
#define OMNI_CSCN_BAD_M04 OMNI_U_CONST(0x04)                                                                         // | || [O.3] BAD_04    ||
#define OMNI_CSCN_BAD_M05 OMNI_U_CONST(0x05)                                                                         // | || [O.3] BAD_05    ||
#define OMNI_CSCN_BAD_M08 OMNI_U_CONST(0x08)                                                                         // | || [O.3] BAD_08    ||
#define OMNI_CSCN_BAD_M0B OMNI_U_CONST(0x0B)                                                                         // | || [O.3] BAD_0B    ||
#define OMNI_CSCN_BAD_M10 OMNI_U_CONST(0x10)                                                                         // | || [O.3] BAD_10    ||
#define OMNI_CSCN_BAD_M20 OMNI_U_CONST(0x20)                                                                         // | || [O.3] BAD_20    ||
/** @brief Probe line, block, room, pipe count & non-ASCII/canary vectors for Leaves 0..4. */                        // | || [O.3] DOC_VEC   ||
#define OMNI_CSCN_LINE_1 OMNI_U_CONST(1)                                                                             // | || [O.3] LN_1      ||
#define OMNI_CSCN_LINE_2 OMNI_U_CONST(2)                                                                             // | || [O.3] LN_2      ||
#define OMNI_CSCN_BLK_2 ((uint8_t)OMNI_U_CONST(2))                                                                   // | || [O.3] BLK_2     ||
#define OMNI_CSCN_BLK_3 ((uint8_t)OMNI_U_CONST(3))                                                                   // | || [O.3] BLK_3     ||
#define OMNI_CSCN_RM_4 ((uint8_t)OMNI_U_CONST(4))                                                                    // | || [O.3] RM_4      ||
#define OMNI_CSCN_BAD_COLS OMNI_U_CONST(99)                                                                          // | || [O.3] COLS_99   ||
#define OMNI_CSCN_BAD_RAW_SRC 99                                                                                     // | || [O.3] BSRC_99   ||
#define OMNI_CSCN_CANARY_LEN9 OMNI_U_CONST(9)                                                                        // | || [O.3] CLEN_9    ||
#define OMNI_CSCN_EXP_TRK7 ((uint8_t)OMNI_U_CONST(7))                                                                // | || [O.3] TRK_7     ||
#define OMNI_CSCN_EXP_CUBE30 ((uint8_t)OMNI_U_CONST(30))                                                             // | || [O.3] CUB_30    ||
#define OMNI_CSCN_EXP_OFF53 ((uint8_t)OMNI_U_CONST(53))                                                              // | || [O.3] OFF_53    ||
#define OMNI_CSCN_EXP_SLOT_N7 ((int8_t)(-7))                                                                         // | || [O.3] SLT_N7    ||
#define OMNI_CSCN_EXP_DEPTH3 ((uint8_t)OMNI_U_CONST(3))                                                              // | || [O.3] DPT_3     ||
#define OMNI_CSCN_PIPES_3 OMNI_U_CONST(3)                                                                            // | || [O.3] PIPES_3   ||
#define OMNI_CSCN_SUB_LO OMNI_U_CONST(1)                                                                             // | || [O.3] SUB_1     ||
#define OMNI_CSCN_SUB_HI OMNI_U_CONST(5)                                                                             // | || [O.3] SUB_5     ||
#define OMNI_CSCN_SUB_LEN OMNI_U_CONST(4)                                                                            // | || [O.3] SUB_4     ||
#define OMNI_CSCN_BAD_HI_BYTE ((char)0x80)                                                                           // | || [O.3] BAD_80    ||
#define OMNI_CSCN_ID_PROBE_LEN OMNI_U_CONST(4)                                                                       // | || [O.3] ID_LEN4   ||
#define OMNI_CSCN_WALL_2 OMNI_U_CONST(2)                                                                             // | || [O.3] WALL_2    ||
#define OMNI_CSCN_CANARY_I8 ((int8_t)42)                                                                             // | || [O.3] CNY_I8    ||
#define OMNI_CSCN_CANARY_U8 ((uint8_t)OMNI_U_CONST(0x55))                                                            // | || [O.3] CNY_U8    ||
#define OMNI_CSCN_BAD_CAP ((uint8_t)OMNI_U_CONST(4))                                                                 // | || [O.3] BAD_CAP4  ||
#define OMNI_CSCN_VOID_U8 ((uint8_t)OMNI_U_CONST(0xFF))                                                              // | || [O.3] VOID_FF   ||
#define OMNI_CSCN_NO_LOCK_MASK ((uint8_t)OMNI_U_CONST(0x07))                                                         // | || [O.3] NOLOCK_07 ||
#define OMNI_CSCN_COPY_CAP OMNI_U_CONST(8)                                                                           // | || [O.3] COPY_8B   ||
#define OMNI_CSCN_CANARY_RANK ((uint8_t)OMNI_U_CONST(77))                                                            // | || [O.3] CNY_RNK   ||
#define OMNI_CSCN_EXP_STR_CAP OMNI_U_CONST(96)                                                                       // | || [O.3] CAP_STR96 ||
#define OMNI_CSCN_EXP_LYR_CAP OMNI_U_CONST(48)                                                                       // | || [O.3] CAP_LYR48 ||
#define OMNI_CSCN_EXP_VER_CAP OMNI_U_CONST(32)                                                                       // | || [O.3] CAP_VER32 ||
#define OMNI_CSCN_EXP_PT_MAX OMNI_U_CONST(4096)                                                                      // | || [O.3] PT_MAX4K  ||
#define OMNI_CSCN_EXP_PT_DEF OMNI_U_CONST(512)                                                                       // | || [O.3] PT_DEF512 ||
#define OMNI_CSCN_EXP_PT_DEP OMNI_U_CONST(32)                                                                        // | || [O.3] PT_DEP32  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Standalone Test Quad-State T4 Verdict Enum | Z=0 ONTOLOGY ]--------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Declares quad-state omnicode_c_scan_verdict (+1/0/-1/-2) shared across Block 3..5 driver gates.     | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps CTest driver failures cleanly split into rollback (-1) vs critical tripwire halt (-2).        | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Maps PROCEED=1, AWAIT=0, ROLLBACK=-1, HALT=-2 onto Block 4 4-Signal Quad triad_gate.                | || [O.4] DOC_HOW   ||
/** @brief Quad-state verdict codes for standalone C/C++ scanner driver self-audit. */                               // | || [O.4] DOC_ENUM  ||
enum omnicode_c_scan_verdict {                                                                                       // | || [O.4] EN_VERD   ||
  OMNI_CSCN_PROCEED = 1,                                                                                             // | || [+1] PROCEED    ||
  OMNI_CSCN_AWAIT = 0,                                                                                               // | || [0] AWAIT       ||
  OMNI_CSCN_ROLLBACK = -1,                                                                                           // | || [-1] ROLLBACK   ||
  OMNI_CSCN_HALT = -2                                                                                                // | || [NULL] HALT     ||
};                                                                                                                   // | || [O.4] EN_CLOSE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.5 MODEL||
// ||   : For Everyday Builders: Loads each scanner leaf one step at a time, then proves every good input passes and    : || [O.5] HUMAN     ||
// ||   :   every broken wall, overflow, or shebang stops cleanly without touching caller variables.                    : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Proves scan.h Core-guard re-entrancy across 0x00 -> 0x1F and exercises  : || [O.5] ENGINE    ||
// ||   :   Leaves 0..4 Rev 5 8B/20B Twin-Rail Flight Cards as an independent external SOUND witness across 6 dialects. : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.6 GATE ||
// ||   : @intake_posture class=c_probe | wx_safe=false | hosted_stdio=true | zero_heap=true | standalone_floor2b=true  : || [O.6] POSTURE1  ||
// ||   : @intake_posture+ width_ceiling=143 | record_bytes=144 | no_leak=true                                          : || [O.6] POSTURE2  ||
// ||   : Floor 2B leaves staged 0x00 -> 0x01 -> 0x03 -> 0x07 -> 0x0F -> 0x1F cleanly; entering Body B.1..B.4.          : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | 4-Section DAR Scanner & Rev 5 Leaf Suites | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order | [B.1] Always Pass | [B.2] Never Fail | [B.3] Invariants & Leaves 0..3 | [B.4] Contract  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (class=c_probe | B.0 -> B.1..B.4) | Z=0 NAVIGATION MAP ]----------+ || [B.0] ORG CHART ||
// || | - [class]  c_probe    : Standalone Floor 2B C99..C++23 DAR driver verifying scan.h & Leaves 0..3 Flight Cards.  | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]      : Section 1 Always Pass -- slice/sub, radix, eval_vault_cols, 143 collider & schema eq.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle>    : Section 2 Never Fail -- NULL, non-ASCII, #! W^X, legacy reject & atomic sink canaries.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}      : Section 3 Invariants -- 0x00..0x0F DAG, 5/16 mask law & Leaves 0..3 execute() cards.    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}      : Section 4 Emergence + WHY & @body_contract yielding cleanly across BODY --> AUDIT.      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Section 1 Always Pass - Nominal Slice, Radix, Collider & Schema Parity | Z=0 NOMINAL ]--------+ || [B.1] ALWYS_PS  ||
// || | DOC: WHAT - Verifies nominal slice/sub, radix, eval_vault_cols, eval_ascii_span, eval_row & TOML/tablet parity. | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Acts as external SOUND witness proving Leaves 0..3 nominal paths agree across C99..C23 & C++20..23. | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Builds synthetic 143-col rows on stack and tests OMNI_SLICE_LIT, eval helpers & dual schema match.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Option A Row Builders & Section 1 Always-Pass Nominal Scanner Suite ]------------------------------ | || [B.1.1] NOMINAL ||
/** @brief Fill one Option A 143-col framed .tablet row + newline (144 bytes) into dst. */                           // | || [B.1] DOC_R143  ||
static inline void                                                                                                   // | || [B.1] RET_R143  ||
c_scan_append_row143(char *dst, size_t *pos, const char *text, bool with_walls) OMNI_NOEXCEPT {                      // | || [B.1] FN_R143   ||
  const size_t cols = (size_t)OMNI_TABLET_VAULT_COLS;                                                                // | || [B.1] R143_CL   ||
  const size_t pil = (size_t)OMNI_TABLET_PILLAR_IDX;                                                                 // | || [B.1] R143_PL   ||
  const size_t w2 = (size_t)OMNI_CSCN_WALL_2;                                                                        // | || [B.1] R143_W2   ||
  size_t i = 0U;                                                                                                     // | || [B.1] R143_I    ||
  size_t off = *pos;                                                                                                 // | || [B.1] R143_OFF  ||
  for (i = 0U; i < cols; ++i) { dst[off + i] = ' '; }                                                                // | || [B.1] R143_LP   ||
  dst[off] = '|';                                                                                                    // | || [B.1] R143_L0   ||
  dst[off + 1U] = '|';                                                                                               // | || [B.1] R143_L1   ||
  dst[off + pil] = '|';                                                                                              // | || [B.1] R143_PL0  ||
  dst[off + pil + 1U] = '|';                                                                                         // | || [B.1] R143_PL1  ||
  dst[off + cols - w2] = '|';                                                                                        // | || [B.1] R143_R0   ||
  dst[off + cols - 1U] = '|';                                                                                        // | || [B.1] R143_R1   ||
  if (with_walls) {                                                                                                  // | || [B.1] R143_WIF  ||
    dst[off + OMNI_CSCN_WALL_L_IDX] = '|';                                                                           // | || [B.1] R143_WL   ||
    dst[off + OMNI_CSCN_WALL_R_IDX] = '|';                                                                           // | || [B.1] R143_WR   ||
  }                                                                                                                  // | || [B.1] R143_EW   ||
  for (i = 0U; (text[i] != '\0') && (i < (size_t)OMNI_CSCN_TEXT_MAX); ++i) {                                         // | || [B.1] R143_CP   ||
    dst[off + OMNI_CSCN_TEXT_OFF + i] = text[i];                                                                     // | || [B.1] R143_CH   ||
  }                                                                                                                  // | || [B.1] R143_ECP  ||
  dst[off + cols] = '\n';                                                                                            // | || [B.1] R143_NL   ||
  *pos = off + cols + 1U;                                                                                            // | || [B.1] R143_ADV  ||
}                                                                                                                    // | || [B.1] END_R143  ||
/** @brief Fill one Option A 143-col body row without trailing newline into caller buffer. */                        // | || [B.1] DOC_B143  ||
static inline void c_scan_fill_body143(char *dst) OMNI_NOEXCEPT {                                                    // | || [B.1] FN_B143   ||
  const size_t cols = (size_t)OMNI_TABLET_VAULT_COLS;                                                                // | || [B.1] B143_CL   ||
  const size_t pil = (size_t)OMNI_TABLET_PILLAR_IDX;                                                                 // | || [B.1] B143_PL   ||
  const size_t w2 = (size_t)OMNI_CSCN_WALL_2;                                                                        // | || [B.1] B143_W2   ||
  size_t i = 0U;                                                                                                     // | || [B.1] B143_I    ||
  for (i = 0U; i < cols; ++i) { dst[i] = ' '; }                                                                      // | || [B.1] B143_LP   ||
  dst[0] = '|'; dst[1] = '|';                                                                                        // | || [B.1] B143_WL   ||
  dst[pil] = '|'; dst[pil + 1U] = '|';                                                                               // | || [B.1] B143_PL2  ||
  dst[cols - w2] = '|'; dst[cols - 1U] = '|';                                                                        // | || [B.1] B143_WR   ||
}                                                                                                                    // | || [B.1] END_B143  ||
/** @brief Verify nominal slice, sub-slice, radix, Rev 5 eval helpers, collider & schema parity. */                  // | || [B.1] DOC_S1    ||
OMNI_NODISCARD static inline enum omnicode_c_scan_verdict                                                            // | || [B.1] RET_S1    ||
c_scan_sec1_always_pass(void) OMNI_NOEXCEPT {                                                                        // | || [B.1] FN_S1     ||
  static const char id_toml[] =                                                                                      // | || [B.1] S1_T1     ||
      "[schema]\nid = \"omnicode.t0.demo\"\nname = \"scan\"\nlayer = \"Floor2B\"\n"                                  // | || [B.1] S1_T2     ||
      "version = \"0.1.3-dev\"\nrank = 2\n";                                                                         // | || [B.1] S1_T3     ||
  static const char tab_span[] = "abc\tdef\r\n";                                                                     // | || [B.1] S1_TAB    ||
  const omnicode_scan_parse_cfg_t pcfg = omni_scan_parse_default_cfg();                                              // | || [B.1] S1_PCF    ||
  const omnicode_scan_vault_cfg_t vcfg = omni_scan_vault_default_cfg();                                              // | || [B.1] S1_VCF    ||
  const omnicode_scan_identity_cfg_t icfg = omni_scan_identity_default_cfg();                                        // | || [B.1] S1_ICF    ||
  const omnicode_scan_vault_cfg_t lcfg = {                                                                           // | || [B.1] S1_LC1    ||
      OMNI_SCAN_VAULT_INTERFACE_REV, OMNI_SCAN_VAULT_MODE_ALL, 0U, 1U, OMNI_SCAN_VAULT_MAX_BLOCK};                   // | || [B.1] S1_LC2    ||
  const omni_slice_t s255 = OMNI_SLICE_LIT("255");                                                                   // | || [B.1] S1_S255   ||
  const omni_slice_t sneg = OMNI_SLICE_LIT("-32768");                                                                // | || [B.1] S1_SNEG   ||
  const omni_slice_t shex = OMNI_SLICE_LIT("0xABCD");                                                                // | || [B.1] S1_SHEX   ||
  const omni_slice_t strue = OMNI_SLICE_LIT("true");                                                                 // | || [B.1] S1_STRU   ||
  const omni_slice_t smid =                                                                                          // | || [B.1] S1_SMID1  ||
      omni_slice_sub(OMNI_SLICE_LIT("XSCANZ"), OMNI_CSCN_SUB_LO, OMNI_CSCN_SUB_HI);                                  // | || [B.1] S1_SMID2  ||
  char id_tab[OMNI_CSCN_TAB_BUF_BYTES];                                                                              // | || [B.1] S1_TB1    ||
  char cp_buf[OMNI_CSCN_COPY_CAP];                                                                                   // | || [B.1] S1_CPB    ||
  char body_row[OMNI_TABLET_VAULT_COLS];                                                                             // | || [B.1] S1_ROW    ||
  char leg_row[OMNI_TABLET_LEGACY_COLS];                                                                             // | || [B.1] S1_LROW   ||
  size_t tab_len = 0U;                                                                                               // | || [B.1] S1_TBLEN  ||
  size_t i = 0U;                                                                                                     // | || [B.1] S1_I      ||
  omni_slice_t sr;                                                                                                   // | || [B.1] S1_SR     ||
  omni_slice_t sl;                                                                                                   // | || [B.1] S1_SL     ||
  omni_slice_t inn = omni_slice_empty();                                                                             // | || [B.1] S1_INN    ||
  omni_slice_t gut = omni_slice_empty();                                                                             // | || [B.1] S1_GUT    ||
  bool is_body = false;                                                                                              // | || [B.1] S1_BDY    ||
  uint8_t u8v = 0U;                                                                                                  // | || [B.1] S1_U8     ||
  int16_t i16v = 0;                                                                                                  // | || [B.1] S1_I16    ||
  uint16_t h16v = 0U;                                                                                                // | || [B.1] S1_H16    ||
  bool bv = false;                                                                                                   // | || [B.1] S1_BV     ||
  omnicode_data_identity_t toml_id;                                                                                  // | || [B.1] S1_IDT    ||
  omnicode_data_identity_t tab_id;                                                                                   // | || [B.1] S1_IDB    ||
  c_scan_append_row143(id_tab, &tab_len, "BLOCK 2: SCHEMA", false);                                                  // | || [B.1] S1_TR1    ||
  c_scan_append_row143(id_tab, &tab_len, "ROOM 2.1: SCHEMA", true);                                                  // | || [B.1] S1_TR2    ||
  c_scan_append_row143(                                                                                              // | || [B.1] S1_TR3A   ||
      id_tab, &tab_len, "id: omnicode.t0.demo | name: scan | layer: Floor2B", true);                                 // | || [B.1] S1_TR3B   ||
  c_scan_append_row143(id_tab, &tab_len, "version: 0.1.3-dev | rank: 2", true);                                      // | || [B.1] S1_TR4    ||
  if ((smid.len != (size_t)OMNI_CSCN_SUB_LEN) || !OMNI_SLICE_EQ_LIT(smid, "SCAN")                                    // | || [B.1] S1_SUB    ||
      || !OMNI_SLICE_STARTS_WITH_LIT(smid, "SC") || !OMNI_SLICE_CONTAINS_LIT(smid, "CA")                             // | || [B.1] S1_LIT    ||
      || !OMNI_SLICE_ENDS_WITH_LIT(smid, "AN") || !omni_slice_ends_with(smid, "SCAN")                                // | || [B.1] S1_EW1    ||
      || !omni_slice_ends_with_slice(smid, OMNI_SLICE_LIT("CAN"))                                                    // | || [B.1] S1_EW2    ||
      || omni_slice_ends_with(smid, (const char *)OMNI_NULL) || OMNI_SLICE_ENDS_WITH_LIT(smid, "SC")                 // | || [B.1] S1_EW3    ||
      || (omni_copy_slice_fixed(cp_buf, sizeof(cp_buf), OMNI_SLICE_LIT(" SCAN "))                                    // | || [B.1] S1_CP1    ||
          != (uint8_t)OMNI_CSCN_SUB_LEN)                                                                             // | || [B.1] S1_CP2    ||
      || (cp_buf[OMNI_CSCN_SUB_LEN] != '\0')                                                                         // | || [B.1] S1_CP3    ||
      || !omni_span_bytes_eq(cp_buf, "SCAN", (size_t)OMNI_CSCN_SUB_LEN)                                              // | || [B.1] S1_CP4    ||
      || omni_span_has_shebang(tab_span, sizeof(tab_span) - 1U)                                                      // | || [B.1] S1_NSB    ||
      || (omni_scan_types_eval_vault_cols((size_t)OMNI_TABLET_VAULT_COLS, false)                                     // | || [B.1] S1_EV43A  ||
          != OMNI_SCAN_TYPES_PROCEED)                                                                                // | || [B.1] S1_EV43B  ||
      || (omni_scan_types_eval_vault_cols((size_t)OMNI_TABLET_LEGACY_COLS, true)                                     // | || [B.1] S1_EV00A  ||
          != OMNI_SCAN_TYPES_AWAIT)                                                                                  // | || [B.1] S1_EV00B  ||
      || (omni_scan_parse_eval_ascii_span(tab_span, sizeof(tab_span) - 1U, &pcfg)                                    // | || [B.1] S1_EVTBA  ||
          != OMNI_SCAN_PARSE_PROCEED)                                                                                // | || [B.1] S1_EVTBB  ||
      || (omni_scan_parse_eval_ascii_span(tab_span, 0U, &pcfg) != OMNI_SCAN_PARSE_AWAIT)                             // | || [B.1] S1_EVEM   ||
      || (OMNI_SCHEMA_STR_CAP != OMNI_CSCN_EXP_STR_CAP)                                                              // | || [B.1] S1_CAP1   ||
      || (OMNI_SCHEMA_LAYER_CAP != OMNI_CSCN_EXP_LYR_CAP)                                                            // | || [B.1] S1_CAP2   ||
      || (OMNI_SCHEMA_VER_CAP != OMNI_CSCN_EXP_VER_CAP)                                                              // | || [B.1] S1_CAP3   ||
      || (OMNI_SCAN_PATH_MAX_BYTES_ABS != OMNI_CSCN_EXP_PT_MAX)                                                      // | || [B.1] S1_PTM    ||
      || (OMNI_SCAN_PATH_DEF_BYTES_FALLBACK != OMNI_CSCN_EXP_PT_DEF)                                                 // | || [B.1] S1_PTD    ||
      || (OMNI_SCAN_PATH_DEF_DEPTH_FALLBACK != OMNI_CSCN_EXP_PT_DEP)                                                 // | || [B.1] S1_PTP    ||
      || !omni_slice_is_empty(omni_slice_from_cstr((const char *)OMNI_NULL))                                         // | || [B.1] S1_CSN    ||
      || !OMNI_SLICE_EQ_LIT(omni_slice_from_cstr("SCAN"), "SCAN")                                                    // | || [B.1] S1_CSOK   ||
      || (omni_slice_cmp(OMNI_SLICE_LIT("alpha"), OMNI_SLICE_LIT("beta")) != -1)                                     // | || [B.1] S1_CMPL   ||
      || (omni_slice_cmp(OMNI_SLICE_LIT("beta"), OMNI_SLICE_LIT("alpha")) != 1)                                      // | || [B.1] S1_CMPG   ||
      || (omni_slice_cmp(OMNI_SLICE_LIT("alpha"), OMNI_SLICE_LIT("alpha")) != 0)                                     // | || [B.1] S1_CMPE   ||
      || (omni_slice_cmp(OMNI_SLICE_LIT("a"), OMNI_SLICE_LIT("ab")) != -1)                                           // | || [B.1] S1_CMPS   ||
      || (omni_slice_cmp(omni_slice_empty(), omni_slice_empty()) != 0)) {                                            // | || [B.1] S1_CMP0   ||
    return OMNI_CSCN_ROLLBACK;                                                                                       // | || [B.1] S1_R0     ||
  }                                                                                                                  // | || [B.1] S1_E0     ||
  if (!omni_parse_u8_slice(s255, &u8v) || (u8v != OMNI_CSCN_EXP_U8)                                                  // | || [B.1] S1_C1     ||
      || !omni_parse_i16_slice(sneg, &i16v) || (i16v != OMNI_CSCN_EXP_I16)                                           // | || [B.1] S1_C2     ||
      || !omni_parse_hex_u16_slice(shex, &h16v) || (h16v != OMNI_CSCN_EXP_HEX16)                                     // | || [B.1] S1_C3     ||
      || !omni_parse_bool_slice(strue, &bv) || !bv) {                                                                // | || [B.1] S1_C4     ||
    return OMNI_CSCN_ROLLBACK;                                                                                       // | || [B.1] S1_R1     ||
  }                                                                                                                  // | || [B.1] S1_E1     ||
  c_scan_fill_body143(body_row);                                                                                     // | || [B.1] S1_BROW   ||
  sr.ptr = body_row;                                                                                                 // | || [B.1] S1_SRP    ||
  sr.len = sizeof(body_row);                                                                                         // | || [B.1] S1_SRL    ||
  for (i = 0U; i < (size_t)OMNI_TABLET_LEGACY_COLS; ++i) { leg_row[i] = ' '; }                                       // | || [B.1] S1_LLP    ||
  leg_row[0] = '|';                                                                                                  // | || [B.1] S1_LL0    ||
  leg_row[OMNI_TABLET_LEGACY_PILLAR_IDX] = '|';                                                                      // | || [B.1] S1_LPL    ||
  leg_row[OMNI_TABLET_LEGACY_COLS - 1U] = '|';                                                                       // | || [B.1] S1_LR0    ||
  sl.ptr = leg_row;                                                                                                  // | || [B.1] S1_SLP    ||
  sl.len = sizeof(leg_row);                                                                                          // | || [B.1] S1_SLL    ||
  if (omni_slice_has_shebang(sr)                                                                                     // | || [B.1] S1_VRSB   ||
      || (omni_validate_tablet_row(sr, OMNI_CSCN_LINE_2, &inn, &gut, &is_body) != OMNI_SCAN_OK)                      // | || [B.1] S1_VROW1  ||
      || !is_body                                                                                                    // | || [B.1] S1_VROW2  ||
      || (omni_scan_vault_eval_row(&vcfg, sr, OMNI_CSCN_LINE_2, &inn, &gut, &is_body)                                // | || [B.1] S1_EVV1A  ||
          != OMNI_SCAN_VAULT_PROCEED)                                                                                // | || [B.1] S1_EVV1B  ||
      || (omni_scan_vault_eval_row(                                                                                  // | || [B.1] S1_EVVN1  ||
              (const omnicode_scan_vault_cfg_t *)OMNI_NULL, sr, OMNI_CSCN_LINE_2,                                    // | || [B.1] S1_EVVN2A ||
              &inn, &gut, &is_body)                                                                                  // | || [B.1] S1_EVVN2  ||
          != OMNI_SCAN_VAULT_AWAIT)                                                                                  // | || [B.1] S1_EVVN3  ||
      || (omni_scan_vault_eval_row(&lcfg, sl, OMNI_CSCN_LINE_2, &inn, &gut, &is_body)                                // | || [B.1] S1_EVV0A  ||
          != OMNI_SCAN_VAULT_AWAIT)) {                                                                               // | || [B.1] S1_EVV0B  ||
    return OMNI_CSCN_ROLLBACK;                                                                                       // | || [B.1] S1_R2     ||
  }                                                                                                                  // | || [B.1] S1_E2     ||
  if ((omni_parse_schema_identity_toml(id_toml, sizeof(id_toml) - 1U, &toml_id) != OMNI_SCAN_OK)                     // | || [B.1] S1_PTML   ||
      || (omni_parse_schema_identity_tablet(id_tab, tab_len, &tab_id) != OMNI_SCAN_OK)                               // | || [B.1] S1_PTAB   ||
      || !omni_data_identity_is_complete(&toml_id) || !omni_data_identity_is_complete(&tab_id)                       // | || [B.1] S1_PCMP   ||
      || !omni_data_identities_equal(&toml_id, &tab_id)                                                              // | || [B.1] S1_PEQ    ||
      || (omni_scan_identity_eval_pair(                                                                              // | || [B.1] S1_EP1    ||
              &icfg, id_toml, sizeof(id_toml) - 1U, id_tab, tab_len, &toml_id, &tab_id)                              // | || [B.1] S1_EP2    ||
          != OMNI_SCAN_IDENTITY_PROCEED)                                                                             // | || [B.1] S1_EP3    ||
      || (omni_scan_identity_eval_toml(                                                                              // | || [B.1] S1_EN1A   ||
              (const omnicode_scan_identity_cfg_t *)OMNI_NULL, id_toml,                                              // | || [B.1] S1_EN1B1  ||
              sizeof(id_toml) - 1U, &toml_id)                                                                        // | || [B.1] S1_EN1B   ||
          != OMNI_SCAN_IDENTITY_AWAIT)                                                                               // | || [B.1] S1_EN1C   ||
      || (omni_scan_identity_eval_tablet(                                                                            // | || [B.1] S1_EN2A   ||
              (const omnicode_scan_identity_cfg_t *)OMNI_NULL, id_tab, tab_len, &tab_id)                             // | || [B.1] S1_EN2B   ||
          != OMNI_SCAN_IDENTITY_AWAIT)                                                                               // | || [B.1] S1_EN2C   ||
      || (omni_scan_identity_eval_pair(                                                                              // | || [B.1] S1_EN3A   ||
              (const omnicode_scan_identity_cfg_t *)OMNI_NULL, id_toml,                                              // | || [B.1] S1_EN3B1  ||
              sizeof(id_toml) - 1U, id_tab, tab_len, &toml_id, &tab_id)                                              // | || [B.1] S1_EN3B   ||
          != OMNI_SCAN_IDENTITY_AWAIT)) {                                                                            // | || [B.1] S1_EN3C   ||
    return OMNI_CSCN_ROLLBACK;                                                                                       // | || [B.1] S1_R3     ||
  }                                                                                                                  // | || [B.1] S1_E3     ||
  {                                                                                                                  // | || [B.1] S1_W2_B   ||
    static const char ml_src[] = "\"\"\"\nline_a\nline_b\"\"\"";                                                     // | || [B.1] S1_ML     ||
    static const char seal_doc[] = "// || : @scripture_seal OMNI-SEAL-V2:O:demo:abcd :\n";                           // | || [B.1] S1_SLD    ||
    const omnicode_scan_path_cfg_t pt_cfg = omni_scan_path_fallback_cfg();                                           // | || [B.1] S1_PTCF   ||
    int32_t i32v = 0;                                                                                                // | || [B.1] S1_I32    ||
    int64_t i64v = 0;                                                                                                // | || [B.1] S1_I64    ||
    uint32_t h32v = 0U;                                                                                              // | || [B.1] S1_H32    ||
    omni_slice_t tbl_nm = omni_slice_empty();                                                                        // | || [B.1] S1_TNM    ||
    omni_slice_t arr_e1 = omni_slice_empty();                                                                        // | || [B.1] S1_AE1    ||
    omni_slice_t arr_e2 = omni_slice_empty();                                                                        // | || [B.1] S1_AE2    ||
    omni_slice_t ml_out = omni_slice_empty();                                                                        // | || [B.1] S1_MLO    ||
    omni_slice_t tag_k = omni_slice_empty();                                                                         // | || [B.1] S1_TK     ||
    omni_slice_t tag_v = omni_slice_empty();                                                                         // | || [B.1] S1_TV     ||
    omni_slice_t v2_out = omni_slice_empty();                                                                        // | || [B.1] S1_V2O    ||
    size_t acur = 0U;                                                                                                // | || [B.1] S1_ACU    ||
    size_t mcur = 0U;                                                                                                // | || [B.1] S1_MCU    ||
    omnicode_uri_scheme_t usch = OMNI_URI_NONE;                                                                      // | || [B.1] S1_USC    ||
    omni_slice_t ubody = omni_slice_empty();                                                                         // | || [B.1] S1_UBD    ||
    omni_slice_t trole = omni_slice_empty();                                                                         // | || [B.1] S1_TRL    ||
    omni_slice_t arest = omni_slice_empty();                                                                         // | || [B.1] S1_ARS    ||
    omni_slice_t aname = omni_slice_empty();                                                                         // | || [B.1] S1_ANM    ||
    omni_slice_t ctrit = omni_slice_empty();                                                                         // | || [B.1] S1_CTR    ||
    uint8_t p_trk = 0U;                                                                                              // | || [B.1] S1_PTK    ||
    uint8_t p_dpt = 0U;                                                                                              // | || [B.1] S1_PDP    ||
    uint8_t p_cub = 0U;                                                                                              // | || [B.1] S1_PCB    ||
    uint8_t p_off = 0U;                                                                                              // | || [B.1] S1_POF    ||
    int8_t p_slt = 0;                                                                                                // | || [B.1] S1_PSL    ||
    bool p_num = false;                                                                                              // | || [B.1] S1_PNM    ||
    if (!omni_parse_i32_slice(OMNI_SLICE_LIT("-2147483648"), &i32v) || (i32v != OMNI_CSCN_EXP_I32)                   // | || [B.1] S1_W1     ||
        || !omni_parse_i64_slice(OMNI_SLICE_LIT("-9223372036854775808"), &i64v)                                      // | || [B.1] S1_W2     ||
        || (i64v != OMNI_CSCN_EXP_I64)                                                                               // | || [B.1] S1_W3     ||
        || !omni_parse_hex_u32_slice(OMNI_SLICE_LIT("0xDEADBEEF"), &h32v)                                            // | || [B.1] S1_W4     ||
        || (h32v != OMNI_CSCN_EXP_HEX32)                                                                             // | || [B.1] S1_W5     ||
        || !omni_vault_parse_array_table_header(OMNI_SLICE_LIT("[[scan_leaves]] # ok"), &tbl_nm)                     // | || [B.1] S1_W6     ||
        || !OMNI_SLICE_EQ_LIT(tbl_nm, "scan_leaves")                                                                 // | || [B.1] S1_W7     ||
        || !omni_vault_next_inline_array_elem(OMNI_SLICE_LIT("[\"a,b\", 42]"), &acur, &arr_e1)                       // | || [B.1] S1_W8     ||
        || !OMNI_SLICE_EQ_LIT(arr_e1, "\"a,b\"")                                                                     // | || [B.1] S1_W9     ||
        || !omni_vault_next_inline_array_elem(OMNI_SLICE_LIT("[\"a,b\", 42]"), &acur, &arr_e2)                       // | || [B.1] S1_W10    ||
        || !OMNI_SLICE_EQ_LIT(arr_e2, "42")                                                                          // | || [B.1] S1_W11    ||
        || !omni_vault_scan_multiline_basic(ml_src, sizeof(ml_src) - 1U, &mcur, &ml_out)                             // | || [B.1] S1_W12    ||
        || !OMNI_SLICE_EQ_LIT(ml_out, "line_a\nline_b")                                                              // | || [B.1] S1_W13    ||
        || !omni_identity_scan_comment_tag(OMNI_SLICE_LIT("// || @id omni.scan ||"), &tag_k, &tag_v)                 // | || [B.1] S1_W14    ||
        || !OMNI_SLICE_EQ_LIT(tag_k, "id")                                                                           // | || [B.1] S1_W15    ||
        || !omni_identity_scan_v2_seal(seal_doc, sizeof(seal_doc) - 1U, &v2_out)                                     // | || [B.1] S1_W16    ||
        || !OMNI_SLICE_EQ_LIT(v2_out, "OMNI-SEAL-V2:O:demo:abcd")) {                                                 // | || [B.1] S1_W17    ||
      return OMNI_CSCN_ROLLBACK;                                                                                     // | || [B.1] S1_WR1    ||
    }                                                                                                                // | || [B.1] S1_WE1    ||
    if ((omni_scan_path_classify_uri(OMNI_SLICE_LIT("rom://vx02/C30"), &usch, &ubody)                                // | || [B.1] S1_P1A    ||
         != OMNI_SCAN_PATH_PROCEED)                                                                                  // | || [B.1] S1_P1B1   ||
        || (usch != OMNI_URI_ROM) || !OMNI_SLICE_EQ_LIT(ubody, "vx02/C30")                                           // | || [B.1] S1_P1B2   ||
        || (omni_scan_path_classify_uri(OMNI_SLICE_LIT("faithnet://peer/a"), &usch, &ubody)                          // | || [B.1] S1_P2A    ||
            != OMNI_SCAN_PATH_PROCEED) || (usch != OMNI_URI_FAITHNET)                                                // | || [B.1] S1_P2B    ||
        || (omni_scan_path_classify_uri(OMNI_SLICE_LIT("vaultfs://tov/r"), &usch, &ubody)                            // | || [B.1] S1_P3A    ||
            != OMNI_SCAN_PATH_PROCEED) || (usch != OMNI_URI_VAULTFS)                                                 // | || [B.1] S1_P3B    ||
        || (omni_scan_path_classify_uri(OMNI_SLICE_LIT("plain/rel"), &usch, &ubody)                                  // | || [B.1] S1_P4A    ||
            != OMNI_SCAN_PATH_PROCEED) || (usch != OMNI_URI_NONE)                                                    // | || [B.1] S1_P4B    ||
        || (omni_scan_path_classify_uri(OMNI_SLICE_LIT("rom://"), &usch, &ubody)                                     // | || [B.1] S1_P5A    ||
            != OMNI_SCAN_PATH_AWAIT)                                                                                 // | || [B.1] S1_P5B    ||
        || (omni_scan_path_validate(&pt_cfg, OMNI_SLICE_LIT("vaultfs://tov/root/file"), &p_dpt)                      // | || [B.1] S1_P6A    ||
            != OMNI_SCAN_PATH_PROCEED) || (p_dpt != OMNI_CSCN_EXP_DEPTH3)                                            // | || [B.1] S1_P6B    ||
        || !omni_scan_path_parse_track_dir(OMNI_SLICE_LIT("<TRACK 7> : {Ops}"), &p_trk, &trole)                      // | || [B.1] S1_P7A    ||
        || (p_trk != OMNI_CSCN_EXP_TRK7) || !OMNI_SLICE_EQ_LIT(trole, "Ops")                                         // | || [B.1] S1_P7B    ||
        || !omni_scan_path_is_agents_root(OMNI_SLICE_LIT("![.agents]/laws/t4"), &arest)                              // | || [B.1] S1_P8A    ||
        || !OMNI_SLICE_EQ_LIT(arest, "laws/t4")                                                                      // | || [B.1] S1_P8B    ||
        || !omni_scan_path_parse_at_token(OMNI_SLICE_LIT("@-7"), &p_num, &p_slt, &aname)                             // | || [B.1] S1_P9A    ||
        || !p_num || (p_slt != OMNI_CSCN_EXP_SLOT_N7)                                                                // | || [B.1] S1_P9B    ||
        || !omni_scan_path_parse_at_token(OMNI_SLICE_LIT("@hal_bus"), &p_num, &p_slt, &aname)                        // | || [B.1] S1_P10A   ||
        || p_num || !OMNI_SLICE_EQ_LIT(aname, "hal_bus")                                                             // | || [B.1] S1_P10B   ||
        || !omni_scan_path_parse_cube_slice(                                                                         // | || [B.1] S1_P11A1  ||
                OMNI_SLICE_LIT("[C30.53[-0+++]]"), &p_cub, &p_off, &ctrit)                                           // | || [B.1] S1_P11A2  ||
        || (p_cub != OMNI_CSCN_EXP_CUBE30) || (p_off != OMNI_CSCN_EXP_OFF53)                                         // | || [B.1] S1_P11B   ||
        || !OMNI_SLICE_EQ_LIT(ctrit, "-0+++")) {                                                                     // | || [B.1] S1_P11C   ||
      return OMNI_CSCN_ROLLBACK;                                                                                     // | || [B.1] S1_PR1    ||
    }                                                                                                                // | || [B.1] S1_PE1    ||
  }                                                                                                                  // | || [B.1] S1_W2_E   ||
  return OMNI_CSCN_PROCEED;                                                                                          // | || [B.1] S1_OK     ||
}                                                                                                                    // | || [B.1] END_S1    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Section 2 Never Fail - Traps, #! W^X & Atomic Non-Mutation Canaries | Z=0 ADVERSARIAL ]-----+ || [B.2] NVR_FAIL  ||
// || | DOC: WHAT - Verifies NULL, non-ASCII, radix OVF, strict TAB/CR, #! W^X halt, legacy reject & sink canaries.     | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees Leaves 0..3 fail closed with zero partial caller sink writes across all 6 C/C++ builds.  | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Seeds canary stack sinks before invoking failing split_two, i8_range, split_pipes, unquote & room.  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Section 2 Adversarial Traps, #! W^X Halt & Atomic Sink Non-Mutation Canaries ]--------------------- | || [B.2.1] ADVERS  ||
/** @brief Verify bad ASCII, overflows, #! W^X, legacy width & atomic non-mutation canaries hold. */                 // | || [B.2] DOC_S2    ||
OMNI_NODISCARD static inline enum omnicode_c_scan_verdict                                                            // | || [B.2] RET_S2    ||
c_scan_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                         // | || [B.2] FN_S2     ||
  static const char shebang_row[] = "#!/bin/sh                                    ";                                 // | || [B.2] S2_SB     ||
  static const char wx_hi[] = "#!/bin/sh\n\x80[schema]\nid = \"x\"\n";                                               // | || [B.2] S2_WXH    ||
  static const char bad_utf[] = { 'a', 'b', OMNI_CSCN_BAD_HI_BYTE };                                                 // | || [B.2] S2_HI     ||
  static const char tab_str[] = "a\tb";                                                                              // | || [B.2] S2_TAB    ||
  const omnicode_scan_parse_cfg_t p_notab = {                                                                        // | || [B.2] S2_PN1    ||
      OMNI_SCAN_PARSE_INTERFACE_REV, OMNI_SCAN_PARSE_MODE_ALL, 0U,                                                   // | || [B.2] S2_PN2    ||
      (uint8_t)OMNI_SCAN_ASCII_MIN, (uint8_t)OMNI_SCAN_ASCII_MAX};                                                   // | || [B.2] S2_PN3    ||
  const omnicode_scan_vault_cfg_t v_strict = omni_scan_vault_fallback_cfg();                                         // | || [B.2] S2_VS     ||
  omnicode_scan_vault_cfg_t v_zrev = v_strict;                                                                       // | || [B.2] S2_VZ     ||
  const omnicode_scan_identity_cfg_t i_def = omni_scan_identity_fallback_cfg();                                      // | || [B.2] S2_ID1    ||
  omnicode_scan_identity_cfg_t i_zrev = i_def;                                                                       // | || [B.2] S2_IZ     ||
  const omni_slice_t s256 = OMNI_SLICE_LIT("256");                                                                   // | || [B.2] S2_S256   ||
  const omni_slice_t s128 = OMNI_SLICE_LIT("128");                                                                   // | || [B.2] S2_S128   ||
  const omni_slice_t shex_wide = OMNI_SLICE_LIT("0x0001");                                                           // | || [B.2] S2_SXW    ||
  const omni_slice_t shb = OMNI_SLICE_LIT("#!/bin/sh                                    ");                          // | || [B.2] S2_SHB    ||
  const omni_slice_t cny_sl = OMNI_SLICE_LIT("CANARY");                                                              // | || [B.2] S2_CSL    ||
  omni_slice_t inn = cny_sl;                                                                                         // | || [B.2] S2_INN    ||
  omni_slice_t gut = cny_sl;                                                                                         // | || [B.2] S2_GUT    ||
  omni_slice_t tk_a = cny_sl;                                                                                        // | || [B.2] S2_TKA    ||
  omni_slice_t tk_b = cny_sl;                                                                                        // | || [B.2] S2_TKB    ||
  omni_slice_t pcells[OMNI_CSCN_PIPES_3];                                                                            // | || [B.2] S2_PCL    ||
  omni_slice_t unq_c = cny_sl;                                                                                       // | || [B.2] S2_UNQ    ||
  bool is_body = true;                                                                                               // | || [B.2] S2_BDY    ||
  uint8_t u8v = 0U;                                                                                                  // | || [B.2] S2_U8     ||
  int8_t i8v = 0;                                                                                                    // | || [B.2] S2_I8     ||
  int8_t rmin = OMNI_CSCN_CANARY_I8;                                                                                 // | || [B.2] S2_RMN    ||
  int8_t rmax = OMNI_CSCN_CANARY_I8;                                                                                 // | || [B.2] S2_RMX    ||
  uint8_t cmaj = OMNI_CSCN_CANARY_U8;                                                                                // | || [B.2] S2_CMJ    ||
  uint8_t cmin = OMNI_CSCN_CANARY_U8;                                                                                // | || [B.2] S2_CMN    ||
  omnicode_data_identity_t dummy;                                                                                    // | || [B.2] S2_ID     ||
  pcells[0] = cny_sl; pcells[1] = cny_sl; pcells[OMNI_CSCN_WALL_2] = cny_sl;                                         // | || [B.2] S2_PC0    ||
  v_zrev.version_tag = 0U;                                                                                           // | || [B.2] S2_VZR    ||
  i_zrev.version_tag = 0U;                                                                                           // | || [B.2] S2_IZR    ||
  omni_data_identity_zero(&dummy);                                                                                   // | || [B.2] S2_DZR    ||
  dummy.rank = OMNI_CSCN_CANARY_RANK;                                                                                // | || [B.2] S2_DRK    ||
  dummy.id[0] = 'C';                                                                                                 // | || [B.2] S2_DID    ||
  if (!omni_span_has_shebang(shebang_row, sizeof(shebang_row) - 1U) || !omni_slice_has_shebang(shb)                  // | || [B.2] S2_SH1    ||
      || omni_span_has_shebang((const char *)OMNI_NULL, (size_t)OMNI_CSCN_WALL_2)                                    // | || [B.2] S2_SH2    ||
      || (omni_scan_types_validate_cfg((const omnicode_scan_types_cfg_t *)OMNI_NULL)                                 // | || [B.2] S2_VN0A   ||
          != OMNI_SCAN_TYPES_ROLLBACK)                                                                               // | || [B.2] S2_VN0B   ||
      || (omni_scan_parse_validate_cfg((const omnicode_scan_parse_cfg_t *)OMNI_NULL)                                 // | || [B.2] S2_VN1A   ||
          != OMNI_SCAN_PARSE_ROLLBACK)                                                                               // | || [B.2] S2_VN1B   ||
      || (omni_scan_vault_validate_cfg((const omnicode_scan_vault_cfg_t *)OMNI_NULL)                                 // | || [B.2] S2_VN2A   ||
          != OMNI_SCAN_VAULT_ROLLBACK)                                                                               // | || [B.2] S2_VN2B   ||
      || (omni_scan_vault_validate_cfg(&v_zrev) != OMNI_SCAN_VAULT_HALT)                                             // | || [B.2] S2_VZH    ||
      || (omni_scan_identity_validate_cfg((const omnicode_scan_identity_cfg_t *)OMNI_NULL)                           // | || [B.2] S2_VN3A   ||
          != OMNI_SCAN_IDENTITY_ROLLBACK)                                                                            // | || [B.2] S2_VN3B   ||
      || (omni_scan_identity_validate_cfg(&i_zrev) != OMNI_SCAN_IDENTITY_HALT)) {                                    // | || [B.2] S2_IZH    ||
    return OMNI_CSCN_ROLLBACK;                                                                                       // | || [B.2] S2_RVN    ||
  }                                                                                                                  // | || [B.2] S2_EVN    ||
  if (omni_parse_u8_slice(s256, &u8v) || omni_parse_u8_slice(s256, (uint8_t *)OMNI_NULL)                             // | || [B.2] S2_C1     ||
      || omni_parse_i8_slice(s128, &i8v) || omni_parse_hex_u8_slice(shex_wide, &u8v)                                 // | || [B.2] S2_C2     ||
      || (omni_scan_types_eval_vault_cols((size_t)OMNI_CSCN_BAD_COLS, true)                                          // | || [B.2] S2_C2BA   ||
          != OMNI_SCAN_TYPES_ROLLBACK)) {                                                                            // | || [B.2] S2_C2BB   ||
    return OMNI_CSCN_ROLLBACK;                                                                                       // | || [B.2] S2_R1     ||
  }                                                                                                                  // | || [B.2] S2_E1     ||
  if (omni_validate_ascii_span(bad_utf, sizeof(bad_utf))                                                             // | || [B.2] S2_C3     ||
      || omni_validate_ascii_span((const char *)OMNI_NULL, 1U)                                                       // | || [B.2] S2_C4     ||
      || omni_room_matches_block(OMNI_CSCN_BLK_3, OMNI_CSCN_RM_4)                                                    // | || [B.2] S2_C5     ||
      || (omni_scan_parse_eval_ascii_span(tab_str, sizeof(tab_str) - 1U, &p_notab)                                   // | || [B.2] S2_C6A    ||
          != OMNI_SCAN_PARSE_ROLLBACK)                                                                               // | || [B.2] S2_C6B    ||
      || (omni_scan_parse_eval_ascii_span(bad_utf, sizeof(bad_utf), &p_notab)                                        // | || [B.2] S2_C7A    ||
          != OMNI_SCAN_PARSE_ROLLBACK)                                                                               // | || [B.2] S2_C7B    ||
      || (omni_scan_parse_eval_ascii_span(shebang_row, sizeof(shebang_row) - 1U, &p_notab)                           // | || [B.2] S2_C8A    ||
          != OMNI_SCAN_PARSE_HALT)) {                                                                                // | || [B.2] S2_C8B    ||
    return OMNI_CSCN_ROLLBACK;                                                                                       // | || [B.2] S2_R2     ||
  }                                                                                                                  // | || [B.2] S2_E2     ||
  if (omni_split_two_tokens(OMNI_SLICE_LIT("only_one"), &tk_a, &tk_b)                                                // | || [B.2] S2_CN1    ||
      || (tk_a.ptr != cny_sl.ptr) || (tk_b.ptr != cny_sl.ptr)                                                        // | || [B.2] S2_CN2    ||
      || omni_parse_i8_range(OMNI_SLICE_LIT("-13..999"), &rmin, &rmax)                                               // | || [B.2] S2_CN3    ||
      || (rmin != OMNI_CSCN_CANARY_I8) || (rmax != OMNI_CSCN_CANARY_I8)                                              // | || [B.2] S2_CN4    ||
      || omni_split_pipes(OMNI_SLICE_LIT("| one | two |"), pcells, OMNI_CSCN_PIPES_3)                                // | || [B.2] S2_CN5    ||
      || (pcells[0].ptr != cny_sl.ptr) || (pcells[1].ptr != cny_sl.ptr)                                              // | || [B.2] S2_CN6    ||
      || omni_unquote_toml(OMNI_SLICE_LIT("plain"), &unq_c) || (unq_c.ptr != cny_sl.ptr)                             // | || [B.2] S2_CN7    ||
      || omni_parse_room_marker(OMNI_SLICE_LIT("| ROOM 3.x:"), &cmaj, &cmin)                                         // | || [B.2] S2_CN8    ||
      || (cmaj != OMNI_CSCN_CANARY_U8) || (cmin != OMNI_CSCN_CANARY_U8)) {                                           // | || [B.2] S2_CN9    ||
    return OMNI_CSCN_ROLLBACK;                                                                                       // | || [B.2] S2_RCN    ||
  }                                                                                                                  // | || [B.2] S2_ECN    ||
  if ((omni_validate_tablet_row(shb, OMNI_CSCN_LINE_1, &inn, &gut, &is_body)                                         // | || [B.2] S2_WX1A   ||
       != OMNI_SCAN_ERR_WX_HALT)                                                                                     // | || [B.2] S2_WX1B   ||
      || (omni_scan_vault_eval_row(&v_strict, shb, OMNI_CSCN_LINE_1, &inn, &gut, &is_body)                           // | || [B.2] S2_WX2A   ||
          != OMNI_SCAN_VAULT_HALT)                                                                                   // | || [B.2] S2_WX2B   ||
      || (inn.ptr != cny_sl.ptr) || !is_body                                                                         // | || [B.2] S2_WXC    ||
      || (omni_parse_schema_identity_toml(wx_hi, sizeof(wx_hi) - 1U, &dummy)                                         // | || [B.2] S2_IWX1   ||
          != OMNI_SCAN_ERR_WX_HALT)                                                                                  // | || [B.2] S2_IWX2   ||
      || (omni_parse_schema_identity_toml((const char *)OMNI_NULL, OMNI_CSCN_ID_PROBE_LEN, &dummy)                   // | || [B.2] S2_NUL1   ||
          != OMNI_SCAN_ERR_BOUNDS)                                                                                   // | || [B.2] S2_NUL2   ||
      || (omni_scan_identity_eval_pair(                                                                              // | || [B.2] S2_IEP1   ||
              &i_def, wx_hi, sizeof(wx_hi) - 1U, wx_hi, sizeof(wx_hi) - 1U,                                          // | || [B.2] S2_IEP2   ||
              &dummy, (omnicode_data_identity_t *)OMNI_NULL)                                                         // | || [B.2] S2_IEP3   ||
          != OMNI_SCAN_IDENTITY_HALT)                                                                                // | || [B.2] S2_IEP4   ||
      || (dummy.rank != OMNI_CSCN_CANARY_RANK) || (dummy.id[0] != 'C')) {                                            // | || [B.2] S2_DCNY   ||
    return OMNI_CSCN_HALT;                                                                                           // | || [B.2] S2_R3     ||
  }                                                                                                                  // | || [B.2] S2_E3     ||
  {                                                                                                                  // | || [B.2] S2_LG_B   ||
    char leg_row[OMNI_TABLET_LEGACY_COLS];                                                                           // | || [B.2] S2_LGBF   ||
    omni_slice_t sleg;                                                                                               // | || [B.2] S2_LGSL   ||
    size_t li = 0U;                                                                                                  // | || [B.2] S2_LGI    ||
    for (li = 0U; li < (size_t)OMNI_TABLET_LEGACY_COLS; ++li) { leg_row[li] = ' '; }                                 // | || [B.2] S2_LGLP   ||
    leg_row[0] = '|';                                                                                                // | || [B.2] S2_LGL0   ||
    leg_row[OMNI_TABLET_LEGACY_PILLAR_IDX] = '|';                                                                    // | || [B.2] S2_LGPL   ||
    leg_row[OMNI_TABLET_LEGACY_COLS - 1U] = '|';                                                                     // | || [B.2] S2_LGR    ||
    sleg.ptr = leg_row;                                                                                              // | || [B.2] S2_LGP    ||
    sleg.len = sizeof(leg_row);                                                                                      // | || [B.2] S2_LGL    ||
    if ((omni_validate_tablet_row(sleg, OMNI_CSCN_LINE_2, &inn, &gut, &is_body)                                      // | || [B.2] S2_LGCK1  ||
         != OMNI_SCAN_ERR_BOUNDS)                                                                                    // | || [B.2] S2_LGCK2  ||
        || (omni_scan_vault_eval_row(&v_strict, sleg, OMNI_CSCN_LINE_2, &inn, &gut, &is_body)                        // | || [B.2] S2_LGV1   ||
            != OMNI_SCAN_VAULT_ROLLBACK)                                                                             // | || [B.2] S2_LGV2   ||
        || (inn.ptr != cny_sl.ptr) || !is_body) {                                                                    // | || [B.2] S2_LGCN   ||
      return OMNI_CSCN_ROLLBACK;                                                                                     // | || [B.2] S2_LGRB   ||
    }                                                                                                                // | || [B.2] S2_LGE1   ||
  }                                                                                                                  // | || [B.2] S2_LG_E   ||
  {                                                                                                                  // | || [B.2] S2_SEC_B  ||
    omnicode_scan_types_cfg_t t_vr = omni_scan_types_fallback_cfg();                                                 // | || [B.2] S2_TVR    ||
    omnicode_scan_parse_cfg_t p_vr = omni_scan_parse_fallback_cfg();                                                 // | || [B.2] S2_PVR    ||
    omnicode_scan_vault_cfg_t v_vr = v_strict;                                                                       // | || [B.2] S2_VVR    ||
    omnicode_scan_identity_cfg_t i_vr = i_def;                                                                       // | || [B.2] S2_IVR    ||
    char fz_buf[OMNI_SCHEMA_VER_CAP];                                                                                // | || [B.2] S2_FZB    ||
    char w_row[OMNI_TABLET_VAULT_COLS];                                                                              // | || [B.2] S2_WROW   ||
    omni_slice_t w_sl;                                                                                               // | || [B.2] S2_WSL    ||
    omni_slice_t fz_sl = cny_sl;                                                                                     // | || [B.2] S2_FZS    ||
    size_t wrap_cur = 0U;                                                                                            // | || [B.2] S2_WRP    ||
    const size_t wrap_pil = (~((size_t)0U)) - 1U;                                                                    // | || [B.2] S2_WPIL   ||
    c_scan_fill_body143(w_row);                                                                                      // | || [B.2] S2_WFIL   ||
    w_sl.ptr = w_row;                                                                                                // | || [B.2] S2_WSP    ||
    w_sl.len = sizeof(w_row);                                                                                        // | || [B.2] S2_WSLN   ||
    t_vr.version_tag = OMNI_SCAN_VOID_REV32;                                                                         // | || [B.2] S2_STV    ||
    p_vr.version_tag = OMNI_SCAN_VOID_REV32;                                                                         // | || [B.2] S2_SPV    ||
    v_vr.version_tag = OMNI_SCAN_VOID_REV32;                                                                         // | || [B.2] S2_SVV    ||
    i_vr.version_tag = OMNI_SCAN_VOID_REV32;                                                                         // | || [B.2] S2_SIV    ||
    if ((omni_scan_types_validate_cfg(&t_vr) != OMNI_SCAN_TYPES_HALT)                                                // | || [B.2] S2_V32_0  ||
        || (omni_scan_parse_validate_cfg(&p_vr) != OMNI_SCAN_PARSE_HALT)                                             // | || [B.2] S2_V32_1  ||
        || (omni_scan_vault_validate_cfg(&v_vr) != OMNI_SCAN_VAULT_HALT)                                             // | || [B.2] S2_V32_2  ||
        || (omni_scan_identity_validate_cfg(&i_vr) != OMNI_SCAN_IDENTITY_HALT)) {                                    // | || [B.2] S2_V32_3  ||
      return OMNI_CSCN_HALT;                                                                                         // | || [B.2] S2_V32_H  ||
    }                                                                                                                // | || [B.2] S2_V32_E  ||
    {                                                                                                                // | || [B.2] S2_PT_B   ||
      static const char p_nul[] = { 'a', '/', '\0', 'b' };                                                           // | || [B.2] S2_PNL    ||
      static const char p_ff[] = { 'a', '/', (char)OMNI_CSCN_VOID_U8 };                                              // | || [B.2] S2_PFF    ||
      const omnicode_scan_path_cfg_t pt_flb = omni_scan_path_fallback_cfg();                                         // | || [B.2] S2_PTF    ||
      omnicode_scan_path_cfg_t pt_vr = pt_flb;                                                                       // | || [B.2] S2_PTV    ||
      uint8_t pt_dpt = OMNI_CSCN_CANARY_U8;                                                                          // | || [B.2] S2_PTD    ||
      uint8_t pt_cub = OMNI_CSCN_CANARY_U8;                                                                          // | || [B.2] S2_PTC    ||
      uint8_t pt_off = OMNI_CSCN_CANARY_U8;                                                                          // | || [B.2] S2_PTO    ||
      omnicode_uri_scheme_t pt_sch = OMNI_URI_ROM;                                                                   // | || [B.2] S2_PTS    ||
      omni_slice_t pt_sl = cny_sl;                                                                                   // | || [B.2] S2_PTL    ||
      pt_vr.version_tag = OMNI_SCAN_VOID_REV32;                                                                      // | || [B.2] S2_PVS    ||
      if ((omni_scan_path_validate_cfg(&pt_vr) != OMNI_SCAN_PATH_HALT)                                               // | || [B.2] S2_PT1    ||
          || (omni_scan_path_validate(&pt_flb, omni_slice_from_parts(p_nul, sizeof(p_nul)), &pt_dpt)                 // | || [B.2] S2_PT2A   ||
              != OMNI_SCAN_PATH_HALT)                                                                                // | || [B.2] S2_PT2B   ||
          || (omni_scan_path_validate(&pt_flb, omni_slice_from_parts(p_ff, sizeof(p_ff)), &pt_dpt)                   // | || [B.2] S2_PT3A   ||
              != OMNI_SCAN_PATH_HALT)                                                                                // | || [B.2] S2_PT3B   ||
          || (omni_scan_path_validate(&pt_flb, OMNI_SLICE_LIT("#!/bin/sh"), &pt_dpt)                                 // | || [B.2] S2_PT4A   ||
              != OMNI_SCAN_PATH_HALT)                                                                                // | || [B.2] S2_PT4B   ||
          || (omni_scan_path_validate(&pt_flb, OMNI_SLICE_LIT("a/../b"), &pt_dpt)                                    // | || [B.2] S2_PT5A   ||
              != OMNI_SCAN_PATH_ROLLBACK)                                                                            // | || [B.2] S2_PT5B   ||
          || (omni_scan_path_validate(&pt_flb, OMNI_SLICE_LIT("a\\b"), &pt_dpt)                                      // | || [B.2] S2_PT6A   ||
              != OMNI_SCAN_PATH_ROLLBACK)                                                                            // | || [B.2] S2_PT6B   ||
          || (omni_scan_path_classify_uri(OMNI_SLICE_LIT("http://x"), &pt_sch, &pt_sl)                               // | || [B.2] S2_PT7A   ||
              != OMNI_SCAN_PATH_ROLLBACK)                                                                            // | || [B.2] S2_PT7B   ||
          || omni_scan_path_parse_cube_slice(                                                                        // | || [B.2] S2_PT8A   ||
                 OMNI_SLICE_LIT("[C128.0[-----]]"), &pt_cub, &pt_off, &pt_sl)                                        // | || [B.2] S2_PT8B   ||
          || (pt_dpt != OMNI_CSCN_CANARY_U8) || (pt_cub != OMNI_CSCN_CANARY_U8)                                      // | || [B.2] S2_PT9    ||
          || (pt_off != OMNI_CSCN_CANARY_U8) || (pt_sch != OMNI_URI_ROM)                                             // | || [B.2] S2_PT10A  ||
          || (pt_sl.ptr != cny_sl.ptr)) {                                                                            // | || [B.2] S2_PT10B  ||
        return OMNI_CSCN_HALT;                                                                                       // | || [B.2] S2_PTH    ||
      }                                                                                                              // | || [B.2] S2_PTE1   ||
    }                                                                                                                // | || [B.2] S2_PT_E   ||
    if (omni_next_line("a", OMNI_SCAN_PARSE_SIZE_MAX, &wrap_cur, &fz_sl)                                             // | || [B.2] S2_NLW    ||
        || (omni_freeze_ascii_slice(fz_buf, sizeof(fz_buf), bad_utf, sizeof(bad_utf), &fz_sl)                        // | || [B.2] S2_FA1A   ||
            != OMNI_SCAN_PARSE_ROLLBACK)                                                                             // | || [B.2] S2_FA1B   ||
        || (fz_buf[0] != '\0') || (fz_sl.ptr != cny_sl.ptr)                                                          // | || [B.2] S2_FA1C   ||
        || (omni_freeze_ascii_slice(fz_buf, sizeof(fz_buf), shebang_row,                                             // | || [B.2] S2_FA2A   ||
                (size_t)OMNI_CSCN_WALL_2, &fz_sl) != OMNI_SCAN_PARSE_HALT)                                           // | || [B.2] S2_FA2B   ||
        || (fz_buf[0] != '\0') || (fz_sl.ptr != cny_sl.ptr)                                                          // | || [B.2] S2_FA2C   ||
        || (omni_freeze_ascii_slice(fz_buf, sizeof(fz_buf), "SCAN", (size_t)OMNI_CSCN_RM_4, &fz_sl)                  // | || [B.2] S2_FA3A   ||
            != OMNI_SCAN_PARSE_PROCEED)                                                                              // | || [B.2] S2_FA3B   ||
        || !omni_slice_eq(fz_sl, "SCAN") || (fz_buf[OMNI_CSCN_RM_4] != '\0')                                         // | || [B.2] S2_FA3C   ||
        || (omni_collide_wide_tablet_row(                                                                            // | || [B.2] S2_WR1A   ||
                w_sl, (size_t)OMNI_TABLET_VAULT_COLS, wrap_pil, &inn, &gut, &is_body)                                // | || [B.2] S2_WR1B   ||
            != OMNI_SCAN_ERR_BOUNDS)                                                                                 // | || [B.2] S2_WR1C   ||
        || (omni_collide_wide_tablet_row(                                                                            // | || [B.2] S2_WR2A   ||
                w_sl, (size_t)OMNI_TABLET_VAULT_COLS, ~((size_t)0U), &inn, &gut, &is_body)                           // | || [B.2] S2_WR2B   ||
            != OMNI_SCAN_ERR_BOUNDS)                                                                                 // | || [B.2] S2_WR2C   ||
        || (inn.ptr != cny_sl.ptr) || (gut.ptr != cny_sl.ptr) || !is_body) {                                         // | || [B.2] S2_WRCN   ||
      return OMNI_CSCN_ROLLBACK;                                                                                     // | || [B.2] S2_FA_R   ||
    }                                                                                                                // | || [B.2] S2_FA_E   ||
  }                                                                                                                  // | || [B.2] S2_SEC_E  ||
  return OMNI_CSCN_PROCEED;                                                                                          // | || [B.2] S2_OK     ||
}                                                                                                                    // | || [B.2] END_S2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Section 3 Invariants - Staged DAG & Leaves 0..3 Twin-Rail Flight Cards | Z=0 INVARIANTS ]-----+ || [B.3] INVAR     ||
// || | DOC: WHAT - Verifies 0x00..0x0F staging, 5-of-16 coherence & Leaves 0..3 execute() (+1/0/-1/-2 + canaries).     | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Ensures every upgraded Floor 2B leaf's 20B Flight Card & baton (0x01..0x0F) is externally sound.    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Drives execute() on types, parse, vault & identity through nominal, fallback, conflict & void.      | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Leaves 0..3 Twin-Rail Flight Card Verification & 0x00..0x0F Staged DAG Invariants ]---------------- | || [B.3.1] DAG_FC  ||
/** @brief Exercise Leaf 0..3 Rev 5 execute() Twin-Rail Flight Cards (+1/0/-1/-2) & canaries. */                     // | || [B.3] DOC_LFC   ||
OMNI_NODISCARD static inline enum omnicode_c_scan_verdict                                                            // | || [B.3] RET_LFC   ||
c_scan_verify_leaves0123_flight_cards_(void) OMNI_NOEXCEPT {                                                         // | || [B.3] FN_LFC    ||
  const omnicode_scan_types_cfg_t t_ok = omni_scan_types_default_cfg();                                              // | || [B.3] L0_OK     ||
  const omnicode_scan_types_cfg_t t_flb = omni_scan_types_fallback_cfg();                                            // | || [B.3] L0_FLB    ||
  const omnicode_scan_types_cfg_t t_bad = {                                                                          // | || [B.3] L0_BD1    ||
      OMNI_SCAN_TYPES_INTERFACE_REV, OMNI_SCAN_TYPES_MODE_ALL, OMNI_CSCN_BAD_CAP,                                    // | || [B.3] L0_BD2    ||
      OMNI_SCHEMA_LAYER_CAP, OMNI_SCHEMA_VER_CAP};                                                                   // | || [B.3] L0_BD3    ||
  const omnicode_scan_types_cfg_t t_hlt = {                                                                          // | || [B.3] L0_HL1    ||
      OMNI_SCAN_TYPES_INTERFACE_REV, OMNI_CSCN_NO_LOCK_MASK, OMNI_SCHEMA_STR_CAP,                                    // | || [B.3] L0_HL2    ||
      OMNI_SCHEMA_LAYER_CAP, OMNI_SCHEMA_VER_CAP};                                                                   // | || [B.3] L0_HL3    ||
  omnicode_scan_types_cfg_t t_out = t_ok;                                                                            // | || [B.3] L0_OUT    ||
  omnicode_scan_types_source_t t_src = OMNI_SCAN_TYPES_SRC_FALLBACK;                                                 // | || [B.3] L0_SRC    ||
  omnicode_scan_types_flight_card_t t_card;                                                                          // | || [B.3] L0_CRD    ||
  const omnicode_scan_parse_cfg_t p_ok = omni_scan_parse_default_cfg();                                              // | || [B.3] L1_OK     ||
  const omnicode_scan_parse_cfg_t p_flb = omni_scan_parse_fallback_cfg();                                            // | || [B.3] L1_FLB    ||
  const omnicode_scan_parse_cfg_t p_bad = {                                                                          // | || [B.3] L1_BD1    ||
      OMNI_SCAN_PARSE_POISON_REV, OMNI_SCAN_PARSE_MODE_ALL, 1U,                                                      // | || [B.3] L1_BD2    ||
      (uint8_t)OMNI_SCAN_ASCII_MIN, (uint8_t)OMNI_SCAN_ASCII_MAX};                                                   // | || [B.3] L1_BD3    ||
  const omnicode_scan_parse_cfg_t p_hlt = {                                                                          // | || [B.3] L1_HL1    ||
      OMNI_SCAN_PARSE_INTERFACE_REV, OMNI_CSCN_VOID_U8, 1U,                                                          // | || [B.3] L1_HL2    ||
      (uint8_t)OMNI_SCAN_ASCII_MIN, (uint8_t)OMNI_SCAN_ASCII_MAX};                                                   // | || [B.3] L1_HL3    ||
  omnicode_scan_parse_cfg_t p_out = p_ok;                                                                            // | || [B.3] L1_OUT    ||
  omnicode_scan_parse_source_t p_src = OMNI_SCAN_PARSE_SRC_FALLBACK;                                                 // | || [B.3] L1_SRC    ||
  omnicode_scan_parse_flight_card_t p_card;                                                                          // | || [B.3] L1_CRD    ||
  const omnicode_scan_vault_cfg_t v_ok = omni_scan_vault_default_cfg();                                              // | || [B.3] L2_OK     ||
  const omnicode_scan_vault_cfg_t v_flb = omni_scan_vault_fallback_cfg();                                            // | || [B.3] L2_FLB    ||
  const omnicode_scan_vault_cfg_t v_bad = {                                                                          // | || [B.3] L2_BD1    ||
      OMNI_SCAN_VAULT_INTERFACE_REV, OMNI_SCAN_VAULT_MODE_ALL, 1U, 1U, OMNI_SCAN_VAULT_MAX_BLOCK};                   // | || [B.3] L2_BD2    ||
  const omnicode_scan_vault_cfg_t v_hlt = {                                                                          // | || [B.3] L2_HL1    ||
      OMNI_SCAN_VAULT_INTERFACE_REV, OMNI_CSCN_NO_LOCK_MASK, 1U, 0U, OMNI_SCAN_VAULT_MAX_BLOCK};                     // | || [B.3] L2_HL2    ||
  omnicode_scan_vault_cfg_t v_out = v_ok;                                                                            // | || [B.3] L2_OUT    ||
  omnicode_scan_vault_source_t v_src = OMNI_SCAN_VAULT_SRC_FALLBACK;                                                 // | || [B.3] L2_SRC    ||
  omnicode_scan_vault_flight_card_t v_card;                                                                          // | || [B.3] L2_CRD    ||
  const omnicode_scan_identity_cfg_t i_ok = omni_scan_identity_default_cfg();                                        // | || [B.3] L3_OK     ||
  const omnicode_scan_identity_cfg_t i_flb = omni_scan_identity_fallback_cfg();                                      // | || [B.3] L3_FLB    ||
  const omnicode_scan_identity_cfg_t i_bad = {                                                                       // | || [B.3] L3_BD1    ||
      OMNI_SCAN_IDENTITY_INTERFACE_REV, OMNI_SCAN_IDENTITY_MODE_ALL,                                                 // | || [B.3] L3_BD2    ||
      OMNI_SCAN_IDENTITY_POISON_BOOL2, 1U, OMNI_SCAN_IDENTITY_CORE_FIELDS};                                          // | || [B.3] L3_BD3    ||
  const omnicode_scan_identity_cfg_t i_hlt = {                                                                       // | || [B.3] L3_HL1    ||
      OMNI_SCAN_IDENTITY_INTERFACE_REV, OMNI_CSCN_NO_LOCK_MASK, 1U, 1U,                                              // | || [B.3] L3_HL2    ||
      OMNI_SCAN_IDENTITY_CORE_FIELDS};                                                                               // | || [B.3] L3_HL3    ||
  omnicode_scan_identity_cfg_t i_out = i_ok;                                                                         // | || [B.3] L3_OUT    ||
  omnicode_scan_identity_source_t i_src = OMNI_SCAN_IDENTITY_SRC_FALLBACK;                                           // | || [B.3] L3_SRC    ||
  omnicode_scan_identity_flight_card_t i_card;                                                                       // | || [B.3] L3_CRD    ||
  if ((omni_scan_types_execute(&t_ok, &t_out, &t_src, &t_card) < OMNI_SCAN_TYPES_AWAIT)                              // | || [B.3] L0_E1     ||
      || (omni_scan_types_validate_cfg(&t_flb) < OMNI_SCAN_TYPES_AWAIT)                                              // | || [B.3] L0_E1F    ||
      || (omni_scan_types_protocol_status(&t_ok) < OMNI_SCAN_TYPES_AWAIT)                                            // | || [B.3] L0_E1P    ||
      || (omni_scan_types_cfg_triad_gate(&t_ok) < OMNI_SCAN_TYPES_AWAIT)                                             // | || [B.3] L0_E1G    ||
      || (t_card.commit_ok != 1U) || (t_card.baton_mask != (uint8_t)OMNI_SCAN_TYPES_CUMULATIVE_MASK)                 // | || [B.3] L0_E2     ||
      || (omni_scan_types_execute(                                                                                   // | || [B.3] L0_E3A1   ||
              (const omnicode_scan_types_cfg_t *)OMNI_NULL, &t_out, &t_src, &t_card)                                 // | || [B.3] L0_E3A2   ||
          != OMNI_SCAN_TYPES_AWAIT)                                                                                  // | || [B.3] L0_E3B    ||
      || (omni_scan_types_execute(&t_bad, &t_out, &t_src, &t_card) != OMNI_SCAN_TYPES_ROLLBACK)                      // | || [B.3] L0_E4     ||
      || (t_card.baton_mask != 0U) || (t_out.schema_str_cap != t_ok.schema_str_cap)                                  // | || [B.3] L0_E5     ||
      || (omni_scan_types_execute(&t_hlt, &t_out, &t_src, &t_card) != OMNI_SCAN_TYPES_HALT)                          // | || [B.3] L0_E6     ||
      || (t_card.commit_ok != 0U)                                                                                    // | || [B.3] L0_E7     ||
      || (omni_scan_types_execute(                                                                                   // | || [B.3] L0_E8A    ||
              &t_hlt, (omnicode_scan_types_cfg_t *)OMNI_NULL, &t_src, &t_card)                                       // | || [B.3] L0_E8B    ||
          != OMNI_SCAN_TYPES_HALT)                                                                                   // | || [B.3] L0_E8C    ||
      || (t_card.commit_ok != 0U) || (t_card.baton_mask != 0U)) {                                                    // | || [B.3] L0_E8D    ||
    return OMNI_CSCN_ROLLBACK;                                                                                       // | || [B.3] L0_FL     ||
  }                                                                                                                  // | || [B.3] L0_EN     ||
  if ((omni_scan_parse_execute(&p_ok, &p_out, &p_src, &p_card) < OMNI_SCAN_PARSE_AWAIT)                              // | || [B.3] L1_E1     ||
      || (omni_scan_parse_validate_cfg(&p_flb) < OMNI_SCAN_PARSE_AWAIT)                                              // | || [B.3] L1_E1F    ||
      || (omni_scan_parse_protocol_status(&p_ok) < OMNI_SCAN_PARSE_AWAIT)                                            // | || [B.3] L1_E1P    ||
      || (omni_scan_parse_cfg_triad_gate(&p_ok) < OMNI_SCAN_PARSE_AWAIT)                                             // | || [B.3] L1_E1G    ||
      || (p_card.commit_ok != 1U) || (p_card.baton_mask != (uint8_t)OMNI_SCAN_PARSE_CUMULATIVE_MASK)                 // | || [B.3] L1_E2     ||
      || (omni_scan_parse_execute(                                                                                   // | || [B.3] L1_E3A1   ||
              (const omnicode_scan_parse_cfg_t *)OMNI_NULL, &p_out, &p_src, &p_card)                                 // | || [B.3] L1_E3A2   ||
          != OMNI_SCAN_PARSE_AWAIT)                                                                                  // | || [B.3] L1_E3B    ||
      || (omni_scan_parse_execute(&p_bad, &p_out, &p_src, &p_card) != OMNI_SCAN_PARSE_ROLLBACK)                      // | || [B.3] L1_E4     ||
      || (p_card.baton_mask != 0U) || (p_out.version_tag != p_ok.version_tag)                                        // | || [B.3] L1_E5     ||
      || (omni_scan_parse_execute(&p_hlt, &p_out, &p_src, &p_card) != OMNI_SCAN_PARSE_HALT)                          // | || [B.3] L1_E6     ||
      || (p_card.commit_ok != 0U)                                                                                    // | || [B.3] L1_E7     ||
      || (omni_scan_parse_execute(                                                                                   // | || [B.3] L1_E8A    ||
              &p_hlt, (omnicode_scan_parse_cfg_t *)OMNI_NULL, &p_src, &p_card)                                       // | || [B.3] L1_E8B    ||
          != OMNI_SCAN_PARSE_HALT)                                                                                   // | || [B.3] L1_E8C    ||
      || (p_card.commit_ok != 0U) || (p_card.baton_mask != 0U)) {                                                    // | || [B.3] L1_E8D    ||
    return OMNI_CSCN_ROLLBACK;                                                                                       // | || [B.3] L1_FL     ||
  }                                                                                                                  // | || [B.3] L1_EN     ||
  if ((omni_scan_vault_execute(&v_ok, &v_out, &v_src, &v_card) < OMNI_SCAN_VAULT_AWAIT)                              // | || [B.3] L2_E1     ||
      || (omni_scan_vault_validate_cfg(&v_flb) < OMNI_SCAN_VAULT_AWAIT)                                              // | || [B.3] L2_E1F    ||
      || (omni_scan_vault_protocol_status(&v_ok) < OMNI_SCAN_VAULT_AWAIT)                                            // | || [B.3] L2_E1P    ||
      || (omni_scan_vault_cfg_triad_gate(&v_ok) < OMNI_SCAN_VAULT_AWAIT)                                             // | || [B.3] L2_E1G    ||
      || (v_card.commit_ok != 1U) || (v_card.baton_mask != (uint8_t)OMNI_SCAN_VAULT_CUMULATIVE_MASK)                 // | || [B.3] L2_E2     ||
      || (omni_scan_vault_execute(                                                                                   // | || [B.3] L2_E3A1   ||
              (const omnicode_scan_vault_cfg_t *)OMNI_NULL, &v_out, &v_src, &v_card)                                 // | || [B.3] L2_E3A2   ||
          != OMNI_SCAN_VAULT_AWAIT)                                                                                  // | || [B.3] L2_E3B    ||
      || (omni_scan_vault_execute(&v_bad, &v_out, &v_src, &v_card) != OMNI_SCAN_VAULT_ROLLBACK)                      // | || [B.3] L2_E4     ||
      || (v_card.baton_mask != 0U) || (v_out.allow_legacy_vault != 0U)                                               // | || [B.3] L2_E5     ||
      || (omni_scan_vault_execute(&v_hlt, &v_out, &v_src, &v_card) != OMNI_SCAN_VAULT_HALT)                          // | || [B.3] L2_E6     ||
      || (v_card.commit_ok != 0U)                                                                                    // | || [B.3] L2_E7     ||
      || (omni_scan_vault_execute(                                                                                   // | || [B.3] L2_E8A    ||
              &v_hlt, (omnicode_scan_vault_cfg_t *)OMNI_NULL, &v_src, &v_card)                                       // | || [B.3] L2_E8B    ||
          != OMNI_SCAN_VAULT_HALT)                                                                                   // | || [B.3] L2_E8C    ||
      || (v_card.commit_ok != 0U) || (v_card.baton_mask != 0U)) {                                                    // | || [B.3] L2_E8D    ||
    return OMNI_CSCN_ROLLBACK;                                                                                       // | || [B.3] L2_FL     ||
  }                                                                                                                  // | || [B.3] L2_EN     ||
  if ((omni_scan_identity_execute(&i_ok, &i_out, &i_src, &i_card) < OMNI_SCAN_IDENTITY_AWAIT)                        // | || [B.3] L3_E1     ||
      || (omni_scan_identity_validate_cfg(&i_flb) < OMNI_SCAN_IDENTITY_AWAIT)                                        // | || [B.3] L3_E1F    ||
      || (omni_scan_identity_protocol_status(&i_ok) < OMNI_SCAN_IDENTITY_AWAIT)                                      // | || [B.3] L3_E1P    ||
      || (omni_scan_identity_cfg_triad_gate(&i_ok) < OMNI_SCAN_IDENTITY_AWAIT)                                       // | || [B.3] L3_E1G    ||
      || (i_card.commit_ok != 1U)                                                                                    // | || [B.3] L3_E2A    ||
      || (i_card.baton_mask != (uint8_t)OMNI_SCAN_IDENTITY_CUMULATIVE_MASK)                                          // | || [B.3] L3_E2B    ||
      || (omni_scan_identity_execute(                                                                                // | || [B.3] L3_E3A1   ||
              (const omnicode_scan_identity_cfg_t *)OMNI_NULL, &i_out, &i_src, &i_card)                              // | || [B.3] L3_E3A2   ||
          != OMNI_SCAN_IDENTITY_AWAIT)                                                                               // | || [B.3] L3_E3B    ||
      || (omni_scan_identity_execute(&i_bad, &i_out, &i_src, &i_card)                                                // | || [B.3] L3_E4A    ||
          != OMNI_SCAN_IDENTITY_ROLLBACK)                                                                            // | || [B.3] L3_E4B    ||
      || (i_card.baton_mask != 0U) || (i_out.require_complete != i_ok.require_complete)                              // | || [B.3] L3_E5     ||
      || (omni_scan_identity_execute(&i_hlt, &i_out, &i_src, &i_card) != OMNI_SCAN_IDENTITY_HALT)                    // | || [B.3] L3_E6     ||
      || (i_card.commit_ok != 0U)                                                                                    // | || [B.3] L3_E7     ||
      || (omni_scan_identity_execute(                                                                                // | || [B.3] L3_E8A    ||
              &i_hlt, (omnicode_scan_identity_cfg_t *)OMNI_NULL, &i_src, &i_card)                                    // | || [B.3] L3_E8B    ||
          != OMNI_SCAN_IDENTITY_HALT)                                                                                // | || [B.3] L3_E8C    ||
      || (i_card.commit_ok != 0U) || (i_card.baton_mask != 0U)) {                                                    // | || [B.3] L3_E8D    ||
    return OMNI_CSCN_ROLLBACK;                                                                                       // | || [B.3] L3_FL     ||
  }                                                                                                                  // | || [B.3] L3_EN     ||
  {                                                                                                                  // | || [B.3] L4_BLK    ||
    const omnicode_scan_path_cfg_t pt_ok = omni_scan_path_default_cfg();                                             // | || [B.3] L4_OK     ||
    const omnicode_scan_path_cfg_t pt_flb = omni_scan_path_fallback_cfg();                                           // | || [B.3] L4_FLB    ||
    const omnicode_scan_path_cfg_t pt_bad = {                                                                        // | || [B.3] L4_BD1    ||
        OMNI_SCAN_PATH_INTERFACE_REV, OMNI_SCAN_PATH_POISON_BYTES16,                                                 // | || [B.3] L4_BD2    ||
        OMNI_SCAN_PATH_MODE_ALL, OMNI_SCAN_PATH_DEF_DEPTH_FALLBACK,                                                  // | || [B.3] L4_BD3A   ||
        OMNI_SCAN_PATH_SCHEME_COUNT, {0U, 0U, 0U}};                                                                  // | || [B.3] L4_BD3B   ||
    const omnicode_scan_path_cfg_t pt_hlt = {                                                                        // | || [B.3] L4_HL1    ||
        OMNI_SCAN_PATH_INTERFACE_REV, OMNI_SCAN_PATH_DEF_BYTES_FALLBACK,                                             // | || [B.3] L4_HL2    ||
        OMNI_CSCN_NO_LOCK_MASK, OMNI_SCAN_PATH_DEF_DEPTH_FALLBACK,                                                   // | || [B.3] L4_HL3A   ||
        OMNI_SCAN_PATH_SCHEME_COUNT, {0U, 0U, 0U}};                                                                  // | || [B.3] L4_HL3B   ||
    omnicode_scan_path_cfg_t pt_out = pt_ok;                                                                         // | || [B.3] L4_OUT    ||
    omnicode_scan_path_source_t pt_src = OMNI_SCAN_PATH_SRC_FALLBACK;                                                // | || [B.3] L4_SRC    ||
    omnicode_scan_path_flight_card_t pt_card;                                                                        // | || [B.3] L4_CRD    ||
    if ((omni_scan_path_execute(&pt_ok, &pt_out, &pt_src, &pt_card) < OMNI_SCAN_PATH_AWAIT)                          // | || [B.3] L4_E1     ||
        || (omni_scan_path_validate_cfg(&pt_flb) < OMNI_SCAN_PATH_AWAIT)                                             // | || [B.3] L4_E1F    ||
        || (omni_scan_path_protocol_status(&pt_ok) < OMNI_SCAN_PATH_AWAIT)                                           // | || [B.3] L4_E1P    ||
        || (omni_scan_path_cfg_triad_gate(&pt_ok) < OMNI_SCAN_PATH_AWAIT)                                            // | || [B.3] L4_E1G    ||
        || (pt_card.commit_ok != 1U)                                                                                 // | || [B.3] L4_E2A    ||
        || (pt_card.baton_mask != (uint8_t)OMNI_SCAN_PATH_CUMULATIVE_MASK)                                           // | || [B.3] L4_E2B    ||
        || (omni_scan_path_execute(                                                                                  // | || [B.3] L4_E3A1   ||
                (const omnicode_scan_path_cfg_t *)OMNI_NULL, &pt_out, &pt_src, &pt_card)                             // | || [B.3] L4_E3A2   ||
            != OMNI_SCAN_PATH_AWAIT)                                                                                 // | || [B.3] L4_E3B    ||
        || (omni_scan_path_execute(&pt_bad, &pt_out, &pt_src, &pt_card) != OMNI_SCAN_PATH_ROLLBACK)                  // | || [B.3] L4_E4     ||
        || (pt_card.baton_mask != 0U) || (pt_out.max_bytes != pt_ok.max_bytes)                                       // | || [B.3] L4_E5     ||
        || (omni_scan_path_execute(&pt_hlt, &pt_out, &pt_src, &pt_card) != OMNI_SCAN_PATH_HALT)                      // | || [B.3] L4_E6     ||
        || (pt_card.commit_ok != 0U)                                                                                 // | || [B.3] L4_E7     ||
        || (omni_scan_path_execute(                                                                                  // | || [B.3] L4_E8A    ||
                &pt_hlt, (omnicode_scan_path_cfg_t *)OMNI_NULL, &pt_src, &pt_card)                                   // | || [B.3] L4_E8B    ||
            != OMNI_SCAN_PATH_HALT)                                                                                  // | || [B.3] L4_E8C    ||
        || (pt_card.commit_ok != 0U) || (pt_card.baton_mask != 0U)) {                                                // | || [B.3] L4_E8D    ||
      return OMNI_CSCN_ROLLBACK;                                                                                     // | || [B.3] L4_FL     ||
    }                                                                                                                // | || [B.3] L4_EN     ||
  }                                                                                                                  // | || [B.3] L4_END    ||
  return OMNI_CSCN_PROCEED;                                                                                          // | || [B.3] LFC_OK    ||
}                                                                                                                    // | || [B.3] END_LFC   ||
/** @brief Verify 0x00..0x1F staged progression, 6-of-32 coherence & Leaves 0..4 Flight Cards. */                    // | || [B.3] DOC_S3    ||
OMNI_NODISCARD static inline enum omnicode_c_scan_verdict                                                            // | || [B.3] RET_S3    ||
c_scan_sec3_invariants(void) OMNI_NOEXCEPT {                                                                         // | || [B.3] FN_S3     ||
  unsigned m = 0U;                                                                                                   // | || [B.3] S3_M      ||
  unsigned coherent = 0U;                                                                                            // | || [B.3] S3_COH    ||
  if ((OMNI_CSCN_S0_MASK != (unsigned)OMNI_SCAN_MASK_NONE)                                                           // | || [B.3] S3_S0     ||
      || (OMNI_CSCN_S1_MASK != (unsigned)OMNI_SCAN_MASK_TYPES)                                                       // | || [B.3] S3_S1     ||
      || (OMNI_CSCN_S2_MASK != (unsigned)OMNI_SCAN_MASK_PARSE)                                                       // | || [B.3] S3_S2     ||
      || (OMNI_CSCN_S3_MASK != (unsigned)OMNI_SCAN_MASK_VAULT)                                                       // | || [B.3] S3_S3     ||
      || (OMNI_CSCN_S4_MASK != (unsigned)OMNI_SCAN_MASK_IDENTITY)                                                    // | || [B.3] S3_S4     ||
      || (OMNI_CSCN_S5_MASK != (unsigned)OMNI_SCAN_MASK_ALL)) {                                                      // | || [B.3] S3_S5     ||
    return OMNI_CSCN_ROLLBACK;                                                                                       // | || [B.3] S3_R1     ||
  }                                                                                                                  // | || [B.3] S3_E1     ||
  if ((OMNI_CSCN_S0_SEALED != 0U) || (OMNI_CSCN_S1_SEALED != 0U)                                                     // | || [B.3] S3_SL01   ||
      || (OMNI_CSCN_S2_SEALED != 0U) || (OMNI_CSCN_S3_SEALED != 0U)                                                  // | || [B.3] S3_SL23   ||
      || (OMNI_CSCN_S4_SEALED != 0U) || (OMNI_CSCN_S5_SEALED != 1U)                                                  // | || [B.3] S3_SL45   ||
      || (OMNI_SCAN_SEALED != OMNI_U_CONST(1))) {                                                                    // | || [B.3] S3_SLF    ||
    return OMNI_CSCN_ROLLBACK;                                                                                       // | || [B.3] S3_R2     ||
  }                                                                                                                  // | || [B.3] S3_E2     ||
  if ((OMNI_CSCN_S0_TIP != (unsigned)OMNI_SCAN_MASK_NONE)                                                            // | || [B.3] S3_TP0    ||
      || (OMNI_CSCN_S1_TIP != (unsigned)OMNI_SCAN_BIT_TYPES)                                                         // | || [B.3] S3_TP1    ||
      || (OMNI_CSCN_S2_TIP != (unsigned)OMNI_SCAN_BIT_PARSE)                                                         // | || [B.3] S3_TP2    ||
      || (OMNI_CSCN_S3_TIP != (unsigned)OMNI_SCAN_BIT_VAULT)                                                         // | || [B.3] S3_TP3    ||
      || (OMNI_CSCN_S4_TIP != (unsigned)OMNI_SCAN_BIT_IDENTITY)                                                      // | || [B.3] S3_TP4    ||
      || (OMNI_CSCN_S5_TIP != (unsigned)OMNI_SCAN_BIT_PATH)                                                          // | || [B.3] S3_TP5    ||
      || ((unsigned)OMNI_SCAN_TIP_MASK != (unsigned)OMNI_SCAN_BIT_PATH)                                              // | || [B.3] S3_TPF    ||
      || (omni_scan_active_leaf_count() != (uint8_t)OMNI_SCAN_LEAF_COUNT)                                            // | || [B.3] S3_LCNT   ||
      || (omni_scan_mask_leaf_count(OMNI_SCAN_MASK_IDENTITY)                                                         // | || [B.3] S3_MLC1   ||
          != (uint8_t)(OMNI_SCAN_LEAF_COUNT - OMNI_SCAN_FLAG_ON))) {                                                 // | || [B.3] S3_MLC2   ||
    return OMNI_CSCN_ROLLBACK;                                                                                       // | || [B.3] S3_R2B    ||
  }                                                                                                                  // | || [B.3] S3_E2B    ||
  for (m = 0U; m < (unsigned)OMNI_CSCN_MASK_SPACE; ++m) {                                                            // | || [B.3] S3_LP     ||
    if (omni_scan_mask_is_coherent(m)) { ++coherent; }                                                               // | || [B.3] S3_IF     ||
  }                                                                                                                  // | || [B.3] S3_ELP    ||
  if ((coherent != (unsigned)OMNI_CSCN_COHERENT_CNT)                                                                 // | || [B.3] S3_C4     ||
      || omni_scan_mask_is_coherent(OMNI_CSCN_BAD_M02)                                                               // | || [B.3] S3_C5A    ||
      || omni_scan_mask_is_coherent(OMNI_CSCN_BAD_M04)                                                               // | || [B.3] S3_C5B    ||
      || omni_scan_mask_is_coherent(OMNI_CSCN_BAD_M05)                                                               // | || [B.3] S3_C6A    ||
      || omni_scan_mask_is_coherent(OMNI_CSCN_BAD_M08)                                                               // | || [B.3] S3_C6B    ||
      || omni_scan_mask_is_coherent(OMNI_CSCN_BAD_M0B)                                                               // | || [B.3] S3_C7A    ||
      || omni_scan_mask_is_coherent(OMNI_CSCN_BAD_M10)                                                               // | || [B.3] S3_C7B    ||
      || omni_scan_mask_is_coherent(OMNI_CSCN_BAD_M20)) {                                                            // | || [B.3] S3_C7C    ||
    return OMNI_CSCN_ROLLBACK;                                                                                       // | || [B.3] S3_R3     ||
  }                                                                                                                  // | || [B.3] S3_E3     ||
  return c_scan_verify_leaves0123_flight_cards_();                                                                   // | || [B.3] S3_OK     ||
}                                                                                                                    // | || [B.3] END_S3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// || +---[ B.4: {Circle} Section 4 Emergence - Leaf Readiness, Triads & Body Contract | Z=0 EMERGENCE ]----------------+ || [B.4] EMERGENCE ||
// || | DOC: WHAT - Verifies Leaves 0..3 + Hub is_ready(), self-audits, triads & Hub execute() quad-state rail bench.   | || [B.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms upgraded Leaves 0..3 compose with scan.h Hub Flight Card & Null-Sink Dominance cleanly.    | || [B.4] DOC_WHY   ||
// || | DOC: HOW  - Probes is_ready(), leaf/hub triads & omni_scan_execute() across +1/0/-1/-2 before Block 4 audit.    | || [B.4] DOC_HOW   ||
// || | ---[ B.4.1: Section 4 Composite Leaf + Hub Readiness, Triads & Sandwich-Effect Hub Execute Bench ]------------- | || [B.4.1] EMERGE  ||
/** @brief Verify Floor 2B Hub Flight Card & Sandwich-Effect execute() across +1/0/-1/-2 rails. */                   // | || [B.4] DOC_HB    ||
OMNI_NODISCARD static inline enum omnicode_c_scan_verdict                                                            // | || [B.4] RET_HB    ||
c_scan_verify_hub_flight_card_(void) OMNI_NOEXCEPT {                                                                 // | || [B.4] FN_HB     ||
  const omnicode_scan_cfg_t act_hcfg = OMNI_SCAN_DEFAULT_CFG;                                                        // | || [B.4] HB_ACT    ||
  omnicode_scan_cfg_t part_hcfg = OMNI_SCAN_DEFAULT_CFG;                                                             // | || [B.4] HB_PRT    ||
  omnicode_scan_cfg_t bad_hcfg = OMNI_SCAN_DEFAULT_CFG;                                                              // | || [B.4] HB_BAD    ||
  omnicode_scan_cfg_t stale_hcfg = OMNI_SCAN_DEFAULT_CFG;                                                            // | || [B.4] HB_STL    ||
  omnicode_scan_cfg_t void_hcfg = OMNI_SCAN_DEFAULT_CFG;                                                             // | || [B.4] HB_VD     ||
  omnicode_scan_cfg_t pois_hcfg = OMNI_SCAN_DEFAULT_CFG;                                                             // | || [B.4] HB_PS     ||
  omnicode_scan_cfg_t out_hcfg = OMNI_SCAN_DEFAULT_CFG;                                                              // | || [B.4] HB_OUT    ||
  omnicode_scan_hub_source_t out_hsrc = OMNI_SCAN_SRC_FALLBACK;                                                      // | || [B.4] HB_SRC    ||
  omnicode_scan_flight_card_t hcard;                                                                                 // | || [B.4] HB_CRD    ||
  const enum omnicode_scan_hub_status exp_ok = (OMNI_SCAN_CFG_INJECTED > 0)                                          // | || [B.4] HB_EXP1   ||
      ? OMNI_SCAN_HUB_AWAIT : OMNI_SCAN_HUB_PROCEED;                                                                 // | || [B.4] HB_EXP2   ||
  const uint8_t on_u8 = (uint8_t)OMNI_SCAN_FLAG_ON;                                                                  // | || [B.4] HB_ON     ||
  const uint8_t off_u8 = (uint8_t)OMNI_SCAN_FLAG_OFF;                                                                // | || [B.4] HB_OFF    ||
  part_hcfg.def_mask = (uint8_t)OMNI_SCAN_MASK_IDENTITY;                                                             // | || [B.4] HB_PMK    ||
  part_hcfg.require_all = off_u8;                                                                                    // | || [B.4] HB_PRQ    ||
  bad_hcfg.def_mask = (uint8_t)OMNI_CSCN_BAD_M05;                                                                    // | || [B.4] HB_BMK    ||
  stale_hcfg.interface_rev = (uint16_t)OMNI_SCAN_STALE_REV_LO;                                                       // | || [B.4] HB_SRV    ||
  void_hcfg.interface_rev = (uint16_t)OMNI_SCAN_VOID_REV;                                                            // | || [B.4] HB_VRV    ||
  pois_hcfg.interface_rev = OMNI_SCAN_POISON_REV;                                                                    // | || [B.4] HB_PRV    ||
  if ((omni_scan_hub_audit_verdict(&act_hcfg) != exp_ok)                                                             // | || [B.4] HB_AV1    ||
      || (omni_scan_hub_audit_verdict((const omnicode_scan_cfg_t *)OMNI_NULL)                                        // | || [B.4] HB_AV2A   ||
          != OMNI_SCAN_HUB_AWAIT)                                                                                    // | || [B.4] HB_AV2B   ||
      || (omni_scan_macro_clarity() < OMNI_SCAN_CPI_CATCH)                                                           // | || [B.4] HB_MC1    ||
      || (omni_scan_execute(&act_hcfg, &out_hcfg, &out_hsrc, &hcard) != exp_ok)                                      // | || [B.4] HB_P1     ||
      || (hcard.commit_ok != on_u8) || (hcard.active_mask != (uint8_t)OMNI_SCAN_MASK_ALL)                            // | || [B.4] HB_P2     ||
      || (hcard.tip_mask != (uint8_t)OMNI_SCAN_BIT_PATH)                                                             // | || [B.4] HB_P3     ||
      || (hcard.baton_mask != (uint8_t)OMNI_SCAN_MASK_ALL)                                                           // | || [B.4] HB_P4     ||
      || (out_hsrc != OMNI_SCAN_SRC_DATA)) {                                                                         // | || [B.4] HB_P5     ||
    return OMNI_CSCN_ROLLBACK;                                                                                       // | || [B.4] HB_FL1    ||
  }                                                                                                                  // | || [B.4] HB_EN1    ||
  if ((omni_scan_execute(&part_hcfg, &out_hcfg, &out_hsrc, &hcard) != OMNI_SCAN_HUB_AWAIT)                           // | || [B.4] HB_A1     ||
      || (hcard.commit_ok != on_u8) || (out_hcfg.def_mask != (uint8_t)OMNI_SCAN_MASK_IDENTITY)                       // | || [B.4] HB_A2     ||
      || (out_hsrc != OMNI_SCAN_SRC_DATA)                                                                            // | || [B.4] HB_A3     ||
      || (omni_scan_execute(                                                                                         // | || [B.4] HB_A4A    ||
              (const omnicode_scan_cfg_t *)OMNI_NULL, &out_hcfg, &out_hsrc, &hcard)                                  // | || [B.4] HB_A4B    ||
          != OMNI_SCAN_HUB_AWAIT)                                                                                    // | || [B.4] HB_A4C    ||
      || (hcard.commit_ok != on_u8) || (out_hcfg.def_mask != (uint8_t)OMNI_SCAN_DEF_MASK)) {                         // | || [B.4] HB_A5     ||
    return OMNI_CSCN_ROLLBACK;                                                                                       // | || [B.4] HB_FL2    ||
  }                                                                                                                  // | || [B.4] HB_EN2    ||
  out_hcfg = act_hcfg;                                                                                               // | || [B.4] HB_SEED1  ||
  out_hsrc = OMNI_SCAN_SRC_DATA;                                                                                     // | || [B.4] HB_SEED2  ||
  if ((omni_scan_execute(&bad_hcfg, &out_hcfg, &out_hsrc, &hcard) != OMNI_SCAN_HUB_ROLLBACK)                         // | || [B.4] HB_R1     ||
      || (hcard.commit_ok != off_u8) || (hcard.baton_mask != off_u8)                                                 // | || [B.4] HB_R2     ||
      || (out_hcfg.def_mask != act_hcfg.def_mask) || (out_hsrc != OMNI_SCAN_SRC_DATA)                                // | || [B.4] HB_R3     ||
      || (omni_scan_execute(&stale_hcfg, &out_hcfg, &out_hsrc, &hcard)                                               // | || [B.4] HB_R4A    ||
          != OMNI_SCAN_HUB_ROLLBACK)                                                                                 // | || [B.4] HB_R4B    ||
      || (hcard.commit_ok != off_u8) || (hcard.baton_mask != off_u8)                                                 // | || [B.4] HB_R5     ||
      || (out_hcfg.interface_rev != act_hcfg.interface_rev)                                                          // | || [B.4] HB_R6     ||
      || (omni_scan_execute(                                                                                         // | || [B.4] HB_R7A    ||
              &act_hcfg, (omnicode_scan_cfg_t *)OMNI_NULL, &out_hsrc, &hcard)                                        // | || [B.4] HB_R7B    ||
          != OMNI_SCAN_HUB_ROLLBACK)                                                                                 // | || [B.4] HB_R7C    ||
      || (hcard.commit_ok != off_u8) || (hcard.baton_mask != off_u8)                                                 // | || [B.4] HB_R8     ||
      || (out_hsrc != OMNI_SCAN_SRC_DATA)) {                                                                         // | || [B.4] HB_R9     ||
    return OMNI_CSCN_ROLLBACK;                                                                                       // | || [B.4] HB_FL3    ||
  }                                                                                                                  // | || [B.4] HB_EN3    ||
  if ((omni_scan_execute(&void_hcfg, &out_hcfg, &out_hsrc, &hcard) != OMNI_SCAN_HUB_HALT)                            // | || [B.4] HB_H1     ||
      || (hcard.commit_ok != off_u8) || (hcard.baton_mask != off_u8)                                                 // | || [B.4] HB_H2     ||
      || (out_hcfg.interface_rev != act_hcfg.interface_rev)                                                          // | || [B.4] HB_H3     ||
      || (omni_scan_resolve_cfg(&void_hcfg, (omnicode_scan_cfg_t *)OMNI_NULL, &out_hsrc)                             // | || [B.4] HB_HR1    ||
          != OMNI_SCAN_HUB_HALT)                                                                                     // | || [B.4] HB_HR2    ||
      || (omni_scan_execute(&pois_hcfg, &out_hcfg, &out_hsrc, &hcard) != OMNI_SCAN_HUB_HALT)                         // | || [B.4] HB_H4     ||
      || (hcard.commit_ok != off_u8) || (hcard.baton_mask != off_u8)                                                 // | || [B.4] HB_H5     ||
      || (omni_scan_execute(                                                                                         // | || [B.4] HB_H6A    ||
              &pois_hcfg, (omnicode_scan_cfg_t *)OMNI_NULL, &out_hsrc, &hcard)                                       // | || [B.4] HB_H6B    ||
          != OMNI_SCAN_HUB_HALT)                                                                                     // | || [B.4] HB_H6C    ||
      || (hcard.commit_ok != off_u8) || (hcard.baton_mask != off_u8)                                                 // | || [B.4] HB_H7     ||
      || (out_hsrc != OMNI_SCAN_SRC_DATA)) {                                                                         // | || [B.4] HB_H8     ||
    return OMNI_CSCN_ROLLBACK;                                                                                       // | || [B.4] HB_FL4    ||
  }                                                                                                                  // | || [B.4] HB_EN4    ||
  return OMNI_CSCN_PROCEED;                                                                                          // | || [B.4] HB_OK     ||
}                                                                                                                    // | || [B.4] END_HB    ||
/** @brief Verify 2-bit provenance bitmasks, predicates, fallback_cfg & *_from across Floor 2B. */                   // | || [B.4] DOC_PRV   ||
OMNI_NODISCARD static inline enum omnicode_c_scan_verdict                                                            // | || [B.4] RET_PRV   ||
c_scan_verify_provenance_bitmask_(void) OMNI_NOEXCEPT {                                                              // | || [B.4] FN_PRV    ||
  const volatile int bad_raw = OMNI_CSCN_BAD_RAW_SRC;                                                                // | || [B.4] PRV_BAD   ||
  const omnicode_scan_types_cfg_t t_ok = omni_scan_types_fallback_cfg();                                             // | || [B.4] PRV_TOK   ||
  const omnicode_scan_parse_cfg_t p_ok = omni_scan_parse_fallback_cfg();                                             // | || [B.4] PRV_POK   ||
  const omnicode_scan_vault_cfg_t v_ok = omni_scan_vault_fallback_cfg();                                             // | || [B.4] PRV_VOK   ||
  const omnicode_scan_identity_cfg_t i_ok = omni_scan_identity_fallback_cfg();                                       // | || [B.4] PRV_IOK   ||
  const omnicode_scan_path_cfg_t pt_ok = omni_scan_path_fallback_cfg();                                              // | || [B.4] PRV_PTOK  ||
  const omnicode_scan_cfg_t h_def = omni_scan_default_cfg();                                                         // | || [B.4] PRV_HDF   ||
  const omnicode_scan_cfg_t h_flb = omni_scan_fallback_cfg();                                                        // | || [B.4] PRV_HFB   ||
  omnicode_scan_types_cfg_t t_out = t_ok;                                                                            // | || [B.4] PRV_TO    ||
  omnicode_scan_parse_cfg_t p_out = p_ok;                                                                            // | || [B.4] PRV_PO    ||
  omnicode_scan_vault_cfg_t v_out = v_ok;                                                                            // | || [B.4] PRV_VO    ||
  omnicode_scan_identity_cfg_t i_out = i_ok;                                                                         // | || [B.4] PRV_IO    ||
  omnicode_scan_path_cfg_t pt_out = pt_ok;                                                                           // | || [B.4] PRV_PTO   ||
  omnicode_scan_cfg_t h_out = h_flb;                                                                                 // | || [B.4] PRV_HO    ||
  omnicode_scan_types_source_t t_src = OMNI_SCAN_TYPES_SRC_FALLBACK;                                                 // | || [B.4] PRV_TS    ||
  omnicode_scan_parse_source_t p_src = OMNI_SCAN_PARSE_SRC_FALLBACK;                                                 // | || [B.4] PRV_PS    ||
  omnicode_scan_vault_source_t v_src = OMNI_SCAN_VAULT_SRC_FALLBACK;                                                 // | || [B.4] PRV_VS    ||
  omnicode_scan_identity_source_t i_src = OMNI_SCAN_IDENTITY_SRC_FALLBACK;                                           // | || [B.4] PRV_IS    ||
  omnicode_scan_path_source_t pt_src = OMNI_SCAN_PATH_SRC_FALLBACK;                                                  // | || [B.4] PRV_PTS   ||
  omnicode_scan_hub_source_t h_src = OMNI_SCAN_SRC_FALLBACK;                                                         // | || [B.4] PRV_HS    ||
  omnicode_scan_flight_card_t h_card;                                                                                // | || [B.4] PRV_HC    ||
  if (!omni_scan_types_source_is_valid(OMNI_SCAN_TYPES_SRC_CONFIG_DATA)                                              // | || [B.4] PRV_P0A   ||
      || omni_scan_types_source_is_valid((omnicode_scan_types_source_t)bad_raw)                                      // | || [B.4] PRV_P0B   ||
      || !omni_scan_types_source_is_fallback(OMNI_SCAN_TYPES_SRC_FALLBACK)                                           // | || [B.4] PRV_P0C   ||
      || !omni_scan_types_source_has_config(OMNI_SCAN_TYPES_SRC_CONFIG_DATA)                                         // | || [B.4] PRV_P0D   ||
      || !omni_scan_types_source_has_data(OMNI_SCAN_TYPES_SRC_CONFIG_DATA)                                           // | || [B.4] PRV_P0E   ||
      || !omni_scan_parse_source_is_valid(OMNI_SCAN_PARSE_SRC_CONFIG_DATA)                                           // | || [B.4] PRV_P1A   ||
      || omni_scan_parse_source_is_valid((omnicode_scan_parse_source_t)bad_raw)                                      // | || [B.4] PRV_P1B   ||
      || !omni_scan_vault_source_is_valid(OMNI_SCAN_VAULT_SRC_CONFIG_DATA)                                           // | || [B.4] PRV_P2A   ||
      || omni_scan_vault_source_is_valid((omnicode_scan_vault_source_t)bad_raw)                                      // | || [B.4] PRV_P2B   ||
      || !omni_scan_identity_source_is_valid(OMNI_SCAN_IDENTITY_SRC_CONFIG_DATA)                                     // | || [B.4] PRV_P3A   ||
      || omni_scan_identity_source_is_valid((omnicode_scan_identity_source_t)bad_raw)                                // | || [B.4] PRV_P3B   ||
      || !omni_scan_path_source_is_valid(OMNI_SCAN_PATH_SRC_CONFIG_DATA)                                             // | || [B.4] PRV_PP4A  ||
      || omni_scan_path_source_is_valid((omnicode_scan_path_source_t)bad_raw)                                        // | || [B.4] PRV_PP4B  ||
      || !omni_scan_path_source_is_fallback(OMNI_SCAN_PATH_SRC_FALLBACK)                                             // | || [B.4] PRV_PP4C  ||
      || !omni_scan_path_source_has_config(OMNI_SCAN_PATH_SRC_CONFIG_DATA)                                           // | || [B.4] PRV_PP4D  ||
      || !omni_scan_path_source_has_data(OMNI_SCAN_PATH_SRC_CONFIG_DATA)                                             // | || [B.4] PRV_PP4E  ||
      || !omni_scan_source_is_valid(OMNI_SCAN_SRC_CONFIG_DATA)                                                       // | || [B.4] PRV_P4A   ||
      || omni_scan_source_is_valid((omnicode_scan_hub_source_t)bad_raw)                                              // | || [B.4] PRV_P4B   ||
      || !omni_scan_source_is_fallback(OMNI_SCAN_SRC_FALLBACK)                                                       // | || [B.4] PRV_P4C   ||
      || !omni_scan_source_has_config(OMNI_SCAN_SRC_CONFIG_DATA)                                                     // | || [B.4] PRV_P4D   ||
      || !omni_scan_source_has_data(OMNI_SCAN_SRC_CONFIG_DATA)) {                                                    // | || [B.4] PRV_P4E   ||
    return OMNI_CSCN_ROLLBACK;                                                                                       // | || [B.4] PRV_F1    ||
  }                                                                                                                  // | || [B.4] PRV_E1    ||
  if ((omni_scan_types_resolve_cfg_from(                                                                             // | || [B.4] PRV_R0A   ||
           &t_ok, OMNI_SCAN_TYPES_SRC_CONFIG_DATA, &t_out, &t_src) != OMNI_SCAN_TYPES_AWAIT)                         // | || [B.4] PRV_R0B   ||
      || (t_src != OMNI_SCAN_TYPES_SRC_CONFIG_DATA)                                                                  // | || [B.4] PRV_R0C   ||
      || (omni_scan_types_resolve_cfg_from(                                                                          // | || [B.4] PRV_R0D   ||
              &t_ok, (omnicode_scan_types_source_t)bad_raw, &t_out, &t_src)                                          // | || [B.4] PRV_R0E   ||
          != OMNI_SCAN_TYPES_ROLLBACK)                                                                               // | || [B.4] PRV_R0F   ||
      || (omni_scan_parse_resolve_cfg_from(                                                                          // | || [B.4] PRV_R1A   ||
              &p_ok, OMNI_SCAN_PARSE_SRC_CONFIG_DATA, &p_out, &p_src) != OMNI_SCAN_PARSE_AWAIT)                      // | || [B.4] PRV_R1B   ||
      || (p_src != OMNI_SCAN_PARSE_SRC_CONFIG_DATA)                                                                  // | || [B.4] PRV_R1C   ||
      || (omni_scan_parse_resolve_cfg_from(                                                                          // | || [B.4] PRV_R1D   ||
              &p_ok, (omnicode_scan_parse_source_t)bad_raw, &p_out, &p_src)                                          // | || [B.4] PRV_R1E   ||
          != OMNI_SCAN_PARSE_ROLLBACK)                                                                               // | || [B.4] PRV_R1F   ||
      || (omni_scan_vault_resolve_cfg_from(                                                                          // | || [B.4] PRV_R2A   ||
              &v_ok, OMNI_SCAN_VAULT_SRC_CONFIG_DATA, &v_out, &v_src) != OMNI_SCAN_VAULT_AWAIT)                      // | || [B.4] PRV_R2B   ||
      || (v_src != OMNI_SCAN_VAULT_SRC_CONFIG_DATA)                                                                  // | || [B.4] PRV_R2C   ||
      || (omni_scan_vault_resolve_cfg_from(                                                                          // | || [B.4] PRV_R2D   ||
              &v_ok, (omnicode_scan_vault_source_t)bad_raw, &v_out, &v_src)                                          // | || [B.4] PRV_R2E   ||
          != OMNI_SCAN_VAULT_ROLLBACK)                                                                               // | || [B.4] PRV_R2F   ||
      || (omni_scan_identity_resolve_cfg_from(                                                                       // | || [B.4] PRV_R3A   ||
              &i_ok, OMNI_SCAN_IDENTITY_SRC_CONFIG_DATA, &i_out, &i_src)                                             // | || [B.4] PRV_R3B   ||
          != OMNI_SCAN_IDENTITY_AWAIT)                                                                               // | || [B.4] PRV_R3C   ||
      || (i_src != OMNI_SCAN_IDENTITY_SRC_CONFIG_DATA)                                                               // | || [B.4] PRV_R3D   ||
      || (omni_scan_identity_resolve_cfg_from(                                                                       // | || [B.4] PRV_R3E   ||
              &i_ok, (omnicode_scan_identity_source_t)bad_raw, &i_out, &i_src)                                       // | || [B.4] PRV_R3F   ||
          != OMNI_SCAN_IDENTITY_ROLLBACK)                                                                            // | || [B.4] PRV_R3G   ||
      || (omni_scan_path_resolve_cfg_from(                                                                           // | || [B.4] PRV_R4A   ||
              &pt_ok, OMNI_SCAN_PATH_SRC_CONFIG_DATA, &pt_out, &pt_src) != OMNI_SCAN_PATH_AWAIT)                     // | || [B.4] PRV_R4B   ||
      || (pt_src != OMNI_SCAN_PATH_SRC_CONFIG_DATA)                                                                  // | || [B.4] PRV_R4C   ||
      || (omni_scan_path_resolve_cfg_from(                                                                           // | || [B.4] PRV_R4D   ||
              &pt_ok, (omnicode_scan_path_source_t)bad_raw, &pt_out, &pt_src)                                        // | || [B.4] PRV_R4E   ||
          != OMNI_SCAN_PATH_ROLLBACK)                                                                                // | || [B.4] PRV_R4F   ||
      || (omni_scan_path_protocol_status(&pt_ok) != OMNI_SCAN_PATH_PROCEED)                                          // | || [B.4] PRV_PT4   ||
      || (h_def.interface_rev != (uint16_t)OMNI_SCAN_AXIOM_REV)                                                      // | || [B.4] PRV_H0    ||
      || (h_flb.def_mask != (uint8_t)OMNI_SCAN_MASK_ALL)                                                             // | || [B.4] PRV_H1    ||
      || (omni_scan_execute_from(                                                                                    // | || [B.4] PRV_H2A   ||
              &h_flb, OMNI_SCAN_SRC_CONFIG_DATA, &h_out, &h_src, &h_card)                                            // | || [B.4] PRV_H2B   ||
          != OMNI_SCAN_HUB_AWAIT)                                                                                    // | || [B.4] PRV_H2C   ||
      || (h_src != OMNI_SCAN_SRC_CONFIG_DATA)                                                                        // | || [B.4] PRV_H2D   ||
      || (h_card.source != (uint8_t)OMNI_SCAN_SRC_CONFIG_DATA)                                                       // | || [B.4] PRV_H2E   ||
      || (omni_scan_execute_from(                                                                                    // | || [B.4] PRV_H3A   ||
              &h_flb, (omnicode_scan_hub_source_t)bad_raw, &h_out, &h_src, &h_card)                                  // | || [B.4] PRV_H3B   ||
          != OMNI_SCAN_HUB_ROLLBACK)                                                                                 // | || [B.4] PRV_H3C   ||
      || omni_scan_types_source_has_config((omnicode_scan_types_source_t)bad_raw)                                    // | || [B.4] PRV_B0C   ||
      || omni_scan_types_source_has_data((omnicode_scan_types_source_t)bad_raw)                                      // | || [B.4] PRV_B0D   ||
      || omni_scan_parse_source_has_config((omnicode_scan_parse_source_t)bad_raw)                                    // | || [B.4] PRV_B1C   ||
      || omni_scan_vault_source_has_data((omnicode_scan_vault_source_t)bad_raw)                                      // | || [B.4] PRV_B2D   ||
      || omni_scan_identity_source_has_config((omnicode_scan_identity_source_t)bad_raw)                              // | || [B.4] PRV_B3C   ||
      || omni_scan_source_has_config((omnicode_scan_hub_source_t)bad_raw)                                            // | || [B.4] PRV_B4C   ||
      || omni_scan_source_has_data((omnicode_scan_hub_source_t)bad_raw)                                              // | || [B.4] PRV_B4D   ||
      || (omni_scan_types_protocol_status(&t_ok) != OMNI_SCAN_TYPES_PROCEED)                                         // | || [B.4] PRV_PT0   ||
      || (omni_scan_parse_protocol_status(&p_ok) != OMNI_SCAN_PARSE_PROCEED)                                         // | || [B.4] PRV_PT1   ||
      || (omni_scan_vault_protocol_status(&v_ok) != OMNI_SCAN_VAULT_PROCEED)                                         // | || [B.4] PRV_PT2   ||
      || (omni_scan_identity_protocol_status(&i_ok) != OMNI_SCAN_IDENTITY_PROCEED)                                   // | || [B.4] PRV_PT3   ||
      || (omni_scan_protocol_status(&h_flb) != OMNI_SCAN_HUB_PROCEED)                                                // | || [B.4] PRV_PTH1  ||
      || (omni_scan_protocol_status((const omnicode_scan_cfg_t *)OMNI_NULL) != OMNI_SCAN_HUB_AWAIT)                  // | || [B.4] PRV_PTH2  ||
      || (omni_scan_hub_sec1_always_pass(false) != OMNI_SCAN_HUB_PROCEED)                                            // | || [B.4] PRV_HS1F  ||
      || (omni_scan_hub_sec1_always_pass(true) != OMNI_SCAN_HUB_PROCEED)) {                                          // | || [B.4] PRV_HS1T  ||
    return OMNI_CSCN_ROLLBACK;                                                                                       // | || [B.4] PRV_F2    ||
  }                                                                                                                  // | || [B.4] PRV_E2    ||
  {                                                                                                                  // | || [B.4] PRV_VC0   ||
    static const char k_shb[] = "#!/bin/sh\n";                                                                       // | || [B.4] PRV_SHB   ||
    static const char k_brm[] = "ROOM 4.1:";                                                                         // | || [B.4] PRV_RML   ||
    char bad_rm[OMNI_TABLET_VAULT_COLS];                                                                             // | || [B.4] PRV_BRM   ||
    size_t bi = 0U;                                                                                                  // | || [B.4] PRV_BI    ||
    omni_slice_t s_shb;                                                                                              // | || [B.4] PRV_SSB   ||
    omni_slice_t s_brm;                                                                                              // | || [B.4] PRV_SBM   ||
    omni_slice_t c_in = OMNI_SLICE_LIT("CANARY_IN");                                                                 // | || [B.4] PRV_CIN   ||
    omni_slice_t c_gt = OMNI_SLICE_LIT("CANARY_GT");                                                                 // | || [B.4] PRV_CGT   ||
    bool c_bd = true;                                                                                                // | || [B.4] PRV_CBD   ||
    omnicode_tablet_vault_cursor_t vcur;                                                                             // | || [B.4] PRV_VCR   ||
    omni_tablet_vault_cursor_init(&vcur);                                                                            // | || [B.4] PRV_VCI   ||
    s_shb.ptr = k_shb;                                                                                               // | || [B.4] PRV_SP1   ||
    s_shb.len = sizeof(k_shb) - 1U;                                                                                  // | || [B.4] PRV_SP2   ||
    c_scan_fill_body143(bad_rm);                                                                                     // | || [B.4] PRV_FB1   ||
    bad_rm[OMNI_CSCN_WALL_L_IDX] = '|'; bad_rm[OMNI_CSCN_WALL_R_IDX] = '|';                                          // | || [B.4] PRV_FB1W  ||
    for (bi = 0U; k_brm[bi] != '\0'; ++bi) { bad_rm[OMNI_CSCN_TEXT_OFF + bi] = k_brm[bi]; }                          // | || [B.4] PRV_FB2   ||
    s_brm.ptr = bad_rm;                                                                                              // | || [B.4] PRV_BM1   ||
    s_brm.len = sizeof(bad_rm);                                                                                      // | || [B.4] PRV_BM2   ||
    vcur.cur_block = OMNI_CSCN_BLK_2;                                                                                // | || [B.4] PRV_BK2   ||
    if ((omni_scan_vault_eval_row(                                                                                   // | || [B.4] PRV_WX1   ||
             (const omnicode_scan_vault_cfg_t *)OMNI_NULL, s_shb, OMNI_CSCN_LINE_1,                                  // | || [B.4] PRV_WX2   ||
             (omni_slice_t *)OMNI_NULL, (omni_slice_t *)OMNI_NULL, (bool *)OMNI_NULL)                                // | || [B.4] PRV_WX3A  ||
         != OMNI_SCAN_VAULT_HALT)                                                                                    // | || [B.4] PRV_WX3   ||
        || (omni_scan_identity_eval_toml(                                                                            // | || [B.4] PRV_WX4   ||
                (const omnicode_scan_identity_cfg_t *)OMNI_NULL, k_shb, sizeof(k_shb) - 1U,                          // | || [B.4] PRV_WX5   ||
                (omnicode_data_identity_t *)OMNI_NULL) != OMNI_SCAN_IDENTITY_HALT)                                   // | || [B.4] PRV_WX6   ||
        || (omni_tablet_vault_cursor_step(                                                                           // | || [B.4] PRV_CS1   ||
                (omnicode_tablet_vault_cursor_t *)OMNI_NULL, s_brm, OMNI_CSCN_LINE_2,                                // | || [B.4] PRV_CS2A  ||
                &c_in, &c_gt, &c_bd)                                                                                 // | || [B.4] PRV_CS2   ||
            != OMNI_SCAN_ERR_BOUNDS)                                                                                 // | || [B.4] PRV_CS3   ||
        || (omni_tablet_vault_cursor_step(&vcur, s_brm, OMNI_CSCN_LINE_2, &c_in, &c_gt, &c_bd)                       // | || [B.4] PRV_CS4   ||
            != OMNI_SCAN_ERR_PARITY)                                                                                 // | || [B.4] PRV_CS5   ||
        || (vcur.cur_block != OMNI_CSCN_BLK_2) || (vcur.rmaj != 0U)                                                  // | || [B.4] PRV_CS6A  ||
        || (c_in.len != (size_t)OMNI_CSCN_CANARY_LEN9) || !c_bd) {                                                   // | || [B.4] PRV_CS6B  ||
      return OMNI_CSCN_ROLLBACK;                                                                                     // | || [B.4] PRV_F3    ||
    }                                                                                                                // | || [B.4] PRV_E3    ||
  }                                                                                                                  // | || [B.4] PRV_VCE   ||
  return OMNI_CSCN_PROCEED;                                                                                          // | || [B.4] PRV_OK    ||
}                                                                                                                    // | || [B.4] END_PRV   ||
/** @brief Verify Leaves 0..4 + Hub readiness, self-audits, triads & Hub Flight Card bench. */                       // | || [B.4] DOC_S4    ||
OMNI_NODISCARD static inline enum omnicode_c_scan_verdict                                                            // | || [B.4] RET_S4    ||
c_scan_sec4_emergence(void) OMNI_NOEXCEPT {                                                                          // | || [B.4] FN_S4     ||
  const omnicode_scan_types_cfg_t t_cfg = OMNI_SCAN_TYPES_DEFAULT_CFG;                                               // | || [B.4] S4_TCFG   ||
  const omnicode_scan_parse_cfg_t p_cfg = OMNI_SCAN_PARSE_DEFAULT_CFG;                                               // | || [B.4] S4_PCFG   ||
  const omnicode_scan_vault_cfg_t v_cfg = OMNI_SCAN_VAULT_DEFAULT_CFG;                                               // | || [B.4] S4_VCFG   ||
  const omnicode_scan_identity_cfg_t i_cfg = OMNI_SCAN_IDENTITY_DEFAULT_CFG;                                         // | || [B.4] S4_ICFG   ||
  const omnicode_scan_path_cfg_t pt_cfg = OMNI_SCAN_PATH_DEFAULT_CFG;                                                // | || [B.4] S4_PTCF   ||
  if (!omni_scan_types_is_ready() || !omni_scan_parse_is_ready()                                                     // | || [B.4] S4_RDY1   ||
      || !omni_scan_vault_is_ready() || !omni_scan_identity_is_ready()                                               // | || [B.4] S4_RDY2   ||
      || !omni_scan_path_is_ready() || !omni_scan_is_ready()                                                         // | || [B.4] S4_RDY3   ||
      || !omni_scan_types_self_audit() || !omni_scan_parse_self_audit()                                              // | || [B.4] S4_LF1    ||
      || !omni_scan_vault_self_audit() || !omni_scan_identity_self_audit()                                           // | || [B.4] S4_LF2    ||
      || !omni_scan_path_self_audit() || !omni_scan_self_audit()) {                                                  // | || [B.4] S4_SA     ||
    return OMNI_CSCN_HALT;                                                                                           // | || [B.4] S4_R1     ||
  }                                                                                                                  // | || [B.4] S4_E1     ||
  if ((omni_scan_types_audit_verdict(&t_cfg) < OMNI_SCAN_TYPES_AWAIT)                                                // | || [B.4] S4_AV0    ||
      || (omni_scan_types_audit_verdict(                                                                             // | || [B.4] S4_AV0A   ||
              (const omnicode_scan_types_cfg_t *)OMNI_NULL) != OMNI_SCAN_TYPES_AWAIT)                                // | || [B.4] S4_AV0B   ||
      || (omni_scan_parse_audit_verdict(&p_cfg) < OMNI_SCAN_PARSE_AWAIT)                                             // | || [B.4] S4_AV1    ||
      || (omni_scan_parse_audit_verdict(                                                                             // | || [B.4] S4_AV1A   ||
              (const omnicode_scan_parse_cfg_t *)OMNI_NULL) != OMNI_SCAN_PARSE_AWAIT)                                // | || [B.4] S4_AV1B   ||
      || (omni_scan_vault_audit_verdict(&v_cfg) < OMNI_SCAN_VAULT_AWAIT)                                             // | || [B.4] S4_AV2    ||
      || (omni_scan_vault_audit_verdict(                                                                             // | || [B.4] S4_AV2A   ||
              (const omnicode_scan_vault_cfg_t *)OMNI_NULL) != OMNI_SCAN_VAULT_AWAIT)                                // | || [B.4] S4_AV2B   ||
      || (omni_scan_identity_audit_verdict(&i_cfg) < OMNI_SCAN_IDENTITY_AWAIT)                                       // | || [B.4] S4_AV3    ||
      || (omni_scan_identity_audit_verdict(                                                                          // | || [B.4] S4_AV3A   ||
              (const omnicode_scan_identity_cfg_t *)OMNI_NULL)                                                       // | || [B.4] S4_AV3B   ||
          != OMNI_SCAN_IDENTITY_AWAIT)                                                                               // | || [B.4] S4_AV3C   ||
      || (omni_scan_path_audit_verdict(&pt_cfg) < OMNI_SCAN_PATH_AWAIT)                                              // | || [B.4] S4_AV4    ||
      || (omni_scan_path_audit_verdict(                                                                              // | || [B.4] S4_AV4A   ||
              (const omnicode_scan_path_cfg_t *)OMNI_NULL) != OMNI_SCAN_PATH_AWAIT)) {                               // | || [B.4] S4_AV4B   ||
    return OMNI_CSCN_ROLLBACK;                                                                                       // | || [B.4] S4_RAV    ||
  }                                                                                                                  // | || [B.4] S4_EAV    ||
  if ((omni_scan_orch_triad_gate(OMNI_SCAN_MASK_ALL) != 1)                                                           // | || [B.4] S4_TG1    ||
      || (omni_scan_orch_triad_gate(OMNI_SCAN_MASK_IDENTITY) != 0)                                                   // | || [B.4] S4_TG0    ||
      || (omni_scan_orch_triad_gate(OMNI_CSCN_BAD_M05) != -1)                                                        // | || [B.4] S4_TGM1   ||
      || (omni_scan_identity_triad_gate((const char *)OMNI_NULL, OMNI_CSCN_ID_PROBE_LEN) != -1)                      // | || [B.4] S4_IDT    ||
      || (omni_scan_path_triad_gate(OMNI_SLICE_LIT("vaultfs://tov/root.ofd")) != 1)                                  // | || [B.4] S4_PTH1   ||
      || (omni_scan_path_triad_gate(OMNI_SLICE_LIT("a/../b")) != -1)                                                 // | || [B.4] S4_PTHM   ||
      || (omni_scan_triad_gate(OMNI_SCAN_OK) != 1)                                                                   // | || [B.4] S4_ST1    ||
      || (omni_scan_triad_gate(OMNI_SCAN_ERR_BOUNDS) != -1)                                                          // | || [B.4] S4_STM1   ||
      || (omni_scan_triad_gate(OMNI_SCAN_ERR_WX_HALT) != (int)OMNI_CSCN_HALT)) {                                     // | || [B.4] S4_STH    ||
    return OMNI_CSCN_ROLLBACK;                                                                                       // | || [B.4] S4_R2     ||
  }                                                                                                                  // | || [B.4] S4_E2     ||
  if (!OMNI_SCAN_AUDIT_ACTIVE() || !OMNI_SCAN_MASK_OK()) {                                                           // | || [B.4] S4_ACT    ||
    return OMNI_CSCN_HALT;                                                                                           // | || [B.4] S4_R3     ||
  }                                                                                                                  // | || [B.4] S4_E3     ||
  if (c_scan_verify_provenance_bitmask_() != OMNI_CSCN_PROCEED) {                                                    // | || [B.4] S4_PRV    ||
    return OMNI_CSCN_ROLLBACK;                                                                                       // | || [B.4] S4_RPRV   ||
  }                                                                                                                  // | || [B.4] S4_EPRV   ||
  return c_scan_verify_hub_flight_card_();                                                                           // | || [B.4] S4_OK     ||
}                                                                                                                    // | || [B.4] END_S4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.4] END       ||
// ||   + - [ B.5: Dual-Audience Operational Rationale & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - -+ || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Runs standalone scanner checks across all 4 suites and Leaves 0..3 Flight Cards.       : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Pure stack B.1..B.4 C99..C++23 SOUND harness yielding cleanly to Audit. : || [Z:-1] ENGINE   ||
// ||   : @body_contract class=c_probe | archetype=operational | subsystems=4 | zero_heap=true | omni_null=true         : || [B.5] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.5] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Floor 2B Probe 4x4 Bench| [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Assert | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Floor 2B Probe 4x4 Bench (class=c_probe | A.0 -> A.1..A.6 | AUDIT --> CLOSING) ]------------+ || [A.0] QA_INDEX  ||
// || | - [class]  c_probe    : Standalone Floor 2B DAR cell (12 static pins + 1 wire + 4-Signal Quad + Proof Sheet).   | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   : 12 OMNI_STATIC_ASSERT pins locking 0x00..0x1F, TIP 0..10, SEAL 0->1 & 8B/20B PODs.      | || [A.0] ITEM_1    ||
// || | - [A.2]    [VALIDATE] : Pure non-destructive c_scan_driver_self_audit() covering B.1..B.4 & OMNI_SCAN_HEADER_ID.| || [A.0] ITEM_2    ||
// || | - [A.3]    [ASSERT]   : OMNI_TRIPWIRE + 4-Signal Quad c_scan_triad_gate() (+1/0/-1/-2 T4).                      | || [A.0] ITEM_3    ||
// || | - [A.4]    [EMERGE]   : 1-Layer-Up Floor 2B -> Floor 5 boundary signals & DAR_MAP 1..4 error ledger links.      | || [A.0] ITEM_4    ||
// || | - [A.5]    [PROOF]    : Proof Sheet summary (VALID + SOUND -> +1:PROCEED) prior to Block 5 main() execution.    | || [A.0] ITEM_5    ||
// || | - [A.6]    [WHY]      : Dual-Audience WHY & honest @audit_contract yielding across AUDIT --> CLOSING cleanly.   | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (12 Static Stage, Tip, Seal, POD & Baton Pins) | Z=0 ALWAYS_PASS ]----+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 0x00..0x1F staging, TIP 0x00..0x10, SEALED 0->1, Leaves 0..4 + Hub 8B/20B PODs & batons.      | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Any Floor 2B ABI, POD size, or baton regression breaks compilation immediately across 6 dialects.   | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Emits 12 OMNI_STATIC_ASSERT calipers checked against O.1 captures and scan/{types..scan}.h.         | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (all 12 compile-time pins hold) | 0=AWAIT (N/A) | -1=ROLLBACK/NULL=HALT (compile error) | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Twelve Compile-Time Stage Mask, Tip, SEALED Latch, 8B/20B POD & Baton Calipers ]------------------- | || [A.1.1] CALIPER ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_1A    ||
    (OMNI_SCAN_INTERFACE_REV == OMNI_C_SCAN_TEST_REV)                                                                // | || [A.1] PIN_1B1   ||
        && (OMNI_SCAN_ACTIVE_MASK == OMNI_SCAN_MASK_ALL),                                                            // | || [A.1] PIN_1B2   ||
    c_scan_driver_pin,                                                                                               // | || [A.1] PIN_1U    ||
    "Standalone C scanner driver requires Rev 5 and full 0x1F Floor 2B leaf mount"                                   // | || [A.1] PIN_1C    ||
);                                                                                                                 // ==| || [A.1] PIN_1E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_2A    ||
    (OMNI_CSCN_S0_MASK == 0x00U) && (OMNI_CSCN_S1_MASK == 0x01U) && (OMNI_CSCN_S2_MASK == 0x03U),                    // | || [A.1] PIN_2B    ||
    c_scan_stg02_pin,                                                                                                // | || [A.1] PIN_2U    ||
    "Staged scan.h masks S0..S2 must progress 0x00 -> 0x01 -> 0x03"                                                  // | || [A.1] PIN_2C    ||
);                                                                                                                 // ==| || [A.1] PIN_2E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_3A    ||
    (OMNI_CSCN_S3_MASK == 0x07U) && (OMNI_CSCN_S4_MASK == 0x0FU) && (OMNI_CSCN_S5_MASK == 0x1FU),                    // | || [A.1] PIN_3B    ||
    c_scan_stg35_pin,                                                                                                // | || [A.1] PIN_3U    ||
    "Staged scan.h masks S3..S5 must progress 0x07 -> 0x0F -> 0x1F"                                                  // | || [A.1] PIN_3C    ||
);                                                                                                                 // ==| || [A.1] PIN_3E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_4A    ||
    (OMNI_CSCN_S0_SEALED == 0U) && (OMNI_CSCN_S4_SEALED == 0U) && (OMNI_CSCN_S5_SEALED == 1U),                       // | || [A.1] PIN_4B    ||
    c_scan_seal_latch_pin,                                                                                           // | || [A.1] PIN_4U    ||
    "OMNI_SCAN_SEALED must hold 0 across partial stages and latch 1 at 0x1F"                                         // | || [A.1] PIN_4C    ||
);                                                                                                                 // ==| || [A.1] PIN_4E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_5A    ||
    (sizeof(omnicode_scan_types_cfg_t) == 8U)                                                                        // | || [A.1] PIN_5B1   ||
        && (sizeof(omnicode_scan_types_flight_card_t) == 20U),                                                       // | || [A.1] PIN_5B2   ||
    c_scan_leaf0_pod_pin,                                                                                            // | || [A.1] PIN_5U    ||
    "Leaf 0 scan/types.h PODs must remain exact 8B cfg and 20B Flight Card"                                          // | || [A.1] PIN_5C    ||
);                                                                                                                 // ==| || [A.1] PIN_5E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_6A    ||
    (sizeof(omnicode_scan_parse_cfg_t) == 8U)                                                                        // | || [A.1] PIN_6B1   ||
        && (sizeof(omnicode_scan_parse_flight_card_t) == 20U),                                                       // | || [A.1] PIN_6B2   ||
    c_scan_leaf1_pod_pin,                                                                                            // | || [A.1] PIN_6U    ||
    "Leaf 1 scan/parse.h PODs must remain exact 8B cfg and 20B Flight Card"                                          // | || [A.1] PIN_6C    ||
);                                                                                                                 // ==| || [A.1] PIN_6E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_7A    ||
    (sizeof(omnicode_scan_vault_cfg_t) == 8U)                                                                        // | || [A.1] PIN_7B1   ||
        && (sizeof(omnicode_scan_vault_flight_card_t) == 20U),                                                       // | || [A.1] PIN_7B2   ||
    c_scan_leaf2_pod_pin,                                                                                            // | || [A.1] PIN_7U    ||
    "Leaf 2 scan/vault.h PODs must remain exact 8B cfg and 20B Flight Card"                                          // | || [A.1] PIN_7C    ||
);                                                                                                                 // ==| || [A.1] PIN_7E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_7IA   ||
    (sizeof(omnicode_scan_identity_cfg_t) == 8U)                                                                     // | || [A.1] PIN_7IB1  ||
        && (sizeof(omnicode_scan_identity_flight_card_t) == 20U),                                                    // | || [A.1] PIN_7IB2  ||
    c_scan_leaf3_pod_pin,                                                                                            // | || [A.1] PIN_7IU   ||
    "Leaf 3 scan/identity.h PODs must remain exact 8B cfg and 20B Flight Card"                                       // | || [A.1] PIN_7IC   ||
);                                                                                                                 // ==| || [A.1] PIN_7IE   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_7PA   ||
    (sizeof(omnicode_scan_path_cfg_t) == 12U)                                                                        // | || [A.1] PIN_7PB1  ||
        && (sizeof(omnicode_scan_path_flight_card_t) == 20U),                                                        // | || [A.1] PIN_7PB2  ||
    c_scan_leaf4_pod_pin,                                                                                            // | || [A.1] PIN_7PU   ||
    "Leaf 4 scan/path.h PODs must remain exact 12B cfg and 20B Flight Card"                                          // | || [A.1] PIN_7PC   ||
);                                                                                                                 // ==| || [A.1] PIN_7PE   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_8A    ||
    (OMNI_SCAN_TYPES_LEAF_BIT == 0x01U) && (OMNI_SCAN_TYPES_BATON_BIT == 0x01U)                                      // | || [A.1] PIN_8B1   ||
        && (OMNI_SCAN_TYPES_CUMULATIVE_MASK == 0x01U) && (OMNI_SCAN_TYPES_BATON_MASK == 0x01U)                       // | || [A.1] PIN_8B2   ||
        && (OMNI_SCAN_PARSE_LEAF_BIT == 0x02U) && (OMNI_SCAN_PARSE_BATON_BIT == 0x02U)                               // | || [A.1] PIN_8B3   ||
        && (OMNI_SCAN_PARSE_CUMULATIVE_MASK == 0x03U) && (OMNI_SCAN_PARSE_BATON_MASK == 0x03U)                       // | || [A.1] PIN_8B4   ||
        && (OMNI_SCAN_VAULT_LEAF_BIT == 0x04U) && (OMNI_SCAN_VAULT_BATON_BIT == 0x04U)                               // | || [A.1] PIN_8B5   ||
        && (OMNI_SCAN_VAULT_CUMULATIVE_MASK == 0x07U) && (OMNI_SCAN_VAULT_BATON_MASK == 0x07U)                       // | || [A.1] PIN_8B6   ||
        && (OMNI_SCAN_IDENTITY_LEAF_BIT == 0x08U) && (OMNI_SCAN_IDENTITY_BATON_BIT == 0x08U)                         // | || [A.1] PIN_8B7   ||
        && (OMNI_SCAN_IDENTITY_CUMULATIVE_MASK == 0x0FU)                                                             // | || [A.1] PIN_8B8   ||
        && (OMNI_SCAN_IDENTITY_BATON_MASK == 0x0FU)                                                                  // | || [A.1] PIN_8B9   ||
        && (OMNI_SCAN_PATH_LEAF_BIT == 0x10U) && (OMNI_SCAN_PATH_BATON_BIT == 0x10U)                                 // | || [A.1] PIN_8B10  ||
        && (OMNI_SCAN_PATH_CUMULATIVE_MASK == 0x1FU) && (OMNI_SCAN_PATH_BATON_MASK == 0x1FU),                        // | || [A.1] PIN_8B11  ||
    c_scan_baton_ladder_pin,                                                                                         // | || [A.1] PIN_8U    ||
    "Floor 2B Leaves 0..4 uniform 4-macro batons must ladder 0x01..0x0F -> 0x1F"                                     // | || [A.1] PIN_8C    ||
);                                                                                                                 // ==| || [A.1] PIN_8E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_9A    ||
    (OMNI_SCAN_TYPES_SEALED == 1U) && (OMNI_SCAN_PARSE_SEALED == 1U)                                                 // | || [A.1] PIN_9B1   ||
        && (OMNI_SCAN_VAULT_SEALED == 1U) && (OMNI_SCAN_IDENTITY_SEALED == 1U)                                       // | || [A.1] PIN_9B2   ||
        && (OMNI_SCAN_PATH_SEALED == 1U),                                                                            // | || [A.1] PIN_9B3   ||
    c_scan_leaf_seals_pin,                                                                                           // | || [A.1] PIN_9U    ||
    "Floor 2B Leaves 0..4 completion latches must all read 1"                                                        // | || [A.1] PIN_9C    ||
);                                                                                                                 // ==| || [A.1] PIN_9E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_10A   ||
    (sizeof(omnicode_scan_cfg_t) == 8U) && (sizeof(omnicode_scan_flight_card_t) == 20U)                              // | || [A.1] PIN_10B1  ||
        && (OMNI_CSCN_S0_TIP == 0x00U) && (OMNI_CSCN_S1_TIP == 0x01U)                                                // | || [A.1] PIN_10B2  ||
        && (OMNI_CSCN_S2_TIP == 0x02U) && (OMNI_CSCN_S3_TIP == 0x04U)                                                // | || [A.1] PIN_10B3  ||
        && (OMNI_CSCN_S4_TIP == 0x08U) && (OMNI_CSCN_S5_TIP == 0x10U),                                               // | || [A.1] PIN_10B4  ||
    c_scan_hub_pod_tip_pin,                                                                                          // | || [A.1] PIN_10U   ||
    "Floor 2B Hub PODs must remain 8B/20B and staged TIP_MASK must climb 0x00..0x10"                                 // | || [A.1] PIN_10C   ||
);                                                                                                                 // ==| || [A.1] PIN_10E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive 4-Suite Self-Audit) | Z=0 NEVER_FAIL ]--------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies non-null identity IDs, staged sealed macro, and all 4 DAR suites cleanly.                  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures negative fault tests, atomic sink canaries & Flight Cards pass before main() exits 0.       | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Checks OMNI_SCAN_HEADER_ID, OMNICODE_TRACK0_BEDROCK_SCAN_H & sections B.1..B.4 with zero heap.      | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (4 suites & header IDs clear) | 0=AWAIT (N/A) | -1=ROLLBACK/NULL=HALT (audit false)     | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Non-Destructive Driver Self-Audit Predicate ]------------------------------------------------------ | || [A.2.1] SELF_AU ||
/** @brief Verify non-null identity IDs, staged sealed macro, and all 4 DAR suites cleanly. */                       // | || [A.2] DOC_SA    ||
OMNI_NODISCARD static inline bool c_scan_driver_self_audit(void) OMNI_NOEXCEPT {                                     // | || [A.2] FN_SA     ||
  return (OMNI_SCAN_HEADER_ID[0] != '\0') && (OMNICODE_TRACK0_BEDROCK_SCAN_H == 1)                                   // | || [A.2] SA_HDR    ||
      && (c_scan_sec1_always_pass() == OMNI_CSCN_PROCEED)                                                            // | || [A.2] SA_S1     ||
      && (c_scan_sec2_never_fail() == OMNI_CSCN_PROCEED)                                                             // | || [A.2] SA_S2     ||
      && (c_scan_sec3_invariants() == OMNI_CSCN_PROCEED)                                                             // | || [A.2] SA_S3     ||
      && (c_scan_sec4_emergence() == OMNI_CSCN_PROCEED);                                                             // | || [A.2] SA_S4     ||
}                                                                                                                    // | || [A.2] END_SA    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live 4-Signal Quad Catch/Throw/Tripwire Gate | AUDIT --> CLOSING ]----------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks compile-time OMNI_TRIPWIRE and live 4-Signal Quad gate for Block 5 main() verdict.            | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Maps Floor 2B driver audit verdicts cleanly onto +1/0/-1/-2 so CTest sees exact failure causes.     | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Chains OMNI_TRIPWIRE_GATE, OMNI_THROW_IF, OMNI_CLEAR_IF & OMNI_CATCH_OR over driver self-audit.     | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (4 suites clear) | 0=AWAIT (hold) | -1=ROLLBACK (v==RBK) | NULL=HALT (sa false/HALT)    | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Compile-Time Vault-Width Tripwire & Live 4-Signal Quad Driver Gate ]------------------------------- | || [A.3.1] QUAD_GT ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_TABLET_VAULT_COLS == OMNI_C_SCAN_EXP_VAULT_COLS) && (OMNI_SCAN_MASK_ALL == 0x1FU),                         // | || [A.3] WIRE_2    ||
    c_scan_driver_vault_wire,                                                                                        // | || [A.3] WIRE_3    ||
    "Tripwire: Standalone C scanner driver must verify Option A 143-col width & 0x1F leaf mask"                      // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/** @brief Evaluate C scanner verdict through 4-Signal Quad (+1, 0, -1, -2). */                                      // | || [A.3] DOC_TG    ||
OMNI_NODISCARD static inline int c_scan_triad_gate(enum omnicode_c_scan_verdict v) OMNI_NOEXCEPT {                   // | || [A.3] FN_TG     ||
  OMNI_TRIPWIRE_GATE(c_scan_driver_self_audit(), (int)OMNI_CSCN_HALT);                                               // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(v == OMNI_CSCN_HALT, (int)OMNI_CSCN_HALT);                                                           // | || [A.3] TG_HALT   ||
  OMNI_THROW_IF(v == OMNI_CSCN_ROLLBACK, (int)OMNI_CSCN_ROLLBACK);                                                   // | || [A.3] TG_THROW  ||
  OMNI_CLEAR_IF(v == OMNI_CSCN_PROCEED, (int)OMNI_CSCN_PROCEED);                                                     // | || [A.3] TG_CLEAR  ||
  return OMNI_CATCH_OR(v == OMNI_CSCN_AWAIT, (int)OMNI_CSCN_AWAIT, (int)OMNI_CSCN_ROLLBACK);                         // | || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] END_TG    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR_MAP | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Maps Floor 2B probe verdicts 1-layer-up to Floor 5 readers/ & publishes DAR_MAP 1..4 pointers.      | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Localizes Leaf 0..3 Flight Card, ASCII/radix, or identity regressions directly to error_codes.toml. | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Binds 4-Signal Quad (0xF6/0xF5/0xF4/0xF3) and 4 DAR_MAP entries covering A.1..A.4 cleanly.          | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (Floor 2B->4 clean) | 0=AWAIT (hold) | -1=ROLLBACK (0xF9) | NULL=HALT (0xF3 W^X breach) | || [A.4] T4_COND   ||
// || | ---[ A.4.1: 4-Signal Quad Mapping (0xF6 CLEAR / 0xF5 CATCH / 0xF4 THROW / 0xF3 TRIPWIRE) ]--------------------- | || [A.4.1] SIGNALS ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF9/0xFB RBK) | NULL:TRIPWIRE (0xF3 HALT)  | || [A.4] SIG_QUD   ||
// || | ---[ A.4.2: DAR_MAP 1..4 Fault Localization Ledger (data/abi/error_codes/scan.toml 0x0241..0x0264) ]----------  | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 | target=scan/types.h:O.4 | res=R20 | code=T0.F2B.TYPES.ERR_DISARMED_WX_LOCK | 0xF3          | || [A.4] DAR_VFY   ||
// || | DAR_MAP 2: sec=A.2 | target=scan/parse.h:B.3 | res=R10 | code=T0.F2B.PARSE.ERR_ASCII_LOCK_OR_SHEBANG | 0xF3     | || [A.4] DAR_VAL   ||
// || | DAR_MAP 3: sec=A.3 | target=scan/vault.h:B.3 | res=R15 | code=T0.F2B.VAULT.ERR_STRICT_143_BOUNDS | 0xF9         | || [A.4] DAR_ASR   ||
// || | DAR_MAP 4: sec=A.4 | target=scan/scan.h      | res=R5  | code=T0.F2B.SCAN.ERR_FLOOR2B_SEAL_OR_WX | 0xF3         | || [A.4] DAR_EMR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Summary (Valid vs Sound Verdict) | Z=0 PROOF ]-------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes A.1..A.4 driver verification into a single VALID + SOUND Proof Sheet for Block 5.       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Confirms static pins, Leaves 0..3 Flight Cards, canaries & DAR map converge before main() exits 0.  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Publishes live PROOF_SHEET verdict bound to C.3 PROOF_CARD and C.1 omni_c_scan_test_is_ready().     | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid + Sound Convergence Proof Sheet ]------------------------------------------------------------ | || [A.5.1] SHEET   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & @audit_contract Handshake (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms standalone scanner & Leaves 0..4 Flight Card checks pass across C and C++.    : || [A.6] HUMAN     ||
// ||   : For Systems Programmers & Architects: External SOUND Floor 2B DAR cell locking 12 static pins, 1 tripwire,    : || [A.6] ENGINE    ||
// ||   :   4-Signal Quad gating & DAR_MAP across all 6 strict C99..C23 & C++20..23 compiler tiers.                     : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_probe | domain=tests | subsystems=4 | archetype=c_test_driver                         : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=13 | self_audit=true            : || [A.6] CONTRACT+ ||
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
// || | - [class]   c_probe      : Standalone Floor 2B polyglot probe closing (PLAY->PROJECT->RECORD->COMMIT->WITNESS). | || [C.0] CLASS     ||
// || | - [C.1]     [PLAY] [EXEC]: omni_c_scan_test_is_ready() & main() emitting TRACK0_C_SCAN_OK rev=5 mask=0x1f.      | || [C.0] ITEM_1    ||
// || | - [C.2]     [PROJECT]    : 4 Safe-Stop T4 exits (Macro CPI- : Micro -SI) & Double/Triple-Rail reverse walk.     | || [C.0] ITEM_2    ||
// || | - [C.3]     [RECORD]     : PROOF_CARD, OMNI_C_SCAN_DRIVER_ID & OMNI_C_SCAN_TEST_SEALED completion latch.        | || [C.0] ITEM_3    ||
// || | - [C.4]     [COMMIT]     : Commit Gate Law (pass_on/rest; non-zero exit on fault) & @closing_contract.          | || [C.0] ITEM_4    ||
// || | - [C.5]     [WITNESS]    : Dual-Audience WHY, 4 twin-rail witnesses & Genesis 29:10 Triadic 3rd Key.            | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Readiness Probe & Standalone Polyglot Entrypoint | Z=+1 EXECUTION ]----------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Exports omni_c_scan_test_is_ready() and main() gating all 4 suites + Leaves 0..3 readiness.         | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives CTest and tests/system/bedrock/scan.rs one deterministic PASS/FAIL stdout witness token.      | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Calls c_scan_triad_gate(PROCEED) & readiness probe, returning 0 on +1:PROCEED else 1.               | || [C.1] DOC_HOW   ||
/** @brief Live Block 5 probe proving Floor 2B 0x1F mask, SEALED=1, Hub & Leaves 0..4 are ready. */                  // | || [C.1] DOC_RDY   ||
OMNI_NODISCARD static inline bool omni_c_scan_test_is_ready(void) OMNI_NOEXCEPT {                                    // | || [C.1] FN_RDY    ||
  return (OMNI_SCAN_ACTIVE_MASK == OMNI_SCAN_MASK_ALL)                                                               // | || [C.1] RDY_1     ||
      && (OMNI_SCAN_SEALED == OMNI_U_CONST(1))                                                                       // | || [C.1] RDY_2     ||
      && omni_scan_types_is_ready() && omni_scan_parse_is_ready()                                                    // | || [C.1] RDY_3     ||
      && omni_scan_vault_is_ready() && omni_scan_identity_is_ready()                                                 // | || [C.1] RDY_4     ||
      && omni_scan_path_is_ready() && omni_scan_is_ready();                                                          // | || [C.1] RDY_5     ||
}                                                                                                                    // | || [C.1] END_RDY   ||
/** @brief Execute standalone Floor 2B C/C++ scanner probe across staged leaves and 4 DAR suites. */                 // | || [C.1] DOC_MAIN  ||
int main(void) {                                                                                                     // | || [C.1] MAIN_FN   ||
  if ((c_scan_triad_gate(OMNI_CSCN_PROCEED) != (int)OMNI_CSCN_PROCEED)                                               // | || [C.1] GATE_CK1  ||
      || !omni_c_scan_test_is_ready()) {                                                                             // | || [C.1] GATE_CK2  ||
    (void)printf("TRACK0_C_SCAN_ERR gate=-2\n");                                                                     // | || [C.1] ERR_PRN   ||
    return 1;                                                                                                        // | || [C.1] ERR_RET   ||
  }                                                                                                                  // | || [C.1] END_CHK   ||
  (void)printf(                                                                                                      // | || [C.1] OK_PRN1   ||
      "TRACK0_C_SCAN_OK rev=%u mask=0x%02x cols=%u traps=%u\n",                                                      // | || [C.1] OK_PRN2   ||
      (unsigned)OMNI_SCAN_INTERFACE_REV,                                                                             // | || [C.1] OK_PRN3   ||
      (unsigned)OMNI_SCAN_ACTIVE_MASK,                                                                               // | || [C.1] OK_PRN4   ||
      (unsigned)OMNI_TABLET_VAULT_COLS,                                                                              // | || [C.1] OK_PRN5   ||
      (unsigned)OMNI_C_SCAN_EXP_TRAPS);                                                                              // | || [C.1] OK_PRN6   ||
  return 0;                                                                                                          // | || [C.1] OK_RET    ||
}                                                                                                                    // | || [C.1] END_MAIN  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 outcomes and couples Macro CPI- clarity with Micro -SI driver control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures CTest distinguishes partial 0:AWAIT holds from -1:ROLLBACK failures or NULL:HALT aborts.    | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 documents Double-Rail CPI-<->-SI & Triple-Rail reverse walk.        | || [C.2] DOC_HOW   ||
// || | - proceed_pos1  : +1:PROCEED  ( Staged 0x00..0x1F, Leaves 0..4 Flight Cards & 6 C/C++ probes exit 0 )           | || [C.2] POS_1     ||
// || | - await_0       : 0:AWAIT     ( Partial stage {0x00..0x0F} or fallback/legacy policy holds calmly )             | || [C.2] POS_2     ||
// || | - rollback_neg1 : -1:ROLLBACK ( Any radix trap, collider mismatch, canary drift or bad mask exits 1 cleanly )   | || [C.2] POS_3     ||
// || | - halt_null     : NULL:HALT   ( Static ABI pin, tripwire, or W^X self-audit drift locks CTest exit non-zero )   | || [C.2] POS_4     ||
// || | - double_rail   : Macro CPI- (+1:CLEAR..NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) across Leaves 0..4.    | || [C.2] DBL_RL    ||
// || | - triple_rail   : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler.         | || [C.2] TRP_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Driver Identity & Completion Latch | Z=0 RECORD ]---------------------------------+ || [C.3] RECORD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3, B.4] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                         | || [C.3] PC_REF    ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | BATONS=[ctest:floor2_scan, tests/common/mod.rs, tests/system/bedrock/scan.rs] | || [C.3] PC_BAT    ||
/** @brief Canonical Track 0 Floor 2B standalone scanner probe identity matching Block 1 @id. */                     // | || [C.3] DOC_ID    ||
#define OMNI_C_SCAN_DRIVER_ID "omnicode.track0.tests.unit.bedrock.c_scan"                                            // | || [C.3] SEAL_ID   ||
/** @brief Compile-time standalone Floor 2B driver Block 5 completion latch (1 = sealed). */                         // | || [C.3] DOC_SL    ||
#define OMNI_C_SCAN_TEST_SEALED OMNI_U_CONST(1)                                                                      // | || [C.3] SEAL_FLAG ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Exits 0 strictly on +1:PROCEED (0x1F sealed & 4 suites clear); exits 1 on -1:ROLLBACK/NULL:HALT.  : || [C.4] LAW_1     ||
// ||   : @closing_contract class=c_probe | archetype=c_test_driver | role=test_driver | seal_macro=true                : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=false | extern_c_close=false           : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=main_exec | commit_mode=pass_on | witness_states=4            : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | no_leak=true                            : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Prints clear one-line confirmation once staged scanner & Leaves 0..4 Flight Cards pass.: || [C.5] HUMAN     ||
// ||   : WHY Systems Programmers & Consumers: Returns exit 0 and TRACK0_C_SCAN_OK banner to CTest and Rust harnesses.  : || [C.5] ENGINE    ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 6 standards, 6 stages & Leaves 0..4 Flight Cards clear.      : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR/CATCH:AWAIT; partial stage or fallback policy held calmly.            : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- THROW:ROLLBACK; radix, collider, canary, or mask fault exits 1 cleanly.     : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; static pin, tripwire, or W^X self-audit breach aborted driver.   : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Genesis 29:10 (open:WEB) [C3.76[-++00]]                                                  : || [C.5] THIRD_REF ||
// ||   :   "It happened, when Jacob saw Rachel the daughter of Laban, his mother's brother, and the sheep of Laban,"   : || [C.5] THIRD_TXT ||
// ||   :   "his mother's brother, that Jacob went near, and rolled the stone from the well's mouth, and watered"       : || [C.5] THIRD_TX2 ||
// ||   :   "the flock of Laban his mother's brother."                                                                  : || [C.5] THIRD_TX3 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
