// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 2F Std Substrate Probe    | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 0x00..0x07 DAG, Leaves 0..2 & Hub Cards. | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Floor 2F probe brief.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/tests/unit/bedrock/std/c_std_test.c                | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.tests.unit.bedrock.c_std                                                         | || [M.2] ID        ||
// || | @group         track0.tests.unit                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 0 Floor 2F Verification - Standalone C/C++ Staged 3-Leaf CS Stdlib & Sync Gate             | || [M.2] LAYER     ||
// || | @archetype     standalone_c_driver | c_probe | floor2f_std_verification                                         | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <hosted_probe> [ c_probe ] | Option A 143+1 LF = 144 B | Floor 2F Standalone Driver     | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-18                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-18                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Floor 2F CS Stdlib & Lock-Free Sync Substrate Probe                             | || [M.4] SYSTEM    ||
// || | @role          Verify Floor 0 prelude + Staged Floor 2F std.h (0x00..0x07), Arena, Ring/Bitset & Algo/Fmt       | || [M.4] ROLE      ||
// || | @maturity      Option A Active (+1:STANDARD = 143+1 LF = 144 B; 6-Standard C/C++ CTest Matrix Verified)         | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | C99, C11, C17, C23, C++20, C++23 Standalone Binaries (-Werror -Wpedantic)            | || [M.5] PROFILE   ||
// || | @scale         O(1) stack-only checks across 6 passes, 8 masks, bump/slab, SPSC/SeqLatch, sort, PRNG & fmt_buf  | || [M.5] SCALE     ||
// || | @wx_safe       false                                                                                            | || [M.5] WX_SAFE   ||
// || | @format        c_probe | reentrant_dag_stage_probe | 4x4_dar_audit                                              | || [EXT] FORMAT    ||
// || | @width_ladder  Arena/Slab (0x01) -> SPSC/SeqLatch/Doorbell/Bitset (0x03) -> Sort/SplitMix64/Atomic Fmt (0x07)   | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT=0xF3/0xFF | RBK=0xF4/F9/FB | AWAIT=0xF5 | 0x00..0x07 leaves | 0x01..0x07 baton         | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests subsystem:c_std_probe subsystems:4 class:c_probe floor:2                            | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: bedrock/prelude.h, bedrock/std/std.h | out: CMake CTest floor2_std                           | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | || [M.6] INVAR 1   ||
// || |                2. Standalone Floor 2F Boundary: NEVER includes bedrock.h, registers.h, capabilities or readers. | || [M.6] INVAR 2   ||
// || |                3. Stages 6 passes 0x00..0x07 & exercises golden + adversarial stdlib/sync probes with 0 heap.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Thessalonians 5:21                                                                           : || [Z:-1] KJV (0)  ||
// ||   :   "Prove all things; hold fast that which is good."                                                           : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Psalms 139:23                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "Search me, God, and know my heart. Try me, and know my thoughts."                                          : || [Z:-1] LIGHT    ||
// ||   : @principle     Prove staged 0x00..0x07 Floor 2F zero-heap arenas, lock-free sync & algo/fmt across 6 builds   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:278b7dc7952d35b5c6fee323:4e035aa728be8b2e48e7697cdc2e791f0f2596dba02e1bc3      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Proves scratch arenas, guarded slab pools, lock-free queues, snapshot latches,       : || [M.8] HUMAN     ||
// ||   :     bitsets, sorting, SplitMix64 & rollback-safe formatting pass across six C and C++ compilers with 0 heap.  : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: External SOUND witness staging std.h across 6 passes (0x00..0x07)     : || [M.8] ENGINE    ||
// ||   :     and verifying Leaves 0..2 + Hub 8B/20B/128B STD5 PODs, Null-Sink Dominance & 16 golden vectors.           : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_probe | modules=10 | tags=24 | seal=V2 | wx_safe=false | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, standalone Floor 2F probe posture & ALGO-02 V2 witness locked cleanly; yielding Static Hemisphere X.: || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Staged Floor 2F Intakes 0x00..0x07| [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Staged DAG | [O.2] Firewall | [O.3] Pins | [O.4] Verdict | [O.5..O.6] Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 2F Probe Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_probe : Standalone C99..C++23 Floor 2F probe (prelude.h + std.h + <stdio.h>; zero readers/regs).   | || [O.0] HOST_CLS  ||
// || | - [O.1]    6-Pass Monotonic DAG    : Steps std.h 0x00->0x07 + idempotent 0x01 + bare, capturing MASK/TIP/SEAL.  | || [O.0] ITEM_1    ||
// || | - [O.2]    Hosted Test Firewall    : Mounts <stdio.h> strictly inside test driver; never mounts bedrock/regs.   | || [O.0] ITEM_2    ||
// || | - [O.3]    Rev 5 & Vector Pins     : Hoists all numeric constants & golden witness tokens out of Block 3.       | || [O.0] ITEM_3    ||
// || | - [O.4]    T4 Verdict Ontology     : Defines omnicode_c_std_verdict (+1/0/-1/-2) matching Track 0 T4 rails.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate: Everyday/Systems lens & @intake_posture contract yielding to Block 3.      | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Staged 6-Pass Monotonic Std Inclusion (0x00 -> 0x01 -> 0x03 -> 0x07 -> 0x01 idemp -> bare) | STAGING ]-+ || [O.1] STAGES    ||
// || | DOC: WHAT - Steps std.h across 6 passes and captures ACTIVE_MASK, TIP_MASK & SEALED at every single stage.      | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Proves re-entrant Floor 2F leaf loading advances single-tip frontier 0x00..0x04 and latches 0->1.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Mounts prelude.h first, then NEED_NONE..NEED_ALGO_FMT, idempotent NEED_ARENA, and bare #include.    | || [O.1] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.1] PRELUDE   ||
#define OMNI_STD_NEED_NONE 1                                                                                         // | || [O.1] NEED_NONE ||
#include "bedrock/std/std.h"                                                                                         // | || [O.1] PASS_00   ||
enum { OMNI_CSTD_S0_MASK = (unsigned)OMNI_STD_ACTIVE_MASK };                                                         // | || [O.1] CAPT_00   ||
enum { OMNI_CSTD_S0_TIP = (unsigned)OMNI_STD_TIP_MASK };                                                             // | || [O.1] TIP_00    ||
enum { OMNI_CSTD_S0_SEALED = (unsigned)OMNI_STD_SEALED };                                                            // | || [O.1] SEAL_00   ||
#define OMNI_STD_NEED_ARENA 1                                                                                        // | || [O.1] NEED_ARN  ||
#include "bedrock/std/std.h"                                                                                         // | || [O.1] PASS_01   ||
enum { OMNI_CSTD_S1_MASK = (unsigned)OMNI_STD_ACTIVE_MASK };                                                         // | || [O.1] CAPT_01   ||
enum { OMNI_CSTD_S1_TIP = (unsigned)OMNI_STD_TIP_MASK };                                                             // | || [O.1] TIP_01    ||
enum { OMNI_CSTD_S1_SEALED = (unsigned)OMNI_STD_SEALED };                                                            // | || [O.1] SEAL_01   ||
#define OMNI_STD_NEED_RING_BITSET 1                                                                                  // | || [O.1] NEED_RBS  ||
#include "bedrock/std/std.h"                                                                                         // | || [O.1] PASS_03   ||
enum { OMNI_CSTD_S2_MASK = (unsigned)OMNI_STD_ACTIVE_MASK };                                                         // | || [O.1] CAPT_03   ||
enum { OMNI_CSTD_S2_TIP = (unsigned)OMNI_STD_TIP_MASK };                                                             // | || [O.1] TIP_03    ||
enum { OMNI_CSTD_S2_SEALED = (unsigned)OMNI_STD_SEALED };                                                            // | || [O.1] SEAL_03   ||
#define OMNI_STD_NEED_ALGO_FMT 1                                                                                     // | || [O.1] NEED_AFM  ||
#include "bedrock/std/std.h"                                                                                         // | || [O.1] PASS_07   ||
enum { OMNI_CSTD_S3_MASK = (unsigned)OMNI_STD_ACTIVE_MASK };                                                         // | || [O.1] CAPT_07   ||
enum { OMNI_CSTD_S3_TIP = (unsigned)OMNI_STD_TIP_MASK };                                                             // | || [O.1] TIP_07    ||
enum { OMNI_CSTD_S3_SEALED = (unsigned)OMNI_STD_SEALED };                                                            // | || [O.1] SEAL_07   ||
#define OMNI_STD_NEED_ARENA 1                                                                                        // | || [O.1] NEED_IDM  ||
#include "bedrock/std/std.h"                                                                                         // | || [O.1] PASS_IDM  ||
enum { OMNI_CSTD_S4_MASK = (unsigned)OMNI_STD_ACTIVE_MASK };                                                         // | || [O.1] CAPT_IDM  ||
enum { OMNI_CSTD_S4_TIP = (unsigned)OMNI_STD_TIP_MASK };                                                             // | || [O.1] TIP_IDM   ||
enum { OMNI_CSTD_S4_SEALED = (unsigned)OMNI_STD_SEALED };                                                            // | || [O.1] SEAL_IDM  ||
#include "bedrock/std/std.h"                                                                                         // | || [O.1] PASS_BAR  ||
enum { OMNI_CSTD_S5_MASK = (unsigned)OMNI_STD_ACTIVE_MASK };                                                         // | || [O.1] CAPT_BAR  ||
enum { OMNI_CSTD_S5_TIP = (unsigned)OMNI_STD_TIP_MASK };                                                             // | || [O.1] TIP_BAR   ||
enum { OMNI_CSTD_S5_SEALED = (unsigned)OMNI_STD_SEALED };                                                            // | || [O.1] SEAL_BAR  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Hosted Verification Firewall & Console Output Header | Z=0 FIREWALL ]----------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Includes hosted <stdio.h> strictly after all 6 staged std.h passes finish freestanding mount.       | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves bedrock/std/*.h never pulls libc headers transitively while letting main() print its banner. | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Mounts <stdio.h> once inside O.2 after O.1 freestanding passes complete.                            | || [O.2] DOC_HOW   ||
#include <stdio.h>                                                                                                   // | || [O.2] STDIO     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Hoisted Driver Constants & Golden Probe Tokens (Zero Magic Literals in Block 3) | Z=0 AXIOMS ]---------+ || [O.3] AXIOMS    ||
// || | DOC: WHAT - Pins Rev 5, staged mask targets, golden sort/PRNG/ring/slab counts & adversarial poison tokens.     | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 3 pure and readable with zero bare magic numbers across all 4 Floor 2F test suites.     | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Defines immutable OMNI_C_STD_* constants referencing O.3 header axioms wherever possible.           | || [O.3] DOC_HOW   ||
#define OMNI_C_STD_TEST_REV OMNI_U_CONST(5)                                                                          // | || [O.3] REV_5     ||
#define OMNI_C_STD_ZERO_U ((unsigned int)0U)                                                                         // | || [O.3] ZERO_U    ||
#define OMNI_C_STD_ONE_U ((unsigned int)1U)                                                                          // | || [O.3] ONE_U     ||
#define OMNI_C_STD_TWO_U ((unsigned int)2U)                                                                          // | || [O.3] TWO_U     ||
#define OMNI_C_STD_THREE_U ((unsigned int)3U)                                                                        // | || [O.3] THREE_U   ||
#define OMNI_C_STD_FOUR_U ((unsigned int)4U)                                                                         // | || [O.3] FOUR_U    ||
#define OMNI_C_STD_FIVE_U ((unsigned int)5U)                                                                         // | || [O.3] FIVE_U    ||
#define OMNI_C_STD_SIX_U ((unsigned int)6U)                                                                          // | || [O.3] SIX_U     ||
#define OMNI_C_STD_SEVEN_U ((unsigned int)7U)                                                                        // | || [O.3] SEVEN_U   ||
#define OMNI_C_STD_V_M20 ((int32_t)-20)                                                                              // | || [O.3] V_M20     ||
#define OMNI_C_STD_V_0 ((int32_t)0)                                                                                  // | || [O.3] V_0       ||
#define OMNI_C_STD_V_7 ((int32_t)7)                                                                                  // | || [O.3] V_7       ||
#define OMNI_C_STD_V_11 ((int32_t)11)                                                                                // | || [O.3] V_11      ||
#define OMNI_C_STD_V_42 ((int32_t)42)                                                                                // | || [O.3] V_42      ||
#define OMNI_C_STD_V_50 ((int32_t)50)                                                                                // | || [O.3] V_50      ||
#define OMNI_C_STD_V_99 ((int32_t)99)                                                                                // | || [O.3] V_99      ||
#define OMNI_C_STD_SCRUB_TAG ((uint8_t)0xA5U)                                                                        // | || [O.3] SCRUB_A5  ||
#define OMNI_C_STD_SLAB_WORDS ((uint16_t)1U)                                                                         // | || [O.3] SLB_W1    ||
#define OMNI_C_STD_RING_V1 ((uint64_t)101ULL)                                                                        // | || [O.3] RV_1      ||
#define OMNI_C_STD_RING_V2 ((uint64_t)202ULL)                                                                        // | || [O.3] RV_2      ||
#define OMNI_C_STD_RING_V3 ((uint64_t)303ULL)                                                                        // | || [O.3] RV_3      ||
#define OMNI_C_STD_RING_V4 ((uint64_t)404ULL)                                                                        // | || [O.3] RV_4      ||
#define OMNI_C_STD_RING_V5 ((uint64_t)505ULL)                                                                        // | || [O.3] RV_5      ||
#define OMNI_C_STD_SEQ_PAYLOAD ((uint64_t)0x5A5A12349876C3C3ULL)                                                     // | || [O.3] SEQ_PAY   ||
#define OMNI_C_STD_RANGE_BOUND ((uint64_t)100ULL)                                                                    // | || [O.3] RNG_BND   ||
#define OMNI_C_STD_SORT_N ((size_t)8U)                                                                               // | || [O.3] SRT_N8    ||
#define OMNI_C_STD_FMT_CAP ((size_t)48U)                                                                             // | || [O.3] FMT_C48   ||
#define OMNI_C_STD_FMT_TINY ((size_t)8U)                                                                             // | || [O.3] FMT_C8    ||
#define OMNI_C_STD_HEX64_STR "123456789abcdef0"                                                                      // | || [O.3] H64_STR   ||
#define OMNI_C_STD_PAD_LEN ((size_t)4U)                                                                              // | || [O.3] PAD_4     ||
#define OMNI_C_STD_BAD_MAGIC ((uint32_t)0xDEADBEEFUL)                                                                // | || [O.3] BAD_MAG   ||
#define OMNI_C_STD_EXP_ARN_64M ((uint32_t)67108864UL)                                                                // | || [O.3] ARN_64M   ||
#define OMNI_C_STD_EXP_SLB_8K ((uint16_t)8192U)                                                                      // | || [O.3] SLB_8K    ||
#define OMNI_C_STD_EXP_SQL_DEF ((uint16_t)128U)                                                                      // | || [O.3] SQL_128   ||
#define OMNI_C_STD_EXP_SQL_MAX ((uint16_t)4096U)                                                                     // | || [O.3] SQL_4K    ||
#define OMNI_C_STD_EXP_BS_DEF ((uint16_t)64U)                                                                        // | || [O.3] BS_64     ||
#define OMNI_C_STD_EXP_BS_MAX ((uint16_t)128U)                                                                       // | || [O.3] BS_128    ||
#define OMNI_C_STD_EXP_SRT_DEF ((uint16_t)32768U)                                                                    // | || [O.3] SRT_32K   ||
#define OMNI_C_STD_EXP_SRT_MAX ((uint16_t)65535U)                                                                    // | || [O.3] SRT_65K   ||
#define OMNI_C_STD_EXP_FMT_DEF ((uint16_t)16384U)                                                                    // | || [O.3] FMT_16K   ||
#define OMNI_C_STD_EXP_FMT_MAX ((uint16_t)65535U)                                                                    // | || [O.3] FMT_65K   ||
#define OMNI_C_STD_ARR_CNT ((size_t)4U)                                                                              // | || [O.3] ARR_4     ||
#define OMNI_C_STD_ARR_ESZ ((size_t)8U)                                                                              // | || [O.3] ARR_8     ||
#define OMNI_C_STD_ARR_TOT ((size_t)32U)                                                                             // | || [O.3] ARR_32    ||
#define OMNI_C_STD_ARR_TOT2 ((size_t)64U)                                                                            // | || [O.3] ARR_64    ||
#define OMNI_C_STD_REC24_N ((size_t)4U)                                                                              // | || [O.3] R24_4     ||
#define OMNI_C_STD_REC24_PAD ((size_t)20U)                                                                           // | || [O.3] R24_20    ||
#define OMNI_C_STD_BS_TOT_128 ((uint32_t)128U)                                                                       // | || [O.3] BS_T128   ||
#define OMNI_C_STD_BS_ST_60 ((uint32_t)60U)                                                                          // | || [O.3] BS_ST60   ||
#define OMNI_C_STD_BS_RUN_10 ((uint32_t)10U)                                                                         // | || [O.3] BS_RN10   ||
#define OMNI_C_STD_BS_RUN_12 ((uint32_t)12U)                                                                         // | || [O.3] BS_RN12   ||
#define OMNI_C_STD_BS_RNG_ST ((uint32_t)62U)                                                                         // | || [O.3] BS_RS62   ||
#define OMNI_C_STD_BS_RNG_LEN ((uint32_t)6U)                                                                         // | || [O.3] BS_RL6    ||
#define OMNI_C_STD_BS_CNT_118 ((uint32_t)118U)                                                                       // | || [O.3] BS_C118   ||
#define OMNI_C_STD_BS_CNT_124 ((uint32_t)124U)                                                                       // | || [O.3] BS_C124   ||
#define OMNI_C_STD_BS_OOB_ST ((uint32_t)125U)                                                                        // | || [O.3] BS_O125   ||
#define OMNI_C_STD_HEX8_VAL ((uint8_t)0x5AU)                                                                         // | || [O.3] H8_5A     ||
#define OMNI_C_STD_HEX16_VAL ((uint16_t)0xBEEFU)                                                                     // | || [O.3] H16_BF    ||
#define OMNI_C_STD_HXBY_N ((size_t)3U)                                                                               // | || [O.3] HXB_3     ||
#define OMNI_C_STD_HXBY_B0 ((uint8_t)0x01U)                                                                          // | || [O.3] HXB_01    ||
#define OMNI_C_STD_HXBY_B1 ((uint8_t)0xABU)                                                                          // | || [O.3] HXB_AB    ||
#define OMNI_C_STD_HXBY_B2 ((uint8_t)0xF0U)                                                                          // | || [O.3] HXB_F0    ||
#define OMNI_C_STD_HX_OUT_LEN ((size_t)12U)                                                                          // | || [O.3] HXO_12    ||
#define OMNI_C_STD_HX_OUT_STR "5abeef01abf0"                                                                         // | || [O.3] HXO_STR   ||
#define OMNI_C_STD_FMT_REM47 ((size_t)47U)                                                                           // | || [O.3] REM_47    ||
#define OMNI_C_STD_FMT_REM35 ((size_t)35U)                                                                           // | || [O.3] REM_35    ||
#define OMNI_C_STD_V_M99 ((int32_t)-99)                                                                              // | || [O.3] V_M99     ||
#define OMNI_C_STD_V_200 ((int32_t)200)                                                                              // | || [O.3] V_200     ||
#define OMNI_C_STD_EIGHT_U ((size_t)8U)                                                                              // | || [O.3] EIGHT_U   ||
#define OMNI_C_STD_TAG_A ((uint8_t)0xA1U)                                                                            // | || [O.3] TAG_A     ||
#define OMNI_C_STD_TAG_B ((uint8_t)0xB2U)                                                                            // | || [O.3] TAG_B     ||
#define OMNI_C_STD_TAG_C ((uint8_t)0xC3U)                                                                            // | || [O.3] TAG_C     ||
#define OMNI_C_STD_TAG_D ((uint8_t)0xD4U)                                                                            // | || [O.3] TAG_D     ||
#define OMNI_C_STD_RBY_TAG0 ((uint8_t)0x11U)                                                                         // | || [O.3] RBY_11    ||
#define OMNI_C_STD_RBY_TAG1 ((uint8_t)0x22U)                                                                         // | || [O.3] RBY_22    ||
#define OMNI_C_STD_RBY_TAG2 ((uint8_t)0x33U)                                                                         // | || [O.3] RBY_33    ||
#define OMNI_C_STD_RBY_TAG3 ((uint8_t)0x44U)                                                                         // | || [O.3] RBY_44    ||
#define OMNI_C_STD_RBY_TAG4 ((uint8_t)0x55U)                                                                         // | || [O.3] RBY_55    ||
#define OMNI_C_STD_SUB_CAP ((size_t)OMNI_ARENA_MAX_BYTES_MIN_ABS)                                                    // | || [O.3] SUB_CAP   ||
#define OMNI_C_STD_REEL_SCP_A ((uint64_t)0x05ULL)                                                                    // | || [O.3] RL_SCPA   ||
#define OMNI_C_STD_REEL_SCP_C ((uint64_t)0x04ULL)                                                                    // | || [O.3] RL_SCPC   ||
#define OMNI_C_STD_PAD_U32_VAL ((uint32_t)118U)                                                                      // | || [O.3] PAD_118   ||
#define OMNI_C_STD_PAD_U32_W5 ((size_t)5U)                                                                           // | || [O.3] PAD_W5    ||
#define OMNI_C_STD_PAD_U32_STR "00118"                                                                               // | || [O.3] PAD_S5    ||
#define OMNI_C_STD_PAD_OUT_LEN ((size_t)17U)                                                                         // | || [O.3] PAD_L17   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Standalone Driver Quad-State T4 Verdict Ontology | Z=0 ONTOLOGY ]--------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Declares omnicode_c_std_verdict (+1/0/-1/-2) mirrored to Track 0 T4 execution rails.                | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Feeds Block 4 A.3 c_std_triad_gate() cleanly without magic integer status codes.                    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Defines 4 exact T4 states matching -SI PROCEED/AWAIT/ROLLBACK/HALT.                                 | || [O.4] DOC_HOW   ||
/** @brief Quad-state T4 verdict enum for the standalone Floor 2F C/C++ verification driver. */                      // | || [O.4] DOC_VRD   ||
enum omnicode_c_std_verdict {                                                                                        // | || [O.4] ENM_VRD   ||
  OMNI_CSTD_PROCEED = 1,   /**< +1:PROCEED: all 6 staged passes & 4 Floor 2F suites clear. */                        // | || [+1] PROCEED    ||
  OMNI_CSTD_AWAIT = 0,     /**< 0:AWAIT: calm hold on partial stage or fallback inquiry. */                          // | || [0] AWAIT       ||
  OMNI_CSTD_ROLLBACK = -1, /**< -1:ROLLBACK: golden vector, canary or rejection mismatch. */                         // | || [-1] ROLLBACK   ||
  OMNI_CSTD_HALT = -2      /**< NULL:HALT (-2): seal breach, static pin or tripwire failure. */                      // | || [NULL] HALT     ||
};                                                                                                                   // | || [O.4] END_VRD   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & Projection (Data == Code == Docs) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Steps through Floor 2F piece by piece, then runs real memory, queue, bitset, sort,     : || [O.5] HUMAN     ||
// ||   :   random-number, and safe-formatting tests to prove every edge case holds with zero heap allocations.         : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: External SOUND witness verifying 6 staged passes (0x00..0x07), all 4    : || [O.5] ENGINE    ||
// ||   :   Flight Cards + Null-Sink Dominance, 128B STD5 spec table, and every Floor 2F golden + adversarial branch.   : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_probe | wx_safe=false | zero_deps=false | zero_heap=true | freestanding=false         : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=false | asm_safe=false | width_ceiling=143 | record_bytes=144       : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Six staged Floor 2F passes settled; yielding cleanly into Block 3 verification suites B.1..B.4.               : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Four Floor 2F Verification Suites         | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Hub & 128B STD5 | [B.2] Arena/Slab | [B.3] Ring/Bitset | [B.4] Algo/Fmt | [B.5]     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Four-Suite Probe Map (class=c_probe | B.0 -> B.1..B.4 -> B.5) | Z=0 MAP ]-------------+ || [B.0] ORG CHART ||
// || | - [class]  c_probe : Hosted C99..C++23 standalone Floor 2F driver (0 heap, 0 float, 0 bedrock.h imports).       | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Staged DAG & Hub  : 6-pass 0x00..0x07, Hub Card + Null-Sink Dominance & 128B STD5 table.     | || [B.0] ITEM_1    ||
// || | - [B.2] [Square]   Leaf 0 Arena/Slab : Align 1/8/64, rewind, scrub reset, stale mark & slab double-free guard.  | || [B.0] ITEM_2    ||
// || | - [B.3] <Triangle> Leaf 1 Ring/Bitset: Wrap 0xFFFFFFFE SPSC, SeqLatch odd skew, doorbell & 2-word bitset scans. | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Leaf 2 Algo/Fmt   : Heapsort, insertion, bsearch, SplitMix64 golden seeds & atomic fmt_buf.  | || [B.0] ITEM_4    ||
// || | - [B.5] {Circle}   Dual WHY & Gate   : Plain human + systems summary + @body_contract yielding to Block 4.      | || [B.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Staged 6-Pass DAG, Hub Flight Card, Null-Sink Dominance & 128B STD5 | Z=0 HUB_SUITE ]---------+ || [B.1] HUB_SUITE ||
// || | DOC: WHAT - Verifies 6 staged passes (0x00..0x07), Hub Flight Card, Null-Sink Dominance & 128B STD5 hydration.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Confirms re-entrant staging latches SEALED 0->1 cleanly and rejects tampered STD5 spec tables.      | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Checks O.1 enums, invokes Hub execute/card/table APIs & verifies zero mutation on faulted sinks.    | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Staged Re-Entry, Hub Policy, Null-Sink Dominance & 128B STD5 Spec Table Checks ]------------------- | || [B.1.1] HUB_FN  ||
/** @brief Suite 1: verify 6 staged passes, Hub Flight Card, Null-Sink Dominance & 128B STD5. */                     // | || [B.1.1] DOC_S1  ||
OMNI_NODISCARD static inline bool c_std_test_staged_and_hub_(void) OMNI_NOEXCEPT {                                   // | || [B.1.1] FN_S1   ||
  const omnicode_std_cfg_t nom_cfg = omni_std_fallback_cfg();                                                        // | || [B.1.1] NOM_CF  ||
  omnicode_std_cfg_t void_cfg = omni_std_fallback_cfg();                                                             // | || [B.1.1] VD_CF   ||
  omnicode_std_cfg_t out_cfg;                                                                                        // | || [B.1.1] OUT_CF  ||
  omnicode_std_hub_source_t out_src = OMNI_STD_SRC_FALLBACK;                                                         // | || [B.1.1] OUT_SR  ||
  omnicode_std_flight_card_t card;                                                                                   // | || [B.1.1] CARD    ||
  omnicode_std_spec_table_t tbl;                                                                                     // | || [B.1.1] TBL     ||
  bool stg_ok = false;                                                                                               // | || [B.1.1] STG_OK  ||
  bool hub_ok = false;                                                                                               // | || [B.1.1] HUB_OK  ||
  bool tbl_ok = false;                                                                                               // | || [B.1.1] TBL_OK  ||
  omni_zero_bytes(&out_cfg, sizeof(out_cfg));                                                                        // | || [B.1.1] Z_OCF   ||
  omni_zero_bytes(&card, sizeof(card));                                                                              // | || [B.1.1] Z_CRD   ||
  omni_zero_bytes(&tbl, sizeof(tbl));                                                                                // | || [B.1.1] Z_TBL   ||
  void_cfg.interface_rev = (uint16_t)OMNI_STD_VOID_REV;                                                              // | || [B.1.1] SET_VD  ||
  stg_ok = ((unsigned)OMNI_CSTD_S0_MASK == OMNI_STD_MASK_NONE)                                                       // | || [B.1.1] S0_M    ||
      && ((unsigned)OMNI_CSTD_S0_TIP == OMNI_STD_MASK_NONE)                                                          // | || [B.1.1] S0_T    ||
      && ((unsigned)OMNI_CSTD_S0_SEALED == OMNI_C_STD_ZERO_U)                                                        // | || [B.1.1] S0_S    ||
      && ((unsigned)OMNI_CSTD_S1_MASK == OMNI_STD_MASK_ARENA)                                                        // | || [B.1.1] S1_M    ||
      && ((unsigned)OMNI_CSTD_S1_TIP == OMNI_STD_BIT_ARENA)                                                          // | || [B.1.1] S1_T    ||
      && ((unsigned)OMNI_CSTD_S1_SEALED == OMNI_C_STD_ZERO_U)                                                        // | || [B.1.1] S1_S    ||
      && ((unsigned)OMNI_CSTD_S2_MASK == OMNI_STD_MASK_RING_BITSET)                                                  // | || [B.1.1] S2_M    ||
      && ((unsigned)OMNI_CSTD_S2_TIP == OMNI_STD_BIT_RING_BITSET)                                                    // | || [B.1.1] S2_T    ||
      && ((unsigned)OMNI_CSTD_S2_SEALED == OMNI_C_STD_ZERO_U)                                                        // | || [B.1.1] S2_S    ||
      && ((unsigned)OMNI_CSTD_S3_MASK == OMNI_STD_MASK_ALL)                                                          // | || [B.1.1] S3_M    ||
      && ((unsigned)OMNI_CSTD_S3_TIP == OMNI_STD_BIT_ALGO_FMT)                                                       // | || [B.1.1] S3_T    ||
      && ((unsigned)OMNI_CSTD_S3_SEALED == OMNI_C_STD_ONE_U)                                                         // | || [B.1.1] S3_S    ||
      && ((unsigned)OMNI_CSTD_S4_MASK == OMNI_STD_MASK_ALL)                                                          // | || [B.1.1] S4_M    ||
      && ((unsigned)OMNI_CSTD_S4_TIP == OMNI_STD_BIT_ALGO_FMT)                                                       // | || [B.1.1] S4_T    ||
      && ((unsigned)OMNI_CSTD_S4_SEALED == OMNI_C_STD_ONE_U)                                                         // | || [B.1.1] S4_S    ||
      && ((unsigned)OMNI_CSTD_S5_MASK == OMNI_STD_MASK_ALL)                                                          // | || [B.1.1] S5_M    ||
      && ((unsigned)OMNI_CSTD_S5_TIP == OMNI_STD_BIT_ALGO_FMT)                                                       // | || [B.1.1] S5_T    ||
      && ((unsigned)OMNI_CSTD_S5_SEALED == OMNI_C_STD_ONE_U);                                                        // | || [B.1.1] S5_S    ||
  hub_ok = omni_std_all_stages_ready() && omni_std_self_audit() && omni_std_is_ready()                               // | || [B.1.1] H_RDY   ||
      && (omni_std_active_leaf_count() == (uint8_t)OMNI_STD_LEAF_COUNT)                                              // | || [B.1.1] H_LCNT  ||
      && (omni_std_mask_leaf_count(OMNI_STD_MASK_RING_BITSET) == (uint8_t)OMNI_C_STD_TWO_U)                          // | || [B.1.1] H_MCNT  ||
      && (omni_std_execute(&nom_cfg, &out_cfg, &out_src, &card) >= OMNI_STD_HUB_AWAIT)                               // | || [B.1.1] H_EX1   ||
      && (card.commit_ok == (uint8_t)OMNI_C_STD_ONE_U)                                                               // | || [B.1.1] H_CMT   ||
      && (card.baton_mask == (uint8_t)OMNI_STD_MASK_ALL)                                                             // | || [B.1.1] H_BTN   ||
      && (out_src == OMNI_STD_SRC_DATA)                                                                              // | || [B.1.1] H_SRC   ||
      && (omni_std_execute(&void_cfg, (omnicode_std_cfg_t *)OMNI_NULL, &out_src, &card)                              // | || [B.1.1] H_NS1   ||
          == OMNI_STD_HUB_HALT)                                                                                      // | || [B.1.1] H_NS1B  ||
      && (card.commit_ok == (uint8_t)OMNI_C_STD_ZERO_U)                                                              // | || [B.1.1] H_NS1C  ||
      && (omni_std_execute(&nom_cfg, (omnicode_std_cfg_t *)OMNI_NULL, &out_src, &card)                               // | || [B.1.1] H_NS2   ||
          == OMNI_STD_HUB_ROLLBACK);                                                                                 // | || [B.1.1] H_NS2B  ||
  tbl_ok = (omni_std_table_fallback(&tbl) == OMNI_STD_HUB_PROCEED)                                                   // | || [B.1.1] T_FB    ||
      && (tbl.table_magic == (uint32_t)OMNI_STD_SPEC_TABLE_MAGIC)                                                    // | || [B.1.1] T_MAG   ||
      && (omni_std_table_validate(&tbl) == OMNI_STD_HUB_PROCEED);                                                    // | || [B.1.1] T_VAL   ||
  tbl.table_magic = OMNI_C_STD_BAD_MAGIC;                                                                            // | || [B.1.1] T_TMP1  ||
  tbl_ok = tbl_ok && (omni_std_table_validate(&tbl) == OMNI_STD_HUB_ROLLBACK);                                       // | || [B.1.1] T_RBK   ||
  tbl.table_magic = (uint32_t)OMNI_STD_SPEC_TABLE_MAGIC;                                                             // | || [B.1.1] T_RST   ||
  tbl.interface_rev = (uint16_t)OMNI_STD_VOID_REV;                                                                   // | || [B.1.1] T_TMP2  ||
  tbl_ok = tbl_ok && (omni_std_table_validate(&tbl) == OMNI_STD_HUB_HALT)                                            // | || [B.1.1] T_HLT   ||
      && ((uint32_t)OMNI_ARENA_MAX_BYTES_DEFAULT_ABS == OMNI_C_STD_EXP_ARN_64M)                                      // | || [B.1.1] C_A64M  ||
      && ((uint16_t)OMNI_ARENA_SLOTS_DEFAULT_ABS == OMNI_C_STD_EXP_SLB_8K)                                           // | || [B.1.1] C_S8K   ||
      && ((uint16_t)OMNI_SEQLATCH_RETRIES_DEFAULT_ABS == OMNI_C_STD_EXP_SQL_DEF)                                     // | || [B.1.1] C_QD    ||
      && ((uint16_t)OMNI_SEQLATCH_RETRIES_MAX_ABS == OMNI_C_STD_EXP_SQL_MAX)                                         // | || [B.1.1] C_QM    ||
      && ((uint16_t)OMNI_BITSET_WORDS_DEFAULT_ABS == OMNI_C_STD_EXP_BS_DEF)                                          // | || [B.1.1] C_BD    ||
      && ((uint16_t)OMNI_BITSET_WORDS_MAX_ABS == OMNI_C_STD_EXP_BS_MAX)                                              // | || [B.1.1] C_BM    ||
      && ((uint16_t)OMNI_ALGO_SORT_ELEMS_DEFAULT_ABS == OMNI_C_STD_EXP_SRT_DEF)                                      // | || [B.1.1] C_SD    ||
      && ((uint16_t)OMNI_ALGO_SORT_ELEMS_MAX_ABS == OMNI_C_STD_EXP_SRT_MAX)                                          // | || [B.1.1] C_SM    ||
      && ((uint16_t)OMNI_FMT_BUF_BYTES_DEFAULT_ABS == OMNI_C_STD_EXP_FMT_DEF)                                        // | || [B.1.1] C_FD    ||
      && ((uint16_t)OMNI_FMT_BUF_BYTES_MAX_ABS == OMNI_C_STD_EXP_FMT_MAX);                                           // | || [B.1.1] C_FM    ||
  return stg_ok && hub_ok && tbl_ok;                                                                               // ==| || [B.1.1] S1_RET  ||
}                                                                                                                    // | || [B.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: [Square] Leaf 0 Bump Arena, Rewind Marks & Guarded Slab Pool Suite | Z=0 ARENA_SUITE ]-----------------+ || [B.2] ARENA     ||
// || | DOC: WHAT - Verifies arena alignment 1/8/64, rewind, scrub reset, stale mark & slab double-free/OOB traps.      | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees zero-heap allocators catch every misuse cleanly without corrupting backing buffers.      | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Exercises caller-owned stack arrays across bump, mark, reset & full 4-slot slab lifecycle.          | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Leaf 0 Arena Alignment, Scrub Reset, Stale Mark & Slab Pool Double-Free Checks ]------------------- | || [B.2.1] ARN_FN  ||
/** @brief Suite 2: verify Leaf 0 arena.h bump align, rewind, scrub reset & guarded slab pool. */                    // | || [B.2.1] DOC_S2  ||
OMNI_NODISCARD static inline bool c_std_test_leaf0_arena_(void) OMNI_NOEXCEPT {                                      // | || [B.2.1] FN_S2   ||
  uint8_t buf[OMNI_ARENA_VEC_CAP_BYTES];                                                                             // | || [B.2.1] BUF     ||
  uint8_t slab_mem[OMNI_ARENA_VEC_SLAB_BYTES];                                                                       // | || [B.2.1] SMEM    ||
  uint16_t links[OMNI_ARENA_VEC_SLAB_SLOTS];                                                                         // | || [B.2.1] LINKS   ||
  uint64_t used_bits[OMNI_C_STD_SLAB_WORDS];                                                                         // | || [B.2.1] UBITS   ||
  omnicode_arena_t arn;                                                                                              // | || [B.2.1] ARN     ||
  omnicode_arena_t sub_arn;                                                                                          // | || [B.2.1] SUB_ARN ||
  omnicode_arena_mark_t mk;                                                                                          // | || [B.2.1] MK      ||
  omnicode_arena_mark_t flr_mk;                                                                                      // | || [B.2.1] FLR_MK  ||
  omnicode_slab_pool_t slb;                                                                                          // | || [B.2.1] SLB     ||
  omnicode_idx_dnode_t dl_nodes[OMNI_ARENA_VEC_SLAB_SLOTS];                                                          // | || [B.2.1] DL_NDS  ||
  omnicode_idx_dlist_t lvl_reel;                                                                                     // | || [B.2.1] LVL_RL  ||
  omnicode_idx_dlist_t snk_reel;                                                                                     // | || [B.2.1] SNK_RL  ||
  void *sub_p = OMNI_NULL;                                                                                           // | || [B.2.1] SUB_P   ||
  size_t sub_rem = 0U;                                                                                               // | || [B.2.1] SUB_REM ||
  uint16_t rl_pop = 0U;                                                                                              // | || [B.2.1] RL_POP  ||
  bool rl_lnk = false;                                                                                               // | || [B.2.1] RL_LNK  ||
  omnicode_arena_cfg_t nom = omni_arena_fallback_cfg();                                                              // | || [B.2.1] NOM     ||
  omnicode_arena_cfg_t bad = omni_arena_fallback_cfg();                                                              // | || [B.2.1] BAD     ||
  omnicode_arena_cfg_t out_c;                                                                                        // | || [B.2.1] OUTC    ||
  omnicode_arena_source_t out_s = OMNI_ARENA_SRC_FALLBACK;                                                           // | || [B.2.1] OUTS    ||
  omnicode_arena_flight_card_t card;                                                                                 // | || [B.2.1] CARD    ||
  void *p1 = OMNI_NULL;                                                                                              // | || [B.2.1] P1      ||
  void *p2 = OMNI_NULL;                                                                                              // | || [B.2.1] P2      ||
  void *p3 = OMNI_NULL;                                                                                              // | || [B.2.1] P3      ||
  void *s_ptrs[OMNI_ARENA_VEC_SLAB_SLOTS];                                                                           // | || [B.2.1] SPTRS   ||
  void *s_extra = OMNI_NULL;                                                                                         // | || [B.2.1] SEXTRA  ||
  void *p_arr = OMNI_NULL;                                                                                           // | || [B.2.1] PARR    ||
  void *s_lu = OMNI_NULL;                                                                                            // | || [B.2.1] SLU     ||
  uint16_t s_idx = 0U;                                                                                               // | || [B.2.1] SIDX    ||
  size_t rem = 0U;                                                                                                   // | || [B.2.1] REM     ||
  size_t used_b = 0U;                                                                                                // | || [B.2.1] USEDB   ||
  bool s_used = false;                                                                                               // | || [B.2.1] SUSED   ||
  bool sp_ok = false;                                                                                                // | || [B.2.1] SPOK    ||
  bool ok = false;                                                                                                   // | || [B.2.1] OK      ||
  omni_zero_bytes(buf, sizeof(buf));                                                                                 // | || [B.2.1] Z_BUF   ||
  omni_zero_bytes(slab_mem, sizeof(slab_mem));                                                                       // | || [B.2.1] Z_SM    ||
  omni_zero_bytes(links, sizeof(links));                                                                             // | || [B.2.1] Z_LN    ||
  omni_zero_bytes(used_bits, sizeof(used_bits));                                                                     // | || [B.2.1] Z_UB    ||
  omni_zero_bytes(&arn, sizeof(arn));                                                                                // | || [B.2.1] Z_ARN   ||
  omni_zero_bytes(&sub_arn, sizeof(sub_arn));                                                                        // | || [B.2.1] Z_SUB   ||
  omni_zero_bytes(&mk, sizeof(mk));                                                                                  // | || [B.2.1] Z_MK    ||
  omni_zero_bytes(&flr_mk, sizeof(flr_mk));                                                                          // | || [B.2.1] Z_FLR   ||
  omni_zero_bytes(&slb, sizeof(slb));                                                                                // | || [B.2.1] Z_SLB   ||
  omni_zero_bytes(dl_nodes, sizeof(dl_nodes));                                                                       // | || [B.2.1] Z_DLN   ||
  omni_zero_bytes(&lvl_reel, sizeof(lvl_reel));                                                                      // | || [B.2.1] Z_LVL   ||
  omni_zero_bytes(&snk_reel, sizeof(snk_reel));                                                                      // | || [B.2.1] Z_SNK   ||
  omni_zero_bytes(&out_c, sizeof(out_c));                                                                            // | || [B.2.1] Z_OC    ||
  omni_zero_bytes(&card, sizeof(card));                                                                              // | || [B.2.1] Z_CD    ||
  omni_zero_bytes(s_ptrs, sizeof(s_ptrs));                                                                           // | || [B.2.1] Z_SP    ||
  bad.mode_mask = OMNI_ARENA_POISON_NO_LOCK;                                                                         // | || [B.2.1] BAD_NL  ||
  ok = omni_arena_is_ready()                                                                                         // | || [B.2.1] A_RDY   ||
      && (omni_arena_execute(&nom, &out_c, &out_s, &card) >= OMNI_ARENA_AWAIT)                                       // | || [B.2.1] A_EX1   ||
      && (card.commit_ok == (uint8_t)OMNI_C_STD_ONE_U)                                                               // | || [B.2.1] A_CMT   ||
      && (omni_arena_execute(&bad, (omnicode_arena_cfg_t *)OMNI_NULL, &out_s, &card)                                 // | || [B.2.1] A_NS1   ||
          == OMNI_ARENA_HALT)                                                                                        // | || [B.2.1] A_NS1B  ||
      && (omni_arena_init(&arn, buf, sizeof(buf)) == OMNI_ARENA_PROCEED)                                             // | || [B.2.1] A_INI   ||
      && (omni_arena_alloc(&arn, OMNI_C_STD_ONE_U, OMNI_C_STD_ONE_U, &p1) == OMNI_ARENA_PROCEED)                     // | || [B.2.1] A_AL1   ||
      && ((size_t)((uint8_t *)p1 - buf) == OMNI_C_STD_ZERO_U)                                                        // | || [B.2.1] A_OF1   ||
      && (omni_arena_checkpoint(&arn, &mk) == OMNI_ARENA_PROCEED)                                                    // | || [B.2.1] A_CP    ||
      && (omni_arena_alloc(&arn, OMNI_C_STD_FOUR_U, OMNI_ARENA_VEC_ALIGN_8, &p2)                                     // | || [B.2.1] A_AL8   ||
          == OMNI_ARENA_PROCEED)                                                                                     // | || [B.2.1] A_AL8B  ||
      && ((size_t)((uint8_t *)p2 - buf) == OMNI_ARENA_VEC_ALIGN_8)                                                   // | || [B.2.1] A_OF8   ||
      && (omni_arena_checkpoint(&arn, &flr_mk) == OMNI_ARENA_PROCEED)                                                // | || [B.2.1] A_FLR   ||
      && (omni_arena_contains_span(&arn, p2, OMNI_C_STD_FOUR_U, &sp_ok) == OMNI_ARENA_PROCEED)                       // | || [B.2.1] A_CS1   ||
      && sp_ok                                                                                                       // | || [B.2.1] A_CS1B  ||
      && (omni_arena_contains_span(&arn, (const void *)(buf + OMNI_ARENA_VEC_ALIGN_64),                              // | || [B.2.1] A_CS2A  ||
                                   OMNI_C_STD_ONE_U, &sp_ok) == OMNI_ARENA_PROCEED) && !sp_ok                        // | || [B.2.1] A_CS2B  ||
      && (omni_arena_contains_span((const omnicode_arena_t *)OMNI_NULL, p2, OMNI_C_STD_ONE_U,                        // | || [B.2.1] A_CS3A  ||
                                   &sp_ok) == OMNI_ARENA_HALT)                                                       // | || [B.2.1] A_CS3B  ||
      && (omni_arena_alloc(&arn, OMNI_ARENA_VEC_SLAB_STRIDE, OMNI_ARENA_VEC_ALIGN_64, &p3)                           // | || [B.2.1] A_A64   ||
          == OMNI_ARENA_PROCEED)                                                                                     // | || [B.2.1] A_A64B  ||
      && ((size_t)((uint8_t *)p3 - buf) == OMNI_ARENA_VEC_ALIGN_64)                                                  // | || [B.2.1] A_O64   ||
      && (omni_arena_rewind_floor(&arn, &mk, &flr_mk) == OMNI_ARENA_ROLLBACK)                                        // | || [B.2.1] A_RF1   ||
      && (omni_arena_rewind_floor(&arn, &flr_mk, &flr_mk) == OMNI_ARENA_PROCEED)                                     // | || [B.2.1] A_RF2   ||
      && (arn.offset == (size_t)flr_mk.offset)                                                                       // | || [B.2.1] A_RF3   ||
      && (omni_arena_rewind_floor((omnicode_arena_t *)OMNI_NULL, &flr_mk, &flr_mk)                                   // | || [B.2.1] A_RF4A  ||
          == OMNI_ARENA_HALT)                                                                                        // | || [B.2.1] A_RF4B  ||
      && (omni_arena_alloc(&arn, OMNI_C_STD_ONE_U, OMNI_ARENA_VEC_BAD_ALIGN, &p3)                                    // | || [B.2.1] A_BA3   ||
          == OMNI_ARENA_ROLLBACK)                                                                                    // | || [B.2.1] A_BA3B  ||
      && (omni_arena_alloc(&arn, OMNI_ARENA_VEC_CAP_BYTES, OMNI_C_STD_ONE_U, &p3)                                    // | || [B.2.1] A_OOM   ||
          == OMNI_ARENA_ROLLBACK);                                                                                   // | || [B.2.1] A_OOMB  ||
  if (p1 != OMNI_NULL) { *(uint8_t *)p1 = OMNI_C_STD_SCRUB_TAG; }                                                    // | || [B.2.1] A_TAG   ||
  ok = ok && (omni_arena_rewind(&arn, &mk) == OMNI_ARENA_PROCEED)                                                    // | || [B.2.1] A_RWD   ||
      && (arn.offset == OMNI_C_STD_ONE_U)                                                                            // | || [B.2.1] A_ROF   ||
      && (omni_arena_reset(&arn, true) == OMNI_ARENA_PROCEED)                                                        // | || [B.2.1] A_RST   ||
      && (buf[OMNI_C_STD_ZERO_U] == (uint8_t)OMNI_C_STD_ZERO_U)                                                      // | || [B.2.1] A_SCR   ||
      && (omni_arena_rewind(&arn, &mk) == OMNI_ARENA_ROLLBACK)                                                       // | || [B.2.1] A_STL   ||
      && (omni_arena_remaining(&arn, &rem) == OMNI_ARENA_PROCEED)                                                    // | || [B.2.1] A_RM1   ||
      && (rem == OMNI_ARENA_VEC_CAP_BYTES)                                                                           // | || [B.2.1] A_RM2   ||
      && (omni_arena_used(&arn, &used_b) == OMNI_ARENA_PROCEED) && (used_b == OMNI_C_STD_ZERO_U)                     // | || [B.2.1] A_US0   ||
      && (omni_arena_used((const omnicode_arena_t *)OMNI_NULL, &used_b) == OMNI_ARENA_HALT)                          // | || [B.2.1] A_USN   ||
      && (omni_arena_alloc_array_zero(&arn, OMNI_C_STD_ARR_CNT, OMNI_C_STD_ARR_ESZ,                                  // | || [B.2.1] A_AAZ1  ||
                                      OMNI_ARENA_VEC_ALIGN_8, &p_arr) == OMNI_ARENA_PROCEED)                         // | || [B.2.1] A_AAZ2  ||
      && omni_ct_is_zero(p_arr, OMNI_C_STD_ARR_TOT)                                                                  // | || [B.2.1] A_AAZ3  ||
      && (omni_arena_used(&arn, &used_b) == OMNI_ARENA_PROCEED) && (used_b == OMNI_C_STD_ARR_TOT)                    // | || [B.2.1] A_US1   ||
      && (omni_arena_alloc_array(&arn, OMNI_C_STD_ARR_CNT, OMNI_C_STD_ARR_ESZ,                                       // | || [B.2.1] A_AA1   ||
                                 OMNI_ARENA_VEC_ALIGN_8, &p_arr) == OMNI_ARENA_PROCEED)                              // | || [B.2.1] A_AA2   ||
      && (omni_arena_used(&arn, &used_b) == OMNI_ARENA_PROCEED) && (used_b == OMNI_C_STD_ARR_TOT2)                   // | || [B.2.1] A_US2   ||
      && (omni_arena_alloc_array(&arn, ~(size_t)0U, OMNI_C_STD_ARR_ESZ,                                              // | || [B.2.1] A_AOV1  ||
                                 OMNI_ARENA_VEC_ALIGN_8, &p_arr) == OMNI_ARENA_ROLLBACK)                             // | || [B.2.1] A_AOV2  ||
      && (omni_arena_alloc_array((omnicode_arena_t *)OMNI_NULL, OMNI_C_STD_ARR_CNT,                                  // | || [B.2.1] A_ANL1  ||
                                 OMNI_C_STD_ARR_ESZ, OMNI_ARENA_VEC_ALIGN_8, &p_arr)                                 // | || [B.2.1] A_ANL2  ||
          == OMNI_ARENA_HALT);                                                                                       // | || [B.2.1] A_ANL3  ||
  ok = ok && (omni_slab_pool_init(&slb, slab_mem, sizeof(slab_mem), OMNI_ARENA_VEC_SLAB_STRIDE,                      // | || [B.2.1] S_INI1  ||
                                  OMNI_ARENA_VEC_SLAB_SLOTS, links, used_bits,                                       // | || [B.2.1] S_INI2  ||
                                  OMNI_C_STD_SLAB_WORDS) == OMNI_ARENA_PROCEED)                                      // | || [B.2.1] S_INI3  ||
      && (omni_slab_pool_alloc(&slb, &s_ptrs[OMNI_C_STD_ZERO_U], &s_idx) == OMNI_ARENA_PROCEED)                      // | || [B.2.1] S_A0A   ||
      && (s_idx == (uint16_t)OMNI_C_STD_ZERO_U)                                                                      // | || [B.2.1] S_A0B   ||
      && (omni_slab_pool_alloc(&slb, &s_ptrs[OMNI_C_STD_ONE_U], &s_idx) == OMNI_ARENA_PROCEED)                       // | || [B.2.1] S_A1A   ||
      && (s_idx == (uint16_t)OMNI_C_STD_ONE_U)                                                                       // | || [B.2.1] S_A1B   ||
      && (omni_slab_pool_alloc(&slb, &s_ptrs[OMNI_C_STD_TWO_U], &s_idx) == OMNI_ARENA_PROCEED)                       // | || [B.2.1] S_A2A   ||
      && (s_idx == (uint16_t)OMNI_C_STD_TWO_U)                                                                       // | || [B.2.1] S_A2B   ||
      && (omni_slab_pool_alloc(&slb, &s_ptrs[OMNI_C_STD_THREE_U], &s_idx) == OMNI_ARENA_PROCEED)                     // | || [B.2.1] S_A3A   ||
      && (s_idx == (uint16_t)OMNI_C_STD_THREE_U)                                                                     // | || [B.2.1] S_A3B   ||
      && (omni_slab_pool_alloc(&slb, &s_extra, &s_idx) == OMNI_ARENA_ROLLBACK)                                       // | || [B.2.1] S_FUL   ||
      && (omni_slab_pool_is_used(&slb, (uint16_t)OMNI_C_STD_ZERO_U, &s_used)                                         // | || [B.2.1] S_IU0A  ||
          == OMNI_ARENA_PROCEED) && s_used                                                                           // | || [B.2.1] S_IU0B  ||
      && (omni_slab_pool_get_ptr(&slb, (uint16_t)OMNI_C_STD_ZERO_U, &s_lu) == OMNI_ARENA_PROCEED)                    // | || [B.2.1] S_GP0A  ||
      && (s_lu == s_ptrs[OMNI_C_STD_ZERO_U])                                                                         // | || [B.2.1] S_GP0B  ||
      && (omni_slab_pool_free(&slb, s_ptrs[OMNI_C_STD_ONE_U]) == OMNI_ARENA_PROCEED)                                 // | || [B.2.1] S_FR1   ||
      && (omni_slab_pool_is_used(&slb, (uint16_t)OMNI_C_STD_ONE_U, &s_used)                                          // | || [B.2.1] S_IU1A  ||
          == OMNI_ARENA_PROCEED) && !s_used                                                                          // | || [B.2.1] S_IU1B  ||
      && (omni_slab_pool_get_ptr(&slb, (uint16_t)OMNI_C_STD_ONE_U, &s_lu) == OMNI_ARENA_ROLLBACK)                    // | || [B.2.1] S_GP1   ||
      && (omni_slab_pool_is_used(&slb, OMNI_ARENA_VEC_SLAB_SLOTS, &s_used) == OMNI_ARENA_ROLLBACK)                   // | || [B.2.1] S_IUOB  ||
      && (omni_slab_pool_get_ptr(&slb, OMNI_ARENA_VEC_SLAB_SLOTS, &s_lu) == OMNI_ARENA_ROLLBACK)                     // | || [B.2.1] S_GPOB  ||
      && (omni_slab_pool_is_used((const omnicode_slab_pool_t *)OMNI_NULL, 0U, &s_used)                               // | || [B.2.1] S_IUN1  ||
          == OMNI_ARENA_HALT)                                                                                        // | || [B.2.1] S_IUN2  ||
      && (omni_slab_pool_get_ptr((const omnicode_slab_pool_t *)OMNI_NULL, 0U, &s_lu)                                 // | || [B.2.1] S_GPN1  ||
          == OMNI_ARENA_HALT)                                                                                        // | || [B.2.1] S_GPN2  ||
      && (omni_slab_pool_free(&slb, s_ptrs[OMNI_C_STD_ONE_U]) == OMNI_ARENA_ROLLBACK)                                // | || [B.2.1] S_DFR   ||
      && (omni_slab_pool_free(&slb, (void *)(slab_mem + OMNI_C_STD_ONE_U)) == OMNI_ARENA_ROLLBACK)                   // | || [B.2.1] S_MAL   ||
      && (omni_slab_pool_alloc(&slb, &s_extra, &s_idx) == OMNI_ARENA_PROCEED)                                        // | || [B.2.1] S_REAA  ||
      && (s_idx == (uint16_t)OMNI_C_STD_ONE_U)                                                                       // | || [B.2.1] S_REAB  ||
      && (omni_arena_sub_init(&arn, OMNI_C_STD_SUB_CAP, OMNI_ARENA_VEC_ALIGN_8, &sub_arn)                            // | || [B.2.1] RL_SB1  ||
          == OMNI_ARENA_PROCEED)                                                                                     // | || [B.2.1] RL_SB2  ||
      && (omni_arena_alloc_zero(&sub_arn, OMNI_C_STD_ARR_ESZ, OMNI_ARENA_VEC_ALIGN_8, &sub_p)                        // | || [B.2.1] RL_SA1  ||
          == OMNI_ARENA_PROCEED)                                                                                     // | || [B.2.1] RL_SA2  ||
      && (omni_arena_reset(&sub_arn, true) == OMNI_ARENA_PROCEED)                                                    // | || [B.2.1] RL_SR1  ||
      && (omni_arena_remaining(&sub_arn, &sub_rem) == OMNI_ARENA_PROCEED)                                            // | || [B.2.1] RL_SR2  ||
      && (sub_rem == OMNI_C_STD_SUB_CAP)                                                                             // | || [B.2.1] RL_SR3  ||
      && (omni_arena_sub_init((omnicode_arena_t *)OMNI_NULL, OMNI_C_STD_SUB_CAP,                                     // | || [B.2.1] RL_SN1  ||
                              OMNI_ARENA_VEC_ALIGN_8, &sub_arn) == OMNI_ARENA_HALT)                                  // | || [B.2.1] RL_SN2  ||
      && (omni_idx_dnodes_init(dl_nodes, OMNI_ARENA_VEC_SLAB_SLOTS) == OMNI_ARENA_PROCEED)                           // | || [B.2.1] RL_NI   ||
      && (omni_idx_dlist_init(&lvl_reel, OMNI_ARENA_VEC_SLAB_SLOTS) == OMNI_ARENA_PROCEED)                           // | || [B.2.1] RL_LI   ||
      && (omni_idx_dlist_init(&snk_reel, OMNI_ARENA_VEC_SLAB_SLOTS) == OMNI_ARENA_PROCEED)                           // | || [B.2.1] RL_SI   ||
      && (omni_idx_dlist_push_back(&lvl_reel, dl_nodes, (uint16_t)OMNI_C_STD_ZERO_U)                                 // | || [B.2.1] RL_PA1  ||
          == OMNI_ARENA_PROCEED)                                                                                     // | || [B.2.1] RL_PA2  ||
      && (omni_idx_dlist_push_back(&lvl_reel, dl_nodes, (uint16_t)OMNI_C_STD_TWO_U)                                  // | || [B.2.1] RL_PC1  ||
          == OMNI_ARENA_PROCEED)                                                                                     // | || [B.2.1] RL_PC2  ||
      && (omni_idx_dlist_is_linked(dl_nodes, OMNI_ARENA_VEC_SLAB_SLOTS,                                              // | || [B.2.1] RL_LK1  ||
                                   (uint16_t)OMNI_C_STD_ZERO_U, &rl_lnk) == OMNI_ARENA_PROCEED)                      // | || [B.2.1] RL_LK2  ||
      && rl_lnk                                                                                                      // | || [B.2.1] RL_LK3  ||
      && (omni_idx_dlist_push_back(&snk_reel, dl_nodes, (uint16_t)OMNI_C_STD_ZERO_U)                                 // | || [B.2.1] RL_DP1  ||
          == OMNI_ARENA_ROLLBACK)                                                                                    // | || [B.2.1] RL_DP2  ||
      && (omni_idx_dlist_remove(&snk_reel, dl_nodes, (uint16_t)OMNI_C_STD_ZERO_U)                                    // | || [B.2.1] RL_WL1  ||
          == OMNI_ARENA_ROLLBACK)                                                                                    // | || [B.2.1] RL_WL2  ||
      && (omni_idx_dlist_remove(&lvl_reel, dl_nodes, (uint16_t)OMNI_C_STD_ZERO_U)                                    // | || [B.2.1] RL_SK1  ||
          == OMNI_ARENA_PROCEED)                                                                                     // | || [B.2.1] RL_SK2  ||
      && (omni_idx_dlist_push_back(&snk_reel, dl_nodes, (uint16_t)OMNI_C_STD_ZERO_U)                                 // | || [B.2.1] RL_SK3  ||
          == OMNI_ARENA_PROCEED)                                                                                     // | || [B.2.1] RL_SK4  ||
      && (omni_idx_dlist_pop_front(&lvl_reel, dl_nodes, &rl_pop) == OMNI_ARENA_PROCEED)                              // | || [B.2.1] RL_C1   ||
      && (rl_pop == (uint16_t)OMNI_C_STD_TWO_U)                                                                      // | || [B.2.1] RL_C2   ||
      && (omni_slab_pool_free_idx(&slb, rl_pop) == OMNI_ARENA_PROCEED)                                               // | || [B.2.1] RL_CF   ||
      && (omni_slab_pool_free_idx(&slb, rl_pop) == OMNI_ARENA_ROLLBACK)                                              // | || [B.2.1] RL_CDF  ||
      && ((OMNI_C_STD_REEL_SCP_A & OMNI_C_STD_REEL_SCP_C) != 0ULL)                                                   // | || [B.2.1] RL_BM   ||
      && (omni_idx_dlist_remove(&snk_reel, dl_nodes, (uint16_t)OMNI_C_STD_ZERO_U)                                    // | || [B.2.1] RL_PP1  ||
          == OMNI_ARENA_PROCEED)                                                                                     // | || [B.2.1] RL_PP2  ||
      && (omni_idx_dlist_push_front(&lvl_reel, dl_nodes, (uint16_t)OMNI_C_STD_ZERO_U)                                // | || [B.2.1] RL_PP3  ||
          == OMNI_ARENA_PROCEED)                                                                                     // | || [B.2.1] RL_PP4  ||
      && (omni_idx_dlist_pop_front(&lvl_reel, dl_nodes, &rl_pop) == OMNI_ARENA_PROCEED)                              // | || [B.2.1] RL_A1   ||
      && (rl_pop == (uint16_t)OMNI_C_STD_ZERO_U)                                                                     // | || [B.2.1] RL_A2   ||
      && (omni_idx_dlist_pop_front(&lvl_reel, dl_nodes, &rl_pop) == OMNI_ARENA_AWAIT)                                // | || [B.2.1] RL_EMP  ||
      && (omni_idx_dlist_push_back(&lvl_reel, dl_nodes, (uint16_t)OMNI_C_STD_ZERO_U)                                 // | || [B.2.1] RL_BK1  ||
          == OMNI_ARENA_PROCEED)                                                                                     // | || [B.2.1] RL_BK1B ||
      && (omni_idx_dlist_pop_back(&lvl_reel, dl_nodes, &rl_pop) == OMNI_ARENA_PROCEED)                               // | || [B.2.1] RL_BK2  ||
      && (rl_pop == (uint16_t)OMNI_C_STD_ZERO_U)                                                                     // | || [B.2.1] RL_BK3  ||
      && (omni_idx_dlist_pop_back(&lvl_reel, dl_nodes, &rl_pop) == OMNI_ARENA_AWAIT)                                 // | || [B.2.1] RL_BK4  ||
      && (omni_slab_pool_free_idx(&slb, rl_pop) == OMNI_ARENA_PROCEED);                                              // | || [B.2.1] RL_AF   ||
  return ok;                                                                                                       // ==| || [B.2.1] S2_RET  ||
}                                                                                                                    // | || [B.2.1] END_S2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: <Triangle> Leaf 1 SPSC Wrap, SeqLatch, 64b Doorbell & Bitset Suite | Z=0 SYNC_SUITE ]------------------+ || [B.3] SYNC      ||
// || | DOC: WHAT - Verifies SPSC u32 wraparound, SeqLatch contention, doorbell drain & 2-word bitset ffs/ffz/OOB.      | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Floor 0 acq/rel atomics & bits.h scans hold order with zero OS locks or infinite loops.    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Exercises wrap head 0xFFFFFFFE, odd-seq snapshot failure, doorbell bitmask & 128-bit bitset scans.  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Leaf 1 Lock-Free SPSC Ring, SeqLatch, Doorbell & Fixed-Word Bitset Checks ]-----------------------  | || [B.3.1] RBS_FN  ||
/** @brief Suite 3: verify Leaf 1 ring_bitset.h SPSC wrap, SeqLatch, doorbell & bitset scans. */                     // | || [B.3.1] DOC_S3  ||
OMNI_NODISCARD static inline bool c_std_test_leaf1_ring_bitset_(void) OMNI_NOEXCEPT {                                // | || [B.3.1] FN_S3   ||
  omnicode_spsc_ring_t rng;                                                                                          // | || [B.3.1] RNG     ||
  uint64_t rslots[OMNI_RING_VEC_CAP];                                                                                // | || [B.3.1] RSLT    ||
  omnicode_seqlatch_t slt;                                                                                           // | || [B.3.1] SLT     ||
  omnicode_doorbell_t db;                                                                                            // | || [B.3.1] DB      ||
  uint64_t bwords[OMNI_BITSET_VEC_WORDS];                                                                            // | || [B.3.1] BWRD    ||
  uint64_t bsub[OMNI_BITSET_VEC_WORDS];                                                                              // | || [B.3.1] BSUB    ||
  uint8_t rbytes[OMNI_RING_VEC_CAP * OMNI_C_STD_ARR_ESZ];                                                            // | || [B.3.1] RBYT    ||
  uint8_t rb_in[OMNI_C_STD_ARR_ESZ];                                                                                 // | || [B.3.1] RBIN    ||
  uint8_t rb_out[OMNI_C_STD_ARR_ESZ];                                                                                // | || [B.3.1] RBOUT   ||
  bool bs_any = false;                                                                                               // | || [B.3.1] BSANY   ||
  const uint64_t sat_word[1] = {~(uint64_t)0ULL};                                                                    // | || [B.3.1] SATW    ||
  omnicode_ring_bitset_cfg_t nom = omni_ring_bitset_fallback_cfg();                                                  // | || [B.3.1] NOM     ||
  omnicode_ring_bitset_cfg_t bad = omni_ring_bitset_fallback_cfg();                                                  // | || [B.3.1] BAD     ||
  omnicode_ring_bitset_cfg_t out_c;                                                                                  // | || [B.3.1] OUTC    ||
  omnicode_ring_bitset_source_t out_s = OMNI_RING_BITSET_SRC_FALLBACK;                                               // | || [B.3.1] OUTS    ||
  omnicode_ring_bitset_flight_card_t card;                                                                           // | || [B.3.1] CARD    ||
  uint64_t val = 0ULL;                                                                                               // | || [B.3.1] VAL     ||
  const uint64_t src_pay = OMNI_C_STD_SEQ_PAYLOAD;                                                                   // | || [B.3.1] SPAY    ||
  uint64_t dst_pay = 0ULL;                                                                                           // | || [B.3.1] DPAY    ||
  uint32_t cnt = 0U;                                                                                                 // | || [B.3.1] CNT     ||
  uint32_t b_idx = 0U;                                                                                               // | || [B.3.1] BIDX    ||
  uint32_t db_bit = 0U;                                                                                              // | || [B.3.1] DBBIT   ||
  bool is_set = false;                                                                                               // | || [B.3.1] ISET    ||
  bool bs_rel = false;                                                                                               // | || [B.3.1] BSREL   ||
  bool ok = false;                                                                                                   // | || [B.3.1] OK      ||
  omni_zero_bytes(&rng, sizeof(rng));                                                                                // | || [B.3.1] Z_RNG   ||
  omni_zero_bytes(rslots, sizeof(rslots));                                                                           // | || [B.3.1] Z_RS    ||
  omni_zero_bytes(&slt, sizeof(slt));                                                                                // | || [B.3.1] Z_SLT   ||
  omni_zero_bytes(&db, sizeof(db));                                                                                  // | || [B.3.1] Z_DB    ||
  omni_zero_bytes(bwords, sizeof(bwords));                                                                           // | || [B.3.1] Z_BW    ||
  omni_zero_bytes(bsub, sizeof(bsub));                                                                               // | || [B.3.1] Z_BSB   ||
  omni_zero_bytes(rbytes, sizeof(rbytes));                                                                           // | || [B.3.1] Z_RB    ||
  omni_zero_bytes(rb_in, sizeof(rb_in));                                                                             // | || [B.3.1] Z_RI    ||
  omni_zero_bytes(rb_out, sizeof(rb_out));                                                                           // | || [B.3.1] Z_RO    ||
  omni_zero_bytes(&out_c, sizeof(out_c));                                                                            // | || [B.3.1] Z_OC    ||
  omni_zero_bytes(&card, sizeof(card));                                                                              // | || [B.3.1] Z_CD    ||
  bad.mode_mask = OMNI_RING_BITSET_POISON_NO_LOCK;                                                                   // | || [B.3.1] BAD_NL  ||
  ok = omni_ring_bitset_is_ready()                                                                                   // | || [B.3.1] R_RDY   ||
      && (omni_ring_bitset_execute(&nom, &out_c, &out_s, &card) >= OMNI_RING_BITSET_AWAIT)                           // | || [B.3.1] R_EX1   ||
      && (card.commit_ok == (uint8_t)OMNI_C_STD_ONE_U)                                                               // | || [B.3.1] R_CMT   ||
      && (omni_ring_bitset_execute(&bad, (omnicode_ring_bitset_cfg_t *)OMNI_NULL, &out_s, &card)                     // | || [B.3.1] R_NS1   ||
          == OMNI_RING_BITSET_HALT)                                                                                  // | || [B.3.1] R_NS1B  ||
      && (omni_spsc_ring_init(&rng, (uint32_t)OMNI_RING_BITSET_BAD_CAP_3)                                            // | || [B.3.1] R_BC3A  ||
          == OMNI_RING_BITSET_ROLLBACK)                                                                              // | || [B.3.1] R_BC3B  ||
      && (omni_spsc_ring_init(&rng, OMNI_RING_VEC_CAP) == OMNI_RING_BITSET_PROCEED)                                  // | || [B.3.1] R_INI   ||
      && (omni_spsc_ring_pop_u64(&rng, rslots, &val) == OMNI_RING_BITSET_AWAIT);                                     // | || [B.3.1] R_EMP   ||
  omni_atomic_store_rlx_u32(&rng.head, OMNI_RING_VEC_WRAP_HEAD);                                                     // | || [B.3.1] R_WH    ||
  omni_atomic_store_rlx_u32(&rng.tail, OMNI_RING_VEC_WRAP_HEAD);                                                     // | || [B.3.1] R_WT    ||
  ok = ok && (omni_spsc_ring_push_u64(&rng, rslots, OMNI_C_STD_RING_V1) == OMNI_RING_BITSET_PROCEED)                 // | || [B.3.1] R_P1    ||
      && (omni_spsc_ring_push_u64(&rng, rslots, OMNI_C_STD_RING_V2) == OMNI_RING_BITSET_PROCEED)                     // | || [B.3.1] R_P2    ||
      && (omni_spsc_ring_push_u64(&rng, rslots, OMNI_C_STD_RING_V3) == OMNI_RING_BITSET_PROCEED)                     // | || [B.3.1] R_P3    ||
      && (omni_spsc_ring_push_u64(&rng, rslots, OMNI_C_STD_RING_V4) == OMNI_RING_BITSET_PROCEED)                     // | || [B.3.1] R_P4    ||
      && (omni_spsc_ring_push_u64(&rng, rslots, OMNI_C_STD_RING_V5) == OMNI_RING_BITSET_ROLLBACK)                    // | || [B.3.1] R_FUL   ||
      && (omni_spsc_ring_count(&rng) == OMNI_RING_VEC_CAP) && (omni_spsc_ring_space(&rng) == 0U)                     // | || [B.3.1] R_CNT   ||
      && (omni_spsc_ring_pop_u64(&rng, rslots, &val) == OMNI_RING_BITSET_PROCEED)                                    // | || [B.3.1] R_G1    ||
      && (val == OMNI_C_STD_RING_V1)                                                                                 // | || [B.3.1] R_G1V   ||
      && (omni_spsc_ring_pop_u64(&rng, rslots, &val) == OMNI_RING_BITSET_PROCEED)                                    // | || [B.3.1] R_G2    ||
      && (val == OMNI_C_STD_RING_V2)                                                                                 // | || [B.3.1] R_G2V   ||
      && (omni_spsc_ring_pop_u64(&rng, rslots, &val) == OMNI_RING_BITSET_PROCEED)                                    // | || [B.3.1] R_G3    ||
      && (val == OMNI_C_STD_RING_V3)                                                                                 // | || [B.3.1] R_G3V   ||
      && (omni_spsc_ring_pop_u64(&rng, rslots, &val) == OMNI_RING_BITSET_PROCEED)                                    // | || [B.3.1] R_G4    ||
      && (val == OMNI_C_STD_RING_V4)                                                                                 // | || [B.3.1] R_G4V   ||
      && (omni_spsc_ring_pop_u64(&rng, rslots, &val) == OMNI_RING_BITSET_AWAIT);                                     // | || [B.3.1] R_E2    ||
  omni_atomic_store_rlx_u32(&rng.head, OMNI_RING_VEC_WRAP_HEAD);                                                     // | || [B.3.1] RB_WH   ||
  omni_atomic_store_rlx_u32(&rng.tail, OMNI_RING_VEC_WRAP_HEAD);                                                     // | || [B.3.1] RB_WT   ||
  ok = ok && (omni_spsc_ring_peek_bytes(&rng, rbytes, sizeof(rb_in), rb_out)                                         // | || [B.3.1] RB_PK0A ||
              == OMNI_RING_BITSET_AWAIT)                                                                             // | || [B.3.1] RB_PK0B ||
      && (omni_spsc_ring_pop_bytes(&rng, rbytes, sizeof(rb_in), rb_out) == OMNI_RING_BITSET_AWAIT)                   // | || [B.3.1] RB_PP0  ||
      && (omni_spsc_ring_push_bytes((omnicode_spsc_ring_t *)OMNI_NULL, rbytes, sizeof(rb_in), rb_in)                 // | || [B.3.1] RB_NL1  ||
          == OMNI_RING_BITSET_HALT)                                                                                  // | || [B.3.1] RB_NL2  ||
      && (omni_spsc_ring_push_bytes(&rng, rbytes, OMNI_C_STD_ZERO_U, rb_in)                                          // | || [B.3.1] RB_ST0A ||
          == OMNI_RING_BITSET_ROLLBACK);                                                                             // | || [B.3.1] RB_ST0B ||
  rb_in[0] = OMNI_C_STD_RBY_TAG0;                                                                                    // | || [B.3.1] RB_T0   ||
  ok = ok && (omni_spsc_ring_push_bytes(&rng, rbytes, sizeof(rb_in), rb_in)                                          // | || [B.3.1] RB_P0A  ||
              == OMNI_RING_BITSET_PROCEED);                                                                          // | || [B.3.1] RB_P0B  ||
  rb_in[0] = OMNI_C_STD_RBY_TAG1;                                                                                    // | || [B.3.1] RB_T1   ||
  ok = ok && (omni_spsc_ring_push_bytes(&rng, rbytes, sizeof(rb_in), rb_in)                                          // | || [B.3.1] RB_P1A  ||
              == OMNI_RING_BITSET_PROCEED);                                                                          // | || [B.3.1] RB_P1B  ||
  rb_in[0] = OMNI_C_STD_RBY_TAG2;                                                                                    // | || [B.3.1] RB_T2   ||
  ok = ok && (omni_spsc_ring_push_bytes(&rng, rbytes, sizeof(rb_in), rb_in)                                          // | || [B.3.1] RB_P2A  ||
              == OMNI_RING_BITSET_PROCEED);                                                                          // | || [B.3.1] RB_P2B  ||
  rb_in[0] = OMNI_C_STD_RBY_TAG3;                                                                                    // | || [B.3.1] RB_T3   ||
  ok = ok && (omni_spsc_ring_push_bytes(&rng, rbytes, sizeof(rb_in), rb_in)                                          // | || [B.3.1] RB_P3A  ||
              == OMNI_RING_BITSET_PROCEED);                                                                          // | || [B.3.1] RB_P3B  ||
  rb_in[0] = OMNI_C_STD_RBY_TAG4;                                                                                    // | || [B.3.1] RB_T4   ||
  ok = ok && (omni_spsc_ring_push_bytes(&rng, rbytes, sizeof(rb_in), rb_in)                                          // | || [B.3.1] RB_FULA ||
              == OMNI_RING_BITSET_AWAIT)                                                                             // | || [B.3.1] RB_FULB ||
      && (omni_spsc_ring_peek_bytes(&rng, rbytes, sizeof(rb_in), rb_out)                                             // | || [B.3.1] RB_PK1A ||
          == OMNI_RING_BITSET_PROCEED)                                                                               // | || [B.3.1] RB_PK1B ||
      && (rb_out[0] == OMNI_C_STD_RBY_TAG0) && (omni_spsc_ring_count(&rng) == OMNI_RING_VEC_CAP)                     // | || [B.3.1] RB_PKV  ||
      && (omni_spsc_ring_pop_bytes(&rng, rbytes, sizeof(rb_in), rb_out) == OMNI_RING_BITSET_PROCEED)                 // | || [B.3.1] RB_G0   ||
      && (rb_out[0] == OMNI_C_STD_RBY_TAG0)                                                                          // | || [B.3.1] RB_G0V  ||
      && (omni_spsc_ring_pop_bytes(&rng, rbytes, sizeof(rb_in), rb_out) == OMNI_RING_BITSET_PROCEED)                 // | || [B.3.1] RB_G1   ||
      && (rb_out[0] == OMNI_C_STD_RBY_TAG1)                                                                          // | || [B.3.1] RB_G1V  ||
      && (omni_spsc_ring_pop_bytes(&rng, rbytes, sizeof(rb_in), rb_out) == OMNI_RING_BITSET_PROCEED)                 // | || [B.3.1] RB_G2   ||
      && (rb_out[0] == OMNI_C_STD_RBY_TAG2)                                                                          // | || [B.3.1] RB_G2V  ||
      && (omni_spsc_ring_pop_bytes(&rng, rbytes, sizeof(rb_in), rb_out) == OMNI_RING_BITSET_PROCEED)                 // | || [B.3.1] RB_G3   ||
      && (rb_out[0] == OMNI_C_STD_RBY_TAG3)                                                                          // | || [B.3.1] RB_G3V  ||
      && (omni_spsc_ring_pop_bytes(&rng, rbytes, sizeof(rb_in), rb_out) == OMNI_RING_BITSET_AWAIT);                  // | || [B.3.1] RB_EMP  ||
  omni_seqlatch_init(&slt);                                                                                          // | || [B.3.1] Q_INI   ||
  omni_seqlatch_write_begin(&slt);                                                                                   // | || [B.3.1] Q_WB    ||
  ok = ok && (omni_seqlatch_snapshot_bytes(&slt, &src_pay, &dst_pay, sizeof(src_pay),                                // | || [B.3.1] Q_OD1   ||
      (uint16_t)OMNI_C_STD_TWO_U) == OMNI_RING_BITSET_ROLLBACK);                                                     // | || [B.3.1] Q_OD2   ||
  omni_seqlatch_write_commit(&slt);                                                                                  // | || [B.3.1] Q_WC    ||
  ok = ok && (omni_seqlatch_snapshot_bytes(&slt, &src_pay, &dst_pay, sizeof(src_pay),                                // | || [B.3.1] Q_OK1   ||
                                           (uint16_t)OMNI_C_STD_FOUR_U) == OMNI_RING_BITSET_PROCEED)                 // | || [B.3.1] Q_OK2   ||
      && (dst_pay == OMNI_C_STD_SEQ_PAYLOAD);                                                                        // | || [B.3.1] Q_VAL   ||
  omni_doorbell_init(&db);                                                                                           // | || [B.3.1] D_INI   ||
  ok = ok && (omni_doorbell_raise(&db, OMNI_DOORBELL_VEC_BIT0) == 0ULL)                                              // | || [B.3.1] D_R1    ||
      && (omni_doorbell_raise(&db, OMNI_DOORBELL_VEC_BIT2) == OMNI_DOORBELL_VEC_BIT0)                                // | || [B.3.1] D_R2    ||
      && (omni_doorbell_poll(&db) == OMNI_DOORBELL_VEC_MASK)                                                         // | || [B.3.1] D_PL    ||
      && (omni_doorbell_claim_lowest(&db, &db_bit) == OMNI_RING_BITSET_PROCEED)                                      // | || [B.3.1] D_CL1   ||
      && (db_bit == OMNI_C_STD_ZERO_U)                                                                               // | || [B.3.1] D_CL1V  ||
      && (omni_doorbell_claim_lowest(&db, &db_bit) == OMNI_RING_BITSET_PROCEED)                                      // | || [B.3.1] D_CL2   ||
      && (db_bit == OMNI_DOORBELL_VEC_BIT2_IDX)                                                                      // | || [B.3.1] D_CL2V  ||
      && (omni_doorbell_claim_lowest(&db, &db_bit) == OMNI_RING_BITSET_AWAIT)                                        // | || [B.3.1] D_CL3   ||
      && (omni_doorbell_claim_lowest((omnicode_doorbell_t *)OMNI_NULL, &db_bit)                                      // | || [B.3.1] D_CLN1  ||
          == OMNI_RING_BITSET_HALT)                                                                                  // | || [B.3.1] D_CLN2  ||
      && (omni_doorbell_raise(&db, OMNI_DOORBELL_VEC_MASK) == 0ULL)                                                  // | || [B.3.1] D_R3    ||
      && (omni_doorbell_drain(&db) == OMNI_DOORBELL_VEC_MASK) && (omni_doorbell_poll(&db) == 0ULL);                  // | || [B.3.1] D_DR    ||
  ok = ok && (omni_bitset_zero(bwords, OMNI_BITSET_VEC_WORDS) == OMNI_RING_BITSET_PROCEED)                           // | || [B.3.1] B_ZR    ||
      && (omni_bitset_ffs(bwords, OMNI_BITSET_VEC_WORDS, &b_idx) == OMNI_RING_BITSET_AWAIT)                          // | || [B.3.1] B_EMP   ||
      && (omni_bitset_set(bwords, OMNI_BITSET_VEC_WORDS, OMNI_BITSET_VEC_B0)                                         // | || [B.3.1] B_S0A   ||
          == OMNI_RING_BITSET_PROCEED)                                                                               // | || [B.3.1] B_S0B   ||
      && (omni_bitset_set(bwords, OMNI_BITSET_VEC_WORDS, OMNI_BITSET_VEC_B1)                                         // | || [B.3.1] B_S1A   ||
          == OMNI_RING_BITSET_PROCEED)                                                                               // | || [B.3.1] B_S1B   ||
      && (omni_bitset_set(bwords, OMNI_BITSET_VEC_WORDS, OMNI_BITSET_VEC_B2)                                         // | || [B.3.1] B_S2A   ||
          == OMNI_RING_BITSET_PROCEED)                                                                               // | || [B.3.1] B_S2B   ||
      && (omni_bitset_set(bwords, OMNI_BITSET_VEC_WORDS, OMNI_BITSET_VEC_OOB)                                        // | || [B.3.1] B_OOBA  ||
          == OMNI_RING_BITSET_ROLLBACK)                                                                              // | || [B.3.1] B_OOBB  ||
      && (omni_bitset_count(bwords, OMNI_BITSET_VEC_WORDS, &cnt) == OMNI_RING_BITSET_PROCEED)                        // | || [B.3.1] B_CNT   ||
      && (cnt == OMNI_BITSET_VEC_POP)                                                                                // | || [B.3.1] B_CNV   ||
      && (omni_bitset_ffs(bwords, OMNI_BITSET_VEC_WORDS, &b_idx) == OMNI_RING_BITSET_PROCEED)                        // | || [B.3.1] B_FFS   ||
      && (b_idx == OMNI_BITSET_VEC_B0)                                                                               // | || [B.3.1] B_FFSV  ||
      && (omni_bitset_ffz(bwords, OMNI_BITSET_VEC_WORDS, &b_idx) == OMNI_RING_BITSET_PROCEED)                        // | || [B.3.1] B_FFZ   ||
      && (b_idx == OMNI_C_STD_ZERO_U)                                                                                // | || [B.3.1] B_FFZV  ||
      && (omni_bitset_clear(bwords, OMNI_BITSET_VEC_WORDS, OMNI_BITSET_VEC_B0)                                       // | || [B.3.1] B_CLRA  ||
          == OMNI_RING_BITSET_PROCEED)                                                                               // | || [B.3.1] B_CLRB  ||
      && (omni_bitset_test(bwords, OMNI_BITSET_VEC_WORDS, OMNI_BITSET_VEC_B0, &is_set)                               // | || [B.3.1] B_TS1   ||
          == OMNI_RING_BITSET_PROCEED) && !is_set                                                                    // | || [B.3.1] B_TS2   ||
      && (omni_bitset_ffs(bwords, OMNI_BITSET_VEC_WORDS, &b_idx) == OMNI_RING_BITSET_PROCEED)                        // | || [B.3.1] B_FS2   ||
      && (b_idx == OMNI_BITSET_VEC_B1)                                                                               // | || [B.3.1] B_FS2V  ||
      && (omni_bitset_ffz(sat_word, OMNI_C_STD_ONE_U, &b_idx) == OMNI_RING_BITSET_AWAIT)                             // | || [B.3.1] B_SAT   ||
      && (omni_bitset_zero(bwords, OMNI_BITSET_VEC_WORDS) == OMNI_RING_BITSET_PROCEED)                               // | || [B.3.1] B_ZR2   ||
      && (omni_bitset_any(bwords, OMNI_BITSET_VEC_WORDS, &bs_any)                                                    // | || [B.3.1] B_AN0A  ||
          == OMNI_RING_BITSET_PROCEED) && !bs_any                                                                    // | || [B.3.1] B_AN0B  ||
      && (omni_bitset_fill(bwords, OMNI_BITSET_VEC_WORDS, OMNI_C_STD_BS_TOT_128)                                     // | || [B.3.1] B_FL1A  ||
          == OMNI_RING_BITSET_PROCEED)                                                                               // | || [B.3.1] B_FL1B  ||
      && (omni_bitset_any(bwords, OMNI_BITSET_VEC_WORDS, &bs_any)                                                    // | || [B.3.1] B_AN1A  ||
          == OMNI_RING_BITSET_PROCEED) && bs_any                                                                     // | || [B.3.1] B_AN1B  ||
      && (omni_bitset_clear_range(bwords, OMNI_BITSET_VEC_WORDS, OMNI_C_STD_BS_ST_60,                                // | || [B.3.1] B_CR1A  ||
                                  OMNI_C_STD_BS_RUN_10) == OMNI_RING_BITSET_PROCEED)                                 // | || [B.3.1] B_CR1B  ||
      && (omni_bitset_count(bwords, OMNI_BITSET_VEC_WORDS, &cnt) == OMNI_RING_BITSET_PROCEED)                        // | || [B.3.1] B_C118A ||
      && (cnt == OMNI_C_STD_BS_CNT_118)                                                                              // | || [B.3.1] B_C118B ||
      && (omni_bitset_find_zero_run(bwords, OMNI_BITSET_VEC_WORDS, OMNI_C_STD_BS_TOT_128,                            // | || [B.3.1] B_FZR1A ||
                                    OMNI_C_STD_BS_RUN_10, &b_idx) == OMNI_RING_BITSET_PROCEED)                       // | || [B.3.1] B_FZR1B ||
      && (b_idx == OMNI_C_STD_BS_ST_60)                                                                              // | || [B.3.1] B_FZR1V ||
      && (omni_bitset_find_zero_run(bwords, OMNI_BITSET_VEC_WORDS, OMNI_C_STD_BS_TOT_128,                            // | || [B.3.1] B_FZR2A ||
                                    OMNI_C_STD_BS_RUN_12, &b_idx) == OMNI_RING_BITSET_AWAIT)                         // | || [B.3.1] B_FZR2B ||
      && (omni_bitset_find_zero_run(bwords, OMNI_BITSET_VEC_WORDS, OMNI_C_STD_BS_TOT_128,                            // | || [B.3.1] B_FZR3A ||
                                    0U, &b_idx) == OMNI_RING_BITSET_ROLLBACK)                                        // | || [B.3.1] B_FZR3B ||
      && (omni_bitset_set_range(bwords, OMNI_BITSET_VEC_WORDS, OMNI_C_STD_BS_RNG_ST,                                 // | || [B.3.1] B_SR1A  ||
                                OMNI_C_STD_BS_RNG_LEN) == OMNI_RING_BITSET_PROCEED)                                  // | || [B.3.1] B_SR1B  ||
      && (omni_bitset_count(bwords, OMNI_BITSET_VEC_WORDS, &cnt) == OMNI_RING_BITSET_PROCEED)                        // | || [B.3.1] B_C124A ||
      && (cnt == OMNI_C_STD_BS_CNT_124)                                                                              // | || [B.3.1] B_C124B ||
      && (omni_bitset_set_range(bwords, OMNI_BITSET_VEC_WORDS, OMNI_C_STD_BS_TOT_128, 0U)                            // | || [B.3.1] B_SR0A  ||
          == OMNI_RING_BITSET_PROCEED)                                                                               // | || [B.3.1] B_SR0B  ||
      && (omni_bitset_set_range(bwords, OMNI_BITSET_VEC_WORDS, OMNI_C_STD_BS_OOB_ST,                                 // | || [B.3.1] B_SROB1 ||
                                OMNI_C_STD_BS_RNG_LEN) == OMNI_RING_BITSET_ROLLBACK)                                 // | || [B.3.1] B_SROB2 ||
      && (omni_bitset_clear_range(bwords, OMNI_BITSET_VEC_WORDS, OMNI_C_STD_BS_OOB_ST,                               // | || [B.3.1] B_CROB1 ||
                                  OMNI_C_STD_BS_RNG_LEN) == OMNI_RING_BITSET_ROLLBACK)                               // | || [B.3.1] B_CROB2 ||
      && (omni_bitset_fill((uint64_t *)OMNI_NULL, OMNI_BITSET_VEC_WORDS, OMNI_C_STD_BS_TOT_128)                      // | || [B.3.1] B_FLNL1 ||
          == OMNI_RING_BITSET_HALT)                                                                                  // | || [B.3.1] B_FLNL2 ||
      && (omni_bitset_zero(bsub, OMNI_BITSET_VEC_WORDS) == OMNI_RING_BITSET_PROCEED)                                 // | || [B.3.1] B_SBZ   ||
      && (omni_bitset_set(bsub, OMNI_BITSET_VEC_WORDS, OMNI_BITSET_VEC_B0)                                           // | || [B.3.1] B_SBS1  ||
          == OMNI_RING_BITSET_PROCEED)                                                                               // | || [B.3.1] B_SBS2  ||
      && (omni_bitset_is_subset(bsub, bwords, OMNI_BITSET_VEC_WORDS, &bs_rel)                                        // | || [B.3.1] B_SUB1  ||
          == OMNI_RING_BITSET_PROCEED) && bs_rel                                                                     // | || [B.3.1] B_SUB2  ||
      && (omni_bitset_disjoint(bsub, bwords, OMNI_BITSET_VEC_WORDS, &bs_rel)                                         // | || [B.3.1] B_DJ1   ||
          == OMNI_RING_BITSET_PROCEED) && !bs_rel                                                                    // | || [B.3.1] B_DJ2   ||
      && (omni_bitset_zero(bwords, OMNI_BITSET_VEC_WORDS) == OMNI_RING_BITSET_PROCEED)                               // | || [B.3.1] B_ZDJ   ||
      && (omni_bitset_disjoint(bsub, bwords, OMNI_BITSET_VEC_WORDS, &bs_rel)                                         // | || [B.3.1] B_DJ3   ||
          == OMNI_RING_BITSET_PROCEED) && bs_rel                                                                     // | || [B.3.1] B_DJ4   ||
      && (omni_bitset_is_subset(bsub, bwords, OMNI_BITSET_VEC_WORDS, &bs_rel)                                        // | || [B.3.1] B_SUB3  ||
          == OMNI_RING_BITSET_PROCEED) && !bs_rel;                                                                   // | || [B.3.1] B_SUB4  ||
  return ok;                                                                                                       // ==| || [B.3.1] S3_RET  ||
}                                                                                                                    // | || [B.3.1] END_S3  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// || +---[ B.4: {Circle} Leaf 2 Search/Sort, SplitMix64 Golden Seeds & Atomic Fmt Suite | Z=0 ALGO_SUITE ]-------------+ || [B.4] ALGO_FMT  ||
// || | DOC: WHAT - Verifies heapsort, insertion sort, bsearch, SplitMix64 seeds 0/1 & atomic fmt_buf rollback.         | || [B.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms O(1)-stack sorting, published PRNG streams & INT64_MIN/hex/pad rollback without libc.      | || [B.4] DOC_WHY   ||
// || | DOC: HOW  - Exercises unsorted duplicate arrays, 2 golden seeds, range bounds & overflowing tiny fmt buffers.   | || [B.4] DOC_HOW   ||
// || | ---[ B.4.1: Leaf 2 Sort, Binary Search, SplitMix64 & Atomic Formatter Checks ]--------------------------------- | || [B.4.1] AFM_FN  ||
/** @brief 24-byte test struct exercising 16B chunked + 8B tail omni_algo_swap_bytes_ path. */                       // | || [B.4.1] DOC_R24 ||
typedef struct c_std_rec24 {                                                                                         // | || [B.4.1] ST_R24  ||
  int32_t key;                                                                                                       // | || [B.4.1] R24_KEY ||
  uint8_t payload[OMNI_C_STD_REC24_PAD];                                                                             // | || [B.4.1] R24_PAY ||
} c_std_rec24_t;                                                                                                     // | || [B.4.1] END_R24 ||
/** @brief Ascending comparator over c_std_rec24_t key field for 24B chunk-swap sort tests. */                       // | || [B.4.1] DOC_C24 ||
static inline int c_std_cmp_rec24_(const void *a, const void *b, void *ctx) OMNI_NOEXCEPT {                          // | || [B.4.1] FN_C24  ||
  const c_std_rec24_t *ra = (const c_std_rec24_t *)a;                                                                // | || [B.4.1] C24_A   ||
  const c_std_rec24_t *rb = (const c_std_rec24_t *)b;                                                                // | || [B.4.1] C24_B   ||
  (void)ctx;                                                                                                         // | || [B.4.1] C24_CTX ||
  if (ra->key < rb->key) { return -1; }                                                                              // | || [B.4.1] C24_LT  ||
  if (ra->key > rb->key) { return 1; }                                                                               // | || [B.4.1] C24_GT  ||
  return 0;                                                                                                        // ==| || [B.4.1] C24_EQ  ||
}                                                                                                                    // | || [B.4.1] END_C24 ||
/** @brief Suite 4: verify Leaf 2 algo_fmt.h sort, bsearch, SplitMix64 & atomic fmt_buf. */                          // | || [B.4.1] DOC_S4  ||
OMNI_NODISCARD static inline bool c_std_test_leaf2_algo_fmt_(void) OMNI_NOEXCEPT {                                   // | || [B.4.1] FN_S4   ||
  int32_t h_arr[OMNI_C_STD_SORT_N] = {                                                                               // | || [B.4.1] HARR1   ||
      OMNI_C_STD_V_50, OMNI_C_STD_V_M20, OMNI_C_STD_V_11, OMNI_C_STD_V_0,                                            // | || [B.4.1] HARR2   ||
      OMNI_C_STD_V_M20, OMNI_C_STD_V_99, OMNI_C_STD_V_7, OMNI_C_STD_V_11};                                           // | || [B.4.1] HARR3   ||
  int32_t i_arr[OMNI_C_STD_SORT_N] = {                                                                               // | || [B.4.1] IARR1   ||
      OMNI_C_STD_V_50, OMNI_C_STD_V_M20, OMNI_C_STD_V_11, OMNI_C_STD_V_0,                                            // | || [B.4.1] IARR2   ||
      OMNI_C_STD_V_M20, OMNI_C_STD_V_99, OMNI_C_STD_V_7, OMNI_C_STD_V_11};                                           // | || [B.4.1] IARR3   ||
  const int32_t exp_arr[OMNI_C_STD_SORT_N] = {                                                                       // | || [B.4.1] EARR1   ||
      OMNI_C_STD_V_M20, OMNI_C_STD_V_M20, OMNI_C_STD_V_0, OMNI_C_STD_V_7,                                            // | || [B.4.1] EARR2   ||
      OMNI_C_STD_V_11, OMNI_C_STD_V_11, OMNI_C_STD_V_50, OMNI_C_STD_V_99};                                           // | || [B.4.1] EARR3   ||
  const int32_t hit_k = OMNI_C_STD_V_7;                                                                              // | || [B.4.1] HITK    ||
  const int32_t mis_k = OMNI_C_STD_V_42;                                                                             // | || [B.4.1] MISK    ||
  const int32_t dup_k = OMNI_C_STD_V_11;                                                                             // | || [B.4.1] DUPK    ||
  const int32_t lo_k = OMNI_C_STD_V_M99;                                                                             // | || [B.4.1] LOK     ||
  const int32_t hi_k = OMNI_C_STD_V_200;                                                                             // | || [B.4.1] HIK     ||
  size_t found_i = 0U;                                                                                               // | || [B.4.1] FNDI    ||
  size_t lb_i = 0U;                                                                                                  // | || [B.4.1] LBI     ||
  size_t ub_i = 0U;                                                                                                  // | || [B.4.1] UBI     ||
  size_t f_rem = 0U;                                                                                                 // | || [B.4.1] FREM    ||
  bool is_srt = false;                                                                                               // | || [B.4.1] ISSRT   ||
  c_std_rec24_t recs[OMNI_C_STD_REC24_N];                                                                            // | || [B.4.1] RECS    ||
  const uint8_t hx_raw[OMNI_C_STD_HXBY_N] = {                                                                        // | || [B.4.1] HXR1    ||
      OMNI_C_STD_HXBY_B0, OMNI_C_STD_HXBY_B1, OMNI_C_STD_HXBY_B2};                                                   // | || [B.4.1] HXR2    ||
  omnicode_splitmix64_t prng;                                                                                        // | || [B.4.1] PRNG    ||
  uint64_t v1 = 0ULL;                                                                                                // | || [B.4.1] V1      ||
  uint64_t v2 = 0ULL;                                                                                                // | || [B.4.1] V2      ||
  uint64_t v3 = 0ULL;                                                                                                // | || [B.4.1] V3      ||
  uint64_t v4 = 0ULL;                                                                                                // | || [B.4.1] V4      ||
  uint64_t vr = 0ULL;                                                                                                // | || [B.4.1] VR      ||
  char fbuf[OMNI_C_STD_FMT_CAP];                                                                                     // | || [B.4.1] FBUF    ||
  char tbuf[OMNI_C_STD_FMT_TINY];                                                                                    // | || [B.4.1] TBUF    ||
  omnicode_fmt_buf_t fb;                                                                                             // | || [B.4.1] FB      ||
  omnicode_algo_fmt_cfg_t nom = omni_algo_fmt_fallback_cfg();                                                        // | || [B.4.1] NOM     ||
  omnicode_algo_fmt_cfg_t bad = omni_algo_fmt_fallback_cfg();                                                        // | || [B.4.1] BAD     ||
  omnicode_algo_fmt_cfg_t out_c;                                                                                     // | || [B.4.1] OUTC    ||
  omnicode_algo_fmt_source_t out_s = OMNI_ALGO_FMT_SRC_FALLBACK;                                                     // | || [B.4.1] OUTS    ||
  omnicode_algo_fmt_flight_card_t card;                                                                              // | || [B.4.1] CARD    ||
  bool ok = false;                                                                                                   // | || [B.4.1] OK      ||
  omni_zero_bytes(&prng, sizeof(prng));                                                                              // | || [B.4.1] Z_PRN   ||
  omni_zero_bytes(fbuf, sizeof(fbuf));                                                                               // | || [B.4.1] Z_FB    ||
  omni_zero_bytes(tbuf, sizeof(tbuf));                                                                               // | || [B.4.1] Z_TB    ||
  omni_zero_bytes(&fb, sizeof(fb));                                                                                  // | || [B.4.1] Z_FH    ||
  omni_zero_bytes(&out_c, sizeof(out_c));                                                                            // | || [B.4.1] Z_OC    ||
  omni_zero_bytes(&card, sizeof(card));                                                                              // | || [B.4.1] Z_CD    ||
  omni_zero_bytes(recs, sizeof(recs));                                                                               // | || [B.4.1] Z_REC   ||
  recs[0].key = OMNI_C_STD_V_50;                                                                                     // | || [B.4.1] R0_K    ||
  recs[0].payload[0] = OMNI_C_STD_TAG_A;                                                                             // | || [B.4.1] R0_P    ||
  recs[1].key = OMNI_C_STD_V_M20;                                                                                    // | || [B.4.1] R1_K    ||
  recs[1].payload[0] = OMNI_C_STD_TAG_B;                                                                             // | || [B.4.1] R1_P    ||
  recs[OMNI_C_STD_TWO_U].key = OMNI_C_STD_V_99;                                                                      // | || [B.4.1] R2_K    ||
  recs[OMNI_C_STD_TWO_U].payload[0] = OMNI_C_STD_TAG_C;                                                              // | || [B.4.1] R2_P    ||
  recs[OMNI_C_STD_THREE_U].key = OMNI_C_STD_V_7;                                                                     // | || [B.4.1] R3_K    ||
  recs[OMNI_C_STD_THREE_U].payload[0] = OMNI_C_STD_TAG_D;                                                            // | || [B.4.1] R3_P    ||
  bad.mode_mask = OMNI_ALGO_FMT_POISON_NO_LOCK;                                                                      // | || [B.4.1] BAD_NL  ||
  ok = omni_algo_fmt_is_ready()                                                                                      // | || [B.4.1] F_RDY   ||
      && (omni_algo_fmt_execute(&nom, &out_c, &out_s, &card) >= OMNI_ALGO_FMT_AWAIT)                                 // | || [B.4.1] F_EX1   ||
      && (card.commit_ok == (uint8_t)OMNI_C_STD_ONE_U)                                                               // | || [B.4.1] F_CMT   ||
      && (omni_algo_fmt_execute(&bad, (omnicode_algo_fmt_cfg_t *)OMNI_NULL, &out_s, &card)                           // | || [B.4.1] F_NS1   ||
          == OMNI_ALGO_FMT_HALT)                                                                                     // | || [B.4.1] F_NS1B  ||
      && (omni_is_sorted_slice(h_arr, OMNI_C_STD_SORT_N, sizeof(int32_t),                                            // | || [B.4.1] S_US1   ||
                               omni_algo_fmt_cmp_i32_, OMNI_NULL, &is_srt) == OMNI_ALGO_FMT_PROCEED)                 // | || [B.4.1] S_US2   ||
      && !is_srt                                                                                                     // | || [B.4.1] S_US3   ||
      && (omni_heapsort_slice(h_arr, OMNI_C_STD_SORT_N, sizeof(int32_t),                                             // | || [B.4.1] S_HS1   ||
                              omni_algo_fmt_cmp_i32_, OMNI_NULL) == OMNI_ALGO_FMT_PROCEED)                           // | || [B.4.1] S_HS2   ||
      && (omni_is_sorted_slice(h_arr, OMNI_C_STD_SORT_N, sizeof(int32_t),                                            // | || [B.4.1] S_SR1   ||
                               omni_algo_fmt_cmp_i32_, OMNI_NULL, &is_srt) == OMNI_ALGO_FMT_PROCEED)                 // | || [B.4.1] S_SR2   ||
      && is_srt                                                                                                      // | || [B.4.1] S_SR3   ||
      && (omni_insertion_sort_slice(i_arr, OMNI_C_STD_SORT_N, sizeof(int32_t),                                       // | || [B.4.1] S_IS1   ||
                                    omni_algo_fmt_cmp_i32_, OMNI_NULL) == OMNI_ALGO_FMT_PROCEED)                     // | || [B.4.1] S_IS2   ||
      && omni_span_bytes_eq(h_arr, i_arr, sizeof(h_arr))                                                             // | || [B.4.1] S_EQ    ||
      && omni_span_bytes_eq(h_arr, exp_arr, sizeof(h_arr))                                                           // | || [B.4.1] S_ORD   ||
      && (omni_bsearch_slice(h_arr, OMNI_C_STD_SORT_N, sizeof(int32_t), &hit_k,                                      // | || [B.4.1] S_BS1   ||
                             omni_algo_fmt_cmp_i32_, OMNI_NULL, &found_i) == OMNI_ALGO_FMT_PROCEED)                  // | || [B.4.1] S_BS2   ||
      && (found_i == OMNI_C_STD_THREE_U)                                                                             // | || [B.4.1] S_BS3   ||
      && (omni_bsearch_slice(h_arr, OMNI_C_STD_SORT_N, sizeof(int32_t), &mis_k,                                      // | || [B.4.1] S_BM1   ||
                             omni_algo_fmt_cmp_i32_, OMNI_NULL, &found_i) == OMNI_ALGO_FMT_AWAIT)                    // | || [B.4.1] S_BM2   ||
      && (omni_lower_bound_slice(&dup_k, h_arr, OMNI_C_STD_SORT_N, sizeof(int32_t),                                  // | || [B.4.1] S_LB1   ||
                                 omni_algo_fmt_cmp_i32_, OMNI_NULL, &lb_i) == OMNI_ALGO_FMT_PROCEED)                 // | || [B.4.1] S_LB2   ||
      && (lb_i == OMNI_C_STD_FOUR_U)                                                                                 // | || [B.4.1] S_LB3   ||
      && (omni_upper_bound_slice(&dup_k, h_arr, OMNI_C_STD_SORT_N, sizeof(int32_t),                                  // | || [B.4.1] S_UB1   ||
                                 omni_algo_fmt_cmp_i32_, OMNI_NULL, &ub_i) == OMNI_ALGO_FMT_PROCEED)                 // | || [B.4.1] S_UB2   ||
      && (ub_i == OMNI_C_STD_SIX_U)                                                                                  // | || [B.4.1] S_UB3   ||
      && (omni_lower_bound_slice(&lo_k, h_arr, OMNI_C_STD_SORT_N, sizeof(int32_t),                                   // | || [B.4.1] S_LBL1  ||
                                 omni_algo_fmt_cmp_i32_, OMNI_NULL, &lb_i) == OMNI_ALGO_FMT_PROCEED)                 // | || [B.4.1] S_LBL2  ||
      && (lb_i == OMNI_C_STD_ZERO_U)                                                                                 // | || [B.4.1] S_LBL3  ||
      && (omni_upper_bound_slice(&hi_k, h_arr, OMNI_C_STD_SORT_N, sizeof(int32_t),                                   // | || [B.4.1] S_UBH1  ||
                                 omni_algo_fmt_cmp_i32_, OMNI_NULL, &ub_i) == OMNI_ALGO_FMT_PROCEED)                 // | || [B.4.1] S_UBH2  ||
      && (ub_i == OMNI_C_STD_EIGHT_U)                                                                                // | || [B.4.1] S_UBH3  ||
      && (omni_lower_bound_slice(&dup_k, h_arr, OMNI_C_STD_ZERO_U, sizeof(int32_t),                                  // | || [B.4.1] S_LBZ1  ||
                                 omni_algo_fmt_cmp_i32_, OMNI_NULL, &lb_i) == OMNI_ALGO_FMT_PROCEED)                 // | || [B.4.1] S_LBZ2  ||
      && (lb_i == OMNI_C_STD_ZERO_U)                                                                                 // | || [B.4.1] S_LBZ3  ||
      && (omni_heapsort_slice(recs, OMNI_C_STD_REC24_N, sizeof(c_std_rec24_t),                                       // | || [B.4.1] S_R24A  ||
                              c_std_cmp_rec24_, OMNI_NULL) == OMNI_ALGO_FMT_PROCEED)                                 // | || [B.4.1] S_R24B  ||
      && (recs[0].key == OMNI_C_STD_V_M20) && (recs[0].payload[0] == OMNI_C_STD_TAG_B)                               // | || [B.4.1] S_R24C  ||
      && (recs[1].key == OMNI_C_STD_V_7) && (recs[1].payload[0] == OMNI_C_STD_TAG_D)                                 // | || [B.4.1] S_R24D  ||
      && (recs[OMNI_C_STD_TWO_U].key == OMNI_C_STD_V_50)                                                             // | || [B.4.1] S_R24E1 ||
      && (recs[OMNI_C_STD_TWO_U].payload[0] == OMNI_C_STD_TAG_A)                                                     // | || [B.4.1] S_R24E2 ||
      && (recs[OMNI_C_STD_THREE_U].key == OMNI_C_STD_V_99)                                                           // | || [B.4.1] S_R24F1 ||
      && (recs[OMNI_C_STD_THREE_U].payload[0] == OMNI_C_STD_TAG_C)                                                   // | || [B.4.1] S_R24F2 ||
      && (omni_heapsort_slice(h_arr, OMNI_C_STD_SORT_N, OMNI_ALGO_ZERO_SZ,                                           // | || [B.4.1] S_EB1   ||
                              omni_algo_fmt_cmp_i32_, OMNI_NULL) == OMNI_ALGO_FMT_ROLLBACK);                         // | || [B.4.1] S_EB2   ||
  ok = ok && (omni_splitmix64_seed(&prng, OMNI_SPLITMIX64_VEC_SEED0) == OMNI_ALGO_FMT_PROCEED)                       // | || [B.4.1] P_S0    ||
      && (omni_splitmix64_next_u64(&prng, &v1) == OMNI_ALGO_FMT_PROCEED)                                             // | || [B.4.1] P_S01   ||
      && (v1 == OMNI_SPLITMIX64_VEC_S0_STEP1)                                                                        // | || [B.4.1] P_S01V  ||
      && (omni_splitmix64_next_u64(&prng, &v2) == OMNI_ALGO_FMT_PROCEED)                                             // | || [B.4.1] P_S02   ||
      && (v2 == OMNI_SPLITMIX64_VEC_S0_STEP2)                                                                        // | || [B.4.1] P_S02V  ||
      && (omni_splitmix64_seed(&prng, OMNI_SPLITMIX64_VEC_SEED1) == OMNI_ALGO_FMT_PROCEED)                           // | || [B.4.1] P_S1    ||
      && (omni_splitmix64_next_u64(&prng, &v3) == OMNI_ALGO_FMT_PROCEED)                                             // | || [B.4.1] P_S11   ||
      && (v3 == OMNI_SPLITMIX64_VEC_S1_STEP1)                                                                        // | || [B.4.1] P_S11V  ||
      && (omni_splitmix64_next_u64(&prng, &v4) == OMNI_ALGO_FMT_PROCEED)                                             // | || [B.4.1] P_S12   ||
      && (v4 == OMNI_SPLITMIX64_VEC_S1_STEP2)                                                                        // | || [B.4.1] P_S12V  ||
      && (omni_splitmix64_next_range(&prng, OMNI_ALGO_ZERO_U64, &vr) == OMNI_ALGO_FMT_ROLLBACK)                      // | || [B.4.1] P_RG0   ||
      && (omni_splitmix64_next_range(&prng, OMNI_C_STD_RANGE_BOUND, &vr) == OMNI_ALGO_FMT_PROCEED)                   // | || [B.4.1] P_RG1   ||
      && (vr < OMNI_C_STD_RANGE_BOUND);                                                                              // | || [B.4.1] P_RG1V  ||
  ok = ok && (omni_fmt_buf_init(&fb, fbuf, sizeof(fbuf)) == OMNI_ALGO_FMT_PROCEED)                                   // | || [B.4.1] M_INI   ||
      && (omni_fmt_put_i64(&fb, OMNI_FMT_INT64_MIN_VAL) == OMNI_ALGO_FMT_PROCEED)                                    // | || [B.4.1] M_IMIN  ||
      && (fb.len == OMNI_FMT_VEC_INT64_MIN_LEN)                                                                      // | || [B.4.1] M_ILEN  ||
      && omni_span_bytes_eq(fbuf, OMNI_FMT_VEC_INT64_MIN_STR, OMNI_FMT_VEC_INT64_MIN_LEN)                            // | || [B.4.1] M_IEQ   ||
      && (omni_fmt_buf_reset(&fb) == OMNI_ALGO_FMT_PROCEED)                                                          // | || [B.4.1] M_RST   ||
      && (omni_fmt_put_hex_u32(&fb, OMNI_FMT_VEC_HEX32_IN) == OMNI_ALGO_FMT_PROCEED)                                 // | || [B.4.1] M_H32   ||
      && (omni_fmt_put_char(&fb, ':') == OMNI_ALGO_FMT_PROCEED)                                                      // | || [B.4.1] M_CH    ||
      && (omni_fmt_put_hex_u64(&fb, OMNI_SPLITMIX64_VEC_SEED1) == OMNI_ALGO_FMT_PROCEED)                             // | || [B.4.1] M_H64   ||
      && (omni_fmt_put_pad(&fb, '.', OMNI_C_STD_PAD_LEN) == OMNI_ALGO_FMT_PROCEED)                                   // | || [B.4.1] M_PAD   ||
      && omni_span_bytes_eq(fbuf, OMNI_FMT_VEC_HEX32_STR, OMNI_FMT_HEX32_CHARS)                                      // | || [B.4.1] M_H32E  ||
      && omni_span_bytes_eq(fbuf + OMNI_FMT_HEX32_CHARS + OMNI_ALGO_ONE_SZ,                                          // | || [B.4.1] M_H64E1 ||
                          OMNI_C_STD_HEX64_STR, OMNI_FMT_HEX64_CHARS)                                                // | || [B.4.1] M_H64E2 ||
      && (omni_fmt_buf_init(&fb, tbuf, sizeof(tbuf)) == OMNI_ALGO_FMT_PROCEED)                                       // | || [B.4.1] M_TINI  ||
      && (omni_fmt_put_cstr(&fb, "ok:") == OMNI_ALGO_FMT_PROCEED)                                                    // | || [B.4.1] M_TOK   ||
      && (omni_fmt_put_i64(&fb, OMNI_FMT_INT64_MIN_VAL) == OMNI_ALGO_FMT_ROLLBACK)                                   // | || [B.4.1] M_TOVF  ||
      && (fb.len == OMNI_C_STD_THREE_U) && (tbuf[OMNI_C_STD_THREE_U] == OMNI_FMT_NUL_CHAR)                           // | || [B.4.1] M_TRBK  ||
      && (fb.truncated_count == OMNI_C_STD_ONE_U)                                                                    // | || [B.4.1] M_TCNT  ||
      && (omni_fmt_put_hex_bytes(&fb, hx_raw, OMNI_C_STD_HXBY_N) == OMNI_ALGO_FMT_ROLLBACK)                          // | || [B.4.1] M_HBOV  ||
      && (fb.len == OMNI_C_STD_THREE_U) && (tbuf[OMNI_C_STD_THREE_U] == OMNI_FMT_NUL_CHAR)                           // | || [B.4.1] M_HBRK  ||
      && (fb.truncated_count == OMNI_C_STD_TWO_U)                                                                    // | || [B.4.1] M_HBCN  ||
      && (omni_fmt_put_hex_bytes(&fb, (const uint8_t *)OMNI_NULL, OMNI_C_STD_ONE_U)                                  // | || [B.4.1] M_HBNL1 ||
          == OMNI_ALGO_FMT_HALT)                                                                                     // | || [B.4.1] M_HBNL2 ||
      && (omni_fmt_buf_init(&fb, fbuf, sizeof(fbuf)) == OMNI_ALGO_FMT_PROCEED)                                       // | || [B.4.1] M_HINI  ||
      && (omni_fmt_buf_remaining(&fb, &f_rem) == OMNI_ALGO_FMT_PROCEED)                                              // | || [B.4.1] M_HR47A ||
      && (f_rem == OMNI_C_STD_FMT_REM47)                                                                             // | || [B.4.1] M_HR47B ||
      && (omni_fmt_put_hex_u8(&fb, OMNI_C_STD_HEX8_VAL) == OMNI_ALGO_FMT_PROCEED)                                    // | || [B.4.1] M_H8    ||
      && (omni_fmt_put_hex_u16(&fb, OMNI_C_STD_HEX16_VAL) == OMNI_ALGO_FMT_PROCEED)                                  // | || [B.4.1] M_H16   ||
      && (omni_fmt_put_hex_bytes(&fb, hx_raw, OMNI_C_STD_HXBY_N) == OMNI_ALGO_FMT_PROCEED)                           // | || [B.4.1] M_HBY   ||
      && (fb.len == OMNI_C_STD_HX_OUT_LEN)                                                                           // | || [B.4.1] M_HLEN  ||
      && omni_span_bytes_eq(fbuf, OMNI_C_STD_HX_OUT_STR, OMNI_C_STD_HX_OUT_LEN)                                      // | || [B.4.1] M_HEQ   ||
      && (omni_fmt_buf_remaining(&fb, &f_rem) == OMNI_ALGO_FMT_PROCEED)                                              // | || [B.4.1] M_HR35A ||
      && (f_rem == OMNI_C_STD_FMT_REM35)                                                                             // | || [B.4.1] M_HR35B ||
      && (omni_fmt_put_u32_pad0(&fb, OMNI_C_STD_PAD_U32_VAL, OMNI_C_STD_TWO_U)                                       // | || [B.4.1] M_PDW2A ||
          == OMNI_ALGO_FMT_ROLLBACK) && (fb.len == OMNI_C_STD_HX_OUT_LEN)                                            // | || [B.4.1] M_PDLN0 ||
      && (omni_fmt_put_u32_pad0(&fb, OMNI_C_STD_PAD_U32_VAL, OMNI_C_STD_PAD_U32_W5)                                  // | || [B.4.1] M_PDW5A ||
          == OMNI_ALGO_FMT_PROCEED) && (fb.len == OMNI_C_STD_PAD_OUT_LEN)                                            // | || [B.4.1] M_PDL17 ||
      && omni_span_bytes_eq(fbuf + OMNI_C_STD_HX_OUT_LEN, OMNI_C_STD_PAD_U32_STR,                                    // | || [B.4.1] M_PDEQ1 ||
                            OMNI_C_STD_PAD_U32_W5)                                                                   // | || [B.4.1] M_PDEQ2 ||
      && omni_algo_fmt_source_is_fallback(OMNI_ALGO_FMT_SRC_FALLBACK)                                                // | || [B.4.1] M_SFB1  ||
      && !omni_algo_fmt_source_is_fallback(OMNI_ALGO_FMT_SRC_DATA)                                                   // | || [B.4.1] M_SFB2  ||
      && omni_algo_fmt_source_has_data(OMNI_ALGO_FMT_SRC_DATA)                                                       // | || [B.4.1] M_SDT1  ||
      && !omni_algo_fmt_source_has_data(OMNI_ALGO_FMT_SRC_CONFIG);                                                   // | || [B.4.1] M_SDT2  ||
  return ok;                                                                                                       // ==| || [B.4.1] S4_RET  ||
}                                                                                                                    // | || [B.4.1] END_S4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.4] END       ||
// ||   + - [ B.5: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.5] WHY       ||
// ||   : For Everyday Builders: Runs four clean Floor 2F checks proving memory arenas, queues, bitsets, sorting,       : || [B.5] HUMAN     ||
// ||   :   SplitMix64 numbers, and safe text formatting behave identically without hidden heap calls.                  : || [B.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Executes 6-pass DAG staging, 4 Flight Cards + Null-Sink Dominance,      : || [B.5] ENGINE    ||
// ||   :   128B STD5 spec validation, wraparound SPSC, SeqLatch skew, O(1) heapsort & atomic fmt rollback.             : || [B.5] ENGINE+   ||
// ||   : @body_contract class=c_probe | domain=tests | archetype=operational | subsystems=4 | no_leak=true             : || [B.5] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.5] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Floor 2F Driver Bench   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Floor 2F Standalone Driver Bench (class=c_probe | A.0 -> A.1..A.6) | Z=0 BENCH ]------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 11 static compile-time ABI calipers (POD sizes, masks, 128B STD5 & Rev 5).    | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : Live 4-suite driver self-audit joining B.1..B.4 in bottom-up order.           | || [A.0] STEP_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Compile-time OMNI_TRIPWIRE + 4-Signal Quad c_std_triad_gate().                | || [A.0] STEP_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward baton 0x07 -> VaultFS/Cornerstone/Wave D, 4-Signal Quad & DAR_MAP.    | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : VALID + SOUND convergence summary bound to Block 5 C.3 PROOF_CARD.            | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      WHY/Contract : Z=-1 dual WHY & @audit_contract (static_asserts=12, self_audit=true).         | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (11 Static ABI Calipers Across Leaves 0..2 & Hub) | Z=0 VERIFY ]------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 11 static compile-time ABI calipers covering POD sizes, masks, STD5 magic & 128B parity.      | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops any C99..C++23 struct padding or constant drift before the probe binary even links.           | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Emits 11 OMNI_STATIC_ASSERT pins matching data/abi/std/std.toml 1:1.                                | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (11 calipers pass) | 0=AWAIT (hold) | -1=ROLLBACK (n/a) | NULL=HALT (compile fail)      | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Eleven Compile-Time Floor 2F ABI Size & Mask Calipers ]-------------------------------------------- | || [A.1.1] CALIPER ||
OMNI_STATIC_ASSERT(OMNI_STD_INTERFACE_REV == OMNI_C_STD_TEST_REV, cstd_rev5, "Rev 5 lock");                          // | || [A.1] SA_01     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_arena_mark_t) == OMNI_ARENA_MARK_BYTES, cstd_mk16, "16B");                        // | || [A.1] SA_02     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_spsc_ring_t) == OMNI_SPSC_RING_BYTES, cstd_rg16, "16B");                          // | || [A.1] SA_03     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_seqlatch_t) == OMNI_SEQLATCH_BYTES, cstd_sq8, "8B");                              // | || [A.1] SA_04     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_doorbell_t) == OMNI_DOORBELL_BYTES, cstd_db8, "8B");                              // | || [A.1] SA_05     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_splitmix64_t) == OMNI_SPLITMIX64_BYTES, cstd_sm8, "8B");                          // | || [A.1] SA_06     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_std_cfg_t) == OMNI_STD_POD_CFG_BYTES, cstd_c8, "8B");                             // | || [A.1] SA_07     ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA_08A    ||
    sizeof(omnicode_std_flight_card_t) == OMNI_STD_POD_FC_BYTES, cstd_fc20, "fc 20B");                               // | || [A.1] SA_08     ||
