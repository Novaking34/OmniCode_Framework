// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 2E Time Substrate Probe   | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 0x00..0x07 DAG, Leaves 0..2 & Hub Cards. | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Floor 2E probe brief.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/tests/unit/bedrock/time/c_time_test.c              | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.tests.unit.bedrock.c_time                                                        | || [M.2] ID        ||
// || | @group         track0.tests.unit                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 0 Floor 2E Verification - Standalone C/C++ Staged 3-Leaf Time Substrate Gate               | || [M.2] LAYER     ||
// || | @archetype     standalone_c_driver | c_probe | floor2e_time_verification                                        | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <hosted_probe> [ c_probe ] | Option A 143+1 LF = 144 B | Floor 2E Standalone Driver     | || [M.2] ONTOLOGY  ||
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
// || | @system        OmniCode Track 0 Floor 2E Traditional & Biblical Time Substrate Probe                            | || [M.4] SYSTEM    ||
// || | @role          Verify Floor 0 prelude + Staged Floor 2E time.h (0x00..0x07), Ticks, Calendar & Kairos Pacer     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (+1:STANDARD = 143+1 LF = 144 B; 6-Standard C/C++ CTest Matrix Verified)         | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | C99, C11, C17, C23, C++20, C++23 Standalone Binaries (-Werror -Wpedantic)            | || [M.5] PROFILE   ||
// || | @scale         O(1) stack-only checks across 6 passes, 8 masks, 128b mul_div, UTC/ISO, Chalakim & 64B Pacer     | || [M.5] SCALE     ||
// || | @wx_safe       false                                                                                            | || [M.5] WX_SAFE   ||
// || | @format        c_probe | reentrant_dag_stage_probe | 4x4_dar_audit                                              | || [EXT] FORMAT    ||
// || | @width_ladder  Ticks/128b/Chronos (0x01) -> Civil/ISO/Biblical Calendar (0x03) -> 64B Kairos/Still Pacer (0x07) | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT=0xF3/0xFC/0xFF | DRAG=0xFD | AWAIT=0xF5 | 0x00..0x07 leaves | 0x01..0x07 baton         | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests subsystem:c_time_probe subsystems:4 class:c_probe floor:2                           | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: bedrock/prelude.h, bedrock/time/time.h | out: CMake CTest floor2_time                        | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | || [M.6] INVAR 1   ||
// || |                2. Standalone Floor 2E Boundary: NEVER includes bedrock.h, registers.h, capabilities or readers. | || [M.6] INVAR 2   ||
// || |                3. Stages 6 passes 0x00..0x07 & exercises Traditional + Biblical golden vectors with zero heap.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Micah 7:11                                                                                     : || [Z:-1] KJV (0)  ||
// ||   :   "In the day that thy walls are to be built, in that day shall the decree be far removed."                   : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Jeremiah 30:11                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "For I am with you, says Yahweh, to save you: for I will make a full end of all the nations where I have"   : || [Z:-1] LIGHT    ||
// ||   :   "scattered you, but I will not make a full end of you; but I will correct you in measure, and will in no"   : || [Z:-1] LIGHT+   ||
// ||   :   "way leave you unpunished."                                                                                 : || [Z:-1] LIGHT++  ||
// ||   :   Coordinates: [C93.76[-++00]] (Micah 7:11) | [C80.238[+++00]] (Jeremiah 30:11) dual-witness anchor           : || [Z:-1] COORD    ||
// ||   : @principle     Prove staged 0x00..0x07 Floor 2E traditional and biblical time parity across all six builds    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:e6437da1c39d28f25e5dfabb:8d0186c3371c6d375c96764c3b3411445081bab37cf955a0      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Proves integer tick scaling, ISO-8601 UTC dates, Genesis 1:5 sunset Sabbaths,        : || [M.8] HUMAN     ||
// ||   :     Hebrew lunisolar feasts, and steady Kairos/Sabbath-rest pacing pass across six C and C++ compilers.       : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: External SOUND witness staging time.h across 6 passes (0x00..0x07)    : || [M.8] ENGINE    ||
// ||   :     and verifying Leaves 0..2 + Hub 8B/20B/128B PODs, 128b mul_div, Chalakim vectors & 64B pacer invariants.  : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_probe | modules=10 | tags=25 | seal=V2 | wx_safe=false | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, standalone Floor 2E probe posture & ALGO-02 V2 witness locked cleanly; yielding Static Hemisphere X.: || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Staged Floor 2E Intakes 0x00..0x07| [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Staged DAG | [O.2] Firewall | [O.3] Pins | [O.4] Verdict | [O.5..O.6] Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 2E Probe Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_probe : Standalone C99..C++23 Floor 2E probe (prelude.h + time.h + <stdio.h>; zero readers/regs).  | || [O.0] HOST_CLS  ||
// || | - [O.1]    6-Pass Monotonic DAG    : Steps time.h 0x00->0x07 + idempotent 0x01 + bare, capturing MASK/TIP/SEAL. | || [O.0] ITEM_1    ||
// || | - [O.2]    Hosted Test Firewall    : Mounts <stdio.h> strictly inside test driver; never mounts bedrock/regs.   | || [O.0] ITEM_2    ||
// || | - [O.3]    Rev 5 & Vector Pins     : Hoists all numeric constants, dates, Chalakim & pacer vectors from Block 3.| || [O.0] ITEM_3    ||
// || | - [O.4]    T4 Verdict Ontology     : Defines omnicode_c_tim_verdict (+1/0/-1/-2) matching Track 0 T4 rails.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate: Everyday/Systems lens & @intake_posture contract yielding to Block 3.      | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Staged 6-Pass Monotonic Time Inclusion (0x00 -> 0x01 -> 0x03 -> 0x07 -> 0x01 idemp -> bare) | STAGING ]+ || [O.1] STAGES    ||
// || | DOC: WHAT - Steps time.h across 6 passes and captures ACTIVE_MASK, TIP_MASK & SEALED at every single stage.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Proves re-entrant Floor 2E leaf loading advances single-tip frontier 0x00..0x04 and latches 0->1.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Mounts prelude.h first, then NEED_NONE..NEED_PACER, idempotent NEED_TICKS, and bare #include.       | || [O.1] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.1] PRELUDE   ||
#define OMNI_TIME_NEED_NONE 1                                                                                        // | || [O.1] NEED_NONE ||
#include "bedrock/time/time.h"                                                                                       // | || [O.1] PASS_00   ||
enum { OMNI_CTIM_S0_MASK = (unsigned)OMNI_TIME_ACTIVE_MASK };                                                        // | || [O.1] CAPT_00   ||
enum { OMNI_CTIM_S0_TIP = (unsigned)OMNI_TIME_TIP_MASK };                                                            // | || [O.1] TIP_00    ||
enum { OMNI_CTIM_S0_SEALED = (unsigned)OMNI_TIME_SEALED };                                                           // | || [O.1] SEAL_00   ||
#define OMNI_TIME_NEED_TICKS 1                                                                                       // | || [O.1] NEED_TCK  ||
#include "bedrock/time/time.h"                                                                                       // | || [O.1] PASS_01   ||
enum { OMNI_CTIM_S1_MASK = (unsigned)OMNI_TIME_ACTIVE_MASK };                                                        // | || [O.1] CAPT_01   ||
enum { OMNI_CTIM_S1_TIP = (unsigned)OMNI_TIME_TIP_MASK };                                                            // | || [O.1] TIP_01    ||
enum { OMNI_CTIM_S1_SEALED = (unsigned)OMNI_TIME_SEALED };                                                           // | || [O.1] SEAL_01   ||
#define OMNI_TIME_NEED_CALENDAR 1                                                                                    // | || [O.1] NEED_CAL  ||
#include "bedrock/time/time.h"                                                                                       // | || [O.1] PASS_03   ||
enum { OMNI_CTIM_S2_MASK = (unsigned)OMNI_TIME_ACTIVE_MASK };                                                        // | || [O.1] CAPT_03   ||
enum { OMNI_CTIM_S2_TIP = (unsigned)OMNI_TIME_TIP_MASK };                                                            // | || [O.1] TIP_03    ||
enum { OMNI_CTIM_S2_SEALED = (unsigned)OMNI_TIME_SEALED };                                                           // | || [O.1] SEAL_03   ||
#define OMNI_TIME_NEED_PACER 1                                                                                       // | || [O.1] NEED_PCR  ||
#include "bedrock/time/time.h"                                                                                       // | || [O.1] PASS_07   ||
enum { OMNI_CTIM_S3_MASK = (unsigned)OMNI_TIME_ACTIVE_MASK };                                                        // | || [O.1] CAPT_07   ||
enum { OMNI_CTIM_S3_TIP = (unsigned)OMNI_TIME_TIP_MASK };                                                            // | || [O.1] TIP_07    ||
enum { OMNI_CTIM_S3_SEALED = (unsigned)OMNI_TIME_SEALED };                                                           // | || [O.1] SEAL_07   ||
#define OMNI_TIME_NEED_TICKS 1                                                                                       // | || [O.1] NEED_IDM  ||
#include "bedrock/time/time.h"                                                                                       // | || [O.1] PASS_IDM  ||
enum { OMNI_CTIM_S4_MASK = (unsigned)OMNI_TIME_ACTIVE_MASK };                                                        // | || [O.1] CAPT_IDM  ||
enum { OMNI_CTIM_S4_TIP = (unsigned)OMNI_TIME_TIP_MASK };                                                            // | || [O.1] TIP_IDM   ||
enum { OMNI_CTIM_S4_SEALED = (unsigned)OMNI_TIME_SEALED };                                                           // | || [O.1] SEAL_IDM  ||
#include "bedrock/time/time.h"                                                                                       // | || [O.1] PASS_BAR  ||
enum { OMNI_CTIM_S5_MASK = (unsigned)OMNI_TIME_ACTIVE_MASK };                                                        // | || [O.1] CAPT_BAR  ||
enum { OMNI_CTIM_S5_TIP = (unsigned)OMNI_TIME_TIP_MASK };                                                            // | || [O.1] TIP_BAR   ||
enum { OMNI_CTIM_S5_SEALED = (unsigned)OMNI_TIME_SEALED };                                                           // | || [O.1] SEAL_BAR  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Hosted Verification Firewall & Console Output Header | Z=0 FIREWALL ]----------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Includes hosted <stdio.h> strictly after all 6 staged time.h passes finish freestanding mount.      | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Floor 2E headers 100% freestanding while letting CTest read TRACK0_C_TIME_OK cleanly.         | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Imports <stdio.h> inside test driver only; never includes bedrock.h, registers.h or readers.        | || [O.2] DOC_HOW   ||
#include <stdio.h>                                                                                                   // | || [O.2] STDIO_H   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Standalone Floor 2E Expected Bounds, Vectors & Canary Pins | Z=0 AXIOMS ]------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Hoists all numeric constants, ticks, ISO dates, Chalakim & pacer vectors out of Block 3 completely. | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates magic literals in Block 3 and keeps all 6 C/C++ compiler checks strictly self-documenting| || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Pins Rev 5, Traditional + Biblical golden witnesses, lengths, bounds & fault-injection canaries.    | || [O.3] DOC_HOW   ||
/** @brief Standalone Floor 2E time driver ABI revision pin (Rev 5). */                                              // | || [O.3] DOC_REV   ||
#define OMNI_C_TIM_TEST_REV OMNI_U_CONST(5)                                                                          // | || [PIN] REV=5     ||
#define OMNI_CTIM_BAD_SRC_RAW ((int)99)                                                                              // | || [PIN] BAD_SRC   ||
#define OMNI_CTIM_HUB_CANARY_REV ((uint16_t)OMNI_TIME_STALE_REV_HI)                                                  // | || [PIN] HUB_CNY   ||
#define OMNI_CTIM_LEAF_CANARY_REV ((uint16_t)OMNI_U_CONST(99))                                                       // | || [PIN] LF_CNY    ||
/** @brief Leaf 0 ticks.h golden vector constants (128b mul_div, @-6 delta, chronos & lenses). */                    // | || [O.3] DOC_TCK   ||
#define OMNI_CTIM_U64_MAX ((uint64_t)0xFFFFFFFFFFFFFFFFULL)                                                          // | || [PIN] U64_MAX   ||
#define OMNI_CTIM_U64_TWO ((uint64_t)2ULL)                                                                           // | || [PIN] U64_2     ||
#define OMNI_CTIM_KHZ_1M ((uint32_t)1000000UL)                                                                       // | || [PIN] KHZ_1M    ||
#define OMNI_CTIM_KHZ_1K ((uint32_t)1000UL)                                                                          // | || [PIN] KHZ_1K    ||
#define OMNI_CTIM_TK_5000 ((uint64_t)5000ULL)                                                                        // | || [PIN] TK_5K     ||
#define OMNI_CTIM_TK_12000 ((uint64_t)12000ULL)                                                                      // | || [PIN] TK_12K    ||
#define OMNI_CTIM_TK_7000 ((uint64_t)7000ULL)                                                                        // | || [PIN] TK_7K     ||
#define OMNI_CTIM_NS_5M ((uint64_t)5000000ULL)                                                                       // | || [PIN] NS_5M     ||
#define OMNI_CTIM_US_5K ((uint64_t)5000ULL)                                                                          // | || [PIN] US_5K     ||
#define OMNI_CTIM_MS_5 ((uint64_t)5ULL)                                                                              // | || [PIN] MS_5      ||
#define OMNI_CTIM_WORLD_OFF ((int64_t)1700000000000000000LL)                                                         // | || [PIN] WLD_OFF   ||
#define OMNI_CTIM_WORLD_EXP ((int64_t)1700000000005000000LL)                                                         // | || [PIN] WLD_EXP   ||
#define OMNI_CTIM_HZ_NOW ((uint64_t)1000ULL)                                                                         // | || [PIN] HZ_NOW    ||
#define OMNI_CTIM_HZ_PAST ((uint64_t)500ULL)                                                                         // | || [PIN] HZ_PAST   ||
#define OMNI_CTIM_HZ_FUT ((uint64_t)1500ULL)                                                                         // | || [PIN] HZ_FUT    ||
#define OMNI_CTIM_LENS_BAD ((int8_t)2)                                                                               // | || [PIN] LNS_BAD   ||
#define OMNI_CTIM_LENS_MAX ((uint8_t)8U)                                                                             // | || [PIN] LNS_8     ||
#define OMNI_CTIM_I64_MAX_S ((int64_t)9223372036854775807LL)                                                         // | || [PIN] I64_MAX   ||
/** @brief Leaf 1 calendar.h civil UTC, ISO-8601, Chalakim lunisolar, sunset & era vectors. */                       // | || [O.3] DOC_CAL   ||
#define OMNI_CTIM_YR_1970 ((int32_t)1970)                                                                            // | || [PIN] YR_1970   ||
#define OMNI_CTIM_YR_1969 ((int32_t)1969)                                                                            // | || [PIN] YR_1969   ||
#define OMNI_CTIM_YR_2000 ((int32_t)2000)                                                                            // | || [PIN] YR_2000   ||
#define OMNI_CTIM_YR_1900 ((int32_t)1900)                                                                            // | || [PIN] YR_1900   ||
#define OMNI_CTIM_YR_2026 ((int32_t)2026)                                                                            // | || [PIN] YR_2026   ||
#define OMNI_CTIM_MO_FEB ((uint8_t)2U)                                                                               // | || [PIN] MO_FEB    ||
#define OMNI_CTIM_MO_APR ((uint8_t)4U)                                                                               // | || [PIN] MO_APR    ||
#define OMNI_CTIM_MO_DEC ((uint8_t)12U)                                                                              // | || [PIN] MO_DEC    ||
#define OMNI_CTIM_DY_14 ((uint8_t)14U)                                                                               // | || [PIN] DY_14     ||
#define OMNI_CTIM_DY_29 ((uint8_t)29U)                                                                               // | || [PIN] DY_29     ||
#define OMNI_CTIM_DY_31 ((uint8_t)31U)                                                                               // | || [PIN] DY_31     ||
#define OMNI_CTIM_HR_23 ((uint8_t)23U)                                                                               // | || [PIN] HR_23     ||
#define OMNI_CTIM_MS_59 ((uint8_t)59U)                                                                               // | || [PIN] MS_59     ||
#define OMNI_CTIM_NS_123 ((uint32_t)123456789UL)                                                                     // | || [PIN] NS_123    ||
#define OMNI_CTIM_WD_THU ((uint8_t)4U)                                                                               // | || [PIN] WD_THU    ||
#define OMNI_CTIM_WD_FRI6 ((uint8_t)6U)                                                                              // | || [PIN] WD_FRI6   ||
#define OMNI_CTIM_WD_SHB7 ((uint8_t)7U)                                                                              // | || [PIN] WD_SHB7   ||
#define OMNI_CTIM_SH_12 ((uint8_t)12U)                                                                               // | || [PIN] SH_12     ||
#define OMNI_CTIM_WP_11 ((uint8_t)0x11U)                                                                             // | || [PIN] WP_11     ||
#define OMNI_CTIM_SUNSET_18 ((uint8_t)18U)                                                                           // | || [PIN] SUN_18    ||
#define OMNI_CTIM_SUNSET_BAD ((uint8_t)23U)                                                                          // | || [PIN] SUN_BAD   ||
#define OMNI_CTIM_ISO_1969 "1969-12-31T23:59:59.123456789Z"                                                          // | || [PIN] ISO_69    ||
#define OMNI_CTIM_ISO_1969S "1969-12-31T23:59:59Z"                                                                   // | || [PIN] ISO_69S   ||
#define OMNI_CTIM_ISO_BAD29 "1900-02-29T00:00:00Z"                                                                   // | || [PIN] ISO_1900  ||
#define OMNI_CTIM_ISO_FRIPRE "2026-12-18T17:59:59Z"                                                                  // | || [PIN] ISO_FPR   ||
#define OMNI_CTIM_AM_5782 ((int32_t)5782)                                                                            // | || [PIN] AM_5782   ||
#define OMNI_CTIM_AM_5786 ((int32_t)5786)                                                                            // | || [PIN] AM_5786   ||
#define OMNI_CTIM_AM_5787 ((int32_t)5787)                                                                            // | || [PIN] AM_5787   ||
#define OMNI_CTIM_LEN_5786 ((uint16_t)354U)                                                                          // | || [PIN] LEN_5786  ||
#define OMNI_CTIM_CM_NISAN_5786 ((uint8_t)7U)                                                                        // | || [PIN] CM_NIS7   ||
#define OMNI_CTIM_SHM_7 ((uint8_t)7U)                                                                                // | || [PIN] SHM_7     ||
#define OMNI_CTIM_PRP_1260 ((uint64_t)1260ULL)                                                                       // | || [PIN] PRP_1260  ||
#define OMNI_CTIM_PRP_42 ((uint64_t)42ULL)                                                                           // | || [PIN] PRP_42    ||
#define OMNI_CTIM_ERA_S1 ((int64_t)100LL)                                                                            // | || [PIN] ERA_100   ||
#define OMNI_CTIM_ERA_E1 ((int64_t)250LL)                                                                            // | || [PIN] ERA_250   ||
#define OMNI_CTIM_ERA_S2 ((int64_t)200LL)                                                                            // | || [PIN] ERA_200   ||
#define OMNI_CTIM_ERA_E2 ((int64_t)400LL)                                                                            // | || [PIN] ERA_400   ||
#define OMNI_CTIM_ERA_S3 ((int64_t)300LL)                                                                            // | || [PIN] ERA_300   ||
#define OMNI_CTIM_ERA_ID2 ((uint32_t)2UL)                                                                            // | || [PIN] ERA_ID2   ||
#define OMNI_CTIM_ISO_SHRT ((size_t)10U)                                                                             // | || [PIN] ISO_S10   ||
/** @brief Leaf 2 pacer.h 64B accumulator, Q16 alpha, Kairos, Sabbath <still> & watchdog pins. */                    // | || [O.3] DOC_PCR   ||
#define OMNI_CTIM_STP_10MS_US ((uint32_t)10000UL)                                                                    // | || [PIN] STP_10K   ||
#define OMNI_CTIM_DLT_50MS ((uint16_t)50U)                                                                           // | || [PIN] DLT_50    ||
#define OMNI_CTIM_WDG_2 ((uint16_t)2U)                                                                               // | || [PIN] WDG_2     ||
#define OMNI_CTIM_SUB_4 ((uint8_t)4U)                                                                                // | || [PIN] SUB_4     ||
#define OMNI_CTIM_KDB_50 ((uint8_t)50U)                                                                              // | || [PIN] KDB_50    ||
#define OMNI_CTIM_T0_1S ((uint64_t)1000000000ULL)                                                                    // | || [PIN] T0_1S     ||
#define OMNI_CTIM_T1_25MS ((uint64_t)1025000000ULL)                                                                  // | || [PIN] T1_25M    ||
#define OMNI_CTIM_STEPS_2 ((uint64_t)2ULL)                                                                           // | || [PIN] STP_2     ||
#define OMNI_CTIM_STEP_10MS_NS ((uint64_t)10000000ULL)                                                               // | || [PIN] S10M_NS   ||
#define OMNI_CTIM_ALP_500 ((uint16_t)500U)                                                                           // | || [PIN] ALP_500   ||
#define OMNI_CTIM_AQ16_HALF ((uint32_t)32768UL)                                                                      // | || [PIN] AQ16_HF   ||
#define OMNI_CTIM_DRG_30MS_NS ((uint64_t)30000000ULL)                                                                // | || [PIN] DRG_30M   ||
#define OMNI_CTIM_OVS_4MS_NS ((uint64_t)4000000ULL)                                                                  // | || [PIN] OVS_4M    ||
#define OMNI_CTIM_REST_T ((uint64_t)90000000000ULL)                                                                  // | || [PIN] RST_90S   ||
#define OMNI_CTIM_POST_T ((uint64_t)90010000000ULL)                                                                  // | || [PIN] PST_90S   ||
#define OMNI_CTIM_STL1_T ((uint64_t)90200000000ULL)                                                                  // | || [PIN] STL_1     ||
#define OMNI_CTIM_STL2_T ((uint64_t)90400000000ULL)                                                                  // | || [PIN] STL_2     ||
#define OMNI_CTIM_DL_5K ((uint64_t)5000ULL)                                                                          // | || [PIN] DL_5K     ||
#define OMNI_CTIM_DL_10K ((uint64_t)10000ULL)                                                                        // | || [PIN] DL_10K    ||
#define OMNI_CTIM_DL_10001 ((uint64_t)10001ULL)                                                                      // | || [PIN] DL_10K1   ||
#define OMNI_CTIM_BACK_T ((uint64_t)10ULL)                                                                           // | || [PIN] BCK_10    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Standalone Test Quad-State T4 Verdict Enum | Z=0 ONTOLOGY ]--------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Declares quad-state omnicode_c_tim_verdict (+1/0/-1/-2) shared across Block 3..5 driver gates.      | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps CTest driver failures cleanly split into rollback (-1) vs critical tripwire halt (-2).        | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Maps PROCEED=1, AWAIT=0, ROLLBACK=-1, HALT=-2 onto Block 4 4-Signal Quad triad_gate.                | || [O.4] DOC_HOW   ||
/** @brief Quad-state verdict codes for standalone C/C++ Floor 2E time test driver. */                               // | || [O.4] DOC_ENUM  ||
enum omnicode_c_tim_verdict {                                                                                        // | || [O.4] EN_VERD   ||
  OMNI_CTIM_PROCEED = 1,                                                                                             // | || [+1] PROCEED    ||
  OMNI_CTIM_AWAIT = 0,                                                                                               // | || [0] AWAIT       ||
  OMNI_CTIM_ROLLBACK = -1,                                                                                           // | || [-1] ROLLBACK   ||
  OMNI_CTIM_HALT = -2                                                                                                // | || [NULL] HALT     ||
};                                                                                                                   // | || [O.4] EN_CLOSE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.5 MODEL||
// ||   : For Everyday Builders: Loads each Floor 2E time layer step by step, then proves tick scaling, civil UTC       : || [O.5] HUMAN     ||
// ||   :   dates, biblical sunset Sabbaths, Hebrew feasts, and steady Kairos/Sabbath-rest pacing pass every check.     : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Standalone hosted C/C++ probe capturing 6 staged time.h passes and      : || [O.5] ENGINE    ||
// ||   :   verifying 4/8 DAG coherence, 128B spec table, Twin-Rail Flight Cards & Traditional + Biblical golden sets.  : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_probe | wx_safe=false | zero_deps=false | zero_heap=true | freestanding=false         : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=false | asm_safe=false | width_ceiling=143 | record_bytes=144       : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Standalone Floor 2E probe intake settled; yielding cleanly across OPENING --> BODY.                           : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Four Floor 2E Time Test Suites            | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Hub+DAG | [B.2] Leaf 0 Ticks | [B.3] Leaf 1 Cal | [B.4] Leaf 2 Pacer | B.5      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Suite Map (class=c_probe | B.0 -> B.1..B.4 -> B.5) | Z=0 MAP ]------------------------+ || [B.0] ORG CHART ||
// || | - [class]  c_probe    : Four zero-heap standalone suites covering Hub + Leaves 0..2 (zero bare literals).       | || [B.0] HOST_CLS  ||
// || | - [B.1]    [Square]   : 6 staged passes (0x00..0x07), 8-mask sweep, 128B table, Hub Flight Cards & canaries.    | || [B.0] ITEM_1    ||
// || | - [B.2]    <Triangle> : Leaf 0 128b mul_div, kHz scaling, @-6 delta, 24B <chronos>, [0..now] horizon & 9 lens.  | || [B.0] ITEM_2    ||
// || | - [B.3]    {Circle}   : Leaf 1 Hinnant UTC, negative ISO-8601, Chalakim AM/Pesach, sunset Sabbath, watches/era. | || [B.0] ITEM_3    ||
// || | - [B.4]    {Circle}   : Leaf 2 64B pacer, Q16/permille alpha, <kairos> 0xFD/F6/F5, Sabbath <still> & 0xFC.      | || [B.0] ITEM_4    ||
// || | - [B.5]    {Circle}   : Dual-Audience WHY & @body_contract yielding cleanly to Block 4 QA bench.                | || [B.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Suite 1 - Staged 6-Pass DAG Climb, 8-Mask Sweep, 128B Table & Hub Cards | Z=0 HUB ]-----------+ || [B.1] HUB_SUITE ||
// || | DOC: WHAT - Verifies 6 staged passes, 4/8 DAG coherence, 128B spec table, Hub execute_from() & canary safety.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees monotonic Floor 2E climbs, HALT-over-Null-Sink dominance & zero mutation on fault.       | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Checks captured S0..S5 enums, sweeps masks 0..7 + OOB 8 & exercises all 4 T4 states on Hub cards.   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Staged 0x00..0x07 Capture, 4/8 DAG Sweep, 128B Table & Hub Execute Gate ]-------------------------- | || [B.1.1] HUB_CHK ||
/** @brief Internal fixed-length ASCII equality helper (zero libc <string.h> dependency). */                         // | || [B.1] DOC_EQ    ||
OMNI_NODISCARD static inline bool c_tim_streq_(                                                                      // | || [B.1] FN_EQ1    ||
    const char *a, const char *b, size_t n) OMNI_NOEXCEPT {                                                          // | || [B.1] FN_EQ2    ||
  size_t i = 0U;                                                                                                     // | || [B.1] EQ_I      ||
  for (i = 0U; i < n; ++i) {                                                                                         // | || [B.1] EQ_LP     ||
    if (a[i] != b[i]) { return false; }                                                                              // | || [B.1] EQ_NE     ||
  }                                                                                                                  // | || [B.1] EQ_ELP    ||
  return true;                                                                                                     // ==| || [B.1] EQ_OK     ||
}                                                                                                                    // | || [B.1] END_EQ    ||
/** @brief Suite 1: verify 6 staged passes, 4/8 DAG masks, 128B spec table & Hub Flight Cards. */                    // | || [B.1] DOC_S1    ||
OMNI_NODISCARD static inline bool c_tim_test_staged_and_hub_(void) OMNI_NOEXCEPT {                                   // | || [B.1] FN_S1     ||
  const omnicode_time_cfg_t full = OMNI_TIME_DEFAULT_CFG;                                                            // | || [B.1] FULL      ||
  omnicode_time_cfg_t part = OMNI_TIME_DEFAULT_CFG;                                                                  // | || [B.1] PART      ||
  omnicode_time_cfg_t void_c = OMNI_TIME_DEFAULT_CFG;                                                                // | || [B.1] VOID      ||
  omnicode_time_cfg_t bad_c = OMNI_TIME_DEFAULT_CFG;                                                                 // | || [B.1] BAD       ||
  omnicode_time_cfg_t out_c = OMNI_TIME_DEFAULT_CFG;                                                                 // | || [B.1] OUT_C     ||
  omnicode_time_hub_source_t out_s = OMNI_TIME_SRC_DATA;                                                             // | || [B.1] OUT_S     ||
  omnicode_time_flight_card_t card;                                                                                  // | || [B.1] CARD      ||
  omnicode_time_spec_table_t stbl;                                                                                   // | || [B.1] STBL      ||
  unsigned int m = 0U;                                                                                               // | || [B.1] M         ||
  unsigned int coh = 0U;                                                                                             // | || [B.1] COH       ||
  const volatile int bad_raw = OMNI_CTIM_BAD_SRC_RAW;                                                                // | || [B.1] BAD_RAW   ||
  if ((OMNI_CTIM_S0_MASK != OMNI_TIME_MASK_NONE)                                                                     // | || [B.1] S0_1      ||
      || (OMNI_CTIM_S0_TIP != OMNI_TIME_MASK_NONE) || (OMNI_CTIM_S0_SEALED != 0U)                                    // | || [B.1] S0_2      ||
      || (OMNI_CTIM_S1_MASK != OMNI_TIME_MASK_TICKS)                                                                 // | || [B.1] S1_1      ||
      || (OMNI_CTIM_S1_TIP != OMNI_TIME_BIT_TICKS) || (OMNI_CTIM_S1_SEALED != 0U)                                    // | || [B.1] S1_2      ||
      || (OMNI_CTIM_S2_MASK != OMNI_TIME_MASK_CALENDAR)                                                              // | || [B.1] S2_1      ||
      || (OMNI_CTIM_S2_TIP != OMNI_TIME_BIT_CALENDAR) || (OMNI_CTIM_S2_SEALED != 0U)                                 // | || [B.1] S2_2      ||
      || (OMNI_CTIM_S3_MASK != OMNI_TIME_MASK_ALL)                                                                   // | || [B.1] S3_1      ||
      || (OMNI_CTIM_S3_TIP != OMNI_TIME_BIT_PACER) || (OMNI_CTIM_S3_SEALED != 1U)                                    // | || [B.1] S3_2      ||
      || (OMNI_CTIM_S4_MASK != OMNI_TIME_MASK_ALL) || (OMNI_CTIM_S4_SEALED != 1U)                                    // | || [B.1] S4_1      ||
      || (OMNI_CTIM_S5_MASK != OMNI_TIME_MASK_ALL) || (OMNI_CTIM_S5_SEALED != 1U)) {                                 // | || [B.1] S5_1      ||
    return false;                                                                                                    // | || [B.1] STG_ERR   ||
  }                                                                                                                  // | || [B.1] ESTG      ||
  if (!omni_time_all_stages_ready() || !omni_time_self_audit()                                                       // | || [B.1] RDY_1     ||
      || (omni_time_active_leaf_count() != (uint8_t)OMNI_TIME_LEAF_COUNT)) {                                         // | || [B.1] RDY_2     ||
    return false;                                                                                                    // | || [B.1] RDY_ERR   ||
  }                                                                                                                  // | || [B.1] ERDY      ||
  for (m = 0U; m < (unsigned int)OMNI_TIME_MASK_SPACE; ++m) {                                                        // | || [B.1] LP_M      ||
    if (omni_time_mask_is_coherent(m)) { ++coh; }                                                                    // | || [B.1] INC_C     ||
  }                                                                                                                  // | || [B.1] ELP_M     ||
  if ((coh != (unsigned int)OMNI_TIME_COHERENT_STATES)                                                               // | || [B.1] COH_CK    ||
      || omni_time_mask_is_coherent((unsigned int)OMNI_TIME_BAD_MASK_OOB)                                            // | || [B.1] OOB_CK    ||
      || (omni_time_orch_triad_gate(OMNI_TIME_MASK_ALL) != 1)                                                        // | || [B.1] GT_07     ||
      || (omni_time_orch_triad_gate(OMNI_TIME_MASK_CALENDAR) != 0)                                                   // | || [B.1] GT_03     ||
      || (omni_time_orch_triad_gate((unsigned int)OMNI_TIME_BAD_NO_TICKS) != -1)) {                                  // | || [B.1] GT_B06    ||
    return false;                                                                                                    // | || [B.1] DAG_ERR   ||
  }                                                                                                                  // | || [B.1] EDAG      ||
  if ((omni_time_table_fallback(&stbl) != OMNI_TIME_HUB_PROCEED)                                                     // | || [B.1] TBL_1     ||
      || (omni_time_table_validate(&stbl) != OMNI_TIME_HUB_PROCEED)                                                  // | || [B.1] TBL_2     ||
      || (omni_time_table_eval_from(&stbl, OMNI_TIME_SRC_DATA, &full, OMNI_TIME_SRC_DATA,                            // | || [B.1] TBL_3A    ||
                                    &out_c, &out_s) != OMNI_TIME_HUB_PROCEED)) {                                     // | || [B.1] TBL_3B    ||
    return false;                                                                                                    // | || [B.1] TBL_ERR   ||
  }                                                                                                                  // | || [B.1] ETBL      ||
  if ((omni_time_execute_from(&full, OMNI_TIME_SRC_DATA, &out_c, &out_s, &card)                                      // | || [B.1] EX_P1     ||
       != OMNI_TIME_HUB_PROCEED)                                                                                     // | || [B.1] EX_P2     ||
      || (out_s != OMNI_TIME_SRC_DATA) || (card.commit_ok != 1U)                                                     // | || [B.1] EX_P3     ||
      || (card.baton_mask != (uint8_t)OMNI_TIME_MASK_ALL)) {                                                         // | || [B.1] EX_P4     ||
    return false;                                                                                                    // | || [B.1] EX_PERR   ||
  }                                                                                                                  // | || [B.1] EEXP      ||
  if ((omni_time_execute_from(&full, OMNI_TIME_SRC_CONFIG, &out_c, &out_s, &card)                                    // | || [B.1] EX_C1     ||
       != OMNI_TIME_HUB_AWAIT)                                                                                       // | || [B.1] EX_C2     ||
      || (out_s != OMNI_TIME_SRC_CONFIG)                                                                             // | || [B.1] EX_C3     ||
      || (omni_time_execute_from(&full, OMNI_TIME_SRC_CONFIG_DATA, &out_c, &out_s, &card)                            // | || [B.1] EX_CD1    ||
          != OMNI_TIME_HUB_AWAIT)                                                                                    // | || [B.1] EX_CD2    ||
      || (out_s != OMNI_TIME_SRC_CONFIG_DATA)) {                                                                     // | || [B.1] EX_CD3    ||
    return false;                                                                                                    // | || [B.1] EX_CERR   ||
  }                                                                                                                  // | || [B.1] EEXC      ||
  part.def_mask = (uint8_t)OMNI_TIME_MASK_CALENDAR;                                                                  // | || [B.1] PT_SET    ||
  if ((omni_time_execute(&part, &out_c, &out_s, &card) != OMNI_TIME_HUB_AWAIT)                                       // | || [B.1] PT_EX     ||
      || (omni_time_execute((const omnicode_time_cfg_t *)OMNI_NULL, &out_c, &out_s, &card)                           // | || [B.1] NL_EX     ||
          != OMNI_TIME_HUB_AWAIT)) {                                                                                 // | || [B.1] NL_EQ     ||
    return false;                                                                                                    // | || [B.1] PT_ERR    ||
  }                                                                                                                  // | || [B.1] EPT       ||
  void_c.interface_rev = (uint16_t)OMNI_TIME_VOID_REV;                                                               // | || [B.1] VD_SET    ||
  bad_c.def_mask = (uint8_t)OMNI_TIME_BAD_CAL_ONLY;                                                                  // | || [B.1] BD_SET    ||
  out_c.interface_rev = OMNI_CTIM_HUB_CANARY_REV;                                                                    // | || [B.1] CNY_C     ||
  out_s = OMNI_TIME_SRC_DATA;                                                                                        // | || [B.1] CNY_S     ||
  if ((omni_time_execute(&void_c, &out_c, &out_s, &card) != OMNI_TIME_HUB_HALT)                                      // | || [B.1] VD_EX     ||
      || (out_c.interface_rev != OMNI_CTIM_HUB_CANARY_REV)                                                           // | || [B.1] VD_CNY    ||
      || (omni_time_execute(&void_c, (omnicode_time_cfg_t *)OMNI_NULL, &out_s, &card)                                // | || [B.1] VD_NUL1   ||
          != OMNI_TIME_HUB_HALT)                                                                                     // | || [B.1] VD_NUL2   ||
      || (omni_time_execute(&bad_c, &out_c, &out_s, &card) != OMNI_TIME_HUB_ROLLBACK)                                // | || [B.1] BD_EX     ||
      || (out_c.interface_rev != OMNI_CTIM_HUB_CANARY_REV)                                                           // | || [B.1] BD_CNY    ||
      || (omni_time_execute_from(&full, (omnicode_time_hub_source_t)bad_raw,                                         // | || [B.1] BS_1      ||
                                 &out_c, &out_s, &card) != OMNI_TIME_HUB_ROLLBACK)) {                                // | || [B.1] BS_2      ||
    return false;                                                                                                    // | || [B.1] FLT_ERR   ||
  }                                                                                                                  // | || [B.1] EFLT      ||
  return true;                                                                                                     // ==| || [B.1] S1_OK     ||
}                                                                                                                    // | || [B.1] END_S1    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Suite 2 - Leaf 0 Ticks (128b Mul-Div, @-6 Delta, 24B <chronos> & 9 Lenses) | Z=0 TICKS ]----+ || [B.2] TICKS_ST  ||
// || | DOC: WHAT - Verifies 32b-limb 128b mul_div, kHz conversions, @-6 delta, 24B <chronos>, horizon & 9 lenses.      | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms zero __int128 overflow traps, backwards clock rejection & exact 3x3 Temporal Lens grid.    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Runs golden vectors, u64_max edges, overflow/zero-den traps, <chronos> & Leaf 0 provenance cards.   | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Leaf 0 128b Mul-Div, Scaling, Chronos, Horizon, Lenses & Provenance Checks ]----------------------- | || [B.2.1] TCK_CHK ||
/** @brief Suite 2: verify Leaf 0 128b mul_div, @-6 delta, 24B <chronos>, horizon & 9 lenses. */                     // | || [B.2] DOC_S2    ||
OMNI_NODISCARD static inline bool c_tim_test_leaf0_ticks_(void) OMNI_NOEXCEPT {                                      // | || [B.2] FN_S2     ||
  uint64_t q = OMNI_TICKS_CANARY_U64;                                                                                // | || [B.2] Q         ||
  uint64_t dl_rem = OMNI_TICKS_CANARY_U64;                                                                           // | || [B.2] DL_REM    ||
  bool dl_exp = false;                                                                                               // | || [B.2] DL_EXP    ||
  int64_t ep = 0LL;                                                                                                  // | || [B.2] EP        ||
  uint8_t lid = 0U;                                                                                                  // | || [B.2] LID       ||
  int8_t f = -1;                                                                                                     // | || [B.2] F         ||
  int8_t a = -1;                                                                                                     // | || [B.2] A         ||
  uint8_t exp_lid = 0U;                                                                                              // | || [B.2] ELID      ||
  omnicode_chronos_clock_t clk;                                                                                      // | || [B.2] CLK       ||
  const omnicode_ticks_cfg_t full = OMNI_TICKS_DEFAULT_CFG;                                                          // | || [B.2] FULL      ||
  omnicode_ticks_cfg_t out_c = OMNI_TICKS_DEFAULT_CFG;                                                               // | || [B.2] OUT_C     ||
  omnicode_ticks_source_t out_s = OMNI_TICKS_SRC_DATA;                                                               // | || [B.2] OUT_S     ||
  omnicode_ticks_flight_card_t card;                                                                                 // | || [B.2] CARD      ||
  if ((omni_mul_div_u64(OMNI_TICKS_VEC_BIG_VAL, OMNI_TICKS_VEC_BIG_NUM,                                              // | || [B.2] MD_1A     ||
                        OMNI_TICKS_VEC_BIG_DEN, &q) != OMNI_TICKS_PROCEED)                                           // | || [B.2] MD_1B     ||
      || (q != OMNI_TICKS_VEC_BIG_VAL)                                                                               // | || [B.2] MD_1C     ||
      || (omni_mul_div_u64(OMNI_CTIM_U64_MAX, 1ULL, 1ULL, &q) != OMNI_TICKS_PROCEED)                                 // | || [B.2] MD_2A     ||
      || (q != OMNI_CTIM_U64_MAX)                                                                                    // | || [B.2] MD_2B     ||
      || (omni_mul_div_u64(OMNI_CTIM_U64_MAX, OMNI_CTIM_U64_MAX, OMNI_CTIM_U64_MAX, &q)                              // | || [B.2] MD_3A     ||
          != OMNI_TICKS_PROCEED)                                                                                     // | || [B.2] MD_3B     ||
      || (q != OMNI_CTIM_U64_MAX)) {                                                                                 // | || [B.2] MD_3C     ||
    return false;                                                                                                    // | || [B.2] MD_ERR    ||
  }                                                                                                                  // | || [B.2] EMD       ||
  q = OMNI_TICKS_CANARY_U64;                                                                                         // | || [B.2] CNY_1     ||
  if ((omni_mul_div_u64(OMNI_CTIM_U64_MAX, OMNI_CTIM_U64_TWO, 1ULL, &q) != OMNI_TICKS_ROLLBACK)                      // | || [B.2] OV_1      ||
      || (q != OMNI_TICKS_CANARY_U64)                                                                                // | || [B.2] OV_2      ||
      || (omni_mul_div_u64(1ULL, 1ULL, 0ULL, &q) != OMNI_TICKS_ROLLBACK)                                             // | || [B.2] ZD_1      ||
      || (q != OMNI_TICKS_CANARY_U64)) {                                                                             // | || [B.2] ZD_2      ||
    return false;                                                                                                    // | || [B.2] FLT_ERR   ||
  }                                                                                                                  // | || [B.2] EFLT      ||
  if ((omni_ticks_to_ns(OMNI_CTIM_TK_5000, OMNI_CTIM_KHZ_1K, &q) != OMNI_TICKS_PROCEED)                              // | || [B.2] NS_1      ||
      || (q != OMNI_CTIM_NS_5M)                                                                                      // | || [B.2] NS_2      ||
      || (omni_ticks_to_us(OMNI_CTIM_TK_5000, OMNI_CTIM_KHZ_1K, &q) != OMNI_TICKS_PROCEED)                           // | || [B.2] US_1      ||
      || (q != OMNI_CTIM_US_5K)                                                                                      // | || [B.2] US_2      ||
      || (omni_ticks_to_ms(OMNI_CTIM_TK_5000, OMNI_CTIM_KHZ_1K, &q) != OMNI_TICKS_PROCEED)                           // | || [B.2] MS_1      ||
      || (q != OMNI_CTIM_MS_5)                                                                                       // | || [B.2] MS_2      ||
      || (omni_ticks_to_ms(OMNI_CTIM_TK_5000, OMNI_CTIM_KHZ_1K, (uint64_t *)OMNI_NULL)                               // | || [B.2] MS_NUL1   ||
          != OMNI_TICKS_ROLLBACK)                                                                                    // | || [B.2] MS_NUL2   ||
      || (omni_ns_to_ticks(OMNI_CTIM_NS_5M, OMNI_CTIM_KHZ_1K, &q) != OMNI_TICKS_PROCEED)                             // | || [B.2] NT_1      ||
      || (q != OMNI_CTIM_TK_5000)                                                                                    // | || [B.2] NT_2      ||
      || (omni_ticks_delta_checked(OMNI_CTIM_TK_5000, OMNI_CTIM_TK_12000, &q)                                        // | || [B.2] DL_1A     ||
          != OMNI_TICKS_PROCEED)                                                                                     // | || [B.2] DL_1B     ||
      || (q != OMNI_CTIM_TK_7000)                                                                                    // | || [B.2] DL_2      ||
      || (omni_ticks_delta_checked(OMNI_CTIM_TK_12000, OMNI_CTIM_TK_5000, &q)                                        // | || [B.2] DL_B1     ||
          != OMNI_TICKS_ROLLBACK)                                                                                    // | || [B.2] DL_B2     ||
      || (omni_ticks_deadline_remaining(OMNI_CTIM_TK_5000, OMNI_CTIM_TK_12000, &dl_rem, &dl_exp)                     // | || [B.2] DR_1A     ||
          != OMNI_TICKS_PROCEED)                                                                                     // | || [B.2] DR_1B     ||
      || (dl_rem != OMNI_CTIM_TK_7000) || dl_exp                                                                     // | || [B.2] DR_1C     ||
      || (omni_ticks_deadline_remaining(OMNI_CTIM_TK_5000, OMNI_CTIM_TK_5000, &dl_rem, &dl_exp)                      // | || [B.2] DR_2A     ||
          != OMNI_TICKS_PROCEED)                                                                                     // | || [B.2] DR_2B     ||
      || (dl_rem != 0ULL) || !dl_exp                                                                                 // | || [B.2] DR_2C     ||
      || (omni_ticks_deadline_remaining(OMNI_CTIM_TK_12000, OMNI_CTIM_TK_5000, &dl_rem, &dl_exp)                     // | || [B.2] DR_3A     ||
          != OMNI_TICKS_PROCEED)                                                                                     // | || [B.2] DR_3B     ||
      || (dl_rem != 0ULL) || !dl_exp                                                                                 // | || [B.2] DR_3C     ||
      || (omni_ticks_deadline_remaining(OMNI_CTIM_TK_5000, OMNI_CTIM_TK_12000,                                       // | || [B.2] DR_4A     ||
                                        (uint64_t *)OMNI_NULL, &dl_exp) != OMNI_TICKS_HALT)                          // | || [B.2] DR_4B     ||
      || (omni_ticks_deadline_remaining(OMNI_CTIM_TK_5000, OMNI_CTIM_TK_12000,                                       // | || [B.2] DR_5A     ||
                                        &dl_rem, (bool *)OMNI_NULL) != OMNI_TICKS_HALT)) {                           // | || [B.2] DR_5B     ||
    return false;                                                                                                    // | || [B.2] SC_ERR    ||
  }                                                                                                                  // | || [B.2] ESC       ||
  clk.local_tick = OMNI_CTIM_TK_5000;                                                                                // | || [B.2] CK_LT     ||
  clk.world_offset_ns = OMNI_CTIM_WORLD_OFF;                                                                         // | || [B.2] CK_WO     ||
  clk.tick_khz = OMNI_CTIM_KHZ_1K;                                                                                   // | || [B.2] CK_KHZ    ||
  clk.flags = 0U;                                                                                                    // | || [B.2] CK_FL     ||
  clk.reserved_zero = 0U;                                                                                            // | || [B.2] CK_RZ     ||
  if ((omni_chronos_project_epoch_ns(&clk, &ep) != OMNI_TICKS_PROCEED)                                               // | || [B.2] CH_1      ||
      || (ep != OMNI_CTIM_WORLD_EXP)) {                                                                              // | || [B.2] CH_2      ||
    return false;                                                                                                    // | || [B.2] CH_ERR    ||
  }                                                                                                                  // | || [B.2] ECH       ||
  clk.world_offset_ns = OMNI_CTIM_I64_MAX_S;                                                                         // | || [B.2] CH_OVS    ||
  if ((omni_chronos_project_epoch_ns(&clk, &ep) != OMNI_TICKS_ROLLBACK)                                              // | || [B.2] CH_OV1    ||
      || (omni_ticks_horizon_classify(OMNI_CTIM_HZ_PAST, OMNI_CTIM_HZ_NOW) != -1)                                    // | || [B.2] HZ_1      ||
      || (omni_ticks_horizon_classify(OMNI_CTIM_HZ_NOW, OMNI_CTIM_HZ_NOW) != 0)                                      // | || [B.2] HZ_2      ||
      || (omni_ticks_horizon_classify(OMNI_CTIM_HZ_FUT, OMNI_CTIM_HZ_NOW) != 1)) {                                   // | || [B.2] HZ_3      ||
    return false;                                                                                                    // | || [B.2] HZ_ERR    ||
  }                                                                                                                  // | || [B.2] EHZ       ||
  for (f = -1; f <= 1; ++f) {                                                                                        // | || [B.2] LN_F      ||
    for (a = -1; a <= 1; ++a) {                                                                                      // | || [B.2] LN_A      ||
      if ((omni_ticks_temporal_lens(f, a, &lid) != OMNI_TICKS_PROCEED) || (lid != exp_lid)) {                        // | || [B.2] LN_CK     ||
        return false;                                                                                                // | || [B.2] LN_ER     ||
      }                                                                                                              // | || [B.2] ELN_CK    ||
      ++exp_lid;                                                                                                     // | || [B.2] LN_INC    ||
    }                                                                                                                // | || [B.2] ELN_A     ||
  }                                                                                                                  // | || [B.2] ELN_F     ||
  if ((omni_ticks_temporal_lens(OMNI_CTIM_LENS_BAD, 0, &lid) != OMNI_TICKS_ROLLBACK)                                 // | || [B.2] LN_B1     ||
      || (lid != OMNI_CTIM_LENS_MAX)                                                                                 // | || [B.2] LN_B2     ||
      || (omni_ticks_execute(&full, &out_c, &out_s, &card) != OMNI_TICKS_PROCEED)                                    // | || [B.2] EX_1      ||
      || (card.baton_mask != (uint8_t)OMNI_TICKS_CUMULATIVE_MASK)) {                                                 // | || [B.2] EX_2      ||
    return false;                                                                                                    // | || [B.2] EX_ERR    ||
  }                                                                                                                  // | || [B.2] EEX       ||
  return true;                                                                                                     // ==| || [B.2] S2_OK     ||
}                                                                                                                    // | || [B.2] END_S2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Suite 3 - Leaf 1 Calendar (Civil UTC, ISO-8601, Chalakim, Sunset & Era) | Z=0 CALENDAR ]------+ || [B.3] CAL_ST    ||
// || | DOC: WHAT - Verifies Hinnant UTC, negative ISO-8601, Chalakim AM/Pesach, sunset Sabbath, watches, Shemitah/era. | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Confirms unified integer clock projects losslessly to both civil wire formats and Biblical time.    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Tests 1970/1969/2000/1900, AM 1/5782/5786/5787, Pesach 5786, Friday 17:59->18:00 & <era> overlap.   | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Leaf 1 Civil UTC, ISO-8601, Chalakim Lunisolar, Sunset Sabbath & Era Checks ]---------------------- | || [B.3.1] CAL_CHK ||
/** @brief Suite 3: verify Leaf 1 civil UTC, ISO-8601, Biblical Chalakim, sunset & <era>. */                         // | || [B.3] DOC_S3    ||
OMNI_NODISCARD static inline bool c_tim_test_leaf1_calendar_(void) OMNI_NOEXCEPT {                                   // | || [B.3] FN_S3     ||
  int64_t days = 0LL;                                                                                                // | || [B.3] DAYS      ||
  int64_t ep = 0LL;                                                                                                  // | || [B.3] EP        ||
  int64_t rh = 0LL;                                                                                                  // | || [B.3] RH        ||
  uint16_t ylen = 0U;                                                                                                // | || [B.3] YLEN      ||
  uint64_t pm = 0ULL;                                                                                                // | || [B.3] PM        ||
  uint64_t pr = 0ULL;                                                                                                // | || [B.3] PR        ||
  omnicode_civil_time_t civ;                                                                                         // | || [B.3] CIV       ||
  omnicode_civil_time_t par;                                                                                         // | || [B.3] PAR       ||
  omnicode_biblical_time_t bib;                                                                                      // | || [B.3] BIB       ||
  omnicode_biblical_time_t bib2;                                                                                     // | || [B.3] BIB2      ||
  omnicode_era_span_t e1;                                                                                            // | || [B.3] E1        ||
  omnicode_era_span_t e2;                                                                                            // | || [B.3] E2        ||
  bool ov = false;                                                                                                   // | || [B.3] OV        ||
  char b21[OMNI_CAL_ISO8601_SEC_BUF];                                                                                // | || [B.3] B21       ||
  char b31[OMNI_CAL_ISO8601_NS_BUF];                                                                                 // | || [B.3] B31       ||
  const omnicode_calendar_cfg_t full = OMNI_CALENDAR_DEFAULT_CFG;                                                    // | || [B.3] FULL      ||
  omnicode_calendar_cfg_t out_c = OMNI_CALENDAR_DEFAULT_CFG;                                                         // | || [B.3] OUT_C     ||
  omnicode_calendar_source_t out_s = OMNI_CALENDAR_SRC_DATA;                                                         // | || [B.3] OUT_S     ||
  omnicode_calendar_flight_card_t card;                                                                              // | || [B.3] CARD      ||
  if ((omni_calendar_days_from_civil(OMNI_CTIM_YR_1970, 1U, 1U, &days) != OMNI_CALENDAR_PROCEED)                     // | || [B.3] EP70_1    ||
      || (days != 0LL) || (omni_calendar_weekday_from_days(days) != OMNI_CTIM_WD_THU)                                // | || [B.3] EP70_2    ||
      || (omni_calendar_days_from_civil(OMNI_CTIM_YR_2000, OMNI_CTIM_MO_FEB, OMNI_CTIM_DY_29, &days)                 // | || [B.3] LP00_1    ||
          != OMNI_CALENDAR_PROCEED)                                                                                  // | || [B.3] LP00_2    ||
      || (days != OMNI_CAL_VEC_LEAP2000_DAYS)                                                                        // | || [B.3] LP00_3    ||
      || (omni_calendar_days_from_civil(OMNI_CTIM_YR_1900, OMNI_CTIM_MO_FEB, OMNI_CTIM_DY_29, &days)                 // | || [B.3] NL00_1    ||
          != OMNI_CALENDAR_ROLLBACK)) {                                                                              // | || [B.3] NL00_2    ||
    return false;                                                                                                    // | || [B.3] CIV_ERR   ||
  }                                                                                                                  // | || [B.3] ECIV      ||
  if ((omni_calendar_epoch_ns_to_civil(OMNI_CAL_VEC_PRE_EPOCH_NS, &civ) != OMNI_CALENDAR_PROCEED)                    // | || [B.3] PRE_1     ||
      || (civ.year != OMNI_CTIM_YR_1969) || (civ.month != OMNI_CTIM_MO_DEC)                                          // | || [B.3] PRE_2     ||
      || (civ.day != OMNI_CTIM_DY_31) || (civ.hour != OMNI_CTIM_HR_23)                                               // | || [B.3] PRE_3     ||
      || (civ.minute != OMNI_CTIM_MS_59) || (civ.second != OMNI_CTIM_MS_59)                                          // | || [B.3] PRE_4     ||
      || (civ.nanosecond != OMNI_CTIM_NS_123)                                                                        // | || [B.3] PRE_5     ||
      || (omni_calendar_civil_to_epoch_ns(&civ, &ep) != OMNI_CALENDAR_PROCEED)                                       // | || [B.3] PRE_6     ||
      || (ep != OMNI_CAL_VEC_PRE_EPOCH_NS)                                                                           // | || [B.3] PRE_7     ||
      || (omni_calendar_format_iso8601_utc_ns(&civ, b31, sizeof(b31)) != OMNI_CALENDAR_PROCEED)                      // | || [B.3] PRE_8     ||
      || !c_tim_streq_(b31, OMNI_CTIM_ISO_1969, OMNI_CAL_ISO8601_NS_LEN)                                             // | || [B.3] PRE_9     ||
      || (omni_calendar_format_iso8601_utc(&civ, b21, sizeof(b21)) != OMNI_CALENDAR_PROCEED)                         // | || [B.3] PRE_10    ||
      || !c_tim_streq_(b21, OMNI_CTIM_ISO_1969S, OMNI_CAL_ISO8601_SEC_LEN)                                           // | || [B.3] PRE_11    ||
      || (omni_calendar_parse_iso8601_utc(b31, OMNI_CAL_ISO8601_NS_LEN, &par)                                        // | || [B.3] PRE_12A   ||
          != OMNI_CALENDAR_PROCEED)                                                                                  // | || [B.3] PRE_12B   ||
      || (par.nanosecond != OMNI_CTIM_NS_123)                                                                        // | || [B.3] PRE_13    ||
      || (omni_calendar_format_iso8601_utc(&civ, b21, OMNI_CTIM_ISO_SHRT) != OMNI_CALENDAR_ROLLBACK)                 // | || [B.3] PRE_14    ||
      || (omni_calendar_parse_iso8601_utc(OMNI_CTIM_ISO_BAD29, OMNI_CAL_ISO8601_SEC_LEN, &par)                       // | || [B.3] PRE_15A   ||
          != OMNI_CALENDAR_ROLLBACK)) {                                                                              // | || [B.3] PRE_15B   ||
    return false;                                                                                                    // | || [B.3] ISO_ERR   ||
  }                                                                                                                  // | || [B.3] EISO      ||
  if ((omni_calendar_rosh_hashanah_unix_days(1, &rh) != OMNI_CALENDAR_PROCEED)                                       // | || [B.3] AM1_1     ||
      || (rh != OMNI_CAL_AM1_TISHREI1_DAYS)                                                                          // | || [B.3] AM1_2     ||
      || (omni_calendar_rosh_hashanah_unix_days(OMNI_CTIM_AM_5786, &rh) != OMNI_CALENDAR_PROCEED)                    // | || [B.3] AM86_1    ||
      || (rh != OMNI_CAL_VEC_AM5786_DAYS)                                                                            // | || [B.3] AM86_2    ||
      || (omni_calendar_hebrew_year_days(OMNI_CTIM_AM_5786, &ylen) != OMNI_CALENDAR_PROCEED)                         // | || [B.3] AM86_3    ||
      || (ylen != OMNI_CTIM_LEN_5786)                                                                                // | || [B.3] AM86_4    ||
      || (omni_calendar_rosh_hashanah_unix_days(OMNI_CTIM_AM_5787, &rh) != OMNI_CALENDAR_PROCEED)                    // | || [B.3] AM87_1    ||
      || (rh != OMNI_CAL_VEC_AM5787_DAYS)                                                                            // | || [B.3] AM87_2    ||
      || (omni_calendar_hebrew_year_days(OMNI_CTIM_AM_5787, &ylen) != OMNI_CALENDAR_PROCEED)                         // | || [B.3] AM87_3    ||
      || (ylen != OMNI_CAL_VEC_AM5787_LEN)                                                                           // | || [B.3] AM87_4    ||
      || !omni_calendar_is_hebrew_leap(OMNI_CTIM_AM_5787)                                                            // | || [B.3] AM87_5    ||
      || omni_calendar_is_hebrew_leap(OMNI_CTIM_AM_5786)) {                                                          // | || [B.3] AM86_5    ||
    return false;                                                                                                    // | || [B.3] AM_ERR    ||
  }                                                                                                                  // | || [B.3] EAM       ||
  if ((omni_calendar_days_from_civil(OMNI_CTIM_YR_2026, OMNI_CTIM_MO_APR, 1U, &days)                                 // | || [B.3] PES_1A    ||
       != OMNI_CALENDAR_PROCEED)                                                                                     // | || [B.3] PES_1B    ||
      || (days != OMNI_CAL_VEC_PESACH5786_DAYS)                                                                      // | || [B.3] PES_2     ||
      || (omni_calendar_unix_days_to_biblical(days, &bib) != OMNI_CALENDAR_PROCEED)                                  // | || [B.3] PES_3     ||
      || (bib.am_year != OMNI_CTIM_AM_5786) || (bib.sacred_month != 1U)                                              // | || [B.3] PES_4     ||
      || (bib.civil_month != OMNI_CTIM_CM_NISAN_5786) || (bib.day_of_month != OMNI_CTIM_DY_14)                       // | || [B.3] PES_5     ||
      || (bib.moed_id != (uint8_t)OMNI_CAL_MOED_PASSOVER)                                                            // | || [B.3] PES_6     ||
      || (omni_calendar_biblical_to_unix_days(OMNI_CTIM_AM_5786, OMNI_CTIM_CM_NISAN_5786,                            // | || [B.3] PES_7A    ||
                                              OMNI_CTIM_DY_14, &rh) != OMNI_CALENDAR_PROCEED)                        // | || [B.3] PES_7B    ||
      || (rh != OMNI_CAL_VEC_PESACH5786_DAYS)) {                                                                     // | || [B.3] PES_8     ||
    return false;                                                                                                    // | || [B.3] PES_ERR   ||
  }                                                                                                                  // | || [B.3] EPES      ||
  if ((omni_calendar_rosh_hashanah_unix_days(OMNI_CTIM_AM_5782, &rh) != OMNI_CALENDAR_PROCEED)                       // | || [B.3] SHM_1     ||
      || (omni_calendar_unix_days_to_biblical(rh, &bib) != OMNI_CALENDAR_PROCEED)                                    // | || [B.3] SHM_2     ||
      || (bib.shemitah_year != OMNI_CTIM_SHM_7)                                                                      // | || [B.3] SHM_3     ||
      || ((bib.flags & OMNI_CAL_BIB_FLAG_SHEMITAH) == 0U)                                                            // | || [B.3] SHM_4     ||
      || (bib.moed_id != (uint8_t)OMNI_CAL_MOED_TRUMPETS)                                                            // | || [B.3] SHM_5     ||
      || (omni_calendar_prophetic_days_to_months(OMNI_CTIM_PRP_1260, &pm, &pr)                                       // | || [B.3] PRP_1A    ||
          != OMNI_CALENDAR_PROCEED)                                                                                  // | || [B.3] PRP_1B    ||
      || (pm != OMNI_CTIM_PRP_42) || (pr != 0ULL)) {                                                                 // | || [B.3] PRP_2     ||
    return false;                                                                                                    // | || [B.3] SHM_ERR   ||
  }                                                                                                                  // | || [B.3] ESHM      ||
  if ((omni_calendar_parse_iso8601_utc(OMNI_CTIM_ISO_FRIPRE, OMNI_CAL_ISO8601_SEC_LEN, &civ)                         // | || [B.3] SUN_1A    ||
       != OMNI_CALENDAR_PROCEED)                                                                                     // | || [B.3] SUN_1B    ||
      || (omni_calendar_civil_to_epoch_ns(&civ, &ep) != OMNI_CALENDAR_PROCEED)                                       // | || [B.3] SUN_2     ||
      || (omni_calendar_epoch_ns_to_biblical(ep, OMNI_CTIM_SUNSET_18, &bib)                                          // | || [B.3] SUN_3A    ||
          != OMNI_CALENDAR_PROCEED)                                                                                  // | || [B.3] SUN_3B    ||
      || (bib.biblical_weekday != OMNI_CTIM_WD_FRI6) || (bib.seasonal_hour != OMNI_CTIM_SH_12)                       // | || [B.3] SUN_4     ||
      || ((bib.flags & OMNI_CAL_BIB_FLAG_SABBATH) != 0U)                                                             // | || [B.3] SUN_5     ||
      || (omni_calendar_epoch_ns_to_biblical(ep + (int64_t)OMNI_TICKS_NS_PER_SEC,                                    // | || [B.3] SUN_6A    ||
                                             OMNI_CTIM_SUNSET_18, &bib2) != OMNI_CALENDAR_PROCEED)                   // | || [B.3] SUN_6B    ||
      || (bib2.biblical_weekday != OMNI_CTIM_WD_SHB7) || (bib2.watch_pack != OMNI_CTIM_WP_11)                        // | || [B.3] SUN_7     ||
      || ((bib2.flags & OMNI_CAL_BIB_FLAG_SABBATH) == 0U)                                                            // | || [B.3] SUN_8     ||
      || ((bib2.flags & OMNI_CAL_BIB_FLAG_NIGHT) == 0U)                                                              // | || [B.3] SUN_9     ||
      || (omni_calendar_epoch_ns_to_biblical(ep, OMNI_CTIM_SUNSET_BAD, &bib2)                                        // | || [B.3] SUN_10A   ||
          != OMNI_CALENDAR_ROLLBACK)) {                                                                              // | || [B.3] SUN_10B   ||
    return false;                                                                                                    // | || [B.3] SUN_ERR   ||
  }                                                                                                                  // | || [B.3] ESUN      ||
  e1.start_day = OMNI_CTIM_ERA_S1;                                                                                   // | || [B.3] ER_S1     ||
  e1.end_day = OMNI_CTIM_ERA_E1;                                                                                     // | || [B.3] ER_E1     ||
  e1.era_id = 1U;                                                                                                    // | || [B.3] ER_I1     ||
  e1.flags = 0U;                                                                                                     // | || [B.3] ER_F1     ||
  e2.start_day = OMNI_CTIM_ERA_S2;                                                                                   // | || [B.3] ER_S2     ||
  e2.end_day = OMNI_CTIM_ERA_E2;                                                                                     // | || [B.3] ER_E2     ||
  e2.era_id = OMNI_CTIM_ERA_ID2;                                                                                     // | || [B.3] ER_I2     ||
  e2.flags = 0U;                                                                                                     // | || [B.3] ER_F2     ||
  if ((omni_calendar_era_spans_overlap(&e1, &e2, &ov) != OMNI_CALENDAR_PROCEED) || !ov) {                            // | || [B.3] ER_OV     ||
    return false;                                                                                                    // | || [B.3] ER_E1R    ||
  }                                                                                                                  // | || [B.3] EER1      ||
  e2.start_day = OMNI_CTIM_ERA_S3;                                                                                   // | || [B.3] ER_S3     ||
  if ((omni_calendar_era_spans_overlap(&e1, &e2, &ov) != OMNI_CALENDAR_PROCEED) || ov) {                             // | || [B.3] ER_DIS    ||
    return false;                                                                                                    // | || [B.3] ER_E2R    ||
  }                                                                                                                  // | || [B.3] EER2      ||
  e2.start_day = OMNI_CTIM_ERA_E2;                                                                                   // | || [B.3] ER_INV1   ||
  e2.end_day = OMNI_CTIM_ERA_S3;                                                                                     // | || [B.3] ER_INV2   ||
  if ((omni_calendar_era_spans_overlap(&e1, &e2, &ov) != OMNI_CALENDAR_ROLLBACK)                                     // | || [B.3] ER_INV3   ||
      || (omni_calendar_civil_doy_(OMNI_CTIM_YR_1970, 0U, 1U) != 0U)                                                 // | || [B.3] DY_BAD0   ||
      || (omni_calendar_civil_doy_(OMNI_CTIM_YR_1970,                                                                // | || [B.3] DY_BADH1  ||
              (uint8_t)(OMNI_CAL_MONTHS_PER_YEAR + 1U), 1U) != 0U)                                                   // | || [B.3] DY_BADH2  ||
      || (omni_calendar_weekday_from_days(OMNI_B_I64_MAX_) >= (uint8_t)OMNI_CAL_DAYS_PER_WEEK)                       // | || [B.3] WK_IMAX   ||
      || (omni_calendar_weekday_from_days(OMNI_B_I64_MIN_) >= (uint8_t)OMNI_CAL_DAYS_PER_WEEK)                       // | || [B.3] WK_IMIN   ||
      || (omni_calendar_execute(&full, &out_c, &out_s, &card) != OMNI_CALENDAR_PROCEED)                              // | || [B.3] EX_1      ||
      || (card.baton_mask != (uint8_t)OMNI_CALENDAR_CUMULATIVE_MASK)) {                                              // | || [B.3] EX_2      ||
    return false;                                                                                                    // | || [B.3] EX_ERR    ||
  }                                                                                                                  // | || [B.3] EEX       ||
  return true;                                                                                                     // ==| || [B.3] S3_OK     ||
}                                                                                                                    // | || [B.3] END_S3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// || +---[ B.4: {Circle} Suite 4 - Leaf 2 Pacer (64B Accum, Q16 Alpha, Kairos, Sabbath <still> & 0xFC) | Z=0 PACER ]---+ || [B.4] PACER_ST  ||
// || | DOC: WHAT - Verifies 64B pacer stepping, integer alpha, <kairos> 0xFD/F6/F5, Sabbath <still>, ARINC 653 & 0xFC. | || [B.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms intentional Sabbath stillness resumes cleanly with zero false watchdog stall alarms.       | || [B.4] DOC_WHY   ||
// || | DOC: HOW  - Drives deterministic synthetic ns timestamps across steady, rest, drag, overspeed & stall regimes.  | || [B.4] DOC_HOW   ||
// || | ---[ B.4.1: Leaf 2 64B Fixed-Step, Kairos Deadband, Sabbath <still> & Watchdog Checks ]------------------------ | || [B.4.1] PCR_CHK ||
/** @brief Suite 4: verify Leaf 2 64B pacer, alpha, <kairos>, Sabbath <still>, ARINC 653 & 0xFC. */                  // | || [B.4] DOC_S4    ||
OMNI_NODISCARD static inline bool c_tim_test_leaf2_pacer_(void) OMNI_NOEXCEPT {                                      // | || [B.4] FN_S4     ||
  omnicode_pacer_cfg_t cfg = OMNI_PACER_DEFAULT_CFG;                                                                 // | || [B.4] CFG       ||
  omnicode_pacer_state_t st;                                                                                         // | || [B.4] ST        ||
  const omnicode_pacer_cfg_t full = OMNI_PACER_DEFAULT_CFG;                                                          // | || [B.4] FULL      ||
  omnicode_pacer_cfg_t out_c = OMNI_PACER_DEFAULT_CFG;                                                               // | || [B.4] OUT_C     ||
  omnicode_pacer_source_t out_s = OMNI_PACER_SRC_DATA;                                                               // | || [B.4] OUT_S     ||
  omnicode_pacer_flight_card_t card;                                                                                 // | || [B.4] CARD      ||
  cfg.step_us = OMNI_CTIM_STP_10MS_US;                                                                               // | || [B.4] C_STP     ||
  cfg.max_delta_ms = OMNI_CTIM_DLT_50MS;                                                                             // | || [B.4] C_DLT     ||
  cfg.watchdog_frames = OMNI_CTIM_WDG_2;                                                                             // | || [B.4] C_WDG     ||
  cfg.max_substeps = OMNI_CTIM_SUB_4;                                                                                // | || [B.4] C_SUB     ||
  cfg.kairos_deadband_pct = OMNI_CTIM_KDB_50;                                                                        // | || [B.4] C_KDB     ||
  omni_zero_bytes(&st, sizeof(st));                                                                                  // | || [B.4] ZRO_ST    ||
  if ((omni_pacer_state_init(&st, &cfg, OMNI_CTIM_T0_1S) != OMNI_PACER_PROCEED)                                      // | || [B.4] R_INI     ||
      || (omni_pacer_begin_frame(&st, OMNI_CTIM_T1_25MS) != OMNI_PACER_PROCEED)                                      // | || [B.4] R_BEG     ||
      || !omni_pacer_should_step(&st) || (omni_pacer_consume_step(&st) != OMNI_PACER_PROCEED)                        // | || [B.4] R_S1      ||
      || !omni_pacer_should_step(&st) || (omni_pacer_consume_step(&st) != OMNI_PACER_PROCEED)                        // | || [B.4] R_S2      ||
      || omni_pacer_should_step(&st) || (st.step_count != OMNI_CTIM_STEPS_2)                                         // | || [B.4] R_CNT     ||
      || (st.accum_ns != OMNI_CTIM_NS_5M)                                                                            // | || [B.4] R_ACM     ||
      || (omni_pacer_end_frame(&st, OMNI_CTIM_STEP_10MS_NS) != OMNI_PACER_PROCEED)                                   // | || [B.4] R_END     ||
      || (st.alpha_permille != OMNI_CTIM_ALP_500) || (st.alpha_q16 != OMNI_CTIM_AQ16_HALF)                           // | || [B.4] R_ALP     ||
      || (omni_pacer_kairos_sentinel(&st) != (uint8_t)OMNI_SENTINEL_PROCEED)) {                                      // | || [B.4] R_KAI     ||
    return false;                                                                                                    // | || [B.4] RUN_ERR   ||
  }                                                                                                                  // | || [B.4] ERUN      ||
  if ((omni_pacer_end_frame(&st, OMNI_CTIM_DRG_30MS_NS) != OMNI_PACER_AWAIT)                                         // | || [B.4] K_DRG1    ||
      || (omni_pacer_kairos_sentinel(&st) != (uint8_t)OMNI_TRAP_THERMAL_POWER)                                       // | || [B.4] K_DRG2    ||
      || (omni_pacer_end_frame(&st, OMNI_CTIM_OVS_4MS_NS) != OMNI_PACER_AWAIT)                                       // | || [B.4] K_OVS1    ||
      || (omni_pacer_kairos_sentinel(&st) != (uint8_t)OMNI_SENTINEL_AWAIT)) {                                        // | || [B.4] K_OVS2    ||
    return false;                                                                                                    // | || [B.4] KAI_ERR   ||
  }                                                                                                                  // | || [B.4] EKAI      ||
  if ((omni_pacer_enter_sabbath_rest(&st) != OMNI_PACER_AWAIT)                                                       // | || [B.4] SB_1      ||
      || (omni_pacer_begin_frame(&st, OMNI_CTIM_REST_T) != OMNI_PACER_AWAIT)                                         // | || [B.4] SB_2      ||
      || (omni_pacer_kairos_sentinel(&st) != (uint8_t)OMNI_SENTINEL_AWAIT)                                           // | || [B.4] SB_3      ||
      || (st.spiral_clamp_count != 0U) || (st.consecutive_clamps != 0U)                                              // | || [B.4] SB_4      ||
      || (omni_pacer_resume_from_rest(&st, OMNI_CTIM_REST_T) != OMNI_PACER_PROCEED)                                  // | || [B.4] SB_5      ||
      || (omni_pacer_begin_frame(&st, OMNI_CTIM_POST_T) != OMNI_PACER_PROCEED)                                       // | || [B.4] SB_6      ||
      || (st.spiral_clamp_count != 0U)) {                                                                            // | || [B.4] SB_7      ||
    return false;                                                                                                    // | || [B.4] SB_ERR    ||
  }                                                                                                                  // | || [B.4] ESB       ||
  if ((omni_pacer_begin_frame(&st, OMNI_CTIM_STL1_T) != OMNI_PACER_AWAIT)                                            // | || [B.4] WD_1      ||
      || (omni_pacer_begin_frame(&st, OMNI_CTIM_STL2_T) != OMNI_PACER_HALT)                                          // | || [B.4] WD_2      ||
      || (omni_pacer_kairos_sentinel(&st) != (uint8_t)OMNI_TRAP_WATCHDOG)                                            // | || [B.4] WD_3      ||
      || (omni_pacer_begin_frame(&st, OMNI_CTIM_BACK_T) != OMNI_PACER_ROLLBACK)                                      // | || [B.4] WD_4      ||
      || (omni_pacer_check_partition_deadline(OMNI_CTIM_DL_5K, OMNI_CTIM_DL_10K)                                     // | || [B.4] DL_1A     ||
          != OMNI_PACER_PROCEED)                                                                                     // | || [B.4] DL_1B     ||
      || (omni_pacer_check_partition_deadline(OMNI_CTIM_DL_10001, OMNI_CTIM_DL_10K)                                  // | || [B.4] DL_2A     ||
          != OMNI_PACER_ROLLBACK)                                                                                    // | || [B.4] DL_2B     ||
      || (omni_pacer_check_partition_deadline(0ULL, 0ULL) != OMNI_PACER_ROLLBACK)                                    // | || [B.4] DL_3      ||
      || (omni_pacer_execute(&full, &out_c, &out_s, &card) != OMNI_PACER_PROCEED)                                    // | || [B.4] EX_1      ||
      || (card.baton_mask != (uint8_t)OMNI_PACER_CUMULATIVE_MASK)) {                                                 // | || [B.4] EX_2      ||
    return false;                                                                                                    // | || [B.4] WD_ERR    ||
  }                                                                                                                  // | || [B.4] EWD       ||
  return true;                                                                                                     // ==| || [B.4] S4_OK     ||
}                                                                                                                    // | || [B.4] END_S4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.4] END       ||
// ||   + - [ B.5: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.5] WHY       ||
// ||   : For Everyday Builders: Exercises every Floor 2E time piece end-to-end -- staged climbs, 128-bit tick scaling, : || [B.5] HUMAN     ||
// ||   :   UTC ISO-8601 dates, Hebrew lunisolar feasts, Genesis 1:5 sunset Sabbaths & Kairos/Sabbath-rest pacing.      : || [B.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure zero-literal Block 3 suites validating 0x00..0x07 DAG closure,     : || [B.5] ENGINE    ||
// ||   :   128B spec table, Leaves 0..2 + Hub Flight Cards, HALT-over-Null-Sink dominance & Traditional+Biblical ABI.  : || [B.5] ENGINE+   ||
// ||   : @body_contract class=c_probe | domain=tests | archetype=operational | subsystems=4 | no_leak=true             : || [B.5] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.5] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Floor 2E Probe 4x4 Bench| [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Assert | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Floor 2E Probe 4x4 Bench (class=c_probe | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ]------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 11 static ABI calipers over Leaves 0..2 + Hub PODs & Rev 5 + 1 tripwire.      | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : Live driver self-audit executing all 4 Floor 2E suites (B.1..B.4).            | || [A.0] STEP_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Compile-time sealed tripwire & live 4-Signal Quad c_tim_triad_gate().         | || [A.0] STEP_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward baton 0x07 -> Sabbath/Cornerstone/VaultFS, 4-Signal Quad & DAR_MAP.   | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : VALID + SOUND convergence summary bound to Block 5 C.3 PROOF_CARD.            | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      WHY/Contract : Z=-1 dual WHY & @audit_contract (static_asserts=12, self_audit=true).         | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (11 Static ABI Calipers Across Leaves 0..2 & Hub) | Z=0 VERIFY ]------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 11 static compile-time ABI calipers covering POD sizes, masks, 64B pacer & 128B table parity. | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops any C99..C++23 struct padding or constant drift before the probe binary even links.           | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Emits 11 OMNI_STATIC_ASSERT pins matching data/abi/time/time.toml 1:1.                              | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (11 calipers pass) | 0=AWAIT (hold) | -1=ROLLBACK (n/a) | NULL=HALT (compile fail)      | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Eleven Compile-Time Floor 2E ABI Size & Mask Calipers ]-------------------------------------------- | || [A.1.1] CALIPER ||
OMNI_STATIC_ASSERT(OMNI_TIME_INTERFACE_REV == OMNI_C_TIM_TEST_REV, ctim_rev5, "Rev 5 lock");                         // | || [A.1] SA_01     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_chronos_clock_t) == OMNI_TICKS_CHRONOS_BYTES, ctim_c24, "24B");                   // | || [A.1] SA_02     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_civil_time_t) == OMNI_CALENDAR_CIVIL_BYTES, ctim_cv16, "16B");                    // | || [A.1] SA_03     ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA_04A    ||
    sizeof(omnicode_biblical_time_t) == OMNI_CALENDAR_BIBLICAL_BYTES, ctim_b16, "16B");                              // | || [A.1] SA_04     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_era_span_t) == OMNI_CALENDAR_ERA_BYTES, ctim_e24, "24B");                         // | || [A.1] SA_05     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_pacer_state_t) == OMNI_PACER_STATE_BYTES, ctim_p64, "64B");                       // | || [A.1] SA_06     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_time_cfg_t) == OMNI_TIME_POD_CFG_BYTES, ctim_c8, "8B");                           // | || [A.1] SA_07     ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA_08A    ||
    sizeof(omnicode_time_flight_card_t) == OMNI_TIME_POD_FC_BYTES, ctim_fc20, "fc 20B");                             // | || [A.1] SA_08     ||
