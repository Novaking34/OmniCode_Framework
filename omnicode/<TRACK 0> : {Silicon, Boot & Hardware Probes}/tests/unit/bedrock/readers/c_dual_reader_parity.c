// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 C99..C++23 Dual-Reader Parity    | [Z:+1] META   || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 18 dual readers, 43 pairs & 1 MiB bufs.  | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect live parity summary.    | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/tests/unit/bedrock/readers/c_dual_reader_parity.c  | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.tests.unit.bedrock.c_parity                                                      | || [M.2] ID        ||
// || | @group         track0.tests.unit                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 0 Floor 5 Verification - Polyglot C99..C23 / C++20..23 Live Dual-Reader Parity Harness     | || [M.2] LAYER     ||
// || | @archetype     standalone_c_driver | c_probe | floor5_dual_reader_parity                                        | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <hosted_probe> [ c_probe ] | Option A 143+1 LF = 144 B | Floor 5 Live Parity Driver     | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-22                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Polyglot C/C++ Live Dual-Reader Verifier                                        | || [M.4] SYSTEM    ||
// || | @role          Verify 18 Specialized Dual Readers, 43 Schema Pairs, RDR5/BDK5, 64B OFD1 & 208B/256B RegBank     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (+1:STANDARD = 143+1 LF = 144 B; 1 MiB Zero-Heap Static Buffers; OMNI_NULL)      | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-heap | C99/C11/C17/C23/C++20/C++23 hosted stdio live disk verifier (-Werror -Wpedantic)     | || [M.5] PROFILE   ||
// || | @scale         1 MiB static buffers | 18 specialized dual readers | 43 schema pairs | 19 error shards | OFD1    | || [M.5] SCALE     ||
// || | @wx_safe       false                                                                                            | || [M.5] WX_SAFE   ||
// || | @format        c_probe | live_disk_dual_reader_parity | 4x4_dar_audit                                           | || [EXT] FORMAT    ||
// || | @width_ladder  BEDROCK_NEED_ALL(0xFFFF) -> READERS(0x1FFFF) -> 18 Dual Readers -> 43 Pairs -> 19 Shards         | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT=0xF3/FF | RBK=0xF4/F9/FB | AWAIT=0xF5 | 0xFFFF/0x1FFFF | 43 Pairs | 1 MiB Static Bufs  | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests subsystem:c_parity subsystems:3 class:c_probe floor:5 limb:0x4000 pairs:43          | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: bedrock/bedrock.h (NEED_ALL=1 ONLY) | reads: data/abi/*, data/profiles/*, config/*           | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body; pure 7-bit ASCII).   | || [M.6] INVAR 1   ||
// || |                2. Single-entry #define OMNI_BEDROCK_NEED_ALL 1 + #include "bedrock/bedrock.h" proves 0xFFFF.    | || [M.6] INVAR 2   ||
// || |                3. Zero heap allocations; 1 MiB static buffers; OMNI_NULL everywhere; 18 dual readers + 43 pairs.| || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Genesis 31:49                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And Mizpah; for he said, The LORD watch between me and thee, when we are absent one from another."         : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Genesis 24:27                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "He said, \"Blessed be Yahweh, the God of my master Abraham, who has not forsaken his loving kindness       : || [Z:-1] LIGHT    ||
// ||   :    and his truth toward my master. As for me, Yahweh has led me in the way to the house of my                 : || [Z:-1] LIGHT2   ||
// ||   :    master's relatives.\""                                                                                     : || [Z:-1] LIGHT3   ||
// ||   : @principle Polyglot C99..C23 and C++20..C++23 harness proves dual-reader parity, 64B alignment, and traps     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:78b0fa7d5ebb27693bee8250:3855a66bd2b4129bdf9ed971e055197b8f469fba95cd7e0a      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Compiles across 6 C/C++ dialects to test every Track 0 data & config pair on disk.   : || [M.8] HUMAN     ||
// ||   :   For Systems Programmers & Architects: Proves single-entry bedrock.h NEED_ALL (0xFFFF / 0x1FFFF), all 18     : || [M.8] ENGINE    ||
// ||   :     specialized dual readers, all 43 schema pairs, 19 error shards, 64B OFD1, RDR5/BDK5 & 208B/256B RegBank.  : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_probe | modules=10 | tags=24 | seal=V2 | wx_safe=false | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, Floor 5 live parity posture & ALGO-02 V2 witness locked cleanly; yielding Static Hemisphere X.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Hosted I/O, Single-Entry Bedrock & 1 MiB Caps      || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Hosted Std | [O.2] Bedrock ALL | [O.3] Caps | [O.4] Disk IO | [O.5..O.6] Gate || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 5 Parity Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_probe : Hosted C99..C++23 Floor 5 live parity driver (single-entry bedrock.h NEED_ALL + <stdio.h>).| || [O.0] HOST_CLS  ||
// || | - [O.1]    Hosted Std Headers      : Mounts <stdint.h> and <stdio.h> for bounded read-only disk fixture loading.| || [O.0] ITEM_1    ||
// || | - [O.2]    Single-Entry Bedrock    : #define OMNI_BEDROCK_NEED_ALL 1 + #include "bedrock/bedrock.h" ONLY.       | || [O.0] ITEM_2    ||
// || | - [O.3]    Caps & T4 Verdict Enum  : 1 MiB static buffer cap, 43 schema pairs, 19 shards & T4 verdict ontology. | || [O.0] ITEM_3    ||
// || | - [O.4]    Bounded Disk I/O Helpers: Fixed path joiner, 1 MiB zero-heap file loader & pure C string equality.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate: Everyday/Systems lens & @intake_posture contract yielding to Block 3.      | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hosted Standard Test Harness Headers | Z=0 MACHINE SURFACE ]-------------------------------------------+ || [O.1] HOSTED    ||
// || | DOC: WHAT - Mounts <stdint.h> and <stdio.h> strictly for read-only disk fixture inspection & verdict printing.  | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps zero malloc/free/stdlib heap symbols in scope while exercising freestanding Track 0 headers.  | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Includes <stdint.h> and <stdio.h> before entering single-entry Floor 6 bedrock.h intake.            | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Minimal Hosted Fixed-Width Integer & File I/O Headers ]-------------------------------------------- | || [O.1.1] STD     ||
#include <stdint.h>                                                                                                  // | || [O.1] INC_INT   ||
#include <stdio.h>                                                                                                   // | || [O.1] INC_STDIO ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Single-Entry Track 0 Floor 6 Bedrock Umbrella (NEED_ALL=1 -> 0xFFFF / 0x1FFFF) | Z=0 FIREWALL ]--------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Mounts all 16 Bedrock limbs & all 17 Floor 5 reader leaves strictly through bedrock/bedrock.h.      | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Directly proves zero redundant manual sub-hub includes are needed once Floor 6 capstone is active.  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Sets OMNI_BEDROCK_NEED_ALL 1 and includes "bedrock/bedrock.h" alone with zero sibling includes.     | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Single-Entry Floor 6 Bedrock Master Include ]------------------------------------------------------ | || [O.2.1] BEDROCK ||
#define OMNI_BEDROCK_NEED_ALL 1                                                                                      // | || [O.2] NEED_ALL  ||
#include "bedrock/bedrock.h"                                                                                         // | || [O.2] INC_BDRK  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Zero-Heap 1 MiB Buffer Caps, Schema Quotas & T4 Verdict Ontology | Z=0 BOUNDS ]------------------------+ || [O.3] BOUNDS    ||
// || | DOC: WHAT - Hoists 1 MiB static file cap, 4096B path cap, 43 pairs, 19 shards, 18 readers & T4 verdict enum.    | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates magic literals in Block 3 and gives large expanded data twins ample 1 MiB static space.  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Defines immutable unsigned caps and omnicode_c_parity_verdict (+1/0/-1/-2) in O.3.1.                | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Static Caps, Table Quotas & Quad-State Verdict Ontology ]------------------------------------------ | || [O.3.1] CAPS    ||
#define OMNI_TEST_BUF_CAP OMNI_U_CONST(1048576)                                                                      // | || [O.3] DEF_BUF   ||
#define OMNI_TEST_PATH_CAP OMNI_U_CONST(4096)                                                                        // | || [O.3] DEF_PATH  ||
#define OMNI_PARITY_SCHEMA_PAIR_COUNT OMNI_U_CONST(43)                                                               // | || [O.3] DEF_PAIR  ||
#define OMNI_PARITY_ERROR_SHARD_COUNT OMNI_U_CONST(19)                                                               // | || [O.3] DEF_ERR   ||
#define OMNI_PARITY_EXTRA_PAIR_COUNT OMNI_U_CONST(17)                                                                // | || [O.3] DEF_XTRA  ||
#define OMNI_PARITY_MIN_CFG_TABLES OMNI_U_CONST(21)                                                                  // | || [O.3] DEF_CFGT  ||
#define OMNI_PARITY_TOKEN_LEN_WHOSE OMNI_U_CONST(5)                                                                  // | || [O.3] DEF_WH    ||
#define OMNI_PARITY_TOKEN_LEN_RIGHTS OMNI_U_CONST(6)                                                                 // | || [O.3] DEF_RG    ||
#define OMNI_PARITY_TOKEN_LEN_THEM OMNI_U_CONST(4)                                                                   // | || [O.3] DEF_TH    ||
#define OMNI_PARITY_TOKEN_LEN_BUS OMNI_U_CONST(3)                                                                    // | || [O.3] DEF_BS    ||
#define OMNI_PARITY_REG_RIGHTS_IDX (-8)                                                                              // | || [O.3] DEF_RGI   ||
#define OMNI_PARITY_REG_BUS_IDX (-7)                                                                                 // | || [O.3] DEF_BSI   ||
#define OMNI_PARITY_REG_EXT_MIN (-13)                                                                                // | || [O.3] DEF_EMN   ||
#define OMNI_PARITY_REG_OOB_NEG (-14)                                                                                // | || [O.3] DEF_ON    ||
#define OMNI_PARITY_REG_OOB_POS 14                                                                                   // | || [O.3] DEF_OP    ||
#define OMNI_PARITY_BLOCK_BODY OMNI_U_CONST(3)                                                                       // | || [O.3] DEF_B3    ||
#define OMNI_PARITY_ROOM_MAJOR OMNI_U_CONST(3)                                                                       // | || [O.3] DEF_RMJ   ||
#define OMNI_PARITY_ROOM_MINOR_2 OMNI_U_CONST(2)                                                                     // | || [O.3] DEF_RM2   ||
#define OMNI_PARITY_ROOM_MINOR_4 OMNI_U_CONST(4)                                                                     // | || [O.3] DEF_RM4   ||
#define OMNI_PARITY_REG_SLOT_4 OMNI_U_CONST(4)                                                                       // | || [O.3] DEF_RS4   ||
#define OMNI_PARITY_TRYTE5_MAX_DATA OMNI_U_CONST(242)                                                                // | || [O.3] DEF_T5D   ||
#define OMNI_PARITY_TRYTE5_FIRST_SENT OMNI_U_CONST(243)                                                              // | || [O.3] DEF_T5S   ||
#define OMNI_PARITY_STRIDE_MIN OMNI_U_CONST(224)                                                                     // | || [O.3] DEF_SMIN  ||
#define OMNI_PARITY_STRIDE_IDEAL OMNI_U_CONST(256)                                                                   // | || [O.3] DEF_SIDL  ||
#define OMNI_PARITY_CL_MIN OMNI_U_CONST(32)                                                                          // | || [O.3] DEF_CL32  ||
#define OMNI_PARITY_CL_IDEAL OMNI_U_CONST(64)                                                                        // | || [O.3] DEF_CL64  ||
#define OMNI_PARITY_CL_BAD OMNI_U_CONST(96)                                                                          // | || [O.3] DEF_CL96  ||
#define OMNI_PARITY_VAL_CAFE 0xCAFEBABEULL                                                                           // | || [O.3] DEF_CAFE  ||
#define OMNI_PARITY_VAL_Z0_TEST 0x1234ULL                                                                            // | || [O.3] DEF_Z0T   ||
#define OMNI_PARITY_VAL_SENTINEL 999ULL                                                                              // | || [O.3] DEF_V999  ||
enum omnicode_c_parity_verdict {                                                                                     // | || [O.3] EN_VRD    ||
  OMNI_CPAR_PROCEED = 1,                                                                                             // | || [O.3] VR_P1     ||
  OMNI_CPAR_AWAIT = 0,                                                                                               // | || [O.3] VR_0      ||
  OMNI_CPAR_ROLLBACK = -1,                                                                                           // | || [O.3] VR_N1     ||
  OMNI_CPAR_HALT = -2                                                                                                // | || [O.3] VR_N2     ||
};                                                                                                                   // | || [O.3] EN_VRDE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Bounded Path Join, 1 MiB Static File Reader & String Equality | Z=0 SURFACE ]--------------------------+ || [O.4] SURFACE   ||
// || | DOC: WHAT - Provides zero-heap path joining, 1 MiB static file reading, and exact byte-wise C string equality.  | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Loads all 43 TOML/.tablet schema pairs from disk without malloc or unbounded path concatenation.    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Uses fixed stack path arrays, OMNI_NULL checks, and shared static 1 MiB toml/tablet read buffers.   | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Shared 1 MiB Static Fixture Buffers & Pure Bounded I/O Helpers ]----------------------------------- | || [O.4.1] IO_HELP ||
static char g_parity_toml_buf[OMNI_TEST_BUF_CAP];                                                                    // | || [O.4] G_TBUF    ||
static char g_parity_tab_buf[OMNI_TEST_BUF_CAP];                                                                     // | || [O.4] G_BBUF    ||
/** @brief Joins base and rel into fixed dst[cap] with OMNI_NULL and overflow guards. */                             // | || [O.4] DOC_JOIN  ||
static bool join_path_fixed(                                                                                         // | || [O.4] FN_JOIN1  ||
    char *dst, size_t cap, const char *base, const char *rel) {                                                      // | || [O.4] FN_JOIN2  ||
  size_t pos = 0U;                                                                                                   // | || [O.4] JN_POS    ||
  size_t i = 0U;                                                                                                     // | || [O.4] JN_I      ||
  if (dst == OMNI_NULL || base == OMNI_NULL || rel == OMNI_NULL || cap == 0U) { return false; }                      // | || [O.4] JN_NULL   ||
  for (i = 0U; base[i] != '\0'; ++i) {                                                                               // | || [O.4] JN_LP1    ||
    if (pos + 2U >= cap) { return false; }                                                                           // | || [O.4] JN_B1     ||
    dst[pos++] = base[i];                                                                                            // | || [O.4] JN_C1     ||
  }                                                                                                                  // | || [O.4] JN_LP1E   ||
  if (pos > 0U && dst[pos - 1U] != '/') {                                                                            // | || [O.4] JN_SL     ||
    if (pos + 2U >= cap) { return false; }                                                                           // | || [O.4] JN_SLB    ||
    dst[pos++] = '/';                                                                                                // | || [O.4] JN_SLC    ||
  }                                                                                                                  // | || [O.4] JN_SLE    ||
  for (i = 0U; rel[i] != '\0'; ++i) {                                                                                // | || [O.4] JN_LP2    ||
    if (pos + 1U >= cap) { return false; }                                                                           // | || [O.4] JN_B2     ||
    dst[pos++] = rel[i];                                                                                             // | || [O.4] JN_C2     ||
  }                                                                                                                  // | || [O.4] JN_LP2E   ||
  dst[pos] = '\0';                                                                                                   // | || [O.4] JN_TERM   ||
  return true;                                                                                                       // | || [O.4] JN_OK     ||
}                                                                                                                    // | || [O.4] FN_JOINE  ||
/** @brief Reads base/rel into fixed buffer buf[cap] with zero heap allocation. */                                   // | || [O.4] DOC_RD    ||
static size_t read_file_stack(                                                                                       // | || [O.4] FN_RD1    ||
    const char *base, const char *rel, char *buf, size_t cap) {                                                      // | || [O.4] FN_RD2    ||
  char path[OMNI_TEST_PATH_CAP];                                                                                     // | || [O.4] RD_PATH   ||
  FILE *fp = OMNI_NULL;                                                                                              // | || [O.4] RD_FP     ||
  size_t nread = 0U;                                                                                                 // | || [O.4] RD_N      ||
  if (!join_path_fixed(path, sizeof(path), base, rel)) {                                                             // | || [O.4] RD_JN     ||
    (void)fprintf(stderr, "[ERR ] Path too long for %s/%s\n", base, rel);                                            // | || [O.4] RD_JNE    ||
    return 0U;                                                                                                       // | || [O.4] RD_JNR    ||
  }                                                                                                                  // | || [O.4] RD_JNC    ||
  fp = fopen(path, "rb");                                                                                            // | || [O.4] RD_FOP    ||
  if (fp == OMNI_NULL) {                                                                                             // | || [O.4] RD_NL     ||
    (void)fprintf(stderr, "[ERR ] Failed to open fixture: %s\n", path);                                              // | || [O.4] RD_NLE    ||
    return 0U;                                                                                                       // | || [O.4] RD_NLR    ||
  }                                                                                                                  // | || [O.4] RD_NLC    ||
  nread = fread(buf, 1U, cap, fp);                                                                                   // | || [O.4] RD_FRD    ||
  (void)fclose(fp);                                                                                                  // | || [O.4] RD_FCL    ||
  if (nread == 0U || nread >= cap) {                                                                                 // | || [O.4] RD_CAP    ||
    (void)fprintf(stderr, "[ERR ] Fixture empty or overflows 1 MiB buffer cap: %s\n", path);                         // | || [O.4] RD_CAPE   ||
    return 0U;                                                                                                       // | || [O.4] RD_CAPR   ||
  }                                                                                                                  // | || [O.4] RD_CAPC   ||
  buf[nread] = '\0';                                                                                                 // | || [O.4] RD_TERM   ||
  return nread;                                                                                                      // | || [O.4] RD_OK     ||
}                                                                                                                    // | || [O.4] FN_RDE    ||
/** @brief Exact null-terminated ASCII string equality with OMNI_NULL guard. */                                      // | || [O.4] DOC_SEQ   ||
static bool str_eq_c(const char *a, const char *b) {                                                                 // | || [O.4] FN_SEQ1   ||
  size_t i = 0U;                                                                                                     // | || [O.4] SQ_I      ||
  if (a == OMNI_NULL || b == OMNI_NULL) { return false; }                                                            // | || [O.4] SQ_NULL   ||
  while (a[i] != '\0' && b[i] != '\0') {                                                                             // | || [O.4] SQ_LP     ||
    if (a[i] != b[i]) { return false; }                                                                              // | || [O.4] SQ_NEQ    ||
    i += 1U;                                                                                                         // | || [O.4] SQ_INC    ||
  }                                                                                                                  // | || [O.4] SQ_LPE    ||
  return a[i] == b[i];                                                                                               // | || [O.4] SQ_RET    ||
}                                                                                                                    // | || [O.4] FN_SEQE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Loads every real Track 0 file into fixed 1 MiB buffers without malloc or heap growth.  : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Hosted test harness proving single-entry bedrock.h NEED_ALL (0xFFFF)    : || [Z:-1] ENGINE   ||
// ||   :   exposes all 18 Floor 5 readers, RDR5/BDK5 PODs, 64B OFD1 wire & 43 disk schema twins cleanly.               : || [Z:-1] ENGINE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_probe | hosted_io=true | zero_heap=true | omni_null=true | buf_cap=1048576            : || [O.6] PROMISE   ||
// ||   : Single-entry bedrock.h NEED_ALL and 1 MiB zero-heap static buffers ready; yielding cleanly to Block 3.        : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Live Triangles, 18 Specialized Readers & 43 Pairs          || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Sentinels/Regs | [B.2] 18 Specialized Dual Readers | [B.3] 43 Pairs & Traps | B.4   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Floor 5 Live Parity Cogs (B.1..B.3 -> B.4) | Z=0 NAVIGATION MAP ]-----------------+ || [B.0] Z=0 BOX   ||
// || | B.0 Internal Flow (Y-Space): [O.6] -> [B.1] Sent/Reg Triangles -> [B.2] 18 Dual Readers -> [B.3] 43 Pairs -> B4 | || [B.0] FLOW      ||
// || | - [B.1] [Square]   Core Triangles       : 13-Sentinel & 27-Register TOML/tablet/compiled parity + trace checks. | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> 18 Specialized Duals : Live disk dual verification across all 18 domain/config/profile twins.| || [B.0] COG_2     ||
// || | - [B.3] {Circle}   43 Pairs, Traps & RB : 43/43 schema V2 seals, 19 error shards, 64B OFD1, RegBank & W^X traps.| || [B.0] COG_3     ||
// || | - [B.4]            Dual WHY & Contract  : Locks zero-heap 3-subsystem c_probe body contract before Block 4.     | || [B.0] COG_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Sentinels & Registers Disk Triangle Verifiers | Z=0 COGS ]------------------------------------+ || [B.1] Z=0 BOX   ||
// || | DOC: WHAT - Verifies 13 Tryte5 sentinels and 27 signed registers across live TOML, .tablet, and C tables.       | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Pins exact 3-way provenance line order, room numbers, and Option 4 (-8 rights / -7 bus) tokens.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Parses live disk twins via *_with_trace() into stack structs and checks monotonic origin ordering.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Live 13-Sentinel & 27-Register Three-Way Disk Triangle Verifiers ]--------------------------------- | || [B.1.1] TRIANGL ||
/** @brief Verifies live sentinels.{toml,tablet} three-way parity and trace provenance. */                           // | || [B.1] DOC_VST   ||
static int verify_sentinels_triangle(const char *base, bool verbose) {                                               // | || [B.1] FN_VST    ||
  size_t toml_len = read_file_stack(                                                                                 // | || [B.1] ST_TL     ||
      base, "data/abi/sentinels/sentinels.toml", g_parity_toml_buf, sizeof(g_parity_toml_buf));                      // | || [B.1] ST_TL2    ||
  size_t tab_len = read_file_stack(                                                                                  // | || [B.1] ST_BL     ||
      base, "data/abi/sentinels/sentinels.tablet", g_parity_tab_buf, sizeof(g_parity_tab_buf));                      // | || [B.1] ST_BL2    ||
  omnicode_sentinel_table_t from_toml;                                                                               // | || [B.1] ST_FTM    ||
  omnicode_sentinel_table_t from_tab;                                                                                // | || [B.1] ST_FTB    ||
  omnicode_sentinel_table_t compiled;                                                                                // | || [B.1] ST_CMP    ||
  omnicode_sentinel_trace_t toml_tr;                                                                                 // | || [B.1] ST_MT     ||
  omnicode_sentinel_trace_t tab_tr;                                                                                  // | || [B.1] ST_BT     ||
  enum omnicode_scan_status rc_tm = OMNI_SCAN_ERR_BOUNDS;                                                            // | || [B.1] ST_RTM    ||
  enum omnicode_scan_status rc_tb = OMNI_SCAN_ERR_BOUNDS;                                                            // | || [B.1] ST_RTB    ||
  size_t i = 0U;                                                                                                     // | || [B.1] ST_I      ||
  if (toml_len == 0U || tab_len == 0U) { return 1; }                                                                 // | || [B.1] ST_LEN    ||
  rc_tm = omni_parse_sentinels_toml_with_trace(g_parity_toml_buf, toml_len, &from_toml, &toml_tr);                   // | || [B.1] ST_PTM0   ||
  if (rc_tm != OMNI_SCAN_OK) {                                                                                       // | || [B.1] ST_PTM    ||
    (void)fprintf(stderr, "[ERR ] omni_parse_sentinels_toml_with_trace failed\n");                                   // | || [B.1] ST_PTME   ||
    return 1;                                                                                                        // | || [B.1] ST_PTMR   ||
  }                                                                                                                  // | || [B.1] ST_PTMC   ||
  rc_tb = omni_parse_sentinels_tablet_with_trace(g_parity_tab_buf, tab_len, &from_tab, &tab_tr);                     // | || [B.1] ST_PTB0   ||
  if (rc_tb != OMNI_SCAN_OK) {                                                                                       // | || [B.1] ST_PTB    ||
    (void)fprintf(stderr, "[ERR ] omni_parse_sentinels_tablet_with_trace failed\n");                                 // | || [B.1] ST_PTBE   ||
    return 1;                                                                                                        // | || [B.1] ST_PTBR   ||
  }                                                                                                                  // | || [B.1] ST_PTBC   ||
  omni_sentinel_table_canonical(&compiled);                                                                          // | || [B.1] ST_CAN    ||
  if (!omni_sentinel_tables_equal(&from_toml, &compiled)                                                             // | || [B.1] ST_EQ1    ||
      || !omni_sentinel_tables_equal(&from_tab, &compiled)                                                           // | || [B.1] ST_EQ2    ||
      || !omni_sentinel_tables_equal(&from_toml, &from_tab)) {                                                       // | || [B.1] ST_EQ3    ||
    (void)fprintf(stderr, "[ERR ] Sentinel triangle mismatch (toml/tablet/compiled)\n");                             // | || [B.1] ST_EQE    ||
    return 1;                                                                                                        // | || [B.1] ST_EQR    ||
  }                                                                                                                  // | || [B.1] ST_EQC    ||
  if (tab_tr.entry_origins[0].block != OMNI_PARITY_BLOCK_BODY                                                        // | || [B.1] ST_PV1A   ||
      || tab_tr.entry_origins[0].room_major != OMNI_PARITY_ROOM_MAJOR                                                // | || [B.1] ST_PV1B   ||
      || tab_tr.entry_origins[0].room_minor != 1U                                                                    // | || [B.1] ST_PV2    ||
      || (tab_tr.entry_origins[OMNI_TRYTE5_SENTINEL_COUNT - 1U].room_minor                                           // | || [B.1] ST_PV2B1  ||
          != OMNI_PARITY_ROOM_MINOR_4)                                                                               // | || [B.1] ST_PV2B2  ||
      || tab_tr.entry_origins[0].line_start == 0U || toml_tr.entry_origins[0].line_start == 0U) {                    // | || [B.1] ST_PV3    ||
    (void)fprintf(stderr, "[ERR ] Sentinel trace provenance mismatch\n");                                            // | || [B.1] ST_PVE    ||
    return 1;                                                                                                        // | || [B.1] ST_PVR    ||
  }                                                                                                                  // | || [B.1] ST_PVC    ||
  for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                                // | || [B.1] ST_LP     ||
    if (toml_tr.entry_origins[i].line_end < toml_tr.entry_origins[i].line_start) {                                   // | || [B.1] ST_INV    ||
      (void)fprintf(stderr, "[ERR ] Sentinel TOML span inverted\n");                                                 // | || [B.1] ST_INVE   ||
      return 1;                                                                                                      // | || [B.1] ST_INVR   ||
    }                                                                                                                // | || [B.1] ST_INVC   ||
    if (i > 0U                                                                                                       // | || [B.1] ST_ORD1   ||
        && (tab_tr.entry_origins[i].line_start <= tab_tr.entry_origins[i - 1U].line_start                            // | || [B.1] ST_ORD2   ||
            || toml_tr.entry_origins[i].line_start <= toml_tr.entry_origins[i - 1U].line_start)) {                   // | || [B.1] ST_ORD3   ||
      (void)fprintf(stderr, "[ERR ] Sentinel trace line order not strictly increasing\n");                           // | || [B.1] ST_ORDE   ||
      return 1;                                                                                                      // | || [B.1] ST_ORDR   ||
    }                                                                                                                // | || [B.1] ST_ORDC   ||
  }                                                                                                                  // | || [B.1] ST_LPE    ||
  if (verbose) {                                                                                                     // | || [B.1] ST_VB     ||
    (void)printf("[C/C++ TRACE] Sentinels: %s/data/abi/sentinels/sentinels.{tablet,toml}\n", base);                  // | || [B.1] ST_VBH    ||
    for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                              // | || [B.1] ST_VLP    ||
      const omnicode_sentinel_spec_t *sp = &from_tab.entries[i];                                                     // | || [B.1] ST_VSP    ||
      const omnicode_source_origin_t *to = &tab_tr.entry_origins[i];                                                 // | || [B.1] ST_VTO    ||
      const omnicode_source_origin_t *mo = &toml_tr.entry_origins[i];                                                // | || [B.1] ST_VMO    ||
      (void)printf(                                                                                                  // | || [B.1] ST_VP1    ||
          "  %3u 0x%02X %-18s | tablet B%u/R%u.%u:L%u | toml L%u..L%u [OK]\n",                                       // | || [B.1] ST_VP2    ||
          (unsigned)sp->byte_dec, (unsigned)sp->byte_dec, sp->symbol,                                                // | || [B.1] ST_VP3    ||
          (unsigned)to->block, (unsigned)to->room_major, (unsigned)to->room_minor,                                   // | || [B.1] ST_VP4    ||
          (unsigned)to->line_start, (unsigned)mo->line_start, (unsigned)mo->line_end);                               // | || [B.1] ST_VP5    ||
    }                                                                                                                // | || [B.1] ST_VLPE   ||
  }                                                                                                                  // | || [B.1] ST_VBE    ||
  return 0;                                                                                                          // | || [B.1] ST_OK     ||
}                                                                                                                    // | || [B.1] FN_VSTE   ||
/** @brief Verifies live registers.{toml,tablet} three-way parity, Option 4 tokens & traces. */                      // | || [B.1] DOC_VRT   ||
static int verify_registers_triangle(const char *base, bool verbose) {                                               // | || [B.1] FN_VRT    ||
  size_t toml_len = read_file_stack(                                                                                 // | || [B.1] RT_TL     ||
      base, "data/abi/registers/registers.toml", g_parity_toml_buf, sizeof(g_parity_toml_buf));                      // | || [B.1] RT_TL2    ||
  size_t tab_len = read_file_stack(                                                                                  // | || [B.1] RT_BL     ||
      base, "data/abi/registers/registers.tablet", g_parity_tab_buf, sizeof(g_parity_tab_buf));                      // | || [B.1] RT_BL2    ||
  omnicode_reg_table_t from_toml;                                                                                    // | || [B.1] RT_FTM    ||
  omnicode_reg_table_t from_tab;                                                                                     // | || [B.1] RT_FTB    ||
  omnicode_reg_table_t compiled;                                                                                     // | || [B.1] RT_CMP    ||
  omnicode_reg_trace_t toml_tr;                                                                                      // | || [B.1] RT_MT     ||
  omnicode_reg_trace_t tab_tr;                                                                                       // | || [B.1] RT_BT     ||
  enum omnicode_scan_status rc_tm = OMNI_SCAN_ERR_BOUNDS;                                                            // | || [B.1] RT_RTM    ||
  enum omnicode_scan_status rc_tb = OMNI_SCAN_ERR_BOUNDS;                                                            // | || [B.1] RT_RTB    ||
  size_t i = 0U;                                                                                                     // | || [B.1] RT_I      ||
  if (toml_len == 0U || tab_len == 0U) { return 1; }                                                                 // | || [B.1] RT_LEN    ||
  rc_tm = omni_parse_registers_toml_with_trace(g_parity_toml_buf, toml_len, &from_toml, &toml_tr);                   // | || [B.1] RT_PTM0   ||
  if (rc_tm != OMNI_SCAN_OK) {                                                                                       // | || [B.1] RT_PTM    ||
    (void)fprintf(stderr, "[ERR ] omni_parse_registers_toml_with_trace failed\n");                                   // | || [B.1] RT_PTME   ||
    return 1;                                                                                                        // | || [B.1] RT_PTMR   ||
  }                                                                                                                  // | || [B.1] RT_PTMC   ||
  rc_tb = omni_parse_registers_tablet_with_trace(g_parity_tab_buf, tab_len, &from_tab, &tab_tr);                     // | || [B.1] RT_PTB0   ||
  if (rc_tb != OMNI_SCAN_OK) {                                                                                       // | || [B.1] RT_PTB    ||
    (void)fprintf(stderr, "[ERR ] omni_parse_registers_tablet_with_trace failed\n");                                 // | || [B.1] RT_PTBE   ||
    return 1;                                                                                                        // | || [B.1] RT_PTBR   ||
  }                                                                                                                  // | || [B.1] RT_PTBC   ||
  omni_reg_table_canonical(&compiled);                                                                               // | || [B.1] RT_CAN    ||
  if (!omni_reg_tables_equal(&from_toml, &compiled)                                                                  // | || [B.1] RT_EQ1    ||
      || !omni_reg_tables_equal(&from_tab, &compiled)                                                                // | || [B.1] RT_EQ2    ||
      || !omni_reg_tables_equal(&from_toml, &from_tab)) {                                                            // | || [B.1] RT_EQ3    ||
    (void)fprintf(stderr, "[ERR ] Register triangle mismatch (toml/tablet/compiled)\n");                             // | || [B.1] RT_EQE    ||
    return 1;                                                                                                        // | || [B.1] RT_EQR    ||
  }                                                                                                                  // | || [B.1] RT_EQC    ||
  {                                                                                                                  // | || [B.1] RT_LKP0   ||
    const omnicode_reg_spec_t *w_pr =                                                                                // | || [B.1] RT_LKP1A  ||
        omni_reg_lookup_by_token(&from_tab, "whose", OMNI_PARITY_TOKEN_LEN_WHOSE);                                   // | || [B.1] RT_LKP1B  ||
    const omnicode_reg_spec_t *w_al =                                                                                // | || [B.1] RT_LKP2A  ||
        omni_reg_lookup_by_token(&from_tab, "rights", OMNI_PARITY_TOKEN_LEN_RIGHTS);                                 // | || [B.1] RT_LKP2B  ||
    const omnicode_reg_spec_t *b_pr =                                                                                // | || [B.1] RT_LKP3A  ||
        omni_reg_lookup_by_token(&from_tab, "them", OMNI_PARITY_TOKEN_LEN_THEM);                                     // | || [B.1] RT_LKP3B  ||
    const omnicode_reg_spec_t *b_al =                                                                                // | || [B.1] RT_LKP4A  ||
        omni_reg_lookup_by_token(&from_tab, "bus", OMNI_PARITY_TOKEN_LEN_BUS);                                       // | || [B.1] RT_LKP4B  ||
    if (w_pr == OMNI_NULL || w_pr != w_al || w_pr->index != OMNI_PARITY_REG_RIGHTS_IDX                               // | || [B.1] RT_LKP5   ||
        || b_pr == OMNI_NULL || b_pr != b_al || b_pr->index != OMNI_PARITY_REG_BUS_IDX) {                            // | || [B.1] RT_LKP6   ||
      (void)fprintf(stderr, "[ERR ] Option 4 token lookup (-8 rights, -7 bus) drifted\n");                           // | || [B.1] RT_LKPE   ||
      return 1;                                                                                                      // | || [B.1] RT_LKPR   ||
    }                                                                                                                // | || [B.1] RT_LKPC   ||
  }                                                                                                                  // | || [B.1] RT_LKPE2  ||
  if (tab_tr.entry_origins[0].block != OMNI_PARITY_BLOCK_BODY                                                        // | || [B.1] RT_PV1A   ||
      || tab_tr.entry_origins[0].room_major != OMNI_PARITY_ROOM_MAJOR                                                // | || [B.1] RT_PV1B   ||
      || tab_tr.entry_origins[0].room_minor != 1U                                                                    // | || [B.1] RT_PV2A   ||
      || tab_tr.entry_origins[OMNI_PARITY_REG_SLOT_4].room_minor != OMNI_PARITY_ROOM_MINOR_2                         // | || [B.1] RT_PV2B   ||
      || tab_tr.entry_origins[OMNI_REG_SLOTS_TOTAL - 1U].room_minor != OMNI_PARITY_ROOM_MINOR_4                      // | || [B.1] RT_PV3    ||
      || tab_tr.entry_origins[0].line_start == 0U || toml_tr.entry_origins[0].line_start == 0U) {                    // | || [B.1] RT_PV4    ||
    (void)fprintf(stderr, "[ERR ] Register trace provenance mismatch\n");                                            // | || [B.1] RT_PVE    ||
    return 1;                                                                                                        // | || [B.1] RT_PVR    ||
  }                                                                                                                  // | || [B.1] RT_PVC    ||
  for (i = 0U; i < OMNI_REG_SLOTS_TOTAL; ++i) {                                                                      // | || [B.1] RT_LP     ||
    if (toml_tr.entry_origins[i].line_end < toml_tr.entry_origins[i].line_start) {                                   // | || [B.1] RT_INV    ||
      (void)fprintf(stderr, "[ERR ] Register TOML span inverted\n");                                                 // | || [B.1] RT_INVE   ||
      return 1;                                                                                                      // | || [B.1] RT_INVR   ||
    }                                                                                                                // | || [B.1] RT_INVC   ||
    if (i > 0U                                                                                                       // | || [B.1] RT_ORD1   ||
        && (tab_tr.entry_origins[i].line_start <= tab_tr.entry_origins[i - 1U].line_start                            // | || [B.1] RT_ORD2   ||
            || toml_tr.entry_origins[i].line_start <= toml_tr.entry_origins[i - 1U].line_start)) {                   // | || [B.1] RT_ORD3   ||
      (void)fprintf(stderr, "[ERR ] Register trace line order not strictly increasing\n");                           // | || [B.1] RT_ORDE   ||
      return 1;                                                                                                      // | || [B.1] RT_ORDR   ||
    }                                                                                                                // | || [B.1] RT_ORDC   ||
  }                                                                                                                  // | || [B.1] RT_LPE    ||
  if (verbose) {                                                                                                     // | || [B.1] RT_VB     ||
    (void)printf("[C/C++ TRACE] Registers: %s/data/abi/registers/registers.{tablet,toml}\n", base);                  // | || [B.1] RT_VBH    ||
    for (i = 0U; i < OMNI_REG_SLOTS_TOTAL; ++i) {                                                                    // | || [B.1] RT_VLP    ||
      const omnicode_reg_spec_t *sp = &from_tab.entries[i];                                                          // | || [B.1] RT_VSP    ||
      const omnicode_source_origin_t *to = &tab_tr.entry_origins[i];                                                 // | || [B.1] RT_VTO    ||
      const omnicode_source_origin_t *mo = &toml_tr.entry_origins[i];                                                // | || [B.1] RT_VMO    ||
      (void)printf(                                                                                                  // | || [B.1] RT_VP1    ||
          "  %+3d %s %-8s [%-7s] off=%3d %-10s | "                                                                   // | || [B.1] RT_VP2    ||
          "tablet B%u/R%u.%u:L%u | toml L%u..L%u [OK]\n",                                                            // | || [B.1] RT_VP2B   ||
          (int)sp->index, sp->tribble, sp->name, sp->alias, (int)sp->storage_offset_bytes,                           // | || [B.1] RT_VP3    ||
          sp->x86_64, (unsigned)to->block, (unsigned)to->room_major,                                                 // | || [B.1] RT_VP4    ||
          (unsigned)to->room_minor, (unsigned)to->line_start,                                                        // | || [B.1] RT_VP5    ||
          (unsigned)mo->line_start, (unsigned)mo->line_end);                                                         // | || [B.1] RT_VP6    ||
    }                                                                                                                // | || [B.1] RT_VLPE   ||
  }                                                                                                                  // | || [B.1] RT_VBE    ||
  return 0;                                                                                                          // | || [B.1] RT_OK     ||
}                                                                                                                    // | || [B.1] FN_VRTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> All 18 Floor 5 Specialized Dual Readers & RDR5/BDK5 POD Verification | Z=0 COGS ]-----------+ || [B.2] Z=0 BOX   ||
// || | DOC: WHAT - Exercises all 18 specialized Floor 5 omni_verify_*_dual() readers against live TOML/.tablet twins.  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees every Floor 0..6 spec table (PRE5..QRN5, PRF5, CFG5, RDR5, BDK5) hydrates cleanly.       | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Loads each live twin into 1 MiB static buffers, calls omni_verify_*_dual(), and tests W^X traps.    | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Live 18-Pair Specialized Domain, Profile & Config Dual-Reader Verifiers ]-------------------------- | || [B.2.1] DUALS   ||
/** @brief Loads a live TOML/.tablet twin into shared 1 MiB buffers for dual verification. */                        // | || [B.2] DOC_LOAD  ||
static bool load_twin_pair(                                                                                          // | || [B.2] FN_LOAD   ||
    const char *base, const char *tm_rel, const char *tb_rel, size_t *out_tm, size_t *out_tb) {                      // | || [B.2] FN_LOAD2  ||
  size_t tl = 0U;                                                                                                    // | || [B.2] LD_TL     ||
  size_t bl = 0U;                                                                                                    // | || [B.2] LD_BL     ||
  if (out_tm == OMNI_NULL || out_tb == OMNI_NULL) { return false; }                                                  // | || [B.2] LD_NL     ||
  tl = read_file_stack(base, tm_rel, g_parity_toml_buf, sizeof(g_parity_toml_buf));                                  // | || [B.2] LD_R1     ||
  bl = read_file_stack(base, tb_rel, g_parity_tab_buf, sizeof(g_parity_tab_buf));                                    // | || [B.2] LD_R2     ||
  if (tl == 0U || bl == 0U) { return false; }                                                                        // | || [B.2] LD_ZERO   ||
  *out_tm = tl;                                                                                                      // | || [B.2] LD_OT     ||
  *out_tb = bl;                                                                                                      // | || [B.2] LD_OB     ||
  return true;                                                                                                       // | || [B.2] LD_OK     ||
}                                                                                                                    // | || [B.2] FN_LOADE  ||
/** @brief Exercises Floor 0..2 specialized dual readers (prelude..vault). */                                        // | || [B.2] DOC_DL1   ||
static int verify_specialized_dual_readers_lo(const char *base) {                                                    // | || [B.2] FN_DL1    ||
  const char *tb = g_parity_toml_buf;                                                                                // | || [B.2] DL1_TB    ||
  const char *bb = g_parity_tab_buf;                                                                                 // | || [B.2] DL1_BB    ||
  size_t tl = 0U;                                                                                                    // | || [B.2] DL1_TL    ||
  size_t bl = 0U;                                                                                                    // | || [B.2] DL1_BL    ||
  omnicode_data_identity_t id;                                                                                       // | || [B.2] DL1_ID    ||
  {                                                                                                                  // | || [B.2] PRE_OP    ||
    omnicode_prelude_spec_table_t t;                                                                                 // | || [B.2] PRE_T     ||
    if (!load_twin_pair(                                                                                             // | || [B.2] PRE_L1    ||
            base, "data/abi/prelude/prelude.toml", "data/abi/prelude/prelude.tablet", &tl, &bl)                      // | || [B.2] PRE_L2    ||
        || omni_verify_prelude_dual(tb, tl, bb, bl, &t, &id) != OMNI_SCAN_OK) {                                      // | || [B.2] PRE_V     ||
      (void)fprintf(stderr, "[ERR ] omni_verify_prelude_dual failed\n");                                             // | || [B.2] PRE_E     ||
      return 1;                                                                                                      // | || [B.2] PRE_R     ||
    }                                                                                                                // | || [B.2] PRE_C     ||
  }                                                                                                                  // | || [B.2] PRE_END   ||
  {                                                                                                                  // | || [B.2] CHS_OP    ||
    omnicode_chassis_spec_table_t t;                                                                                 // | || [B.2] CHS_T     ||
    if (!load_twin_pair(                                                                                             // | || [B.2] CHS_L1    ||
            base, "data/abi/chassis/chassis.toml", "data/abi/chassis/chassis.tablet", &tl, &bl)                      // | || [B.2] CHS_L2    ||
        || omni_verify_chassis_dual(tb, tl, bb, bl, &t, &id) != OMNI_SCAN_OK                                         // | || [B.2] CHS_V     ||
        || t.spec_magic != (uint32_t)OMNI_CHASSIS_SPEC_MAGIC) {                                                      // | || [B.2] CHS_M     ||
      (void)fprintf(stderr, "[ERR ] omni_verify_chassis_dual failed\n");                                             // | || [B.2] CHS_E     ||
      return 1;                                                                                                      // | || [B.2] CHS_R     ||
    }                                                                                                                // | || [B.2] CHS_C     ||
  }                                                                                                                  // | || [B.2] CHS_END   ||
  {                                                                                                                  // | || [B.2] SCN_OP    ||
    omnicode_scan_spec_table_t t;                                                                                    // | || [B.2] SCN_T     ||
    if (!load_twin_pair(base, "data/abi/scan/scan.toml", "data/abi/scan/scan.tablet", &tl, &bl)                      // | || [B.2] SCN_L     ||
        || omni_verify_scan_dual(tb, tl, bb, bl, &t, &id) != OMNI_SCAN_OK) {                                         // | || [B.2] SCN_V     ||
      (void)fprintf(stderr, "[ERR ] omni_verify_scan_dual failed\n");                                                // | || [B.2] SCN_E     ||
      return 1;                                                                                                      // | || [B.2] SCN_R     ||
    }                                                                                                                // | || [B.2] SCN_C     ||
  }                                                                                                                  // | || [B.2] SCN_END   ||
  {                                                                                                                  // | || [B.2] TRT_OP    ||
    omnicode_trit_spec_table_t t;                                                                                    // | || [B.2] TRT_T     ||
    if (!load_twin_pair(base, "data/abi/trit/trit.toml", "data/abi/trit/trit.tablet", &tl, &bl)                      // | || [B.2] TRT_L     ||
        || omni_verify_trit_dual(tb, tl, bb, bl, &t, &id) != OMNI_SCAN_OK) {                                         // | || [B.2] TRT_V     ||
      (void)fprintf(stderr, "[ERR ] omni_verify_trit_dual failed\n");                                                // | || [B.2] TRT_E     ||
      return 1;                                                                                                      // | || [B.2] TRT_R     ||
    }                                                                                                                // | || [B.2] TRT_C     ||
  }                                                                                                                  // | || [B.2] TRT_END   ||
  {                                                                                                                  // | || [B.2] INT_OP    ||
    omnicode_integrity_spec_table_t t;                                                                               // | || [B.2] INT_T     ||
    if (!load_twin_pair(base, "data/abi/integrity/integrity.toml",                                                   // | || [B.2] INT_L1    ||
                        "data/abi/integrity/integrity.tablet", &tl, &bl)                                             // | || [B.2] INT_L2    ||
        || omni_verify_integrity_dual(tb, tl, bb, bl, &t, &id) != OMNI_SCAN_OK) {                                    // | || [B.2] INT_V     ||
      (void)fprintf(stderr, "[ERR ] omni_verify_integrity_dual failed\n");                                           // | || [B.2] INT_E     ||
      return 1;                                                                                                      // | || [B.2] INT_R     ||
    }                                                                                                                // | || [B.2] INT_C     ||
  }                                                                                                                  // | || [B.2] INT_END   ||
  {                                                                                                                  // | || [B.2] TIM_OP    ||
    omnicode_time_spec_table_t t;                                                                                    // | || [B.2] TIM_T     ||
    if (!load_twin_pair(base, "data/abi/time/time.toml", "data/abi/time/time.tablet", &tl, &bl)                      // | || [B.2] TIM_L     ||
        || omni_verify_time_dual(tb, tl, bb, bl, &t, &id) != OMNI_SCAN_OK) {                                         // | || [B.2] TIM_V     ||
      (void)fprintf(stderr, "[ERR ] omni_verify_time_dual failed\n");                                                // | || [B.2] TIM_E     ||
      return 1;                                                                                                      // | || [B.2] TIM_R     ||
    }                                                                                                                // | || [B.2] TIM_C     ||
  }                                                                                                                  // | || [B.2] TIM_END   ||
  {                                                                                                                  // | || [B.2] STD_OP    ||
    omnicode_std_spec_table_t t;                                                                                     // | || [B.2] STD_T     ||
    if (!load_twin_pair(base, "data/abi/std/std.toml", "data/abi/std/std.tablet", &tl, &bl)                          // | || [B.2] STD_L     ||
        || omni_verify_std_dual(tb, tl, bb, bl, &t, &id) != OMNI_SCAN_OK) {                                          // | || [B.2] STD_V     ||
      (void)fprintf(stderr, "[ERR ] omni_verify_std_dual failed\n");                                                 // | || [B.2] STD_E     ||
      return 1;                                                                                                      // | || [B.2] STD_R     ||
    }                                                                                                                // | || [B.2] STD_C     ||
  }                                                                                                                  // | || [B.2] STD_END   ||
  {                                                                                                                  // | || [B.2] VLT_OP    ||
    omnicode_vault_spec_table_t t;                                                                                   // | || [B.2] VLT_T     ||
    if (!load_twin_pair(base, "data/abi/vault/vault.toml", "data/abi/vault/vault.tablet", &tl, &bl)                  // | || [B.2] VLT_L     ||
        || omni_verify_vault_dual(tb, tl, bb, bl, &t, &id) != OMNI_SCAN_OK) {                                        // | || [B.2] VLT_V     ||
      (void)fprintf(stderr, "[ERR ] omni_verify_vault_dual failed\n");                                               // | || [B.2] VLT_E     ||
      return 1;                                                                                                      // | || [B.2] VLT_R     ||
    }                                                                                                                // | || [B.2] VLT_C     ||
  }                                                                                                                  // | || [B.2] VLT_END   ||
  return 0;                                                                                                          // | || [B.2] DL1_OK    ||
}                                                                                                                    // | || [B.2] FN_DL1E   ||
/** @brief Exercises Floor 3..5 dual readers (isa..quarantine, config, profiles) & RDR5/BDK5. */                     // | || [B.2] DOC_DL2   ||
static int verify_specialized_dual_readers_hi(const char *base) {                                                    // | || [B.2] FN_DL2    ||
  const char *tb = g_parity_toml_buf;                                                                                // | || [B.2] DL2_TB    ||
  const char *bb = g_parity_tab_buf;                                                                                 // | || [B.2] DL2_BB    ||
  size_t tl = 0U;                                                                                                    // | || [B.2] DL2_TL    ||
  size_t bl = 0U;                                                                                                    // | || [B.2] DL2_BL    ||
  omnicode_data_identity_t id;                                                                                       // | || [B.2] DL2_ID    ||
  omnicode_readers_spec_table_t rdr_tbl;                                                                             // | || [B.2] DL2_RDR   ||
  omnicode_bedrock_spec_table_t bdk_tbl;                                                                             // | || [B.2] DL2_BDK   ||
  {                                                                                                                  // | || [B.2] ISA_OP    ||
    omnicode_isa_spec_table_t t;                                                                                     // | || [B.2] ISA_T     ||
    if (!load_twin_pair(base, "data/abi/isa/isa.toml", "data/abi/isa/isa.tablet", &tl, &bl)                          // | || [B.2] ISA_L     ||
        || omni_verify_isa_dual(tb, tl, bb, bl, &t, &id) != OMNI_SCAN_OK) {                                          // | || [B.2] ISA_V     ||
      (void)fprintf(stderr, "[ERR ] omni_verify_isa_dual failed\n");                                                 // | || [B.2] ISA_E     ||
      return 1;                                                                                                      // | || [B.2] ISA_R     ||
    }                                                                                                                // | || [B.2] ISA_C     ||
  }                                                                                                                  // | || [B.2] ISA_END   ||
  {                                                                                                                  // | || [B.2] CAP_OP    ||
    omnicode_capabilities_spec_table_t t;                                                                            // | || [B.2] CAP_T     ||
    if (!load_twin_pair(base, "data/abi/capabilities/capabilities.toml",                                             // | || [B.2] CAP_L1    ||
                        "data/abi/capabilities/capabilities.tablet", &tl, &bl)                                       // | || [B.2] CAP_L2    ||
        || omni_verify_capabilities_dual(tb, tl, bb, bl, &t, &id) != OMNI_SCAN_OK) {                                 // | || [B.2] CAP_V     ||
      (void)fprintf(stderr, "[ERR ] omni_verify_capabilities_dual failed\n");                                        // | || [B.2] CAP_E     ||
      return 1;                                                                                                      // | || [B.2] CAP_R     ||
    }                                                                                                                // | || [B.2] CAP_C     ||
  }                                                                                                                  // | || [B.2] CAP_END   ||
  {                                                                                                                  // | || [B.2] FS_OP     ||
    omnicode_fs_spec_table_t t;                                                                                      // | || [B.2] FS_T      ||
    if (!load_twin_pair(base, "data/abi/fs/fs.toml", "data/abi/fs/fs.tablet", &tl, &bl)                              // | || [B.2] FS_L      ||
        || omni_verify_fs_dual(tb, tl, bb, bl, &t, &id) != OMNI_SCAN_OK) {                                           // | || [B.2] FS_V      ||
      (void)fprintf(stderr, "[ERR ] omni_verify_fs_dual failed\n");                                                  // | || [B.2] FS_E      ||
      return 1;                                                                                                      // | || [B.2] FS_R      ||
    }                                                                                                                // | || [B.2] FS_C      ||
  }                                                                                                                  // | || [B.2] FS_END    ||
  {                                                                                                                  // | || [B.2] LMK_OP    ||
    omnicode_landmarks_spec_table_t t;                                                                               // | || [B.2] LMK_T     ||
    if (!load_twin_pair(base, "data/abi/landmarks/landmarks.toml",                                                   // | || [B.2] LMK_L1    ||
                        "data/abi/landmarks/landmarks.tablet", &tl, &bl)                                             // | || [B.2] LMK_L2    ||
        || omni_verify_landmarks_dual(tb, tl, bb, bl, &t, &id) != OMNI_SCAN_OK) {                                    // | || [B.2] LMK_V     ||
      (void)fprintf(stderr, "[ERR ] omni_verify_landmarks_dual failed\n");                                           // | || [B.2] LMK_E     ||
      return 1;                                                                                                      // | || [B.2] LMK_R     ||
    }                                                                                                                // | || [B.2] LMK_C     ||
  }                                                                                                                  // | || [B.2] LMK_END   ||
  {                                                                                                                  // | || [B.2] EMB_OP    ||
    omnicode_embodiment_spec_table_t t;                                                                              // | || [B.2] EMB_T     ||
    if (!load_twin_pair(base, "data/abi/embodiment/embodiment.toml",                                                 // | || [B.2] EMB_L1    ||
                        "data/abi/embodiment/embodiment.tablet", &tl, &bl)                                           // | || [B.2] EMB_L2    ||
        || omni_verify_embodiment_dual(tb, tl, bb, bl, &t, &id) != OMNI_SCAN_OK) {                                   // | || [B.2] EMB_V     ||
      (void)fprintf(stderr, "[ERR ] omni_verify_embodiment_dual failed\n");                                          // | || [B.2] EMB_E     ||
      return 1;                                                                                                      // | || [B.2] EMB_R     ||
    }                                                                                                                // | || [B.2] EMB_C     ||
  }                                                                                                                  // | || [B.2] EMB_END   ||
  {                                                                                                                  // | || [B.2] SAB_OP    ||
    omnicode_sabbath_spec_table_t t;                                                                                 // | || [B.2] SAB_T     ||
    if (!load_twin_pair(                                                                                             // | || [B.2] SAB_L1    ||
            base, "data/abi/sabbath/sabbath.toml", "data/abi/sabbath/sabbath.tablet", &tl, &bl)                      // | || [B.2] SAB_L2    ||
        || omni_verify_sabbath_dual(tb, tl, bb, bl, &t, &id) != OMNI_SCAN_OK) {                                      // | || [B.2] SAB_V     ||
      (void)fprintf(stderr, "[ERR ] omni_verify_sabbath_dual failed\n");                                             // | || [B.2] SAB_E     ||
      return 1;                                                                                                      // | || [B.2] SAB_R     ||
    }                                                                                                                // | || [B.2] SAB_C     ||
  }                                                                                                                  // | || [B.2] SAB_END   ||
  {                                                                                                                  // | || [B.2] QRN_OP    ||
    omnicode_quarantine_spec_table_t t;                                                                              // | || [B.2] QRN_T     ||
    if (!load_twin_pair(base, "data/abi/quarantine/quarantine.toml",                                                 // | || [B.2] QRN_L1    ||
                        "data/abi/quarantine/quarantine.tablet", &tl, &bl)                                           // | || [B.2] QRN_L2    ||
        || omni_verify_quarantine_dual(tb, tl, bb, bl, &t, &id) != OMNI_SCAN_OK) {                                   // | || [B.2] QRN_V     ||
      (void)fprintf(stderr, "[ERR ] omni_verify_quarantine_dual failed\n");                                          // | || [B.2] QRN_E     ||
      return 1;                                                                                                      // | || [B.2] QRN_R     ||
    }                                                                                                                // | || [B.2] QRN_C     ||
  }                                                                                                                  // | || [B.2] QRN_END   ||
  {                                                                                                                  // | || [B.2] CFG_OP    ||
    omnicode_bedrock_config_summary_t s;                                                                             // | || [B.2] CFG_T     ||
    if (!load_twin_pair(                                                                                             // | || [B.2] CFG_L1    ||
            base, "config/bedrock_config/bedrock_config.toml",                                                       // | || [B.2] CFG_L2    ||
            "config/bedrock_config/bedrock_config.tablet", &tl, &bl)                                                 // | || [B.2] CFG_L3    ||
        || omni_verify_bedrock_config_dual(tb, tl, bb, bl, &s, &id) != OMNI_SCAN_OK                                  // | || [B.2] CFG_V     ||
        || s.toml_sections < (uint16_t)OMNI_PARITY_MIN_CFG_TABLES) {                                                 // | || [B.2] CFG_M     ||
      (void)fprintf(stderr, "[ERR ] omni_verify_bedrock_config_dual failed\n");                                      // | || [B.2] CFG_E     ||
      return 1;                                                                                                      // | || [B.2] CFG_R     ||
    }                                                                                                                // | || [B.2] CFG_C     ||
  }                                                                                                                  // | || [B.2] CFG_END   ||
  {                                                                                                                  // | || [B.2] EL_OP     ||
    omnicode_profile_spec_table_t p;                                                                                 // | || [B.2] EL_T      ||
    if (!load_twin_pair(                                                                                             // | || [B.2] EL_L1     ||
            base, "data/profiles/elasticity_tiers/elasticity_tiers.toml",                                            // | || [B.2] EL_L2     ||
            "data/profiles/elasticity_tiers/elasticity_tiers.tablet", &tl, &bl)                                      // | || [B.2] EL_L3     ||
        || omni_verify_elasticity_tiers_dual(tb, tl, bb, bl, &p, &id) != OMNI_SCAN_OK                                // | || [B.2] EL_V      ||
        || p.spec_magic != (uint32_t)OMNI_PROFILE_SPEC_MAGIC) {                                                      // | || [B.2] EL_M      ||
      (void)fprintf(stderr, "[ERR ] omni_verify_elasticity_tiers_dual failed\n");                                    // | || [B.2] EL_E      ||
      return 1;                                                                                                      // | || [B.2] EL_R      ||
    }                                                                                                                // | || [B.2] EL_C      ||
  }                                                                                                                  // | || [B.2] EL_END    ||
  {                                                                                                                  // | || [B.2] HP_OP     ||
    omnicode_profile_spec_table_t p;                                                                                 // | || [B.2] HP_T      ||
    if (!load_twin_pair(                                                                                             // | || [B.2] HP_L1     ||
            base, "data/profiles/host_inspiron_16_5640/host_inspiron_16_5640.toml",                                  // | || [B.2] HP_L2     ||
            "data/profiles/host_inspiron_16_5640/host_inspiron_16_5640.tablet", &tl, &bl)                            // | || [B.2] HP_L3     ||
        || omni_verify_host_profile_dual(tb, tl, bb, bl, &p, &id) != OMNI_SCAN_OK                                    // | || [B.2] HP_V      ||
        || p.spec_magic != (uint32_t)OMNI_PROFILE_SPEC_MAGIC) {                                                      // | || [B.2] HP_M      ||
      (void)fprintf(stderr, "[ERR ] omni_verify_host_profile_dual failed\n");                                        // | || [B.2] HP_E      ||
      return 1;                                                                                                      // | || [B.2] HP_R      ||
    }                                                                                                                // | || [B.2] HP_C      ||
  }                                                                                                                  // | || [B.2] HP_END    ||
  if (omni_readers_table_fallback(&rdr_tbl) != OMNI_READERS_HUB_PROCEED                                              // | || [B.2] RDR5_1    ||
      || omni_readers_table_validate(&rdr_tbl) != OMNI_READERS_HUB_PROCEED                                           // | || [B.2] RDR5_2    ||
      || rdr_tbl.spec_magic != (uint32_t)OMNI_READERS_SPEC_MAGIC) {                                                  // | || [B.2] RDR5_3    ||
    (void)fprintf(stderr, "[ERR ] RDR5 spec table fallback/validate failed\n");                                      // | || [B.2] RDR5_E    ||
    return 1;                                                                                                        // | || [B.2] RDR5_R    ||
  }                                                                                                                  // | || [B.2] RDR5_C    ||
  if (omni_bedrock_table_fallback(&bdk_tbl) != OMNI_BEDROCK_HUB_PROCEED                                              // | || [B.2] BDK5_1    ||
      || omni_bedrock_table_validate(&bdk_tbl) != OMNI_BEDROCK_HUB_PROCEED                                           // | || [B.2] BDK5_2    ||
      || bdk_tbl.spec_magic != (uint32_t)OMNI_BEDROCK_SPEC_MAGIC) {                                                  // | || [B.2] BDK5_3    ||
    (void)fprintf(stderr, "[ERR ] BDK5 spec table fallback/validate failed\n");                                      // | || [B.2] BDK5_E    ||
    return 1;                                                                                                        // | || [B.2] BDK5_R    ||
  }                                                                                                                  // | || [B.2] BDK5_C    ||
  return 0;                                                                                                          // | || [B.2] DL2_OK    ||
}                                                                                                                    // | || [B.2] FN_DL2E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} 40 Schema Identity Pairs, 19 Error Shards, 64B OFD1, RegBank & W^X Traps | Z=0 COGS ]---------+ || [B.3] Z=0 BOX   ||
// || | DOC: WHAT - Checks all 40 schema pairs + V2 seals, 19 error shards, 64B OFD1 wire, 64B RegBank & W^X traps.     | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Confirms generic tablet.h streaming, V2 seal bridge & negative fault inversion across all 40 pairs. | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Sweeps 40 schema pairs, exercises aligned RegBank/OFD1/sentinels & runs streaming fallback checks.  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: 40-Pair Schema Identity + V2 Seal Bridge & Fault Inversion / Aligned RegBank Probes ]-------------- | || [B.3.1] PAIRS40 ||
/** @brief Verifies TOML/.tablet schema identity parity and ALGO-02 V2 seal bridge for one pair. */                  // | || [B.3] DOC_SP    ||
static int verify_one_schema_pair(                                                                                   // | || [B.3] FN_SP1    ||
    const char *base, const char *toml_rel, const char *tab_rel, bool verbose) {                                     // | || [B.3] FN_SP2    ||
  size_t toml_len = read_file_stack(base, toml_rel, g_parity_toml_buf, sizeof(g_parity_toml_buf));                   // | || [B.3] SP_TL     ||
  size_t tab_len = read_file_stack(base, tab_rel, g_parity_tab_buf, sizeof(g_parity_tab_buf));                       // | || [B.3] SP_BL     ||
  omnicode_data_identity_t id_toml;                                                                                  // | || [B.3] SP_ITM    ||
  omnicode_data_identity_t id_tab;                                                                                   // | || [B.3] SP_ITB    ||
  omni_slice_t sl_tm;                                                                                                // | || [B.3] SP_STM    ||
  omni_slice_t sl_tb;                                                                                                // | || [B.3] SP_STB    ||
  omnicode_seal_v2_pod_t pod_tm;                                                                                     // | || [B.3] SP_PDM    ||
  omnicode_seal_v2_pod_t pod_tb;                                                                                     // | || [B.3] SP_PDB    ||
  if (toml_len == 0U || tab_len == 0U) { return 1; }                                                                 // | || [B.3] SP_LEN    ||
  if (omni_parse_schema_identity_toml(g_parity_toml_buf, toml_len, &id_toml) != OMNI_SCAN_OK) {                      // | || [B.3] SP_PTM    ||
    (void)fprintf(stderr, "[ERR ] TOML schema identity parse failed: %s\n", toml_rel);                               // | || [B.3] SP_PTME   ||
    return 1;                                                                                                        // | || [B.3] SP_PTMR   ||
  }                                                                                                                  // | || [B.3] SP_PTMC   ||
  if (omni_parse_schema_identity_tablet(g_parity_tab_buf, tab_len, &id_tab) != OMNI_SCAN_OK) {                       // | || [B.3] SP_PTB    ||
    (void)fprintf(stderr, "[ERR ] Tablet schema identity parse failed: %s\n", tab_rel);                              // | || [B.3] SP_PTBE   ||
    return 1;                                                                                                        // | || [B.3] SP_PTBR   ||
  }                                                                                                                  // | || [B.3] SP_PTBC   ||
  if (!omni_data_identities_equal(&id_toml, &id_tab)) {                                                              // | || [B.3] SP_EQ     ||
    (void)fprintf(stderr, "[ERR ] Schema identity mismatch: %s vs %s\n", toml_rel, tab_rel);                         // | || [B.3] SP_EQE    ||
    return 1;                                                                                                        // | || [B.3] SP_EQR    ||
  }                                                                                                                  // | || [B.3] SP_EQC    ||
  if (!omni_identity_scan_v2_seal(g_parity_toml_buf, toml_len, &sl_tm)                                               // | || [B.3] SP_SL1    ||
      || !omni_identity_scan_v2_seal(g_parity_tab_buf, tab_len, &sl_tb)                                              // | || [B.3] SP_SL2    ||
      || (omni_seal_v2_parse(sl_tm.ptr, sl_tm.len, &pod_tm) != OMNI_SEAL_PROCEED)                                    // | || [B.3] SP_SL3    ||
      || (omni_seal_v2_parse(sl_tb.ptr, sl_tb.len, &pod_tb) != OMNI_SEAL_PROCEED)                                    // | || [B.3] SP_SL4    ||
      || (omni_seal_v2_verify_pod(&pod_tm, true) != OMNI_SEAL_PROCEED)                                               // | || [B.3] SP_SL5    ||
      || (omni_seal_v2_verify_pod(&pod_tb, true) != OMNI_SEAL_PROCEED)) {                                            // | || [B.3] SP_SL6    ||
    (void)fprintf(stderr, "[ERR ] V2 seal bridge verify failed: %s / %s\n", toml_rel, tab_rel);                      // | || [B.3] SP_SLE    ||
    return 1;                                                                                                        // | || [B.3] SP_SLR    ||
  }                                                                                                                  // | || [B.3] SP_SLC    ||
  if (verbose) {                                                                                                     // | || [B.3] SP_VB     ||
    (void)printf("[C/C++ SCHEMA] %-42s ver=%s [OK]\n", id_toml.id, id_toml.version);                                 // | || [B.3] SP_VP     ||
  }                                                                                                                  // | || [B.3] SP_VBE    ||
  return 0;                                                                                                          // | || [B.3] SP_OK     ||
}                                                                                                                    // | || [B.3] FN_SPE    ||
typedef struct c_parity_pair {                                                                                       // | || [B.3] ST_PP     ||
  const char *tm;                                                                                                    // | || [B.3] PP_TM     ||
  const char *tb;                                                                                                    // | || [B.3] PP_TB     ||
} c_parity_pair_t;                                                                                                   // | || [B.3] ST_PPE    ||
/** @brief Verifies all 43/43 Track 0 schema twins (incl. registry, readers & bedrock). */                           // | || [B.3] DOC_SIP   ||
static int verify_schema_identity_pairs(const char *base, bool verbose) {                                            // | || [B.3] FN_SIP    ||
  static const c_parity_pair_t k_pairs[OMNI_PARITY_SCHEMA_PAIR_COUNT] = {                                            // | || [B.3] SI_TBL    ||
      { "data/registry.toml", "data/registry.tablet" },                                                              // | || [B.3] SI_0      ||
      { "data/abi/sentinels/sentinels.toml", "data/abi/sentinels/sentinels.tablet" },                                // | || [B.3] SI_1      ||
      { "data/abi/registers/registers.toml", "data/abi/registers/registers.tablet" },                                // | || [B.3] SI_2      ||
      { "data/abi/trit/trit.toml", "data/abi/trit/trit.tablet" },                                                    // | || [B.3] SI_3      ||
      { "data/abi/chassis/chassis.toml", "data/abi/chassis/chassis.tablet" },                                        // | || [B.3] SI_4      ||
      { "data/abi/asm_codes/asm_codes.toml", "data/abi/asm_codes/asm_codes.tablet" },                                // | || [B.3] SI_5      ||
      { "data/abi/prelude/prelude.toml", "data/abi/prelude/prelude.tablet" },                                        // | || [B.3] SI_6      ||
      { "data/abi/scan/scan.toml", "data/abi/scan/scan.tablet" },                                                    // | || [B.3] SI_7      ||
      { "data/abi/integrity/integrity.toml", "data/abi/integrity/integrity.tablet" },                                // | || [B.3] SI_7B     ||
      { "data/abi/time/time.toml", "data/abi/time/time.tablet" },                                                    // | || [B.3] SI_7C     ||
      { "data/abi/std/std.toml", "data/abi/std/std.tablet" },                                                        // | || [B.3] SI_7D     ||
      { "data/abi/vault/vault.toml", "data/abi/vault/vault.tablet" },                                                // | || [B.3] SI_7E     ||
      { "data/abi/isa/isa.toml", "data/abi/isa/isa.tablet" },                                                        // | || [B.3] SI_7F     ||
      { "data/abi/capabilities/capabilities.toml", "data/abi/capabilities/capabilities.tablet" },                    // | || [B.3] SI_8A     ||
      { "data/abi/fs/fs.toml", "data/abi/fs/fs.tablet" },                                                            // | || [B.3] SI_8C     ||
      { "data/abi/embodiment/embodiment.toml", "data/abi/embodiment/embodiment.tablet" },                            // | || [B.3] SI_8D1    ||
      { "data/abi/sabbath/sabbath.toml", "data/abi/sabbath/sabbath.tablet" },                                        // | || [B.3] SI_8E     ||
      { "data/abi/quarantine/quarantine.toml", "data/abi/quarantine/quarantine.tablet" },                            // | || [B.3] SI_8F1    ||
      { "data/abi/landmarks/landmarks.toml", "data/abi/landmarks/landmarks.tablet" },                                // | || [B.3] SI_9      ||
      { "data/abi/readers/readers.toml", "data/abi/readers/readers.tablet" },                                        // | || [B.3] SI_9B     ||
      { "data/abi/bedrock/bedrock.toml", "data/abi/bedrock/bedrock.tablet" },                                        // | || [B.3] SI_9C     ||
      { "data/profiles/elasticity_tiers/elasticity_tiers.toml",                                                      // | || [B.3] SI_10A    ||
        "data/profiles/elasticity_tiers/elasticity_tiers.tablet" },                                                  // | || [B.3] SI_10B    ||
      { "data/profiles/host_inspiron_16_5640/host_inspiron_16_5640.toml",                                            // | || [B.3] SI_11A    ||
        "data/profiles/host_inspiron_16_5640/host_inspiron_16_5640.tablet" },                                        // | || [B.3] SI_11B    ||
      { "config/bedrock_config/bedrock_config.toml",                                                                 // | || [B.3] SI_12A    ||
        "config/bedrock_config/bedrock_config.tablet" },                                                             // | || [B.3] SI_12B    ||
      { "data/abi/error_codes/prelude.toml", "data/abi/error_codes/prelude.tablet" },                                // | || [B.3] SI_13     ||
      { "data/abi/error_codes/chassis.toml", "data/abi/error_codes/chassis.tablet" },                                // | || [B.3] SI_14     ||
      { "data/abi/error_codes/sentinels.toml", "data/abi/error_codes/sentinels.tablet" },                            // | || [B.3] SI_15A    ||
      { "data/abi/error_codes/scan.toml", "data/abi/error_codes/scan.tablet" },                                      // | || [B.3] SI_16     ||
      { "data/abi/error_codes/trit.toml", "data/abi/error_codes/trit.tablet" },                                      // | || [B.3] SI_17     ||
      { "data/abi/error_codes/integrity.toml", "data/abi/error_codes/integrity.tablet" },                            // | || [B.3] SI_17B    ||
      { "data/abi/error_codes/time.toml", "data/abi/error_codes/time.tablet" },                                      // | || [B.3] SI_17C    ||
      { "data/abi/error_codes/std.toml", "data/abi/error_codes/std.tablet" },                                        // | || [B.3] SI_17D    ||
      { "data/abi/error_codes/vault.toml", "data/abi/error_codes/vault.tablet" },                                    // | || [B.3] SI_17E    ||
      { "data/abi/error_codes/registers.toml", "data/abi/error_codes/registers.tablet" },                            // | || [B.3] SI_18A    ||
      { "data/abi/error_codes/isa.toml", "data/abi/error_codes/isa.tablet" },                                        // | || [B.3] SI_18C    ||
      { "data/abi/error_codes/capabilities.toml", "data/abi/error_codes/capabilities.tablet" },                      // | || [B.3] SI_19A    ||
      { "data/abi/error_codes/fs.toml", "data/abi/error_codes/fs.tablet" },                                          // | || [B.3] SI_19C    ||
      { "data/abi/error_codes/landmarks.toml", "data/abi/error_codes/landmarks.tablet" },                            // | || [B.3] SI_19C1   ||
      { "data/abi/error_codes/embodiment.toml", "data/abi/error_codes/embodiment.tablet" },                          // | || [B.3] SI_19D1   ||
      { "data/abi/error_codes/sabbath.toml", "data/abi/error_codes/sabbath.tablet" },                                // | || [B.3] SI_19E    ||
      { "data/abi/error_codes/quarantine.toml", "data/abi/error_codes/quarantine.tablet" },                          // | || [B.3] SI_19F1   ||
      { "data/abi/error_codes/readers.toml", "data/abi/error_codes/readers.tablet" },                                // | || [B.3] SI_20     ||
      { "data/abi/error_codes/bedrock.toml", "data/abi/error_codes/bedrock.tablet" }                                 // | || [B.3] SI_21     ||
  };                                                                                                                 // | || [B.3] SI_TBLE   ||
  size_t i = 0U;                                                                                                     // | || [B.3] SI_IDX    ||
  for (i = 0U; i < OMNI_PARITY_SCHEMA_PAIR_COUNT; ++i) {                                                             // | || [B.3] SI_LP     ||
    if (verify_one_schema_pair(base, k_pairs[i].tm, k_pairs[i].tb, verbose) != 0) { return 1; }                      // | || [B.3] SI_CHK    ||
  }                                                                                                                  // | || [B.3] SI_LPE    ||
  return 0;                                                                                                          // | || [B.3] SI_OK     ||
}                                                                                                                    // | || [B.3] FN_SIPE   ||
/** @brief Verifies W^X shebang/wall traps, 64B OFD1 wire & aligned 208B/256B RegBank bounds. */                     // | || [B.3] DOC_FI    ||
static int verify_fault_inversion_and_regbank(void) {                                                                // | || [B.3] FN_FI     ||
  omnicode_sentinel_table_t st;                                                                                      // | || [B.3] FI_ST     ||
  omnicode_reg_table_t rt;                                                                                           // | || [B.3] FI_RT     ||
  omnicode_regbank_t bank;                                                                                           // | || [B.3] FI_BK     ||
  OMNI_CACHELINE_ALIGNED omnicode_regbank_t aligned_bank;                                                            // | || [B.3] FI_ABK    ||
  uint64_t val = OMNI_PARITY_VAL_SENTINEL;                                                                           // | || [B.3] FI_VAL    ||
  static const char k_shebang[] = "#!/bin/sh\n";                                                                     // | || [B.3] FI_SH     ||
  static const char k_short_wall[] = "+=============================================+\n";                            // | || [B.3] FI_SW     ||
  uintptr_t aligned_addr = (uintptr_t)(const void *)&aligned_bank;                                                   // | || [B.3] FI_ADDR   ||
  if (omni_parse_sentinels_tablet(k_shebang, sizeof(k_shebang) - 1U, &st)                                            // | || [B.3] FI_T1A    ||
      != OMNI_SCAN_ERR_WX_HALT) {                                                                                    // | || [B.3] FI_T1B    ||
    (void)fprintf(stderr, "[ERR ] Fault inversion failed: W^X shebang not halted\n");                                // | || [B.3] FI_T1E    ||
    return 1;                                                                                                        // | || [B.3] FI_T1R    ||
  }                                                                                                                  // | || [B.3] FI_T1C    ||
  if (omni_parse_sentinels_tablet(k_short_wall, sizeof(k_short_wall) - 1U, &st)                                      // | || [B.3] FI_T2A    ||
      != OMNI_SCAN_ERR_BOUNDS) {                                                                                     // | || [B.3] FI_T2B    ||
    (void)fprintf(stderr, "[ERR ] Fault inversion failed: short vault wall not bounded\n");                          // | || [B.3] FI_T2E    ||
    return 1;                                                                                                        // | || [B.3] FI_T2R    ||
  }                                                                                                                  // | || [B.3] FI_T2C    ||
  if (omni_parse_registers_tablet(k_short_wall, sizeof(k_short_wall) - 1U, &rt)                                      // | || [B.3] FI_T3A    ||
      != OMNI_SCAN_ERR_BOUNDS) {                                                                                     // | || [B.3] FI_T3B    ||
    (void)fprintf(stderr, "[ERR ] Fault inversion failed: short reg wall not bounded\n");                            // | || [B.3] FI_T3E    ||
    return 1;                                                                                                        // | || [B.3] FI_T3R    ||
  }                                                                                                                  // | || [B.3] FI_T3C    ||
  if (!omni_fs_ofd_self_audit()) {                                                                                   // | || [B.3] FI_OFD    ||
    (void)fprintf(stderr, "[ERR ] 64B OFD1 wire self-audit failed\n");                                               // | || [B.3] FI_OFDE   ||
    return 1;                                                                                                        // | || [B.3] FI_OFDR   ||
  }                                                                                                                  // | || [B.3] FI_OFDC   ||
  omni_regbank_init(&bank);                                                                                          // | || [B.3] FI_BINI   ||
  omni_regbank_init(&aligned_bank);                                                                                  // | || [B.3] FI_AINI   ||
  if ((aligned_addr % (uintptr_t)OMNI_CACHELINE_BYTES) != 0U) {                                                      // | || [B.3] FI_ALN    ||
    (void)fprintf(stderr, "[ERR ] OMNI_CACHELINE_ALIGNED RegBank not 64B aligned\n");                                // | || [B.3] FI_ALNE   ||
    return 1;                                                                                                        // | || [B.3] FI_ALNR   ||
  }                                                                                                                  // | || [B.3] FI_ALNC   ||
  if (!omni_regbank_write(&bank, OMNI_REG_NONE, OMNI_PARITY_VAL_Z0_TEST)                                             // | || [B.3] FI_Z01    ||
      || !omni_regbank_read(&bank, OMNI_REG_NONE, &val) || val != 0U) {                                              // | || [B.3] FI_Z02    ||
    (void)fprintf(stderr, "[ERR ] Z0 zero-sink failed\n");                                                           // | || [B.3] FI_Z0E    ||
    return 1;                                                                                                        // | || [B.3] FI_Z0R    ||
  }                                                                                                                  // | || [B.3] FI_Z0C    ||
  if (!omni_regbank_write(&aligned_bank, OMNI_REG_IT, OMNI_PARITY_VAL_CAFE)                                          // | || [B.3] FI_IT1    ||
      || !omni_regbank_read(&aligned_bank, OMNI_REG_IT, &val) || val != OMNI_PARITY_VAL_CAFE) {                      // | || [B.3] FI_IT2    ||
    (void)fprintf(stderr, "[ERR ] Aligned RegBank IT (+4) read/write failed\n");                                     // | || [B.3] FI_ITE    ||
    return 1;                                                                                                        // | || [B.3] FI_ITR    ||
  }                                                                                                                  // | || [B.3] FI_ITC    ||
  if (omni_regbank_read(&bank, (int8_t)OMNI_PARITY_REG_OOB_NEG, &val)                                                // | || [B.3] FI_OOB1   ||
      || omni_regbank_write(&bank, (int8_t)OMNI_PARITY_REG_OOB_POS, 1U)) {                                           // | || [B.3] FI_OOB2   ||
    (void)fprintf(stderr, "[ERR ] RegBank bounds rejection failed\n");                                               // | || [B.3] FI_OOBE   ||
    return 1;                                                                                                        // | || [B.3] FI_OOBR   ||
  }                                                                                                                  // | || [B.3] FI_OOBC   ||
  if (omni_silicon_regbank_stride(OMNI_PARITY_CL_IDEAL) != (uint16_t)OMNI_REGBANK_STRIDE_BYTES                       // | || [B.3] FI_PL1    ||
      || omni_reg_plane_for_index(0) != OMNI_PLANE_CENTER_EQUILIBRIUM                                                // | || [B.3] FI_PL2    ||
      || omni_reg_plane_for_index(OMNI_REG_IT) != OMNI_PLANE_EXEC_POSITIVE                                           // | || [B.3] FI_PL3    ||
      || omni_reg_plane_for_index(-1) != OMNI_PLANE_CSR_NEGATIVE                                                     // | || [B.3] FI_PL4    ||
      || omni_reg_plane_for_index(OMNI_PARITY_REG_EXT_MIN) != OMNI_PLANE_EXT_RESERVED                                // | || [B.3] FI_PL5    ||
      || omni_reg_plane_for_index(OMNI_PARITY_REG_OOB_POS) != OMNI_REG_PLANE_COUNT) {                                // | || [B.3] FI_PL6    ||
    (void)fprintf(stderr, "[ERR ] Silicon stride or plane classifier parity failed\n");                              // | || [B.3] FI_PLE    ||
    return 1;                                                                                                        // | || [B.3] FI_PLR    ||
  }                                                                                                                  // | || [B.3] FI_PLC    ||
  if (!omni_is_tryte5_data(OMNI_PARITY_TRYTE5_MAX_DATA)                                                              // | || [B.3] FI_T5A    ||
      || omni_is_tryte5_data(OMNI_PARITY_TRYTE5_FIRST_SENT)                                                          // | || [B.3] FI_T5B    ||
      || !omni_is_sentinel_byte(OMNI_SENTINEL_NULL)) {                                                               // | || [B.3] FI_T5C    ||
    (void)fprintf(stderr, "[ERR ] Tryte5 partition predicate failed\n");                                             // | || [B.3] FI_T5E    ||
    return 1;                                                                                                        // | || [B.3] FI_T5R    ||
  }                                                                                                                  // | || [B.3] FI_T5D    ||
  if (omni_sentinel_is_recoverable(OMNI_SENTINEL_HALT)                                                               // | || [B.3] FI_S1     ||
      || !omni_sentinel_is_recoverable(OMNI_TRAP_BUS)                                                                // | || [B.3] FI_S2     ||
      || omni_sentinel_is_recoverable(OMNI_TRAP_WATCHDOG)                                                            // | || [B.3] FI_S3     ||
      || omni_sentinel_is_recoverable(OMNI_SENTINEL_NULL)                                                            // | || [B.3] FI_S4     ||
      || omni_sentinel_t4_state(OMNI_SENTINEL_PROCEED) != (uint8_t)OMNI_T4_PROCEED                                   // | || [B.3] FI_S5     ||
      || omni_sentinel_t4_state(OMNI_SENTINEL_NULL) != (uint8_t)OMNI_T4_HALT                                         // | || [B.3] FI_S6     ||
      || omni_sentinel_band_for_byte(OMNI_SENTINEL_ESCAPE_DOMAIN)                                                    // | || [B.3] FI_S7A    ||
          != (uint8_t)OMNI_BAND_DOMAIN_ESCAPE                                                                        // | || [B.3] FI_S7B    ||
      || omni_sentinel_band_for_byte(0U) != (uint8_t)OMNI_BAND_NULL_ANCHOR) {                                        // | || [B.3] FI_S8     ||
    (void)fprintf(stderr, "[ERR ] Sentinel O(1) dispatch parity failed\n");                                          // | || [B.3] FI_SE     ||
    return 1;                                                                                                        // | || [B.3] FI_SR     ||
  }                                                                                                                  // | || [B.3] FI_SC     ||
  return 0;                                                                                                          // | || [B.3] FI_OK     ||
}                                                                                                                    // | || [B.3] FN_FIE    ||
// || | ---[ B.3.2: Generic Streaming Fallback Reader Across All 19 Error Shards & 19 Core/Extra Pairs ]--------------  | || [B.3.2] FALLBCK ||
#ifdef __cplusplus                                                                                                   // | || [B.3] CPP_O     ||
extern "C" {                                                                                                         // | || [B.3] CPP_EX    ||
#endif                                                                                                               // | || [B.3] CPP_OE    ||
typedef struct c_parity_key_probe {                                                                                  // | || [B.3] ST_KP     ||
  const char *section;                                                                                               // | || [B.3] KP_SEC    ||
  const char *key;                                                                                                   // | || [B.3] KP_KEY    ||
  const char *expected_val;                                                                                          // | || [B.3] KP_VAL    ||
  bool found;                                                                                                        // | || [B.3] KP_FND    ||
  bool matched;                                                                                                      // | || [B.3] KP_MAT    ||
} c_parity_key_probe_t;                                                                                              // | || [B.3] ST_KPE    ||
static bool c_parity_find_key_cb(const omnicode_generic_record_t *rec, void *raw_ctx) {                              // | || [B.3] FN_CB1    ||
  c_parity_key_probe_t *probe = (c_parity_key_probe_t *)raw_ctx;                                                     // | || [B.3] CB_PRB    ||
  if (rec == OMNI_NULL || probe == OMNI_NULL) { return false; }                                                      // | || [B.3] CB_NL     ||
  if (str_eq_c(rec->section, probe->section) && str_eq_c(rec->key, probe->key)) {                                    // | || [B.3] CB_HIT    ||
    probe->found = true;                                                                                             // | || [B.3] CB_FND    ||
    probe->matched = str_eq_c(rec->value, probe->expected_val);                                                      // | || [B.3] CB_MAT    ||
    return false;                                                                                                    // | || [B.3] CB_STP    ||
  }                                                                                                                  // | || [B.3] CB_EHIT   ||
  return true;                                                                                                       // | || [B.3] CB_CONT   ||
}                                                                                                                    // | || [B.3] FN_CBE    ||
#ifdef __cplusplus                                                                                                   // | || [B.3] CPP_C     ||
}                                                                                                                    // | || [B.3] CPP_CL    ||
#endif                                                                                                               // | || [B.3] CPP_CE    ||
static bool doc_matches_section_key(                                                                                 // | || [B.3] FN_DMK1   ||
    const omnicode_generic_doc_t *doc, const char *buf, size_t len,                                                  // | || [B.3] DMK_P1    ||
    const char *section, const char *key, const char *expected_val) {                                                // | || [B.3] DMK_P2    ||
  const omnicode_generic_record_t *rec = OMNI_NULL;                                                                  // | || [B.3] DMK_REC   ||
  c_parity_key_probe_t probe;                                                                                        // | || [B.3] DMK_PRB   ||
  enum omnicode_scan_status st = OMNI_SCAN_ERR_BOUNDS;                                                               // | || [B.3] DMK_ST    ||
  if (doc == OMNI_NULL || buf == OMNI_NULL || section == OMNI_NULL                                                   // | || [B.3] DMK_NL1   ||
      || key == OMNI_NULL || expected_val == OMNI_NULL) {                                                            // | || [B.3] DMK_NL2   ||
    return false;                                                                                                    // | || [B.3] DMK_NLR   ||
  }                                                                                                                  // | || [B.3] DMK_NLE   ||
  rec = omni_generic_doc_find_key(doc, section, key);                                                                // | || [B.3] DMK_FND   ||
  if (rec != OMNI_NULL) { return str_eq_c(rec->value, expected_val); }                                               // | || [B.3] DMK_IF    ||
  if (doc->truncated == 0U) { return false; }                                                                        // | || [B.3] DMK_TR    ||
  probe.section = section;                                                                                           // | || [B.3] DMK_PS    ||
  probe.key = key;                                                                                                   // | || [B.3] DMK_PK    ||
  probe.expected_val = expected_val;                                                                                 // | || [B.3] DMK_PV    ||
  probe.found = false;                                                                                               // | || [B.3] DMK_PF    ||
  probe.matched = false;                                                                                             // | || [B.3] DMK_PM    ||
  st = omni_parse_any_document_stream(buf, len, OMNI_NULL, c_parity_find_key_cb, &probe);                            // | || [B.3] DMK_STR   ||
  return (st == OMNI_SCAN_OK && probe.found && probe.matched);                                                       // | || [B.3] DMK_RET   ||
}                                                                                                                    // | || [B.3] FN_DMKE   ||
static int check_fallback_pair(                                                                                      // | || [B.3] FN_CFP    ||
    const char *base, const char *toml_rel, const char *tab_rel,                                                     // | || [B.3] CFP_P1    ||
    const char *expected_id, bool check_no_prelude, bool verbose) {                                                  // | || [B.3] CFP_P2    ||
  size_t toml_len = read_file_stack(base, toml_rel, g_parity_toml_buf, sizeof(g_parity_toml_buf));                   // | || [B.3] CFP_TL    ||
  size_t tab_len = read_file_stack(base, tab_rel, g_parity_tab_buf, sizeof(g_parity_tab_buf));                       // | || [B.3] CFP_BL    ||
  omnicode_sentinel_table_t st;                                                                                      // | || [B.3] CFP_ST    ||
  omnicode_reg_table_t rt;                                                                                           // | || [B.3] CFP_RT    ||
  omnicode_generic_doc_t tm_doc;                                                                                     // | || [B.3] CFP_TMD   ||
  omnicode_generic_doc_t tb_doc;                                                                                     // | || [B.3] CFP_TBD   ||
  if (toml_len == 0U || tab_len == 0U) { return 1; }                                                                 // | || [B.3] CFP_LEN   ||
  if (omni_parse_sentinels_toml(g_parity_toml_buf, toml_len, &st) == OMNI_SCAN_OK                                    // | || [B.3] CFP_SP1   ||
      || omni_parse_registers_toml(g_parity_toml_buf, toml_len, &rt) == OMNI_SCAN_OK                                 // | || [B.3] CFP_SP2   ||
      || omni_parse_sentinels_tablet(g_parity_tab_buf, tab_len, &st) == OMNI_SCAN_OK                                 // | || [B.3] CFP_SP3   ||
      || omni_parse_registers_tablet(g_parity_tab_buf, tab_len, &rt) == OMNI_SCAN_OK) {                              // | || [B.3] CFP_SP4   ||
    (void)fprintf(stderr, "[ERR ] Specialized reader accepted non-domain file: %s\n", toml_rel);                     // | || [B.3] CFP_SPE   ||
    return 1;                                                                                                        // | || [B.3] CFP_SPR   ||
  }                                                                                                                  // | || [B.3] CFP_SPC   ||
  if (omni_detect_document_format(g_parity_toml_buf, toml_len) != (uint8_t)OMNI_FMT_TOML                             // | || [B.3] CFP_DF1   ||
      || omni_detect_document_format(g_parity_tab_buf, tab_len) != (uint8_t)OMNI_FMT_TABLET) {                       // | || [B.3] CFP_DF2   ||
    (void)fprintf(stderr, "[ERR ] Generic format auto-detect drifted: %s\n", toml_rel);                              // | || [B.3] CFP_DFE   ||
    return 1;                                                                                                        // | || [B.3] CFP_DFR   ||
  }                                                                                                                  // | || [B.3] CFP_DFC   ||
  if (omni_parse_any_document(g_parity_toml_buf, toml_len, &tm_doc) != OMNI_SCAN_OK                                  // | || [B.3] CFP_PA1   ||
      || omni_parse_any_document(g_parity_tab_buf, tab_len, &tb_doc) != OMNI_SCAN_OK) {                              // | || [B.3] CFP_PA2   ||
    (void)fprintf(stderr, "[ERR ] Generic fallback reader failed on %s pair\n", toml_rel);                           // | || [B.3] CFP_PAE   ||
    return 1;                                                                                                        // | || [B.3] CFP_PAR   ||
  }                                                                                                                  // | || [B.3] CFP_PAC   ||
  if (tm_doc.has_identity != 1U || tb_doc.has_identity != 1U                                                         // | || [B.3] CFP_ID1   ||
      || !omni_data_identities_equal(&tm_doc.identity, &tb_doc.identity)) {                                          // | || [B.3] CFP_ID2   ||
    (void)fprintf(stderr, "[ERR ] Generic fallback identity pair mismatch: %s\n", toml_rel);                         // | || [B.3] CFP_IDE   ||
    return 1;                                                                                                        // | || [B.3] CFP_IDR   ||
  }                                                                                                                  // | || [B.3] CFP_IDC   ||
  if (!doc_matches_section_key(&tm_doc, g_parity_toml_buf, toml_len, "schema", "id", expected_id)                    // | || [B.3] CFP_FK1   ||
      || !doc_matches_section_key(                                                                                   // | || [B.3] CFP_FK2A  ||
          &tb_doc, g_parity_tab_buf, tab_len, "ROOM 2.1", "id", expected_id)) {                                      // | || [B.3] CFP_FK2B  ||
    (void)fprintf(stderr, "[ERR ] Generic fallback find_key id mismatch: %s\n", toml_rel);                           // | || [B.3] CFP_FKE   ||
    return 1;                                                                                                        // | || [B.3] CFP_FKR   ||
  }                                                                                                                  // | || [B.3] CFP_FKC   ||
  if (check_no_prelude                                                                                               // | || [B.3] CFP_NPIF  ||
      && !doc_matches_section_key(                                                                                   // | || [B.3] CFP_NPK   ||
          &tm_doc, g_parity_toml_buf, toml_len, "opening.policy", "consumed_by_prelude", "false")) {                 // | || [B.3] CFP_NPV   ||
    (void)fprintf(stderr, "[ERR ] asm_codes consumed_by_prelude drifted\n");                                         // | || [B.3] CFP_NPE   ||
    return 1;                                                                                                        // | || [B.3] CFP_NPR   ||
  }                                                                                                                  // | || [B.3] CFP_NPEND ||
  if (verbose) {                                                                                                     // | || [B.3] CFP_VB    ||
    (void)printf("[C/C++ FALLBACK] %-32s seen=(%u,%u) [OK]\n", toml_rel,                                             // | || [B.3] CFP_V1    ||
                 (unsigned)tm_doc.total_records_seen, (unsigned)tb_doc.total_records_seen);                          // | || [B.3] CFP_V2    ||
  }                                                                                                                  // | || [B.3] CFP_VBE   ||
  return 0;                                                                                                          // | || [B.3] CFP_OK    ||
}                                                                                                                    // | || [B.3] FN_CFPE   ||
typedef struct c_fallback_pair {                                                                                     // | || [B.3] ST_FP     ||
  const char *tm;                                                                                                    // | || [B.3] FP_TM     ||
  const char *tb;                                                                                                    // | || [B.3] FP_TB     ||
  const char *id;                                                                                                    // | || [B.3] FP_ID     ||
} c_fallback_pair_t;                                                                                                 // | || [B.3] ST_FPE    ||
/** @brief Exercises generic tablet.h fallback reader across 19 shards & 19 data/config pairs. */                    // | || [B.3] DOC_GFR   ||
static int verify_generic_fallback_reader(const char *base, bool verbose) {                                          // | || [B.3] FN_GFR    ||
  static const c_fallback_pair_t k_err[OMNI_PARITY_ERROR_SHARD_COUNT] = {                                            // | || [B.3] GFR_ET    ||
      { "data/abi/error_codes/prelude.toml", "data/abi/error_codes/prelude.tablet",                                  // | || [B.3] GFR_E0A   ||
        "omnicode.track0.data.abi.error_codes.prelude" },                                                            // | || [B.3] GFR_E0B   ||
      { "data/abi/error_codes/chassis.toml", "data/abi/error_codes/chassis.tablet",                                  // | || [B.3] GFR_E1A   ||
        "omnicode.track0.data.abi.error_codes.chassis" },                                                            // | || [B.3] GFR_E1B   ||
      { "data/abi/error_codes/sentinels.toml", "data/abi/error_codes/sentinels.tablet",                              // | || [B.3] GFR_E2A   ||
        "omnicode.track0.data.abi.error_codes.sentinels" },                                                          // | || [B.3] GFR_E2C   ||
      { "data/abi/error_codes/scan.toml", "data/abi/error_codes/scan.tablet",                                        // | || [B.3] GFR_E3A   ||
        "omnicode.track0.data.abi.error_codes.scan" },                                                               // | || [B.3] GFR_E3B   ||
      { "data/abi/error_codes/trit.toml", "data/abi/error_codes/trit.tablet",                                        // | || [B.3] GFR_E4A   ||
        "omnicode.track0.data.abi.error_codes.trit" },                                                               // | || [B.3] GFR_E4B   ||
      { "data/abi/error_codes/integrity.toml", "data/abi/error_codes/integrity.tablet",                              // | || [B.3] GFR_E4C   ||
        "omnicode.track0.data.abi.error_codes.integrity" },                                                          // | || [B.3] GFR_E4E   ||
      { "data/abi/error_codes/time.toml", "data/abi/error_codes/time.tablet",                                        // | || [B.3] GFR_E4F   ||
        "omnicode.track0.data.abi.error_codes.time" },                                                               // | || [B.3] GFR_E4G   ||
      { "data/abi/error_codes/std.toml", "data/abi/error_codes/std.tablet",                                          // | || [B.3] GFR_E4H   ||
        "omnicode.track0.data.abi.error_codes.std" },                                                                // | || [B.3] GFR_E4I   ||
      { "data/abi/error_codes/vault.toml", "data/abi/error_codes/vault.tablet",                                      // | || [B.3] GFR_E4J   ||
        "omnicode.track0.data.abi.error_codes.vault" },                                                              // | || [B.3] GFR_E4K   ||
      { "data/abi/error_codes/registers.toml", "data/abi/error_codes/registers.tablet",                              // | || [B.3] GFR_E5A   ||
        "omnicode.track0.data.abi.error_codes.registers" },                                                          // | || [B.3] GFR_E5C   ||
      { "data/abi/error_codes/isa.toml", "data/abi/error_codes/isa.tablet",                                          // | || [B.3] GFR_E5D   ||
        "omnicode.track0.data.abi.error_codes.isa" },                                                                // | || [B.3] GFR_E5E   ||
      { "data/abi/error_codes/capabilities.toml", "data/abi/error_codes/capabilities.tablet",                        // | || [B.3] GFR_E6A   ||
        "omnicode.track0.data.abi.error_codes.capabilities" },                                                       // | || [B.3] GFR_E6C   ||
      { "data/abi/error_codes/fs.toml", "data/abi/error_codes/fs.tablet",                                            // | || [B.3] GFR_E6D   ||
        "omnicode.track0.data.abi.error_codes.fs" },                                                                 // | || [B.3] GFR_E6E   ||
      { "data/abi/error_codes/landmarks.toml", "data/abi/error_codes/landmarks.tablet",                              // | || [B.3] GFR_E6L1  ||
        "omnicode.track0.data.abi.error_codes.landmarks" },                                                          // | || [B.3] GFR_E6L3  ||
      { "data/abi/error_codes/embodiment.toml", "data/abi/error_codes/embodiment.tablet",                            // | || [B.3] GFR_E6F   ||
        "omnicode.track0.data.abi.error_codes.embodiment" },                                                         // | || [B.3] GFR_E6H   ||
      { "data/abi/error_codes/sabbath.toml", "data/abi/error_codes/sabbath.tablet",                                  // | || [B.3] GFR_E6I   ||
        "omnicode.track0.data.abi.error_codes.sabbath" },                                                            // | || [B.3] GFR_E6J   ||
      { "data/abi/error_codes/quarantine.toml", "data/abi/error_codes/quarantine.tablet",                            // | || [B.3] GFR_E6K   ||
        "omnicode.track0.data.abi.error_codes.quarantine" },                                                         // | || [B.3] GFR_E6M   ||
      { "data/abi/error_codes/readers.toml", "data/abi/error_codes/readers.tablet",                                  // | || [B.3] GFR_E7A   ||
        "omnicode.track0.data.abi.error_codes.readers" },                                                            // | || [B.3] GFR_E7B   ||
      { "data/abi/error_codes/bedrock.toml", "data/abi/error_codes/bedrock.tablet",                                  // | || [B.3] GFR_E8A   ||
        "omnicode.track0.data.abi.error_codes.bedrock" }                                                             // | || [B.3] GFR_E8B   ||
  };                                                                                                                 // | || [B.3] GFR_ETE   ||
  static const c_fallback_pair_t k_extra[OMNI_PARITY_EXTRA_PAIR_COUNT] = {                                           // | || [B.3] GFR_XT    ||
      { "data/abi/prelude/prelude.toml", "data/abi/prelude/prelude.tablet",                                          // | || [B.3] GFR_X0A   ||
        "omnicode.track0.data.abi.prelude" },                                                                        // | || [B.3] GFR_X0B   ||
      { "data/abi/chassis/chassis.toml", "data/abi/chassis/chassis.tablet",                                          // | || [B.3] GFR_X1A   ||
        "omnicode.track0.data.abi.chassis" },                                                                        // | || [B.3] GFR_X1B   ||
      { "data/abi/scan/scan.toml", "data/abi/scan/scan.tablet",                                                      // | || [B.3] GFR_X2A   ||
        "omnicode.track0.data.abi.scan" },                                                                           // | || [B.3] GFR_X2B   ||
      { "data/abi/integrity/integrity.toml", "data/abi/integrity/integrity.tablet",                                  // | || [B.3] GFR_X2C   ||
        "omnicode.track0.data.abi.integrity" },                                                                      // | || [B.3] GFR_X2D   ||
      { "data/abi/time/time.toml", "data/abi/time/time.tablet",                                                      // | || [B.3] GFR_X2E   ||
        "omnicode.track0.data.abi.time" },                                                                           // | || [B.3] GFR_X2F   ||
      { "data/abi/std/std.toml", "data/abi/std/std.tablet",                                                          // | || [B.3] GFR_X2G   ||
        "omnicode.track0.data.abi.std" },                                                                            // | || [B.3] GFR_X2H   ||
      { "data/abi/vault/vault.toml", "data/abi/vault/vault.tablet",                                                  // | || [B.3] GFR_X2I   ||
        "omnicode.track0.data.abi.vault" },                                                                          // | || [B.3] GFR_X2J   ||
      { "data/abi/isa/isa.toml", "data/abi/isa/isa.tablet",                                                          // | || [B.3] GFR_X2K   ||
        "omnicode.track0.data.abi.isa" },                                                                            // | || [B.3] GFR_X2L   ||
      { "data/abi/fs/fs.toml", "data/abi/fs/fs.tablet",                                                              // | || [B.3] GFR_X2M   ||
        "omnicode.track0.data.abi.fs" },                                                                             // | || [B.3] GFR_X2N   ||
      { "data/abi/embodiment/embodiment.toml", "data/abi/embodiment/embodiment.tablet",                              // | || [B.3] GFR_X2O1  ||
        "omnicode.track0.data.abi.embodiment" },                                                                     // | || [B.3] GFR_X2O3  ||
      { "data/abi/sabbath/sabbath.toml", "data/abi/sabbath/sabbath.tablet",                                          // | || [B.3] GFR_X2P1  ||
        "omnicode.track0.data.abi.sabbath" },                                                                        // | || [B.3] GFR_X2P2  ||
      { "data/abi/quarantine/quarantine.toml", "data/abi/quarantine/quarantine.tablet",                              // | || [B.3] GFR_X2Q1  ||
        "omnicode.track0.data.abi.quarantine" },                                                                     // | || [B.3] GFR_X2Q3  ||
      { "data/profiles/elasticity_tiers/elasticity_tiers.toml",                                                      // | || [B.3] GFR_X3A   ||
        "data/profiles/elasticity_tiers/elasticity_tiers.tablet",                                                    // | || [B.3] GFR_X3B   ||
        "omnicode.track0.data.profiles.elasticity_tiers" },                                                          // | || [B.3] GFR_X3C   ||
      { "data/profiles/host_inspiron_16_5640/host_inspiron_16_5640.toml",                                            // | || [B.3] GFR_X4A   ||
        "data/profiles/host_inspiron_16_5640/host_inspiron_16_5640.tablet",                                          // | || [B.3] GFR_X4B   ||
        "omnicode.track0.data.profiles.host_inspiron_16_5640" },                                                     // | || [B.3] GFR_X4C   ||
      { "data/abi/readers/readers.toml", "data/abi/readers/readers.tablet",                                          // | || [B.3] GFR_X5A   ||
        "omnicode.track0.data.abi.readers" },                                                                        // | || [B.3] GFR_X5B   ||
      { "data/abi/bedrock/bedrock.toml", "data/abi/bedrock/bedrock.tablet",                                          // | || [B.3] GFR_X6A   ||
        "omnicode.track0.data.abi.bedrock" },                                                                        // | || [B.3] GFR_X6B   ||
      { "data/registry.toml", "data/registry.tablet",                                                                // | || [B.3] GFR_X7A   ||
        "omnicode.track0.data.registry" }                                                                            // | || [B.3] GFR_X7B   ||
  };                                                                                                                 // | || [B.3] GFR_XTE   ||
  omnicode_generic_doc_t trap_doc;                                                                                   // | || [B.3] GFR_TD    ||
  size_t ei = 0U;                                                                                                    // | || [B.3] GFR_EI    ||
  static const char k_shb[] = "#!/bin/sh\n";                                                                         // | || [B.3] GFR_SHB   ||
  static const char k_wall[] = "| bad_width |\n";                                                                    // | || [B.3] GFR_WAL   ||
  if (check_fallback_pair(                                                                                           // | || [B.3] GFR_P1    ||
          base, "data/abi/trit/trit.toml", "data/abi/trit/trit.tablet",                                              // | || [B.3] GFR_P1B   ||
          "omnicode.track0.data.abi.trit", false, verbose) != 0) { return 1; }                                       // | || [B.3] GFR_P1C   ||
  if (check_fallback_pair(                                                                                           // | || [B.3] GFR_P2    ||
          base, "data/abi/asm_codes/asm_codes.toml", "data/abi/asm_codes/asm_codes.tablet",                          // | || [B.3] GFR_P2B   ||
          "omnicode.track0.data.abi.asm_codes", true, verbose) != 0) { return 1; }                                   // | || [B.3] GFR_P2C   ||
  if (check_fallback_pair(                                                                                           // | || [B.3] GFR_P3    ||
          base, "data/abi/capabilities/capabilities.toml",                                                           // | || [B.3] GFR_P3A   ||
          "data/abi/capabilities/capabilities.tablet",                                                               // | || [B.3] GFR_P3B   ||
          "omnicode.track0.data.abi.capabilities", false, verbose) != 0) { return 1; }                               // | || [B.3] GFR_P3C   ||
  if (check_fallback_pair(                                                                                           // | || [B.3] GFR_P4    ||
          base, "data/abi/landmarks/landmarks.toml", "data/abi/landmarks/landmarks.tablet",                          // | || [B.3] GFR_P4B   ||
          "omnicode.track0.data.abi.landmarks", false, verbose) != 0) { return 1; }                                  // | || [B.3] GFR_P4C   ||
  if (check_fallback_pair(                                                                                           // | || [B.3] GFR_P5    ||
          base, "config/bedrock_config/bedrock_config.toml",                                                         // | || [B.3] GFR_P5A   ||
          "config/bedrock_config/bedrock_config.tablet",                                                             // | || [B.3] GFR_P5B   ||
          "omnicode.track0.config.bedrock_config", false, verbose) != 0) { return 1; }                               // | || [B.3] GFR_P5C   ||
  for (ei = 0U; ei < OMNI_PARITY_ERROR_SHARD_COUNT; ++ei) {                                                          // | || [B.3] GFR_ELP   ||
    if (check_fallback_pair(                                                                                         // | || [B.3] GFR_EC1   ||
            base, k_err[ei].tm, k_err[ei].tb, k_err[ei].id, false, verbose) != 0) { return 1; }                      // | || [B.3] GFR_EC2   ||
  }                                                                                                                  // | || [B.3] GFR_ELPE  ||
  for (ei = 0U; ei < OMNI_PARITY_EXTRA_PAIR_COUNT; ++ei) {                                                           // | || [B.3] GFR_XLP   ||
    if (check_fallback_pair(                                                                                         // | || [B.3] GFR_XC1   ||
            base, k_extra[ei].tm, k_extra[ei].tb, k_extra[ei].id, false, verbose) != 0) {                            // | || [B.3] GFR_XC2   ||
      return 1;                                                                                                      // | || [B.3] GFR_XCR   ||
    }                                                                                                                // | || [B.3] GFR_XCE   ||
  }                                                                                                                  // | || [B.3] GFR_XLPE  ||
  if (omni_parse_any_document(k_shb, sizeof(k_shb) - 1U, &trap_doc) != OMNI_SCAN_ERR_WX_HALT                         // | || [B.3] GFR_SH1   ||
      || omni_parse_any_document(k_wall, sizeof(k_wall) - 1U, &trap_doc) != OMNI_SCAN_ERR_BOUNDS) {                  // | || [B.3] GFR_WL1   ||
    (void)fprintf(stderr, "[ERR ] Generic fallback reader W^X/wall trap bypassed\n");                                // | || [B.3] GFR_TE    ||
    return 1;                                                                                                        // | || [B.3] GFR_TR    ||
  }                                                                                                                  // | || [B.3] GFR_TC    ||
  return 0;                                                                                                          // | || [B.3] GFR_OK    ||
}                                                                                                                    // | || [B.3] FN_GFRE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: Dual-Audience Operational Rationale & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Verifies all 43 live TOML/.tablet twins, 18 specialized readers & traps from pure C.   : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero heap allocations across 1 MiB static buffers & OMNI_NULL guards.   : || [Z:-1] ENGINE   ||
// ||   : @body_contract class=c_probe | domain=tests | archetype=operational | subsystems=3 | zero_heap=true           : || [B.4] CONTRACT  ||
// ||   : @body_contract+ omni_null=true | no_leak=true                                                                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] 8 Static Pins, 1 Tripwire, Self-Audit & DAR Bench          | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] Quad Gate | [A.4] DAR | [A.5] Proof    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]------------------------------------+ || [A.0] INDEX     ||
// || | - [A.1] [VERIFY]   : 8 compile-time pins locking RegBank, OFD1, RDR5, BDK5, 0xFFFF & 0x1FFFF reader closure.    | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] : Pure in-memory c_parity_self_audit() verifying bedrock/readers/OFD1 & silicon strides.     | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   : OMNI_TRIPWIRE + 4-Signal Quad triad gate routing +1/0/-1/-2 into Block 5 main().           | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   : 4-Signal Quad + DAR_MAP 1..4 binding Floor 5/6 parity faults to 0x0501..0x05E6 shards.     | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    : VALID+SOUND Proof Sheet lock before Block 5 live disk execution.                           | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      : Dual WHY & honest @audit_contract yielding across AUDIT --> CLOSING cleanly.               | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (8 Polyglot Layout & Single-Entry Closure Pins) | Z=0 PINS ]----------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 208B/256B RegBank, 64B cacheline/OFD1, 13 sentinels, 128B RDR5/BDK5 & 0xFFFF/0x1FFFF closure. | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately if single-entry bedrock.h NEED_ALL misses any limb or reader leaf.    | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Emits 8 compile-time OMNI_STATIC_ASSERT calipers across C99..C23 and C++20..23 builds.              | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (8/8 pins pass) | 0=AWAIT (N/A) | -1=ROLLBACK/NULL=HALT (compile-time ABI break)        | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Eight Polyglot Layout, POD Width & Single-Entry Mask Closure Calipers ]---------------------------- | || [A.1.1] PINS    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_208A  ||
    sizeof(omnicode_regbank_t) == OMNI_REGBANK_SIZE_BYTES, cpar_regbank_sz, "RegBank 208B");                         // | || [A.1] PIN_208B  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_256A  ||
    OMNI_REGBANK_STRIDE_BYTES == OMNI_PARITY_STRIDE_IDEAL, cpar_regbank_stride, "Stride 256B");                      // | || [A.1] PIN_256B  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_64A   ||
    OMNI_CACHELINE_BYTES == OMNI_PARITY_CL_IDEAL, cpar_cacheline_sz, "Cacheline 64B");                               // | || [A.1] PIN_64B   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_S13A  ||
    (OMNI_TRYTE5_SENTINEL_COUNT == OMNI_U_CONST(13))                                                                 // | || [A.1] PIN_S13B  ||
        && ((OMNI_BAND_T4_COUNT + OMNI_BAND_ESCAPE_COUNT                                                             // | || [A.1] PIN_S13C1 ||
             + OMNI_BAND_TRAPS_COUNT + OMNI_BAND_NULL_COUNT)                                                         // | || [A.1] PIN_S13C2 ||
            == OMNI_TRYTE5_SENTINEL_COUNT),                                                                          // | || [A.1] PIN_S13D  ||
    cpar_sentinel_band_sum, "Tryte5 sentinel sub-bands must sum to 13 slots");                                       // | || [A.1] PIN_S13E  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_OFDA  ||
    sizeof(omnicode_fs_ofd_desc_t) == OMNI_FS_OFD_DESC_BYTES, cpar_ofd64, "OFD1 64B");                               // | || [A.1] PIN_OFDB  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_RDRA  ||
    sizeof(omnicode_readers_spec_table_t) == OMNI_READERS_SPEC_TABLE_BYTES, cpar_rdr128, "RDR5");                    // | || [A.1] PIN_RDRB  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_BDKA  ||
    sizeof(omnicode_bedrock_spec_table_t) == OMNI_BEDROCK_SPEC_TABLE_BYTES, cpar_bdk128, "BDK5");                    // | || [A.1] PIN_BDKB  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_MSKA  ||
    (OMNI_BEDROCK_ACTIVE_MASK == OMNI_BEDROCK_MASK_ALL)                                                              // | || [A.1] PIN_MSKB  ||
        && (OMNI_READERS_ACTIVE_MASK == OMNI_READERS_MASK_ALL),                                                      // | || [A.1] PIN_MSKC  ||
    cpar_single_entry_closure, "NEED_ALL must mount 0xFFFF & 0x1FFFF readers");                                      // | || [A.1] PIN_MSKD  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Pure In-Memory C/C++ Parity Self-Audit) | Z=0 AUDIT ]---------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Runs full in-memory bedrock, readers, OFD1, silicon stride & plane self-audits pre-disk I/O.        | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Rejects broken ABI invariants cleanly before touching any fixture path on the filesystem.           | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Calls omni_bedrock_self_audit(), omni_readers_self_audit() & stride/plane checks with zero heap.    | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (returns true) | 0=AWAIT (idle) | -1=ROLLBACK/NULL=HALT (returns false)                 | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Pure In-Memory Floor 0..6 Parity Preflight Self-Audit ]-------------------------------------------- | || [A.2.1] SELF_AD ||