OMNI_STATIC_ASSERT(OMNI_STD_SPEC_TABLE_MAGIC == OMNI_U_CONST(0x53544435), cstd_mag, "STD5");                         // | || [A.1] SA_09     ||
OMNI_STATIC_ASSERT(OMNI_STD_ACTIVE_MASK == OMNI_STD_MASK_ALL, cstd_m07, "mask 0x07");                                // | || [A.1] SA_10     ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA_11A    ||
    sizeof(omnicode_std_spec_table_t) == OMNI_STD_SPEC_TABLE_BYTES, cstd_tbl128, "tbl 128B");                        // | || [A.1] SA_11     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Live 4-Suite Driver Self-Audit) | Z=0 VALIDATE ]--------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Runs all four Floor 2F suites (B.1 Hub/DAG, B.2 Arena, B.3 Ring/Bitset, B.4 Algo/Fmt).              | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Supplies one authoritative live SOUND witness consumed by A.3 triad gate and Block 5 main().        | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Executes B.1..B.4 in monotonic bottom-up order and returns true strictly if every suite passes.     | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (4/4 suites pass) | 0=AWAIT (hold) | -1=ROLLBACK (suite err) | NULL=HALT (sa false)     | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Bottom-Up Four-Suite Live Driver Self-Audit ]------------------------------------------------------ | || [A.2.1] SELF_AD ||