OMNI_STATIC_ASSERT(OMNI_CAL_ISO8601_NS_BUF == 31U, ctim_iso31, "ISO-8601 ns buf == 31B");                            // | || [A.1] SA_09     ||
OMNI_STATIC_ASSERT(OMNI_TIME_ACTIVE_MASK == OMNI_TIME_MASK_ALL, ctim_m07, "mask 0x07");                              // | || [A.1] SA_10     ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA_11A    ||
    sizeof(omnicode_time_spec_table_t) == OMNI_TIME_SPEC_TABLE_BYTES, ctim_tbl128, "tbl 128B");                      // | || [A.1] SA_11     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Live 4-Suite Driver Self-Audit) | Z=0 VALIDATE ]--------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Runs all four Floor 2E suites (B.1 Hub/DAG, B.2 Ticks, B.3 Calendar, B.4 Pacer).                    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Supplies one authoritative live SOUND witness consumed by A.3 triad gate and Block 5 main().        | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Executes B.1..B.4 in monotonic bottom-up order and returns true strictly if every suite passes.     | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (4/4 suites pass) | 0=AWAIT (hold) | -1=ROLLBACK (suite err) | NULL=HALT (sa false)     | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Bottom-Up Four-Suite Live Driver Self-Audit ]------------------------------------------------------ | || [A.2.1] SELF_AD ||