/** @brief Pure in-memory preflight audit across Floor 0..6 bedrock, readers & OFD1. */                              // | || [A.2] DOC_SA    ||
OMNI_NODISCARD static inline bool c_parity_self_audit(void) OMNI_NOEXCEPT {                                          // | || [A.2] FN_SA     ||
  if (!omni_bedrock_self_audit() || !omni_bedrock_is_ready() || !OMNI_BEDROCK_IS_READY()                             // | || [A.2] SA_SUB1   ||
      || !omni_readers_self_audit() || !omni_readers_is_ready() || !OMNI_READERS_IS_READY()                          // | || [A.2] SA_SUB2   ||
      || !omni_fs_ofd_self_audit() || !OMNI_BEDROCK_PREFLIGHT_OK()) {                                                // | || [A.2] SA_SUB3   ||
    return false;                                                                                                    // | || [A.2] SA_SUBR   ||
  }                                                                                                                  // | || [A.2] SA_SUBE   ||
  if (omni_silicon_regbank_stride(OMNI_PARITY_CL_MIN) != (uint16_t)OMNI_PARITY_STRIDE_MIN                            // | || [A.2] SA_S1     ||
      || omni_silicon_regbank_stride(OMNI_PARITY_CL_IDEAL) != (uint16_t)OMNI_PARITY_STRIDE_IDEAL                     // | || [A.2] SA_S2     ||
      || omni_silicon_regbank_stride(OMNI_PARITY_CL_BAD) != 0U) {                                                    // | || [A.2] SA_S3     ||
    return false;                                                                                                    // | || [A.2] SA_SR     ||
  }                                                                                                                  // | || [A.2] SA_SE     ||
  if (omni_reg_plane_for_index(OMNI_PARITY_REG_OOB_POS) != OMNI_REG_PLANE_COUNT) { return false; }                   // | || [A.2] SA_PL     ||
  return true;                                                                                                       // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live 4-Signal Quad Catch/Throw/Tripwire Gate | AUDIT --> CLOSING ]----------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks compile-time OMNI_TRIPWIRE and live 4-Signal Quad gate for Block 5 main() verdict.            | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Routes preflight & live disk parity faults cleanly onto +1/0/-1/-2 without silent truncation.       | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Chains OMNI_TRIPWIRE_GATE, OMNI_THROW_IF, OMNI_CLEAR_IF & OMNI_CATCH_OR over c_parity_self_audit(). | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (audit+disk ok) | 0=AWAIT (hold) | -1=ROLLBACK (mismatch) | NULL=HALT (preflight trip)  | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Compile-Time Dual-Reader Tripwire & Live 4-Signal Quad Gate ]-------------------------------------- | || [A.3.1] QUAD_GT ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_BEDROCK_ALL_SEALED == OMNI_U_CONST(1)) && (OMNI_READERS_SEALED == OMNI_U_CONST(1)),                        // | || [A.3] WIRE_2    ||
    c_parity_single_entry_sealed_wire,                                                                               // | || [A.3] WIRE_3    ||
    "Tripwire: Parity requires Floor 5 READERS_SEALED=1 and Floor 6 BEDROCK_ALL_SEALED=1");                          // | || [A.3] WIRE_4    ||