/** @brief Live driver self-audit executing all 4 Floor 2F suites (Hub + Leaves 0..2). */                            // | || [A.2] DOC_SA    ||
OMNI_NODISCARD static inline bool c_std_driver_self_audit(void) OMNI_NOEXCEPT {                                      // | || [A.2] FN_SA     ||
  return c_std_test_staged_and_hub_() && c_std_test_leaf0_arena_()                                                   // | || [A.2] SA_1      ||
      && c_std_test_leaf1_ring_bitset_() && c_std_test_leaf2_algo_fmt_();                                          // ==| || [A.2] SA_2      ||
}                                                                                                                    // | || [A.2] END_SA    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live 4-Signal Quad Catch/Throw/Tripwire Gate | AUDIT --> CLOSING ]----------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks compile-time OMNI_TRIPWIRE and live 4-Signal Quad gate for Block 5 main() verdict.            | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Maps Floor 2F driver audit verdicts cleanly onto +1/0/-1/-2 so CTest sees exact failure causes.     | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Chains OMNI_TRIPWIRE_GATE, OMNI_THROW_IF, OMNI_CLEAR_IF & OMNI_CATCH_OR over driver self-audit.     | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (4 suites clear) | 0=AWAIT (hold) | -1=ROLLBACK (v==RBK) | NULL=HALT (sa false/HALT)    | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Compile-Time Sealed-Mask Tripwire & Live 4-Signal Quad Driver Gate ]------------------------------- | || [A.3.1] QUAD_GT ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_STD_SEALED == OMNI_U_CONST(1)) && (OMNI_STD_MASK_ALL == OMNI_U_CONST(0x07)),                               // | || [A.3] WIRE_2    ||
    c_std_driver_sealed_wire,                                                                                        // | || [A.3] WIRE_3    ||
    "Tripwire: Standalone C std driver must verify Floor 2F 0x07 mask & SEALED=1"                                    // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/** @brief Evaluate C std verdict through 4-Signal Quad (+1, 0, -1, -2). */                                          // | || [A.3] DOC_TG    ||