/** @brief Live driver self-audit executing all 4 Floor 2E suites (Hub + Leaves 0..2). */                            // | || [A.2] DOC_SA    ||
OMNI_NODISCARD static inline bool c_tim_driver_self_audit(void) OMNI_NOEXCEPT {                                      // | || [A.2] FN_SA     ||
  return c_tim_test_staged_and_hub_() && c_tim_test_leaf0_ticks_()                                                   // | || [A.2] SA_1      ||
      && c_tim_test_leaf1_calendar_() && c_tim_test_leaf2_pacer_();                                                // ==| || [A.2] SA_2      ||
}                                                                                                                    // | || [A.2] END_SA    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live 4-Signal Quad Catch/Throw/Tripwire Gate | AUDIT --> CLOSING ]----------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks compile-time OMNI_TRIPWIRE and live 4-Signal Quad gate for Block 5 main() verdict.            | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Maps Floor 2E driver audit verdicts cleanly onto +1/0/-1/-2 so CTest sees exact failure causes.     | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Chains OMNI_TRIPWIRE_GATE, OMNI_THROW_IF, OMNI_CLEAR_IF & OMNI_CATCH_OR over driver self-audit.     | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (4 suites clear) | 0=AWAIT (hold) | -1=ROLLBACK (v==RBK) | NULL=HALT (sa false/HALT)    | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Compile-Time Sealed-Mask Tripwire & Live 4-Signal Quad Driver Gate ]------------------------------- | || [A.3.1] QUAD_GT ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_TIME_SEALED == OMNI_U_CONST(1)) && (OMNI_TIME_MASK_ALL == OMNI_U_CONST(0x07)),                             // | || [A.3] WIRE_2    ||
    c_tim_driver_sealed_wire,                                                                                        // | || [A.3] WIRE_3    ||
    "Tripwire: Standalone C time driver must verify Floor 2E 0x07 mask & SEALED=1"                                   // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/** @brief Evaluate C time verdict through 4-Signal Quad (+1, 0, -1, -2). */                                         // | || [A.3] DOC_TG    ||