/** @brief Evaluate C parity verdict through 4-Signal Quad (+1, 0, -1, -2). */                                       // | || [A.3] DOC_TG    ||
OMNI_NODISCARD static inline int c_parity_triad_gate(                                                                // | || [A.3] FN_TG1    ||
    enum omnicode_c_parity_verdict v) OMNI_NOEXCEPT {                                                                // | || [A.3] FN_TG2    ||
  OMNI_TRIPWIRE_GATE(c_parity_self_audit(), (int)OMNI_CPAR_HALT);                                                    // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(v == OMNI_CPAR_HALT, (int)OMNI_CPAR_HALT);                                                           // | || [A.3] TG_HALT   ||
  OMNI_THROW_IF(v == OMNI_CPAR_ROLLBACK, (int)OMNI_CPAR_ROLLBACK);                                                   // | || [A.3] TG_THROW  ||
  OMNI_CLEAR_IF(v == OMNI_CPAR_PROCEED, (int)OMNI_CPAR_PROCEED);                                                     // | || [A.3] TG_CLEAR  ||
  return OMNI_CATCH_OR(v == OMNI_CPAR_AWAIT, (int)OMNI_CPAR_AWAIT, (int)OMNI_CPAR_ROLLBACK);                         // | || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] END_TG    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR_MAP | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Binds Floor 5 live parity harness 1-layer-up to CTest & Rust system suite via DAR_MAP 1..4.         | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Localizes TOML/.tablet drift, V2 seal errors, or reader traps directly to 0x0501..0x05E6 shards.    | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Publishes 4-Signal Quad mapping and 4 DAR_MAP coordinates covering Floor 5 & Floor 6 parity.        | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (40/40 pairs) | 0=AWAIT (hold) | -1=ROLLBACK (0xFB drift) | NULL=HALT (0xF3 W^X/seal)   | || [A.4] T4_COND   ||
// || | ---[ A.4.1: 4-Signal Quad Mapping & DAR_MAP 1..4 Fault Localization Ledger ]----------------------------------- | || [A.4.1] DAR_MAP ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF4/F9/FB RBK) | NULL:TRIP (0xF3/FF)       | || [A.4] SIG_QUD   ||
// || | DAR_MAP 1: sec=A.1 | target=bedrock.h:B.3 | res=R20 | code=T0.F6.BEDROCK.ERR_SPEC_OR_SEAL_BREACH | 0xF3         | || [A.4] DAR_VFY   ||
// || | DAR_MAP 2: sec=A.2 | target=readers.h:A.2 | res=R15 | code=T0.F5.READERS.ERR_REV_OR_AUDIT_BREACH | 0xF3         | || [A.4] DAR_VAL   ||
// || | DAR_MAP 3: sec=A.3 | target=c_parity:B.2  | res=R15 | code=T0.F5.TABLET.ERR_FRAMING_PARITY | 0xFB               | || [A.4] DAR_ASR   ||
// || | DAR_MAP 4: sec=A.4 | target=c_parity:B.3  | res=R5  | code=T0.F5.TABLET.ERR_WX_SHEBANG_HALT | 0xF3              | || [A.4] DAR_EMR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Summary (Valid vs Sound Verdict) | Z=0 PROOF ]-------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes A.1..A.4 live parity verification into a single VALID + SOUND Proof Sheet for Block 5.  | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Confirms 8 static pins, 1 tripwire, self-audit & 4-Signal Quad converge before main() reads disk.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Publishes PROOF_SHEET lock bound to C.3 PROOF_CARD and C.1 omni_c_parity_test_is_ready().           | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid + Sound Convergence Proof Sheet ]------------------------------------------------------------ | || [A.5.1] SHEET   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & @audit_contract Handshake (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [A.6] WHY       ||
// ||   : For Everyday Builders: Locks ABI sizes and runs full preflight before scanning 40 real files on disk.         : || [A.6] HUMAN     ||
// ||   : For Systems Programmers & Architects: External SOUND Floor 5 DAR cell locking 8 static pins, 1 tripwire,      : || [A.6] ENGINE    ||
// ||   :   single-entry 0xFFFF/0x1FFFF closure, 4-Signal Quad gating & DAR_MAP across 6 strict C99..C++23 compilers.   : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_probe | domain=tests | subsystems=3 | archetype=c_test_driver                         : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=9 | self_audit=true             : || [A.6] CONTRACT+ ||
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
// || | - [class]   c_probe      : Hosted Floor 5 polyglot parity closing (PLAY->PROJECT->RECORD->COMMIT->WITNESS).     | || [C.0] CLASS     ||
// || | - [C.1]     [PLAY] [EXEC]: omni_c_parity_test_is_ready() & main() emitting TRACK0_C_DUAL_READER_PARITY_OK.      | || [C.0] ITEM_1    ||
// || | - [C.2]     [PROJECT]    : 4 Safe-Stop T4 exits (Macro CPI- : Micro -SI) & Double/Triple-Rail reverse walk.     | || [C.0] ITEM_2    ||
// || | - [C.3]     [RECORD]     : PROOF_CARD, OMNI_C_PARITY_HARNESS_ID & OMNI_C_PARITY_TEST_SEALED latch.              | || [C.0] ITEM_3    ||
// || | - [C.4]     [COMMIT]     : Commit Gate Law (exit 0 strictly on +1:PROCEED) & @closing_contract.                 | || [C.0] ITEM_4    ||
// || | - [C.5]     [WITNESS]    : Dual-Audience WHY, 4 twin-rail witnesses & preserved 3rd Key (Proverbs 22:28).       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Readiness Probe & Hosted Polyglot Entrypoint | Z=+1 EXECUTION ]--------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Exports omni_c_parity_test_is_ready() & main() running triangles, 18 dual readers & 40 pairs.       | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives CTest floor5_readers & Rust system tests one authoritative PASS/FAIL witness across 6 CC.     | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Gates preflight via c_parity_triad_gate(), runs all 6 live disk checks, and returns 0 on +1:PROCEED.| || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Readiness Probe & Hosted Polyglot Main Entrypoint ]------------------------------------------------ | || [C.1.1] MAIN    ||
/** @brief Live Block 5 probe confirming single-entry 0xFFFF/0x1FFFF bedrock & readers readiness. */                 // | || [C.1] DOC_RDY   ||
OMNI_NODISCARD static inline bool omni_c_parity_test_is_ready(void) OMNI_NOEXCEPT {                                  // | || [C.1] FN_RDY    ||
  return (OMNI_BEDROCK_ACTIVE_MASK == OMNI_BEDROCK_MASK_ALL)                                                         // | || [C.1] RDY_1     ||
      && (OMNI_READERS_ACTIVE_MASK == OMNI_READERS_MASK_ALL)                                                         // | || [C.1] RDY_2     ||
      && omni_bedrock_is_ready() && omni_readers_is_ready();                                                         // | || [C.1] RDY_3     ||
}                                                                                                                    // | || [C.1] END_RDY   ||
/** @brief Runs Floor 5 dual-reader parity suite over 18 readers & 40 schema pairs. */                               // | || [C.1] DOC_MAIN  ||
int main(int argc, char **argv) {                                                                                    // | || [C.1] FN_MAIN   ||
  const char *base = ".";                                                                                            // | || [C.1] MN_BASE   ||
  bool verbose = false;                                                                                              // | || [C.1] MN_VB     ||
  int i = 0;                                                                                                         // | || [C.1] MN_I      ||
  if ((c_parity_triad_gate(OMNI_CPAR_PROCEED) != (int)OMNI_CPAR_PROCEED)                                             // | || [C.1] MN_SA1    ||
      || !omni_c_parity_test_is_ready()) {                                                                           // | || [C.1] MN_SA2    ||
    return 1;                                                                                                        // | || [C.1] MN_SAR    ||
  }                                                                                                                  // | || [C.1] MN_SAE    ||
  for (i = 1; i < argc; ++i) {                                                                                       // | || [C.1] MN_LP     ||
    if (str_eq_c(argv[i], "-v") || str_eq_c(argv[i], "--verbose")) {                                                 // | || [C.1] MN_ARG1   ||
      verbose = true;                                                                                                // | || [C.1] MN_ARG2   ||
    } else if (argv[i] != OMNI_NULL) {                                                                               // | || [C.1] MN_ARG3   ||
      base = argv[i];                                                                                                // | || [C.1] MN_ARG4   ||
    }                                                                                                                // | || [C.1] MN_ARGE   ||
  }                                                                                                                  // | || [C.1] MN_LPE    ||
  if (verify_sentinels_triangle(base, verbose) != 0                                                                  // | || [C.1] MN_CHK1   ||
      || verify_registers_triangle(base, verbose) != 0                                                               // | || [C.1] MN_CHK2   ||
      || verify_specialized_dual_readers_lo(base) != 0                                                               // | || [C.1] MN_CHK2B  ||
      || verify_specialized_dual_readers_hi(base) != 0                                                               // | || [C.1] MN_CHK2C  ||
      || verify_schema_identity_pairs(base, verbose) != 0                                                            // | || [C.1] MN_CHK3   ||
      || verify_fault_inversion_and_regbank() != 0                                                                   // | || [C.1] MN_CHK4   ||
      || verify_generic_fallback_reader(base, verbose) != 0) {                                                       // | || [C.1] MN_CHK5   ||
    return 1;                                                                                                        // | || [C.1] MN_FAIL   ||
  }                                                                                                                  // | || [C.1] MN_CHKE   ||
  (void)printf("TRACK0_C_DUAL_READER_PARITY_OK (+1:PROCEED | 13 sentinels | "                                        // | || [C.1] MN_PR1    ||
               "27 regs | 208B RegBank | 256B stride | 18 dual-rdr | 40s)\n");                                       // | || [C.1] MN_PR2    ||
  return 0;                                                                                                          // | || [C.1] MN_OK     ||
}                                                                                                                    // | || [C.1] FN_MAINE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI driver control.     | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures CTest distinguishes partial 0:AWAIT holds from -1:ROLLBACK skew or NULL:HALT aborts.        | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit alongside Double-Rail CPI-<->-SI & Triple-Rail reverse walk bounds.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Quad-State Safe-Stop Projection & Twin/Triple-Rail Coupling ]-------------------------------------- | || [C.2.1] PROJ    ||
// || | - proceed_pos1  : +1:PROCEED  ( 8 pins, self-audit, 18 dual readers, 40 pairs, 19 shards & 64B OFD1 exit 0 )    | || [C.2] POS_1     ||
// || | - await_0       : 0:AWAIT     ( C parity runner compiled cleanly awaiting track root CLI arg or -v flag )       | || [C.2] POS_2     ||
// || | - rollback_neg1 : -1:ROLLBACK ( Triangle skew, dual-reader mismatch, bad wall or alignment drift exits 1 )      | || [C.2] POS_3     ||
// || | - halt_null     : NULL:HALT   ( OMNI_NULL pointer, unreadable fixture, W^X tamper or static pin failure halts ) | || [C.2] POS_4     ||
// || | - double_rail   : Macro CPI- (+1:CLEAR..NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) across 18 readers.     | || [C.2] DBL_RL    ||
// || | - triple_rail   : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler.         | || [C.2] TRP_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Driver Identity & Completion Latch | Z=0 RECORD ]---------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes PROOF_CARD, OMNI_C_PARITY_HARNESS_ID & OMNI_C_PARITY_TEST_SEALED completion latch.        | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Floor 5 parity harness provenance to Block 1 @id and Block 4 A.5 VALID+SOUND proof.         | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Defines immutable identity string & completion latch verified by CTest and Rust system suites.      | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Proof Card, Canonical Driver Identity & Sealed Latch ]--------------------------------------------- | || [C.3.1] SEAL    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3] PC_REF    ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | BATONS=[ctest:floor5_readers, tests/system/bedrock, verify/playtest_abi.rs]   | || [C.3] PC_BAT    ||
/** @brief Canonical Track 0 Floor 5 dual-reader parity harness ID matching Block 1 @id. */                          // | || [C.3] DOC_ID    ||
#define OMNI_C_PARITY_HARNESS_ID "omnicode.track0.tests.unit.bedrock.c_parity"                                       // | || [C.3] SEAL_ID   ||
/** @brief Compile-time Floor 5 parity driver Block 5 completion latch (1 = sealed). */                              // | || [C.3] DOC_SL    ||
#define OMNI_C_PARITY_TEST_SEALED OMNI_U_CONST(1)                                                                    // | || [C.3] SEAL_FLAG ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Exits 0 strictly on +1:PROCEED (0xFFFF/0x1FFFF & 40/40 pairs green); exits 1 on fault.            : || [C.4] LAW_1     ||
// ||   : @closing_contract class=c_probe | archetype=c_test_driver | role=test_driver | seal_macro=true                : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=false | extern_c_close=false           : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=main_exec | commit_mode=pass_on | witness_states=4            : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | no_leak=true                            : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Preserved 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Prints TRACK0_C_DUAL_READER_PARITY_OK (+1:PROCEED) once all 40 disk pairs pass.        : || [C.5] HUMAN     ||
// ||   : WHY Systems Programmers & Consumers: Returns exit 0 proving single-entry NEED_ALL, 18 readers & 40 V2 seals.  : || [C.5] ENGINE    ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 6 dialects, 18 dual readers, 40 pairs & 64B OFD1 clear.      : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR/CATCH:AWAIT; compiled binary awaiting Track 0 root argument.          : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- THROW:ROLLBACK; triangle skew, dual-reader mismatch or bad wall exits 1.    : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; static pin break, W^X tamper or unreadable fixture halts.        : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Proverbs 22:28 (open:WEB) [C70.37[-00-0]]                                                : || [C.5] THIRD_REF ||
// ||   :   "Don't move the ancient boundary stone, which your fathers have set up."                                    : || [C.5] THIRD_TXT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