OMNI_NODISCARD static inline int c_std_triad_gate(enum omnicode_c_std_verdict v) OMNI_NOEXCEPT {                     // | || [A.3] FN_TG     ||
  OMNI_TRIPWIRE_GATE(c_std_driver_self_audit(), (int)OMNI_CSTD_HALT);                                                // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(v == OMNI_CSTD_HALT, (int)OMNI_CSTD_HALT);                                                           // | || [A.3] TG_HALT   ||
  OMNI_THROW_IF(v == OMNI_CSTD_ROLLBACK, (int)OMNI_CSTD_ROLLBACK);                                                   // | || [A.3] TG_THROW  ||
  OMNI_CLEAR_IF(v == OMNI_CSTD_PROCEED, (int)OMNI_CSTD_PROCEED);                                                     // | || [A.3] TG_CLEAR  ||
  return OMNI_CATCH_OR(v == OMNI_CSTD_AWAIT, (int)OMNI_CSTD_AWAIT, (int)OMNI_CSTD_ROLLBACK);                       // ==| || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] END_TG    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR_MAP | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Maps Floor 2F probe verdicts 1-layer-up to VaultFS/Cornerstone & publishes DAR_MAP 1..4 pointers.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Localizes arena, ring/bitset, algo/fmt or Hub DAG regressions straight to shard error codes.        | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Binds 4-Signal Quad (0xF6/0xF5/0xF4/0xF3/0xF9) and 4 DAR_MAP entries covering T0.F2F.* cleanly.     | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (Floor 2F clear) | 0=AWAIT (hold/miss) | -1=ROLLBACK (0xF9) | NULL=HALT (0xF3/FF)       | || [A.4] T4_COND   ||
// || | ---[ A.4.1: 4-Signal Quad Mapping (0xF6 CLEAR / 0xF5 CATCH / 0xF4 THROW / 0xF3 TRIPWIRE) ]--------------------- | || [A.4.1] SIGNALS ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF4/F9/FB RBK) | NULL:TRIP (0xF3/FF)       | || [A.4] SIG_QUD   ||
// || | ---[ A.4.2: DAR_MAP 1..4 Fault Localization Ledger (data/abi/error_codes/std.toml T0.F2F.*) ]------------------ | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 | target=std/arena.h       | res=R20 | code=T0.F2F.ARENA.ZERO_HEAP_LOCK_BREACH | 0xF3        | || [A.4] DAR_VFY   ||
// || | DAR_MAP 2: sec=A.2 | target=std/ring_bitset.h | res=R10 | code=T0.F2F.RING_BITSET.CAPACITY_OR_BIT_BOUNDS | 0xF9 | || [A.4] DAR_VAL   ||
// || | DAR_MAP 3: sec=A.3 | target=std/algo_fmt.h    | res=R15 | code=T0.F2F.ALGO_FMT.FMT_BUFFER_TRUNCATED | 0xF9      | || [A.4] DAR_ASR   ||
// || | DAR_MAP 4: sec=A.4 | target=std/std.h         | res=R5  | code=T0.F2F.STD.UPSTREAM_OR_FRONTIER_FAULT | 0xF3     | || [A.4] DAR_EMR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Summary (Valid vs Sound Verdict) | Z=0 PROOF ]-------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes A.1..A.4 driver verification into a single VALID + SOUND Proof Sheet for Block 5.       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Confirms static pins, Leaves 0..2 + Hub Flight Cards, vectors & DAR map converge before exit 0.     | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Publishes live PROOF_SHEET verdict bound to C.3 PROOF_CARD and C.1 omni_c_std_test_is_ready().      | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid + Sound Convergence Proof Sheet ]------------------------------------------------------------ | || [A.5.1] SHEET   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & @audit_contract Handshake (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms standalone Floor 2F stdlib & sync checks pass across C and C++ compilers.     : || [A.6] HUMAN     ||
// ||   : For Systems Programmers & Architects: External SOUND Floor 2F DAR cell locking 11 static pins, 1 tripwire,    : || [A.6] ENGINE    ||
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
// || | - [class]   c_probe      : Standalone Floor 2F polyglot probe closing (PLAY->PROJECT->RECORD->COMMIT->WITNESS). | || [C.0] CLASS     ||
// || | - [C.1]     [PLAY] [EXEC]: omni_c_std_test_is_ready() & main() emitting TRACK0_C_STD_OK rev=5 mask=0x07.        | || [C.0] ITEM_1    ||
// || | - [C.2]     [PROJECT]    : 4 Safe-Stop T4 exits (Macro CPI- : Micro -SI) & Double/Triple-Rail reverse walk.     | || [C.0] ITEM_2    ||
// || | - [C.3]     [RECORD]     : PROOF_CARD, OMNI_C_STD_DRIVER_ID & OMNI_C_STD_TEST_SEALED latch.                     | || [C.0] ITEM_3    ||
// || | - [C.4]     [COMMIT]     : Commit Gate Law (pass_on/rest; non-zero exit on fault) & @closing_contract.          | || [C.0] ITEM_4    ||
// || | - [C.5]     [WITNESS]    : Dual-Audience WHY, 4 twin-rail witnesses & Triadic 3rd Key witness.                  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Readiness Probe & Standalone Polyglot Entrypoint | Z=+1 EXECUTION ]----------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Exports omni_c_std_test_is_ready() & main() gating all 4 suites + Leaves 0..2 & Hub readiness.      | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives CTest floor2_std one deterministic PASS/FAIL stdout witness token across 6 dialects.          | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Calls c_std_triad_gate(PROCEED) & readiness probe, returning 0 on +1:PROCEED else 1.                | || [C.1] DOC_HOW   ||
/** @brief Live Block 5 probe proving Floor 2F 0x07 mask, SEALED=1, Hub & Leaves 0..2 are ready. */                  // | || [C.1] DOC_RDY   ||
OMNI_NODISCARD static inline bool omni_c_std_test_is_ready(void) OMNI_NOEXCEPT {                                     // | || [C.1] FN_RDY    ||
  return (OMNI_STD_ACTIVE_MASK == OMNI_STD_MASK_ALL)                                                                 // | || [C.1] RDY_1     ||
      && (OMNI_STD_SEALED == OMNI_U_CONST(1))                                                                        // | || [C.1] RDY_2     ||
      && omni_arena_is_ready() && omni_ring_bitset_is_ready()                                                        // | || [C.1] RDY_3     ||
      && omni_algo_fmt_is_ready() && omni_std_is_ready();                                                          // ==| || [C.1] RDY_4     ||
}                                                                                                                    // | || [C.1] END_RDY   ||
/** @brief Execute standalone Floor 2F C/C++ std probe across 6 passes & 4 DAR suites. */                            // | || [C.1] DOC_MAIN  ||
int main(void) {                                                                                                     // | || [C.1] MAIN_FN   ||
  if ((c_std_triad_gate(OMNI_CSTD_PROCEED) != (int)OMNI_CSTD_PROCEED)                                                // | || [C.1] GATE_CK1  ||
      || !omni_c_std_test_is_ready()) {                                                                              // | || [C.1] GATE_CK2  ||
    (void)printf("TRACK0_C_STD_FAIL gate=-2\n");                                                                     // | || [C.1] ERR_PRN   ||
    return 1;                                                                                                        // | || [C.1] ERR_RET   ||
  }                                                                                                                  // | || [C.1] END_CHK   ||
  (void)printf(                                                                                                      // | || [C.1] OK_PRN1   ||
      "TRACK0_C_STD_OK rev=%u mask=0x%02X tip=0x%02X arena=OK sync=OK algo=OK fmt=OK\n",                             // | || [C.1] OK_PRN2   ||
      (unsigned)OMNI_STD_INTERFACE_REV,                                                                              // | || [C.1] OK_PRN3   ||
      (unsigned)OMNI_STD_ACTIVE_MASK,                                                                                // | || [C.1] OK_PRN4   ||
      (unsigned)OMNI_STD_TIP_MASK);                                                                                  // | || [C.1] OK_PRN5   ||
  return 0;                                                                                                          // | || [C.1] OK_RET    ||
}                                                                                                                    // | || [C.1] END_MAIN  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 outcomes and couples Macro CPI- clarity with Micro -SI driver control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures CTest distinguishes partial 0:AWAIT holds from -1:ROLLBACK failures or NULL:HALT aborts.    | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 documents Double-Rail CPI-<->-SI & Triple-Rail reverse walk.        | || [C.2] DOC_HOW   ||
// || | - proceed_pos1  : +1:PROCEED  ( 6 staged passes 0x00..0x07, Leaves 0..2 + Hub Cards & 6 C/C++ probes exit 0 )   | || [C.2] POS_1     ||
// || | - await_0       : 0:AWAIT     ( Partial stage {0x00..0x03}, empty pop, bsearch miss or fallback holds calmly )  | || [C.2] POS_2     ||
// || | - rollback_neg1 : -1:ROLLBACK ( Any arena, slab, SPSC, SeqLatch, sort, PRNG, fmt or STD5 mismatch exits 1 )     | || [C.2] POS_3     ||
// || | - halt_null     : NULL:HALT   ( Static ABI pin, tripwire, void rev or mandatory 0x08 lock breach aborts run )   | || [C.2] POS_4     ||
// || | - double_rail   : Macro CPI- (+1:CLEAR..NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) across Leaves 0..2+Hub.| || [C.2] DBL_RL    ||
// || | - triple_rail   : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler.         | || [C.2] TRP_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Driver Identity & Completion Latch | Z=0 RECORD ]---------------------------------+ || [C.3] RECORD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3, B.4] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                         | || [C.3] PC_REF    ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | BATONS=[ctest:floor2_std, verify/playtest_abi.rs, tests/system/bedrock]       | || [C.3] PC_BAT    ||
/** @brief Canonical Track 0 Floor 2F standalone std probe identity matching Block 1 @id. */                         // | || [C.3] DOC_ID    ||
#define OMNI_C_STD_DRIVER_ID "omnicode.track0.tests.unit.bedrock.c_std"                                              // | || [C.3] SEAL_ID   ||
/** @brief Compile-time standalone Floor 2F driver Block 5 completion latch (1 = sealed). */                         // | || [C.3] DOC_SL    ||
#define OMNI_C_STD_TEST_SEALED OMNI_U_CONST(1)                                                                       // | || [C.3] SEAL_FLAG ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Exits 0 strictly on +1:PROCEED (0x07 sealed & 4 suites clear); exits 1 on -1:ROLLBACK/NULL:HALT.  : || [C.4] LAW_1     ||
// ||   : @closing_contract class=c_probe | archetype=c_test_driver | role=test_driver | seal_macro=true                : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=false | extern_c_close=false           : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=main_exec | commit_mode=pass_on | witness_states=4            : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | no_leak=true                            : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Prints clear one-line confirmation once Floor 2F arenas, lock-free sync & algo/fmt     : || [C.5] HUMAN     ||
// ||   :   pass every golden and adversarial vector cleanly across all six compilers without heap allocations.         : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Consumers: Returns exit 0 and TRACK0_C_STD_OK banner to CTest and Rust suites.      : || [C.5] ENGINE    ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 6 standards, 6 passes & Leaves 0..2 + Hub Cards clear.       : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR/CATCH:AWAIT; partial stage, empty pop, bsearch miss or fallback held. : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- THROW:ROLLBACK; arena, slab, ring, sort, PRNG, fmt or STD5 fault exits 1.   : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; static pin, tripwire, void rev or lock breach aborts run.        : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Nehemiah 8:7 (open:WEB) [C51.109[00--0]]                                                 : || [C.5] THIRD_REF ||
// ||   :   "Also Jeshua, and Bani, and Sherebiah, Jamin, Akkub, Shabbethai, Hodiah, Maaseiah, Kelita, Azariah,"        : || [C.5] THIRD_TXT ||
// ||   :   "Jozabad, Hanan, Pelaiah, and the Levites, caused the people to understand the law: and the people [stood]" : || [C.5] THIRD_TX2 ||
// ||   :   "in their place."                                                                                           : || [C.5] THIRD_TX3 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