OMNI_NODISCARD static inline int c_tim_triad_gate(enum omnicode_c_tim_verdict v) OMNI_NOEXCEPT {                     // | || [A.3] FN_TG     ||
  OMNI_TRIPWIRE_GATE(c_tim_driver_self_audit(), (int)OMNI_CTIM_HALT);                                                // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(v == OMNI_CTIM_HALT, (int)OMNI_CTIM_HALT);                                                           // | || [A.3] TG_HALT   ||
  OMNI_THROW_IF(v == OMNI_CTIM_ROLLBACK, (int)OMNI_CTIM_ROLLBACK);                                                   // | || [A.3] TG_THROW  ||
  OMNI_CLEAR_IF(v == OMNI_CTIM_PROCEED, (int)OMNI_CTIM_PROCEED);                                                     // | || [A.3] TG_CLEAR  ||
  return OMNI_CATCH_OR(v == OMNI_CTIM_AWAIT, (int)OMNI_CTIM_AWAIT, (int)OMNI_CTIM_ROLLBACK);                       // ==| || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] END_TG    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR_MAP | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Maps Floor 2E probe verdicts 1-layer-up to Sabbath/Cornerstone & publishes DAR_MAP 1..4 pointers.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Localizes mul_div, civil/biblical calendar, pacer or Hub DAG regressions straight to shard codes.   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Binds 4-Signal Quad (0xF6/0xF5/0xF4/0xF3/0xFC) and 4 DAR_MAP entries covering T0.F2E.* cleanly.     | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (Floor 2E clear) | 0=AWAIT (hold/rest) | -1=ROLLBACK (0xFB) | NULL=HALT (0xF3/FC/FF)    | || [A.4] T4_COND   ||
// || | ---[ A.4.1: 4-Signal Quad Mapping (0xF6 CLEAR / 0xF5 CATCH / 0xF4 THROW / 0xF3 TRIPWIRE) ]--------------------- | || [A.4.1] SIGNALS ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5/0xFD AWAIT) | -1:THROW (0xF9/0xFB RBK) | NULL:TRIP (0xF3/FC)   | || [A.4] SIG_QUD   ||
// || | ---[ A.4.2: DAR_MAP 1..4 Fault Localization Ledger (data/abi/error_codes/time.toml T0.F2E.*) ]----------------- | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 | target=time/ticks.h    | res=R20 | code=T0.F2E.TICKS.ERR_DISARMED_MONO_LOCK | 0xF3         | || [A.4] DAR_VFY   ||
// || | DAR_MAP 2: sec=A.2 | target=time/calendar.h | res=R10 | code=T0.F2E.CALENDAR.ERR_MALFORMED_ISO8601 | 0xFB       | || [A.4] DAR_VAL   ||
// || | DAR_MAP 3: sec=A.3 | target=time/pacer.h    | res=R15 | code=T0.F2E.PACER.ERR_WATCHDOG_STALL_TRIP | 0xFC        | || [A.4] DAR_ASR   ||
// || | DAR_MAP 4: sec=A.4 | target=time/time.h     | res=R5  | code=T0.F2E.TIME.ERR_FLOOR2E_SEAL_BREACH | 0xF3         | || [A.4] DAR_EMR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Summary (Valid vs Sound Verdict) | Z=0 PROOF ]-------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes A.1..A.4 driver verification into a single VALID + SOUND Proof Sheet for Block 5.       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Confirms static pins, Leaves 0..2 + Hub Flight Cards, vectors & DAR map converge before exit 0.     | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Publishes live PROOF_SHEET verdict bound to C.3 PROOF_CARD and C.1 omni_c_time_test_is_ready().     | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid + Sound Convergence Proof Sheet ]------------------------------------------------------------ | || [A.5.1] SHEET   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & @audit_contract Handshake (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms standalone Floor 2E time checks pass across C and C++ compilers.              : || [A.6] HUMAN     ||
// ||   : For Systems Programmers & Architects: External SOUND Floor 2E DAR cell locking 11 static pins, 1 tripwire,    : || [A.6] ENGINE    ||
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
// || | - [class]   c_probe      : Standalone Floor 2E polyglot probe closing (PLAY->PROJECT->RECORD->COMMIT->WITNESS). | || [C.0] CLASS     ||
// || | - [C.1]     [PLAY] [EXEC]: omni_c_time_test_is_ready() & main() emitting TRACK0_C_TIME_OK rev=5 mask=0x07.      | || [C.0] ITEM_1    ||
// || | - [C.2]     [PROJECT]    : 4 Safe-Stop T4 exits (Macro CPI- : Micro -SI) & Double/Triple-Rail reverse walk.     | || [C.0] ITEM_2    ||
// || | - [C.3]     [RECORD]     : PROOF_CARD, OMNI_C_TIME_DRIVER_ID & OMNI_C_TIME_TEST_SEALED latch.                   | || [C.0] ITEM_3    ||
// || | - [C.4]     [COMMIT]     : Commit Gate Law (pass_on/rest; non-zero exit on fault) & @closing_contract.          | || [C.0] ITEM_4    ||
// || | - [C.5]     [WITNESS]    : Dual-Audience WHY, 4 twin-rail witnesses & Triadic 3rd Key (Psalms 106:40).          | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Readiness Probe & Standalone Polyglot Entrypoint | Z=+1 EXECUTION ]----------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Exports omni_c_time_test_is_ready() & main() gating all 4 suites + Leaves 0..2 & Hub readiness.     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives CTest floor2_time one deterministic PASS/FAIL stdout witness token across 6 dialects.         | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Calls c_tim_triad_gate(PROCEED) & readiness probe, returning 0 on +1:PROCEED else 1.                | || [C.1] DOC_HOW   ||
/** @brief Live Block 5 probe proving Floor 2E 0x07 mask, SEALED=1, Hub & Leaves 0..2 are ready. */                  // | || [C.1] DOC_RDY   ||
OMNI_NODISCARD static inline bool omni_c_time_test_is_ready(void) OMNI_NOEXCEPT {                                    // | || [C.1] FN_RDY    ||
  return (OMNI_TIME_ACTIVE_MASK == OMNI_TIME_MASK_ALL)                                                               // | || [C.1] RDY_1     ||
      && (OMNI_TIME_SEALED == OMNI_U_CONST(1))                                                                       // | || [C.1] RDY_2     ||
      && omni_ticks_is_ready() && omni_calendar_is_ready()                                                           // | || [C.1] RDY_3     ||
      && omni_pacer_is_ready() && omni_time_is_ready();                                                            // ==| || [C.1] RDY_4     ||
}                                                                                                                    // | || [C.1] END_RDY   ||
/** @brief Execute standalone Floor 2E C/C++ time probe across 6 passes & 4 DAR suites. */                           // | || [C.1] DOC_MAIN  ||
int main(void) {                                                                                                     // | || [C.1] MAIN_FN   ||
  if ((c_tim_triad_gate(OMNI_CTIM_PROCEED) != (int)OMNI_CTIM_PROCEED)                                                // | || [C.1] GATE_CK1  ||
      || !omni_c_time_test_is_ready()) {                                                                             // | || [C.1] GATE_CK2  ||
    (void)printf("TRACK0_C_TIME_FAIL gate=-2\n");                                                                    // | || [C.1] ERR_PRN   ||
    return 1;                                                                                                        // | || [C.1] ERR_RET   ||
  }                                                                                                                  // | || [C.1] END_CHK   ||
  (void)printf(                                                                                                      // | || [C.1] OK_PRN1   ||
      "TRACK0_C_TIME_OK rev=%u mask=0x%02X tip=0x%02X muldiv=OK iso8601=OK biblical=OK pacer=OK\n",                  // | || [C.1] OK_PRN2   ||
      (unsigned)OMNI_TIME_INTERFACE_REV,                                                                             // | || [C.1] OK_PRN3   ||
      (unsigned)OMNI_TIME_ACTIVE_MASK,                                                                               // | || [C.1] OK_PRN4   ||
      (unsigned)OMNI_TIME_TIP_MASK);                                                                                 // | || [C.1] OK_PRN5   ||
  return 0;                                                                                                          // | || [C.1] OK_RET    ||
}                                                                                                                    // | || [C.1] END_MAIN  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 outcomes and couples Macro CPI- clarity with Micro -SI driver control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures CTest distinguishes partial 0:AWAIT holds from -1:ROLLBACK failures or NULL:HALT aborts.    | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 documents Double-Rail CPI-<->-SI & Triple-Rail reverse walk.        | || [C.2] DOC_HOW   ||
// || | - proceed_pos1  : +1:PROCEED  ( 6 staged passes 0x00..0x07, Leaves 0..2 + Hub Cards & 6 C/C++ probes exit 0 )   | || [C.2] POS_1     ||
// || | - await_0       : 0:AWAIT     ( Partial stage {0x00..0x03}, Sabbath <still> rest or fallback holds calmly )     | || [C.2] POS_2     ||
// || | - rollback_neg1 : -1:ROLLBACK ( Any mul_div, UTC/ISO, Chalakim, pacer, canary or bad mask mismatch exits 1 )    | || [C.2] POS_3     ||
// || | - halt_null     : NULL:HALT   ( Static ABI pin, tripwire, watchdog 0xFC or lock breach aborts run )             | || [C.2] POS_4     ||
// || | - double_rail   : Macro CPI- (+1:CLEAR..NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) across Leaves 0..2+Hub.| || [C.2] DBL_RL    ||
// || | - triple_rail   : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler.         | || [C.2] TRP_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Driver Identity & Completion Latch | Z=0 RECORD ]---------------------------------+ || [C.3] RECORD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3, B.4] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                         | || [C.3] PC_REF    ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | BATONS=[ctest:floor2_time, verify/playtest_abi.rs, tests/system/bedrock]      | || [C.3] PC_BAT    ||
/** @brief Canonical Track 0 Floor 2E standalone time probe identity matching Block 1 @id. */                        // | || [C.3] DOC_ID    ||
#define OMNI_C_TIME_DRIVER_ID "omnicode.track0.tests.unit.bedrock.c_time"                                            // | || [C.3] SEAL_ID   ||
/** @brief Compile-time standalone Floor 2E driver Block 5 completion latch (1 = sealed). */                         // | || [C.3] DOC_SL    ||
#define OMNI_C_TIME_TEST_SEALED OMNI_U_CONST(1)                                                                      // | || [C.3] SEAL_FLAG ||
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
// ||   : WHY Everyday Builders: Prints clear one-line confirmation once Floor 2E ticks, UTC/Biblical calendars & pacer : || [C.5] HUMAN     ||
// ||   :   pass every traditional and biblical vector cleanly across all six compilers without heap allocations.       : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Consumers: Returns exit 0 and TRACK0_C_TIME_OK banner to CTest and Rust suites.     : || [C.5] ENGINE    ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 6 standards, 6 passes & Leaves 0..2 + Hub Cards clear.       : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR/CATCH:AWAIT; partial stage, Sabbath <still> or fallback held calmly.  : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- THROW:ROLLBACK; mul_div, calendar, pacer, canary or bad mask exits 1.       : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; static pin, tripwire, 0xFC watchdog or lock breach aborts.       : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Psalms 106:40 (open:WEB) [C64.143[0+-++]]                                                : || [C.5] THIRD_REF ||
// ||   :   "Therefore Yahweh burned with anger against his people. He abhorred his inheritance."                       : || [C.5] THIRD_TXT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
