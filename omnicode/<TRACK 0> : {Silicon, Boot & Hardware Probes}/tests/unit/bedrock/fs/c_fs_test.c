// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 4B VaultFS Substrate Probe| [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 0x00..0x0F DAG, Leaves 0..3 & Hub Cards. | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Floor 4B probe brief.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/tests/unit/bedrock/fs/c_fs_test.c                  | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.tests.unit.bedrock.c_fs                                                          | || [M.2] ID        ||
// || | @group         track0.tests.unit                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 0 Floor 4B Verification - Standalone C/C++ Staged 4-Leaf VaultFS, OFD1 & Airlock Gate      | || [M.2] LAYER     ||
// || | @archetype     standalone_c_driver | c_probe | floor4b_fs_verification                                          | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <hosted_probe> [ c_probe ] | Option A 143+1 LF = 144 B | Floor 4B Standalone Driver     | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-20                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-20                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Floor 4B VaultFS Passive Storage, OFD1, .health & T4 Zone Airlock Probe         | || [M.4] SYSTEM    ||
// || | @role          Verify Floor 0 prelude + Staged Floor 4B fs.h (0x00..0x0F), Leaves 0..3 & 128B VFS5 Spec         | || [M.4] ROLE      ||
// || | @maturity      Option A Active (+1:STANDARD = 143+1 LF = 144 B; 6-Standard C/C++ CTest Matrix Verified)         | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | C99, C11, C17, C23, C++20, C++23 Standalone Binaries (-Werror -Wpedantic)            | || [M.5] PROFILE   ||
// || | @scale         O(1) stack checks across 7 passes, 16 masks, 13 exts, 512B/CoW, OFD1, 8 xattrs & .health/Cap48   | || [M.5] SCALE     ||
// || | @wx_safe       false                                                                                            | || [M.5] WX_SAFE   ||
// || | @format        c_probe | reentrant_dag_stage_probe | 4x4_dar_audit                                              | || [EXT] FORMAT    ||
// || | @width_ladder  types(01)->sector(03)->ofd(07)->zone(0F) | 5/16 Coherent Linear DAG States                       | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT=0xF3/0xFF | RBK=0xF4/F8/F9/FB | AWAIT=0xF5 | 0x00..0x0F | 0x0381..0x039E (30 codes)    | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests subsystem:c_fs_probe subsystems:4 class:c_probe floor:4 limb:0x0400                 | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: bedrock/prelude.h, bedrock/fs/fs.h | out: CMake CTest floor4_fs                              | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | || [M.6] INVAR 1   ||
// || |                2. Standalone Floor 4B Boundary: NEVER includes bedrock.h, capabilities.h, or readers.h.         | || [M.6] INVAR 2   ||
// || |                3. Stages 7 passes 0x00..0x0F & verifies 13 exts, W^X, 512B/CoW, OFD1, .health & T4 airlocks.    | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Samuel 18:28                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "And Ahimaaz called, and said unto the king, All is well. And he fell down to the earth upon his face       : || [Z:-1] ANCHOR   ||
// ||   :    before the king, and said, Blessed be the LORD thy God, which hath delivered up the men that lifted up     : || [Z:-1] ANCHOR+  ||
// ||   :    their hand against my lord the king."                                                                      : || [Z:-1] ANCHOR++ ||
// ||   : @scripture_web Matthew 16:27                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "For the Son of Man will come in the glory of his Father with his angels, and then he will render to        : || [Z:-1] LIGHT    ||
// ||   :    everyone according to his deeds."                                                                          : || [Z:-1] LIGHT+   ||
// ||   : @principle     Prove Floor 4B staged 0x00..0x0F VaultFS ext/W^X, 512B/VFS5/CoW, OFD1, .health & T4 airlocks   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:22d94f9cd50847a377ef8371:e1d4c380fdbb3afdadddaa391aacd2f59aa616519ea4660d      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Proves OmniCode's 13 safe file types, 512-byte sectors, copy-on-write history,       : || [M.8] HUMAN     ||
// ||   :     tamper-checked room cards, Track 3 `.health` bytes & `+1:tov` write locks hold across 6 compilers.        : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: External SOUND witness staging fs.h across 7 passes (0x00..0x0F),     : || [M.8] ENGINE    ||
// ||   :     sweeping 16 masks (5 coherent), verifying Leaves 0..3 + Hub Cards, 128B VFS5 & 30 codes 0x0381..0x039E.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_probe | modules=10 | tags=24 | seal=V2 | wx_safe=false | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, standalone Floor 4B probe posture & ALGO-02 V2 witness locked cleanly; yielding Static Hemisphere X.: || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Staged Floor 4B Intakes 0x00..0x0F| [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Staged DAG | [O.2] Firewall | [O.3] Pins | [O.4] Verdict | [O.5..O.6] Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 4B Probe Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_probe : Standalone C99..C++23 Floor 4B probe (prelude.h + fs.h + <stdio.h>; zero bedrock.h).       | || [O.0] HOST_CLS  ||
// || | - [O.1]    7-Pass Monotonic DAG    : Steps fs.h 0x00..0x0F + idempotent 0x01 + bare, capturing MASK/TIP/SEAL.   | || [O.0] ITEM_1    ||
// || | - [O.2]    Hosted Test Firewall    : Mounts <stdio.h> strictly after freestanding Floor 4B passes finish.       | || [O.0] ITEM_2    ||
// || | - [O.3]    Rev 5 & Vector Pins     : Hoists all numeric constants & golden VaultFS/OFD1/.health/Cap48 tokens.   | || [O.0] ITEM_3    ||
// || | - [O.4]    T4 Verdict Ontology     : Defines omnicode_c_fs_verdict (+1/0/-1/-2) matching Track 0 T4 rails.      | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate: Everyday/Systems lens & @intake_posture contract yielding to Block 3.      | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Staged 7-Pass Monotonic VaultFS Inclusion (0x00 -> 0x01 -> 0x03 -> 0x07 -> 0x0F -> idemp -> bare) ]----+ || [O.1] STAGES    ||
// || | DOC: WHAT - Steps fs.h across 7 passes and captures ACTIVE_MASK, TIP_MASK & SEALED at every single stage.       | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Proves re-entrant Floor 4B leaf loading advances single-tip frontier 0x00..0x08 and latches 0->1.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Mounts prelude.h first, then NEED_NONE..NEED_ZONE, idempotent NEED_TYPES, and bare #include.        | || [O.1] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.1] PRELUDE   ||
#define OMNI_FS_NEED_NONE 1                                                                                          // | || [O.1] NEED_NONE ||
#include "bedrock/fs/fs.h"                                                                                           // | || [O.1] PASS_00   ||
enum { OMNI_CFS_S0_MASK = (unsigned)OMNI_FS_ACTIVE_MASK };                                                           // | || [O.1] CAPT_00   ||
enum { OMNI_CFS_S0_TIP = (unsigned)OMNI_FS_TIP_MASK };                                                               // | || [O.1] TIP_00    ||
enum { OMNI_CFS_S0_SEALED = (unsigned)OMNI_FS_SEALED };                                                              // | || [O.1] SEAL_00   ||
#define OMNI_FS_NEED_TYPES 1                                                                                         // | || [O.1] NEED_TYP  ||
#include "bedrock/fs/fs.h"                                                                                           // | || [O.1] PASS_01   ||
enum { OMNI_CFS_S1_MASK = (unsigned)OMNI_FS_ACTIVE_MASK };                                                           // | || [O.1] CAPT_01   ||
enum { OMNI_CFS_S1_TIP = (unsigned)OMNI_FS_TIP_MASK };                                                               // | || [O.1] TIP_01    ||
enum { OMNI_CFS_S1_SEALED = (unsigned)OMNI_FS_SEALED };                                                              // | || [O.1] SEAL_01   ||
#define OMNI_FS_NEED_SECTOR 1                                                                                        // | || [O.1] NEED_SEC  ||
#include "bedrock/fs/fs.h"                                                                                           // | || [O.1] PASS_03   ||
enum { OMNI_CFS_S2_MASK = (unsigned)OMNI_FS_ACTIVE_MASK };                                                           // | || [O.1] CAPT_03   ||
enum { OMNI_CFS_S2_TIP = (unsigned)OMNI_FS_TIP_MASK };                                                               // | || [O.1] TIP_03    ||
enum { OMNI_CFS_S2_SEALED = (unsigned)OMNI_FS_SEALED };                                                              // | || [O.1] SEAL_03   ||
#define OMNI_FS_NEED_OFD 1                                                                                           // | || [O.1] NEED_OFD  ||
#include "bedrock/fs/fs.h"                                                                                           // | || [O.1] PASS_07   ||
enum { OMNI_CFS_S3_MASK = (unsigned)OMNI_FS_ACTIVE_MASK };                                                           // | || [O.1] CAPT_07   ||
enum { OMNI_CFS_S3_TIP = (unsigned)OMNI_FS_TIP_MASK };                                                               // | || [O.1] TIP_07    ||
enum { OMNI_CFS_S3_SEALED = (unsigned)OMNI_FS_SEALED };                                                              // | || [O.1] SEAL_07   ||
#define OMNI_FS_NEED_ZONE 1                                                                                          // | || [O.1] NEED_ZON  ||
#include "bedrock/fs/fs.h"                                                                                           // | || [O.1] PASS_0F   ||
enum { OMNI_CFS_S4_MASK = (unsigned)OMNI_FS_ACTIVE_MASK };                                                           // | || [O.1] CAPT_0F   ||
enum { OMNI_CFS_S4_TIP = (unsigned)OMNI_FS_TIP_MASK };                                                               // | || [O.1] TIP_0F    ||
enum { OMNI_CFS_S4_SEALED = (unsigned)OMNI_FS_SEALED };                                                              // | || [O.1] SEAL_0F   ||
#define OMNI_FS_NEED_TYPES 1                                                                                         // | || [O.1] NEED_IDM  ||
#include "bedrock/fs/fs.h"                                                                                           // | || [O.1] PASS_IDM  ||
enum { OMNI_CFS_S5_MASK = (unsigned)OMNI_FS_ACTIVE_MASK };                                                           // | || [O.1] CAPT_IDM  ||
enum { OMNI_CFS_S5_TIP = (unsigned)OMNI_FS_TIP_MASK };                                                               // | || [O.1] TIP_IDM   ||
enum { OMNI_CFS_S5_SEALED = (unsigned)OMNI_FS_SEALED };                                                              // | || [O.1] SEAL_IDM  ||
#define OMNI_FS_NEED_ALL 1                                                                                           // | || [O.1] NEED_ALL  ||
#include "bedrock/fs/fs.h"                                                                                           // | || [O.1] PASS_BAR  ||
enum { OMNI_CFS_S6_MASK = (unsigned)OMNI_FS_ACTIVE_MASK };                                                           // | || [O.1] CAPT_BAR  ||
enum { OMNI_CFS_S6_TIP = (unsigned)OMNI_FS_TIP_MASK };                                                               // | || [O.1] TIP_BAR   ||
enum { OMNI_CFS_S6_SEALED = (unsigned)OMNI_FS_SEALED };                                                              // | || [O.1] SEAL_BAR  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Hosted Verification Firewall & Console Output Header | Z=0 FIREWALL ]----------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Includes hosted <stdio.h> strictly after all 7 staged fs.h passes finish freestanding mount.        | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves bedrock/fs/*.h never pulls libc headers transitively while letting main() print status.      | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Mounts <stdio.h> once inside O.2 after O.1 freestanding passes complete.                            | || [O.2] DOC_HOW   ||
#include <stdio.h>                                                                                                   // | || [O.2] STDIO     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Hoisted Driver Constants & Golden Probe Tokens (Zero Magic Literals in Block 3) | Z=0 AXIOMS ]---------+ || [O.3] AXIOMS    ||
// || | DOC: WHAT - Pins Rev 5, 30 error count, canary/adversarial values, 512B/CoW/OFD1/.health/Cap48 golden vectors.  | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 3 pure and readable with zero bare magic numbers across all 4 Floor 4B test suites.     | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Defines immutable OMNI_CFS_* constants referencing O.3 header axioms wherever possible.             | || [O.3] DOC_HOW   ||
#define OMNI_CFS_TEST_REV OMNI_U_CONST(5)                                                                            // | || [O.3] REV_5     ||
#define OMNI_CFS_ZERO_U ((unsigned int)0U)                                                                           // | || [O.3] ZERO_U    ||
#define OMNI_CFS_ONE_U ((unsigned int)1U)                                                                            // | || [O.3] ONE_U     ||
#define OMNI_CFS_ERR_COUNT_EXP ((unsigned int)30U)                                                                   // | || [O.3] ERR_30    ||
#define OMNI_CFS_BAD_MAGIC ((uint32_t)0xDEADBEEFUL)                                                                  // | || [O.3] BAD_MAG   ||
#define OMNI_CFS_BAD_SRC_99 ((unsigned int)99U)                                                                      // | || [O.3] SRC_99    ||
#define OMNI_CFS_CANARY_REV ((uint16_t)0x5AA5U)                                                                      // | || [O.3] CAN_REV   ||
#define OMNI_CFS_FD_OK ((uint32_t)242U)                                                                              // | || [O.3] FD_242    ||
#define OMNI_CFS_FD_OOB ((uint32_t)243U)                                                                             // | || [O.3] FD_243    ||
#define OMNI_CFS_MNT_OK ((uint32_t)26U)                                                                              // | || [O.3] MNT_26    ||
#define OMNI_CFS_MNT_OOB ((uint32_t)27U)                                                                             // | || [O.3] MNT_27    ||
#define OMNI_CFS_PERM_HI_BAD ((uint8_t)0x80U)                                                                        // | || [O.3] PRM_HI    ||
#define OMNI_CFS_TRACK_3 ((uint8_t)3U)                                                                               // | || [O.3] TRK_3     ||
#define OMNI_CFS_BYID_BUF_CAP ((size_t)128U)                                                                         // | || [O.3] BID_CAP   ||
#define OMNI_CFS_TOT_SECTORS ((uint64_t)1024ULL)                                                                     // | || [O.3] SEC_1024  ||
#define OMNI_CFS_OFF_ALIGNED ((uint64_t)4096ULL)                                                                     // | || [O.3] OFF_4096  ||
#define OMNI_CFS_OFF_UNALIGNED ((uint64_t)123ULL)                                                                    // | || [O.3] OFF_123   ||
#define OMNI_CFS_LBA_G0 ((uint64_t)16ULL)                                                                            // | || [O.3] LBA_16    ||
#define OMNI_CFS_LBA_G1 ((uint64_t)24ULL)                                                                            // | || [O.3] LBA_24    ||
#define OMNI_CFS_GEN_SKIP ((uint64_t)7ULL)                                                                           // | || [O.3] GEN_7     ||
#define OMNI_CFS_DIGEST_0 ((uint64_t)0x1122334455667788ULL)                                                          // | || [O.3] DIG_0     ||
#define OMNI_CFS_DIGEST_1 ((uint64_t)0x99AABBCCDDEEFF00ULL)                                                          // | || [O.3] DIG_1     ||
#define OMNI_CFS_UUID_LO ((uint64_t)0x0102030405060708ULL)                                                           // | || [O.3] UUID_LO   ||
#define OMNI_CFS_UUID_HI ((uint64_t)0x1112131415161718ULL)                                                           // | || [O.3] UUID_HI   ||
#define OMNI_CFS_HASH32_A ((uint32_t)0xCAFE1234UL)                                                                   // | || [O.3] H32_A     ||
#define OMNI_CFS_HASH32_B ((uint32_t)0xBEEF5678UL)                                                                   // | || [O.3] H32_B     ||
#define OMNI_CFS_HASH32_C ((uint32_t)0xF00D9ABCUL)                                                                   // | || [O.3] H32_C     ||
#define OMNI_CFS_VERSES_BAD ((uint32_t)12345UL)                                                                      // | || [O.3] VRS_BAD   ||
#define OMNI_CFS_CHILDREN_3 ((uint32_t)3UL)                                                                          // | || [O.3] CHD_3     ||
#define OMNI_CFS_RECORDS_12 ((uint32_t)12UL)                                                                         // | || [O.3] REC_12    ||
#define OMNI_CFS_ORD_CNT_3 ((size_t)3U)                                                                              // | || [O.3] ORD_3     ||
#define OMNI_CFS_ORD_CNT_2 ((size_t)2U)                                                                              // | || [O.3] ORD_2     ||
#define OMNI_CFS_DEP_BIT_0 ((uint32_t)0x01UL)                                                                        // | || [O.3] DEP_0     ||
#define OMNI_CFS_DEP_BIT_1 ((uint32_t)0x02UL)                                                                        // | || [O.3] DEP_1     ||
#define OMNI_CFS_DEP_BIT_01 ((uint32_t)0x03UL)                                                                       // | || [O.3] DEP_01    ||
#define OMNI_CFS_NODE_2 ((uint8_t)2U)                                                                                // | || [O.3] ND_2      ||
#define OMNI_CFS_RANK_2 ((uint16_t)2U)                                                                               // | || [O.3] RK_2      ||
#define OMNI_CFS_HLT_B4 ((uint8_t)0x4DU)                                                                             // | || [O.3] HLT_B4    ||
#define OMNI_CFS_HLT_B5 ((uint8_t)0xDAU)                                                                             // | || [O.3] HLT_B5    ||
#define OMNI_CFS_HLT_B6 ((uint8_t)0x39U)                                                                             // | || [O.3] HLT_B6    ||
#define OMNI_CFS_HLT_B7 ((uint8_t)0x69U)                                                                             // | || [O.3] HLT_B7    ||
#define OMNI_CFS_IDX_4 ((size_t)4U)                                                                                  // | || [O.3] IDX_4     ||
#define OMNI_CFS_IDX_5 ((size_t)5U)                                                                                  // | || [O.3] IDX_5     ||
#define OMNI_CFS_IDX_6 ((size_t)6U)                                                                                  // | || [O.3] IDX_6     ||
#define OMNI_CFS_IDX_7 ((size_t)7U)                                                                                  // | || [O.3] IDX_7     ||
#define OMNI_CFS_CAP_R_PROMO ((uint64_t)0x0000000000000009ULL)                                                       // | || [O.3] CAP_RP    ||
#define OMNI_CFS_CAP_RW_PROMO ((uint64_t)0x000000000000000BULL)                                                      // | || [O.3] CAP_RWP   ||
#define OMNI_CFS_CAP_HI_POISON ((uint64_t)0x0001000000000001ULL)                                                     // | || [O.3] CAP_HI    ||
#define OMNI_CFS_COW_SLAB_LBA ((uint64_t)512ULL)                                                                     // | || [O.3] COW_512   ||
#define OMNI_CFS_PERM_RW ((uint8_t)0x03U)                                                                            // | || [O.3] PRM_RW    ||
#define OMNI_CFS_EXT_LOOP_CNT ((size_t)16U)                                                                          // | || [O.3] EX_LP16   ||
#define OMNI_CFS_LBA_8 ((uint64_t)8ULL)                                                                              // | || [O.3] LBA_8     ||
#define OMNI_CFS_BYTES_513 ((uint64_t)513ULL)                                                                        // | || [O.3] BY_513    ||
#define OMNI_CFS_SEC_2 ((uint64_t)2ULL)                                                                              // | || [O.3] SEC_2     ||
#define OMNI_CFS_BAD_ERR_OOB ((uint16_t)0x0400U)                                                                     // | || [O.3] ERR_OOB   ||
#define OMNI_CFS_BAD_ROLE_LEN 4                                                                                      // | || [O.3] BROL_4    ||
/** @brief Helper to construct omni_slice_t from string literal without Block 3 magic lengths. */                    // | || [O.3] DOC_SL    ||
#define OMNI_CFS_SLICE(lit) omni_slice_from_cstr((lit))                                                              // | || [O.3] SL_LIT    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Standalone Driver Quad-State T4 Verdict Ontology | Z=0 ONTOLOGY ]--------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Declares omnicode_c_fs_verdict (+1/0/-1/-2) mirrored to Track 0 T4 execution rails.                 | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Feeds Block 4 A.3 c_fs_triad_gate() cleanly without magic integer status codes.                     | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Defines 4 exact T4 states matching -SI PROCEED/AWAIT/ROLLBACK/HALT.                                 | || [O.4] DOC_HOW   ||
/** @brief Quad-state T4 verdict enum for the standalone Floor 4B C/C++ verification driver. */                      // | || [O.4] DOC_VRD   ||
enum omnicode_c_fs_verdict {                                                                                         // | || [O.4] ENM_VRD   ||
  OMNI_CFS_PROCEED = 1,   /**< +1:PROCEED: all 7 staged passes & 4 Floor 4B suites clear. */                         // | || [+1] PROCEED    ||
  OMNI_CFS_AWAIT = 0,     /**< 0:AWAIT: calm hold on partial stage or fallback inquiry. */                           // | || [0] AWAIT       ||
  OMNI_CFS_ROLLBACK = -1, /**< -1:ROLLBACK: golden vector, ext, sector, OFD1 or zone mismatch. */                    // | || [-1] ROLLBACK   ||
  OMNI_CFS_HALT = -2      /**< NULL:HALT (-2): seal, pin, W^X, cycle or ROM lock err. */                             // | || [NULL] HALT     ||
};                                                                                                                   // | || [O.4] END_VRD   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & Projection (Data == Code == Docs) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Steps through Floor 4B leaf by leaf, then proves 13 safe file types, 512-byte sectors, : || [O.5] HUMAN     ||
// ||   :   copy-on-write rollbacks, tamper-proof OFD1 rooms, Track 3 `.health` bytes & `+1:tov` write locks hold.      : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: External SOUND witness verifying 7 staged passes (0x00..0x0F), all 16   : || [O.5] ENGINE    ||
// ||   :   masks (5 coherent), Leaves 0..3 + Hub Cards, 128B VFS5 table, 30 codes, UBSan-clean (source)99 & canaries.  : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_probe | wx_safe=false | zero_deps=false | zero_heap=true | freestanding=false         : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=false | asm_safe=false | width_ceiling=143 | record_bytes=144       : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Seven staged Floor 4B passes settled; yielding cleanly into Block 3 verification suites B.1..B.4.             : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Four Floor 4B Verification Suites         | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Hub & 128B VFS5 | [B.2] Types/W^X/Proj | [B.3] Sector/OFD | [B.4] Zone | [B.5] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Four-Suite Probe Map (class=c_probe | B.0 -> B.1..B.4 -> B.5) | Z=0 MAP ]-------------+ || [B.0] ORG CHART ||
// || | - [class]  c_probe : Hosted C99..C++23 standalone Floor 4B driver (0 heap, 0 float, 0 bedrock.h imports).       | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Staged DAG & Hub : 7-pass 0x00..0x0F, 5/16 sweep, Cards, 128B VFS5, 30 codes & (src)99.      | || [B.0] ITEM_1    ||
// || | - [B.2] [Square]   Leaf 0 Types     : All 13 sovereign exts + unknown, W^X 0x06, 243/27 bounds & dual-proj.     | || [B.0] ITEM_2    ||
// || | - [B.3] <Triangle> Leaves 1..2      : 512B align, 64B VFS5 CRC, 32B CoW, 64B OFD1, .omni-order & 8 xattrs.      | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Leaf 3 Zone      : 8B Track 3 .health bytes, @-8 Cap48, +1 ROM, Academy CoW & 0->+1 promote. | || [B.0] ITEM_4    ||
// || | - [B.5] {Circle}   Dual WHY & Gate  : Plain human + systems summary + @body_contract yielding to Block 4.       | || [B.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Staged 7-Pass DAG, 16-Mask Sweep, Hub/Leaf Cards, 128B VFS5 & 30 Codes | Z=0 HUB_SUITE ]------+ || [B.1] HUB_SUITE ||
// || | DOC: WHAT - Verifies 7 staged passes (0x00..0x0F), 5/16 coherent masks, Cards, 128B VFS5, 30 codes & canaries.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Confirms re-entrant staging latches SEALED 0->1, rejects (src)99 UBSan-clean & preserves canaries.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Checks O.1 enums, sweeps 0..15, runs Hub + Leaves 0..3 execute/cards & verifies 0x0381..0x039E.     | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Staged Re-Entry, 16-Mask Sweep, Hub/Leaf Cards, 128B VFS5, 30 Codes & Canary Non-Mutation ]-------- | || [B.1.1] HUB_FN  ||
/** @brief Suite 1: verify 7 staged passes, 5/16 sweep, Cards, 128B VFS5, 30 codes & canaries. */                    // | || [B.1.1] DOC_S1  ||
OMNI_NODISCARD static inline bool c_fs_test_staged_and_hub_(void) OMNI_NOEXCEPT {                                    // | || [B.1.1] FN_S1   ||
  const omnicode_fs_cfg_t nom_cfg = omni_fs_fallback_cfg();                                                          // | || [B.1.1] NOM_CF  ||
  omnicode_fs_cfg_t void_cfg = omni_fs_fallback_cfg();                                                               // | || [B.1.1] VD_CF   ||
  omnicode_fs_cfg_t out_cfg;                                                                                         // | || [B.1.1] OUT_CF  ||
  omnicode_fs_hub_source_t out_src = OMNI_FS_SRC_FALLBACK;                                                           // | || [B.1.1] OUT_SR  ||
  omnicode_fs_flight_card_t card;                                                                                    // | || [B.1.1] CARD    ||
  omnicode_fs_spec_table_t tbl;                                                                                      // | || [B.1.1] TBL     ||
  unsigned int m = OMNI_CFS_ZERO_U;                                                                                  // | || [B.1.1] M_IDX   ||
  unsigned int coh = OMNI_CFS_ZERO_U;                                                                                // | || [B.1.1] COH_C   ||
  unsigned int err_span = OMNI_CFS_ZERO_U;                                                                           // | || [B.1.1] ESPAN   ||
  bool stg_ok = false;                                                                                               // | || [B.1.1] STG_OK  ||
  bool hub_ok = false;                                                                                               // | || [B.1.1] HUB_OK  ||
  bool tbl_ok = false;                                                                                               // | || [B.1.1] TBL_OK  ||
  omni_memzero_fixed(&out_cfg, sizeof(out_cfg));                                                                     // | || [B.1.1] Z_OCF   ||
  omni_memzero_fixed(&card, sizeof(card));                                                                           // | || [B.1.1] Z_CRD   ||
  omni_memzero_fixed(&tbl, sizeof(tbl));                                                                             // | || [B.1.1] Z_TBL   ||
  void_cfg.interface_rev = (uint16_t)OMNI_FS_VOID_REV;                                                               // | || [B.1.1] SET_VD  ||
  for (m = OMNI_CFS_ZERO_U; m < (unsigned int)OMNI_FS_MASK_SPACE; ++m) {                                             // | || [B.1.1] SWP_LP  ||
    if (omni_fs_mask_is_coherent(m)) { ++coh; }                                                                      // | || [B.1.1] SWP_UP  ||
  }                                                                                                                  // | || [B.1.1] SWP_EN  ||
  stg_ok = (coh == (unsigned int)OMNI_FS_COHERENT_STATES)                                                            // | || [B.1.1] COH_OK  ||
      && ((unsigned)OMNI_CFS_S0_MASK == OMNI_FS_MASK_NONE)                                                           // | || [B.1.1] S0_M    ||
      && ((unsigned)OMNI_CFS_S0_TIP == OMNI_FS_MASK_NONE)                                                            // | || [B.1.1] S0_T    ||
      && ((unsigned)OMNI_CFS_S0_SEALED == OMNI_CFS_ZERO_U)                                                           // | || [B.1.1] S0_S    ||
      && ((unsigned)OMNI_CFS_S1_MASK == OMNI_FS_MASK_TYPES)                                                          // | || [B.1.1] S1_M    ||
      && ((unsigned)OMNI_CFS_S1_TIP == OMNI_FS_BIT_TYPES)                                                            // | || [B.1.1] S1_T    ||
      && ((unsigned)OMNI_CFS_S1_SEALED == OMNI_CFS_ZERO_U)                                                           // | || [B.1.1] S1_S    ||
      && ((unsigned)OMNI_CFS_S2_MASK == OMNI_FS_MASK_SECTOR)                                                         // | || [B.1.1] S2_M    ||
      && ((unsigned)OMNI_CFS_S2_TIP == OMNI_FS_BIT_SECTOR)                                                           // | || [B.1.1] S2_T    ||
      && ((unsigned)OMNI_CFS_S2_SEALED == OMNI_CFS_ZERO_U)                                                           // | || [B.1.1] S2_S    ||
      && ((unsigned)OMNI_CFS_S3_MASK == OMNI_FS_MASK_OFD)                                                            // | || [B.1.1] S3_M    ||
      && ((unsigned)OMNI_CFS_S3_TIP == OMNI_FS_BIT_OFD)                                                              // | || [B.1.1] S3_T    ||
      && ((unsigned)OMNI_CFS_S3_SEALED == OMNI_CFS_ZERO_U)                                                           // | || [B.1.1] S3_S    ||
      && ((unsigned)OMNI_CFS_S4_MASK == OMNI_FS_MASK_ALL)                                                            // | || [B.1.1] S4_M    ||
      && ((unsigned)OMNI_CFS_S4_TIP == OMNI_FS_BIT_ZONE)                                                             // | || [B.1.1] S4_T    ||
      && ((unsigned)OMNI_CFS_S4_SEALED == OMNI_CFS_ONE_U)                                                            // | || [B.1.1] S4_S    ||
      && ((unsigned)OMNI_CFS_S5_MASK == OMNI_FS_MASK_ALL)                                                            // | || [B.1.1] S5_M    ||
      && ((unsigned)OMNI_CFS_S5_TIP == OMNI_FS_BIT_ZONE)                                                             // | || [B.1.1] S5_T    ||
      && ((unsigned)OMNI_CFS_S5_SEALED == OMNI_CFS_ONE_U)                                                            // | || [B.1.1] S5_S    ||
      && ((unsigned)OMNI_CFS_S6_MASK == OMNI_FS_MASK_ALL)                                                            // | || [B.1.1] S6_M    ||
      && ((unsigned)OMNI_CFS_S6_TIP == OMNI_FS_BIT_ZONE)                                                             // | || [B.1.1] S6_T    ||
      && ((unsigned)OMNI_CFS_S6_SEALED == OMNI_CFS_ONE_U)                                                            // | || [B.1.1] S6_S    ||
      && omni_fs_all_stages_ready() && omni_fs_self_audit()                                                          // | || [B.1.1] ALL_ST  ||
      && (omni_fs_active_leaf_count() == (uint8_t)OMNI_FS_LEAF_COUNT);                                               // | || [B.1.1] CNT_4   ||
  err_span = (unsigned int)(OMNI_FS_HUB_ERR_PARTIAL_AWAIT - OMNI_FS_TYPES_ERR_VOID_REV)                              // | || [B.1.1] ER_SP1  ||
      + OMNI_CFS_ONE_U;                                                                                              // | || [B.1.1] ER_SP2  ||
  hub_ok = (err_span == OMNI_CFS_ERR_COUNT_EXP)                                                                      // | || [B.1.1] ER_30   ||
      && (omni_fs_execute(&nom_cfg, &out_cfg, &out_src, &card) >= OMNI_FS_HUB_AWAIT)                                 // | || [B.1.1] HX_NOM  ||
      && (card.commit_ok == (uint8_t)OMNI_CFS_ONE_U)                                                                 // | || [B.1.1] HX_CMT  ||
      && (card.baton_mask == (uint8_t)OMNI_FS_MASK_ALL)                                                              // | || [B.1.1] HX_BTN  ||
      && (omni_fs_execute((const omnicode_fs_cfg_t *)OMNI_NULL, &out_cfg, &out_src, &card)                           // | || [B.1.1] HX_AW1  ||
          == OMNI_FS_HUB_AWAIT)                                                                                      // | || [B.1.1] HX_AW2  ||
      && (omni_fs_execute(&nom_cfg, (omnicode_fs_cfg_t *)OMNI_NULL, &out_src, &card)                                 // | || [B.1.1] HX_RB1  ||
          == OMNI_FS_HUB_ROLLBACK);                                                                                  // | || [B.1.1] HX_RB2  ||
  out_cfg.interface_rev = OMNI_CFS_CANARY_REV;                                                                       // | || [B.1.1] CAN_ST  ||
  hub_ok = hub_ok && (omni_fs_execute(&void_cfg, &out_cfg, &out_src, &card) == OMNI_FS_HUB_HALT)                     // | || [B.1.1] HX_HL   ||
      && (card.commit_ok == 0U) && (card.baton_mask == 0U)                                                           // | || [B.1.1] HX_H0   ||
      && (out_cfg.interface_rev == OMNI_CFS_CANARY_REV)                                                              // | || [B.1.1] CAN_OK  ||
      && (omni_fs_execute_from(&nom_cfg, (omnicode_fs_hub_source_t)OMNI_CFS_BAD_SRC_99,                              // | || [B.1.1] UB_99A  ||
                               &out_cfg, &out_src, &card) == OMNI_FS_HUB_ROLLBACK)                                   // | || [B.1.1] UB_99B  ||
      && (out_cfg.interface_rev == OMNI_CFS_CANARY_REV);                                                             // | || [B.1.1] CAN_99  ||
  tbl_ok = (omni_fs_table_fallback(&tbl) == OMNI_FS_HUB_PROCEED)                                                     // | || [B.1.1] TB_FB   ||
      && (omni_fs_table_validate(&tbl) == OMNI_FS_HUB_PROCEED)                                                       // | || [B.1.1] TB_VL   ||
      && (tbl.table_magic == (uint32_t)OMNI_FS_SPEC_TABLE_MAGIC)                                                     // | || [B.1.1] TB_MG   ||
      && (tbl.sovereign_ext_count == (uint8_t)OMNI_FS_SOVEREIGN_EXT_COUNT)                                           // | || [B.1.1] TB_E13  ||
      && (tbl.canon_verses == (uint32_t)OMNI_FS_OFD_CANON_VERSES_ABS)                                                // | || [B.1.1] TB_VRS  ||
      && (tbl.health_golden_epoch == (uint32_t)OMNI_FS_HEALTH_GOLDEN_EPOCH)                                          // | || [B.1.1] TB_EP   ||
      && (omni_fs_table_eval_from(&tbl, OMNI_FS_SRC_DATA, &nom_cfg, OMNI_FS_SRC_DATA, &out_cfg,                      // | || [B.1.1] TB_EV1  ||
                                  &out_src) == OMNI_FS_HUB_PROCEED)                                                  // | || [B.1.1] TB_EV2  ||
      && (out_src == OMNI_FS_SRC_DATA);                                                                              // | || [B.1.1] TB_EV3  ||
  tbl.table_magic = OMNI_CFS_BAD_MAGIC;                                                                              // | || [B.1.1] TB_TMP  ||
  tbl_ok = tbl_ok && (omni_fs_table_validate(&tbl) == OMNI_FS_HUB_ROLLBACK);                                         // | || [B.1.1] TB_RBK  ||
  tbl.interface_rev = (uint16_t)OMNI_FS_VOID_REV;                                                                    // | || [B.1.1] TB_VD   ||
  tbl_ok = tbl_ok && (omni_fs_table_validate(&tbl) == OMNI_FS_HUB_HALT);                                             // | || [B.1.1] TB_HLT  ||
  {                                                                                                                  // | || [B.1.1] L0_BEG  ||
    const omnicode_fs_types_cfg_t c_nom = omni_fs_types_fallback_cfg();                                              // | || [B.1.1] L0_NCF  ||
    omnicode_fs_types_cfg_t c_bad = omni_fs_types_fallback_cfg();                                                    // | || [B.1.1] L0_BCF  ||
    omnicode_fs_types_cfg_t c_out;                                                                                   // | || [B.1.1] L0_OCF  ||
    omnicode_fs_types_source_t c_src = OMNI_FS_TYPES_SRC_FALLBACK;                                                   // | || [B.1.1] L0_SRC  ||
    omnicode_fs_types_flight_card_t c_fc;                                                                            // | || [B.1.1] L0_FC   ||
    c_bad.interface_rev = OMNI_FS_TYPES_VOID_REV0;                                                                   // | || [B.1.1] L0_BV   ||
    hub_ok = hub_ok && omni_fs_types_is_ready()                                                                      // | || [B.1.1] L0_RDY  ||
        && (omni_fs_types_execute(&c_nom, &c_out, &c_src, &c_fc) >= OMNI_FS_TYPES_AWAIT)                             // | || [B.1.1] L0_EX   ||
        && (c_fc.commit_ok == (uint8_t)OMNI_CFS_ONE_U)                                                               // | || [B.1.1] L0_CM   ||
        && (omni_fs_types_execute(&c_bad, &c_out, &c_src, &c_fc) == OMNI_FS_TYPES_HALT)                              // | || [B.1.1] L0_HL   ||
        && (c_fc.last_err == (uint16_t)OMNI_FS_TYPES_ERR_VOID_REV);                                                  // | || [B.1.1] L0_HLE  ||
  }                                                                                                                  // | || [B.1.1] L0_END  ||
  {                                                                                                                  // | || [B.1.1] L1_BEG  ||
    const omnicode_fs_sector_cfg_t s_nom = omni_fs_sector_fallback_cfg();                                            // | || [B.1.1] L1_NCF  ||
    omnicode_fs_sector_cfg_t s_bad = omni_fs_sector_fallback_cfg();                                                  // | || [B.1.1] L1_BCF  ||
    omnicode_fs_sector_cfg_t s_out;                                                                                  // | || [B.1.1] L1_OCF  ||
    omnicode_fs_sector_source_t s_src = OMNI_FS_SECTOR_SRC_FALLBACK;                                                 // | || [B.1.1] L1_SRC  ||
    omnicode_fs_sector_flight_card_t s_fc;                                                                           // | || [B.1.1] L1_FC   ||
    s_bad.interface_rev = OMNI_FS_SECTOR_VOID_REV0;                                                                  // | || [B.1.1] L1_BV   ||
    hub_ok = hub_ok && omni_fs_sector_is_ready()                                                                     // | || [B.1.1] L1_RDY  ||
        && (omni_fs_sector_execute(&s_nom, &s_out, &s_src, &s_fc) >= OMNI_FS_SECTOR_AWAIT)                           // | || [B.1.1] L1_EX   ||
        && (s_fc.commit_ok == (uint8_t)OMNI_CFS_ONE_U)                                                               // | || [B.1.1] L1_CM   ||
        && (omni_fs_sector_execute(&s_bad, &s_out, &s_src, &s_fc) == OMNI_FS_SECTOR_HALT)                            // | || [B.1.1] L1_HL   ||
        && (s_fc.last_err == (uint16_t)OMNI_FS_SECTOR_ERR_VOID_REV);                                                 // | || [B.1.1] L1_HLE  ||
  }                                                                                                                  // | || [B.1.1] L1_END  ||
  {                                                                                                                  // | || [B.1.1] L2_BEG  ||
    const omnicode_fs_ofd_cfg_t o_nom = omni_fs_ofd_fallback_cfg();                                                  // | || [B.1.1] L2_NCF  ||
    omnicode_fs_ofd_cfg_t o_bad = omni_fs_ofd_fallback_cfg();                                                        // | || [B.1.1] L2_BCF  ||
    omnicode_fs_ofd_cfg_t o_out;                                                                                     // | || [B.1.1] L2_OCF  ||
    omnicode_fs_ofd_source_t o_src = OMNI_FS_OFD_SRC_FALLBACK;                                                       // | || [B.1.1] L2_SRC  ||
    omnicode_fs_ofd_flight_card_t o_fc;                                                                              // | || [B.1.1] L2_FC   ||
    o_bad.interface_rev = OMNI_FS_OFD_VOID_REV0;                                                                     // | || [B.1.1] L2_BV   ||
    hub_ok = hub_ok && omni_fs_ofd_is_ready()                                                                        // | || [B.1.1] L2_RDY  ||
        && (omni_fs_ofd_execute(&o_nom, &o_out, &o_src, &o_fc) >= OMNI_FS_OFD_AWAIT)                                 // | || [B.1.1] L2_EX   ||
        && (o_fc.commit_ok == (uint8_t)OMNI_CFS_ONE_U)                                                               // | || [B.1.1] L2_CM   ||
        && (omni_fs_ofd_execute(&o_bad, &o_out, &o_src, &o_fc) == OMNI_FS_OFD_HALT)                                  // | || [B.1.1] L2_HL   ||
        && (o_fc.last_err == (uint16_t)OMNI_FS_OFD_ERR_VOID_REV);                                                    // | || [B.1.1] L2_HLE  ||
  }                                                                                                                  // | || [B.1.1] L2_END  ||
  {                                                                                                                  // | || [B.1.1] L3_BEG  ||
    const omnicode_fs_zone_cfg_t z_nom = omni_fs_zone_fallback_cfg();                                                // | || [B.1.1] L3_NCF  ||
    omnicode_fs_zone_cfg_t z_bad = omni_fs_zone_fallback_cfg();                                                      // | || [B.1.1] L3_BCF  ||
    omnicode_fs_zone_cfg_t z_out;                                                                                    // | || [B.1.1] L3_OCF  ||
    omnicode_fs_zone_source_t z_src = OMNI_FS_ZONE_SRC_FALLBACK;                                                     // | || [B.1.1] L3_SRC  ||
    omnicode_fs_zone_flight_card_t z_fc;                                                                             // | || [B.1.1] L3_FC   ||
    z_bad.interface_rev = OMNI_FS_ZONE_VOID_REV0;                                                                    // | || [B.1.1] L3_BV   ||
    hub_ok = hub_ok && omni_fs_zone_is_ready()                                                                       // | || [B.1.1] L3_RDY  ||
        && (omni_fs_zone_execute(&z_nom, &z_out, &z_src, &z_fc) >= OMNI_FS_ZONE_AWAIT)                               // | || [B.1.1] L3_EX   ||
        && (z_fc.commit_ok == (uint8_t)OMNI_CFS_ONE_U)                                                               // | || [B.1.1] L3_CM   ||
        && (omni_fs_zone_execute(&z_bad, &z_out, &z_src, &z_fc) == OMNI_FS_ZONE_HALT)                                // | || [B.1.1] L3_HL   ||
        && (z_fc.last_err == (uint16_t)OMNI_FS_ZONE_ERR_VOID_REV);                                                   // | || [B.1.1] L3_HLE  ||
  }                                                                                                                  // | || [B.1.1] L3_END  ||
  return stg_ok && hub_ok && tbl_ok;                                                                               // ==| || [B.1.1] S1_RET  ||
}                                                                                                                    // | || [B.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: [Square] Leaf 0 Types: All 13 Sovereign Exts, W^X 0x06, 243/27 & Dual-Projection | Z=0 TYPES ]---------+ || [B.2] TYPES     ||
// || | DOC: WHAT - Verifies all 13 sovereign extensions + unknown, W^X 0x06, 243 FD / 27 mount bounds & dual-path.     | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures W+X never passes, unknown suffixes roll back & semantic Track paths match by-id 1:1.        | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Exercises every suffix, omni_fs_wx_perm_check, fd_mount_in_bounds & dual_project round-trip.        | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: 13 Sovereign Extensions, W^X Firewall, 243/27 Bounds & Semantic <-> By-ID Round-Trip ]------------- | || [B.2.1] TYP_FN  ||
/** @brief Suite 2: verify Leaf 0 13 sovereign exts, W^X, 243/27 bounds & dual-projection. */                        // | || [B.2.1] DOC_S2  ||
OMNI_NODISCARD static inline bool c_fs_test_leaf0_types_(void) OMNI_NOEXCEPT {                                       // | || [B.2.1] FN_S2   ||
  static const char *const k_names[OMNI_CFS_EXT_LOOP_CNT] = {                                                        // | || [B.2.1] NM_TBL  ||
      "a.omni", "a.tape", "a.tablet", "a.toml", "a.frame", "a.slate", "a.ofd", "a.health",                           // | || [B.2.1] NM_0_7  ||
      "a.omni-order", "a.adoc", "a.c", "a.h", "a.rs", "a.go", "a.elf", "a.bin"};                                     // | || [B.2.1] NM_8_15 ||
  static const uint8_t k_exp_ext[OMNI_CFS_EXT_LOOP_CNT] = {                                                          // | || [B.2.1] EX_TBL  ||
      (uint8_t)OMNI_FS_EXT_OMNI, (uint8_t)OMNI_FS_EXT_TAPE, (uint8_t)OMNI_FS_EXT_TABLET,                             // | || [B.2.1] EX_0_2  ||
      (uint8_t)OMNI_FS_EXT_TOML, (uint8_t)OMNI_FS_EXT_FRAME, (uint8_t)OMNI_FS_EXT_SLATE,                             // | || [B.2.1] EX_3_5  ||
      (uint8_t)OMNI_FS_EXT_OFD, (uint8_t)OMNI_FS_EXT_HEALTH, (uint8_t)OMNI_FS_EXT_OMNI_ORDER,                        // | || [B.2.1] EX_6_8  ||
      (uint8_t)OMNI_FS_EXT_ADOC, (uint8_t)OMNI_FS_EXT_C_H, (uint8_t)OMNI_FS_EXT_C_H,                                 // | || [B.2.1] EX_9_11 ||
      (uint8_t)OMNI_FS_EXT_RS_GO, (uint8_t)OMNI_FS_EXT_RS_GO,                                                        // | || [B.2.1] EX_1213 ||
      (uint8_t)OMNI_FS_EXT_ELF_BIN, (uint8_t)OMNI_FS_EXT_ELF_BIN};                                                   // | || [B.2.1] EX_1415 ||
  const omni_slice_t sem_p = OMNI_CFS_SLICE("<TRACK 3> : {Vault & Scripture}/rom/kjv.tablet");                       // | || [B.2.1] SEM_P   ||
  const omni_slice_t exp_bid = OMNI_CFS_SLICE("/vaultfs/by-id/track3/rom/kjv.tablet");                               // | || [B.2.1] EXP_P   ||
  const omni_slice_t unk_p = OMNI_CFS_SLICE("alien.xyz");                                                            // | || [B.2.1] UNK_P   ||
  const omnicode_fs_types_cfg_t tcfg = omni_fs_types_fallback_cfg();                                                 // | || [B.2.1] TCFG    ||
  omnicode_fs_ext_id_t eid = OMNI_FS_EXT_UNKNOWN;                                                                    // | || [B.2.1] EID     ||
  omnicode_fs_wx_class_t wx = OMNI_FS_WX_DENY;                                                                       // | || [B.2.1] WX_C    ||
  omnicode_fs_dual_path_t p_sem;                                                                                     // | || [B.2.1] P_SEM   ||
  omnicode_fs_dual_path_t p_bid;                                                                                     // | || [B.2.1] P_BID   ||
  char buf[OMNI_CFS_BYID_BUF_CAP];                                                                                   // | || [B.2.1] BID_BF  ||
  size_t out_len = 0U;                                                                                               // | || [B.2.1] O_LEN   ||
  size_t i = 0U;                                                                                                     // | || [B.2.1] IDX_I   ||
  uint8_t prm = 0U;                                                                                                  // | || [B.2.1] PRM     ||
  uint16_t err = 0U;                                                                                                 // | || [B.2.1] ERR     ||
  bool ok = true;                                                                                                    // | || [B.2.1] OK_V    ||
  omni_memzero_fixed(&p_sem, sizeof(p_sem));                                                                         // | || [B.2.1] Z_SEM   ||
  omni_memzero_fixed(&p_bid, sizeof(p_bid));                                                                         // | || [B.2.1] Z_BID   ||
  omni_memzero_fixed(buf, sizeof(buf));                                                                              // | || [B.2.1] Z_BUF   ||
  for (i = 0U; i < OMNI_CFS_EXT_LOOP_CNT; ++i) {                                                                     // | || [B.2.1] EX_LP   ||
    const omni_slice_t sl = omni_slice_from_cstr(k_names[i]);                                                        // | || [B.2.1] MK_SL   ||
    ok = ok && (omni_fs_ext_classify(sl, &eid, &wx, &prm, &err) == OMNI_FS_TYPES_PROCEED)                            // | || [B.2.1] EX_OK   ||
        && ((uint8_t)eid == k_exp_ext[i]) && (wx != OMNI_FS_WX_DENY)                                                 // | || [B.2.1] EX_ID   ||
        && (omni_fs_wx_perm_check(prm, &err) == OMNI_FS_TYPES_PROCEED) && (err == 0U);                               // | || [B.2.1] EX_WX   ||
  }                                                                                                                  // | || [B.2.1] END_LP  ||
  ok = ok && (omni_fs_ext_classify(unk_p, &eid, &wx, &prm, &err) == OMNI_FS_TYPES_ROLLBACK)                          // | || [B.2.1] UNK_RK  ||
      && (err == (uint16_t)OMNI_FS_TYPES_ERR_EXT_OR_FD)                                                              // | || [B.2.1] UNK_ER  ||
      && (omni_fs_wx_perm_check((uint8_t)OMNI_FS_PERM_WX_MASK, &err) == OMNI_FS_TYPES_HALT)                          // | || [B.2.1] WX_HL   ||
      && (err == (uint16_t)OMNI_FS_TYPES_ERR_WX_OR_LOCK)                                                             // | || [B.2.1] WX_ER   ||
      && (omni_fs_wx_perm_check(OMNI_CFS_PERM_HI_BAD, &err) == OMNI_FS_TYPES_ROLLBACK)                               // | || [B.2.1] HI_RK   ||
      && (err == (uint16_t)OMNI_FS_TYPES_ERR_EXT_OR_FD)                                                              // | || [B.2.1] HI_ER   ||
      && (omni_fs_fd_mount_in_bounds(OMNI_CFS_FD_OK, OMNI_CFS_MNT_OK, &tcfg, &err)                                   // | || [B.2.1] FM_OK1  ||
          == OMNI_FS_TYPES_PROCEED)                                                                                  // | || [B.2.1] FM_OK2  ||
      && (omni_fs_fd_mount_in_bounds(OMNI_CFS_FD_OOB, 0U, &tcfg, &err) == OMNI_FS_TYPES_ROLLBACK)                    // | || [B.2.1] FM_FD   ||
      && (err == (uint16_t)OMNI_FS_TYPES_ERR_EXT_OR_FD)                                                              // | || [B.2.1] FM_FDE  ||
      && (omni_fs_fd_mount_in_bounds(0U, OMNI_CFS_MNT_OOB, &tcfg, &err) == OMNI_FS_TYPES_ROLLBACK)                   // | || [B.2.1] FM_MT   ||
      && (err == (uint16_t)OMNI_FS_TYPES_ERR_EXT_OR_FD);                                                             // | || [B.2.1] FM_MTE  ||
  ok = ok && (omni_fs_dual_project_parse(sem_p, &p_sem, &err) == OMNI_FS_TYPES_PROCEED)                              // | || [B.2.1] DP_SEM  ||
      && (p_sem.track_num == OMNI_CFS_TRACK_3) && (p_sem.is_by_id == 0U)                                             // | || [B.2.1] DP_S3   ||
      && (p_sem.ext_id == (uint8_t)OMNI_FS_EXT_TABLET)                                                               // | || [B.2.1] DP_SEX  ||
      && (omni_fs_dual_project_to_by_id(sem_p, &p_sem, buf, sizeof(buf), &out_len, &err)                             // | || [B.2.1] DP_PB1  ||
          == OMNI_FS_TYPES_PROCEED)                                                                                  // | || [B.2.1] DP_PB2  ||
      && (out_len == exp_bid.len)                                                                                    // | || [B.2.1] DP_PLN  ||
      && omni_ct_bytes_eq((const uint8_t *)buf, (const uint8_t *)exp_bid.ptr, out_len)                               // | || [B.2.1] DP_PEQ  ||
      && (omni_fs_dual_project_parse(omni_slice_from_cstr(buf), &p_bid, &err)                                        // | || [B.2.1] DP_RT1  ||
          == OMNI_FS_TYPES_PROCEED)                                                                                  // | || [B.2.1] DP_RT2  ||
      && (p_bid.track_num == p_sem.track_num) && (p_bid.is_by_id == 1U)                                              // | || [B.2.1] DP_RT3  ||
      && (p_bid.ext_id == p_sem.ext_id) && (p_bid.segment_count == p_sem.segment_count);                             // | || [B.2.1] DP_RT4  ||
  {                                                                                                                  // | || [B.2.1] DP_EXT  ||
    const omni_slice_t vfs_p = OMNI_CFS_SLICE(                                                                       // | || [B.2.1] VFS_P1  ||
        "vaultfs://<TRACK 3> : {Vault & Scripture}/rom/kjv.tablet");                                                 // | || [B.2.1] VFS_P2  ||
    const omni_slice_t rom_p = OMNI_CFS_SLICE("rom://<TRACK 3> : {Vault & Scripture}/rom/cfg.toml");                 // | || [B.2.1] ROM_P   ||
    const omni_slice_t fn_p = OMNI_CFS_SLICE("faithnet://<TRACK 4> : {FaithNet}/peer.toml");                         // | || [B.2.1] FN_P    ||
    const char bad_role[OMNI_CFS_BAD_ROLE_LEN] = {'B', 'a', '\0', 'd'};                                              // | || [B.2.1] B_ROL   ||
    const omni_slice_t psn_r = omni_slice_from_parts(bad_role, sizeof(bad_role));                                    // | || [B.2.1] PSN_R   ||
    omnicode_fs_dual_path_t p_uri;                                                                                   // | || [B.2.1] P_URI   ||
    char sbuf[OMNI_CFS_BYID_BUF_CAP];                                                                                // | || [B.2.1] S_BUF   ||
    size_t slen = 0U;                                                                                                // | || [B.2.1] S_LEN   ||
    omni_memzero_fixed(&p_uri, sizeof(p_uri));                                                                       // | || [B.2.1] Z_PUI   ||
    omni_memzero_fixed(sbuf, sizeof(sbuf));                                                                          // | || [B.2.1] Z_SBF   ||
    ok = ok && (omni_fs_dual_project_to_semantic(                                                                    // | || [B.2.1] SM_1A   ||
                    omni_slice_from_cstr(buf), &p_bid, OMNI_CFS_SLICE("Vault & Scripture"),                          // | || [B.2.1] SM_1B   ||
                    sbuf, sizeof(sbuf), &slen, &err) == OMNI_FS_TYPES_PROCEED)                                       // | || [B.2.1] SM_1C   ||
        && (slen == sem_p.len)                                                                                       // | || [B.2.1] SM_1D   ||
        && omni_ct_bytes_eq((const uint8_t *)sbuf, (const uint8_t *)sem_p.ptr, slen)                                 // | || [B.2.1] SM_1E   ||
        && (omni_fs_dual_project_to_semantic(                                                                        // | || [B.2.1] SM_2A   ||
                omni_slice_from_cstr(buf), &p_bid, psn_r, sbuf, sizeof(sbuf), &slen, &err)                           // | || [B.2.1] SM_2B   ||
            == OMNI_FS_TYPES_HALT) && (err == (uint16_t)OMNI_FS_TYPES_ERR_WX_OR_LOCK)                                // | || [B.2.1] SM_2C   ||
        && (omni_fs_dual_project_parse(vfs_p, &p_uri, &err) == OMNI_FS_TYPES_PROCEED)                                // | || [B.2.1] UR_1A   ||
        && (p_uri.track_num == OMNI_CFS_TRACK_3) && (p_uri.ext_id == (uint8_t)OMNI_FS_EXT_TABLET)                    // | || [B.2.1] UR_1B   ||
        && (omni_fs_dual_project_parse(rom_p, &p_uri, &err) == OMNI_FS_TYPES_PROCEED)                                // | || [B.2.1] UR_2A   ||
        && (p_uri.ext_id == (uint8_t)OMNI_FS_EXT_TOML)                                                               // | || [B.2.1] UR_2B   ||
        && ((p_uri.perm_mask & (uint8_t)OMNI_FS_PERM_WRITE) == 0U)                                                   // | || [B.2.1] UR_2C   ||
        && (omni_fs_dual_project_parse(fn_p, &p_uri, &err) == OMNI_FS_TYPES_ROLLBACK)                                // | || [B.2.1] UR_3A   ||
        && (err == (uint16_t)OMNI_FS_TYPES_ERR_DUAL_PROJ);                                                           // | || [B.2.1] UR_3B   ||
  }                                                                                                                  // | || [B.2.1] DP_END  ||
  return ok;                                                                                                       // ==| || [B.2.1] S2_RET  ||
}                                                                                                                    // | || [B.2.1] END_S2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: <Triangle> Leaves 1..2: 512B/VFS5/Merkle CoW & 64B OFD1/.omni-order/8 Xattrs | Z=0 SEC_OFD ]-----------+ || [B.3] SEC_OFD   ||
// || | DOC: WHAT - Verifies 512B align, 64B VFS5 CRC-32C + 1-bit flip, CoW rollback, OFD1, .omni-order & 8 xattrs.     | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees corruption, skipped generations, circular orders & missing xattrs trap cleanly.          | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Exercises sector.h B.1/B.2 and ofd.h B.1/B.2 APIs across positive and adversarial cases.            | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: 512B Sector/VFS5/Merkle CoW & 64B OFD1/Acyclic .omni-order/Signet Xattr Projection Tests ]--------- | || [B.3.1] SO_FN   ||
/** @brief Suite 3: verify Leaf 1 (sector/VFS5/CoW) and Leaf 2 (OFD1/.omni-order/8 xattrs). */                       // | || [B.3.1] DOC_S3  ||
OMNI_NODISCARD static inline bool c_fs_test_leaves1_2_sec_ofd_(void) OMNI_NOEXCEPT {                                 // | || [B.3.1] FN_S3   ||
  omnicode_fs_superblock_t sb;                                                                                       // | || [B.3.1] VAR_SB  ||
  omnicode_fs_merkle_ptr_t g0;                                                                                       // | || [B.3.1] VAR_G0  ||
  omnicode_fs_merkle_ptr_t g1;                                                                                       // | || [B.3.1] VAR_G1  ||
  omnicode_fs_merkle_ptr_t rev;                                                                                      // | || [B.3.1] VAR_RV  ||
  omnicode_fs_ofd_desc_t od;                                                                                         // | || [B.3.1] VAR_OD  ||
  const omnicode_fs_ofd_cfg_t ocfg = omni_fs_ofd_fallback_cfg();                                                     // | || [B.3.1] OCFG    ||
  omnicode_fs_order_entry_t dag[OMNI_CFS_ORD_CNT_3];                                                                 // | || [B.3.1] VAR_DG  ||
  omnicode_fs_order_entry_t cyc[OMNI_CFS_ORD_CNT_2];                                                                 // | || [B.3.1] VAR_CY  ||
  omnicode_vault_signet_pod_t sig;                                                                                   // | || [B.3.1] VAR_SG  ||
  omnicode_fs_xattr_summary_t xat;                                                                                   // | || [B.3.1] VAR_XA  ||
  uint8_t xi = 0U;                                                                                                   // | || [B.3.1] VAR_XI  ||
  uint16_t err = 0U;                                                                                                 // | || [B.3.1] VAR_ER  ||
  bool ok = true;                                                                                                    // | || [B.3.1] OK_V    ||
  omni_memzero_fixed(&sb, sizeof(sb));                                                                               // | || [B.3.1] Z_SB    ||
  omni_memzero_fixed(&g0, sizeof(g0));                                                                               // | || [B.3.1] Z_G0    ||
  omni_memzero_fixed(&g1, sizeof(g1));                                                                               // | || [B.3.1] Z_G1    ||
  omni_memzero_fixed(&rev, sizeof(rev));                                                                             // | || [B.3.1] Z_RV    ||
  omni_memzero_fixed(&od, sizeof(od));                                                                               // | || [B.3.1] Z_OD    ||
  omni_memzero_fixed(dag, sizeof(dag));                                                                              // | || [B.3.1] Z_DG    ||
  omni_memzero_fixed(cyc, sizeof(cyc));                                                                              // | || [B.3.1] Z_CY    ||
  omni_memzero_fixed(&sig, sizeof(sig));                                                                             // | || [B.3.1] Z_SG    ||
  omni_memzero_fixed(&xat, sizeof(xat));                                                                             // | || [B.3.1] Z_XA    ||
  ok = ok && (omni_fs_sector_align_check(                                                                            // | || [B.3.1] AL_OK1  ||
                  OMNI_CFS_OFF_ALIGNED, (uint64_t)OMNI_FS_SECTOR_BYTES_ABS,                                          // | || [B.3.1] AL_OK2A ||
                  OMNI_CFS_TOT_SECTORS, &err) == OMNI_FS_SECTOR_PROCEED)                                             // | || [B.3.1] AL_OK3  ||
      && (omni_fs_sector_align_check(                                                                                // | || [B.3.1] AL_BD1  ||
              OMNI_CFS_OFF_UNALIGNED, (uint64_t)OMNI_FS_SECTOR_BYTES_ABS,                                            // | || [B.3.1] AL_BD2A ||
              OMNI_CFS_TOT_SECTORS, &err) == OMNI_FS_SECTOR_ROLLBACK)                                                // | || [B.3.1] AL_BD3  ||
      && (err == (uint16_t)OMNI_FS_SECTOR_ERR_ALIGN_OR_SLAB);                                                        // | || [B.3.1] AL_BDE  ||
  {                                                                                                                  // | || [B.3.1] CEL_B   ||
    uint64_t lba_by = 0ULL;                                                                                          // | || [B.3.1] LB_BY   ||
    uint64_t sec_n = 0ULL;                                                                                           // | || [B.3.1] SC_N    ||
    ok = ok && (OMNI_FS_SECTOR_BYTES_ABS == OMNI_SECTOR_SIZE_BYTES)                                                  // | || [B.3.1] CL_P1   ||
        && (OMNI_FS_SLAB_SECTORS_DEF == OMNI_CELL_SECTORS_PER_4K)                                                    // | || [B.3.1] CL_P2   ||
        && (omni_fs_lba_to_bytes_checked(OMNI_CFS_LBA_8, OMNI_CFS_TOT_SECTORS, &lba_by, &err)                        // | || [B.3.1] LB_OK1  ||
            == OMNI_FS_SECTOR_PROCEED) && (lba_by == (uint64_t)OMNI_FS_SLAB_BYTES_DEF)                               // | || [B.3.1] LB_OK2  ||
        && (omni_fs_lba_to_bytes_checked(                                                                            // | || [B.3.1] LB_OB1A ||
                OMNI_CFS_TOT_SECTORS, OMNI_CFS_TOT_SECTORS, &lba_by, &err)                                           // | || [B.3.1] LB_OB1B ||
            == OMNI_FS_SECTOR_ROLLBACK) && (err == (uint16_t)OMNI_FS_SECTOR_ERR_ALIGN_OR_SLAB)                       // | || [B.3.1] LB_OB2  ||
        && (omni_fs_bytes_to_sectors_ceil(0ULL, &sec_n, &err) == OMNI_FS_SECTOR_PROCEED)                             // | || [B.3.1] BC_Z0   ||
        && (sec_n == 0ULL)                                                                                           // | || [B.3.1] BC_Z0V  ||
        && (omni_fs_bytes_to_sectors_ceil(OMNI_CFS_BYTES_513, &sec_n, &err)                                          // | || [B.3.1] BC_2A   ||
            == OMNI_FS_SECTOR_PROCEED)                                                                               // | || [B.3.1] BC_2A2  ||
        && (sec_n == OMNI_CFS_SEC_2)                                                                                 // | || [B.3.1] BC_2B   ||
        && (omni_fs_bytes_to_sectors_ceil(~((uint64_t)0U), &sec_n, &err)                                             // | || [B.3.1] BC_OV1  ||
            == OMNI_FS_SECTOR_ROLLBACK)                                                                              // | || [B.3.1] BC_OV1B ||
        && (err == (uint16_t)OMNI_FS_SECTOR_ERR_ALIGN_OR_SLAB);                                                      // | || [B.3.1] BC_OV2  ||
  }                                                                                                                  // | || [B.3.1] CEL_E   ||
  sb.total_sectors = OMNI_CFS_TOT_SECTORS;                                                                           // | || [B.3.1] SB_TOT  ||
  sb.root_lba = OMNI_CFS_LBA_G0;                                                                                     // | || [B.3.1] SB_LBA  ||
  sb.root_merkle_hash = OMNI_CFS_DIGEST_0;                                                                           // | || [B.3.1] SB_MRK  ||
  sb.generation = 1ULL;                                                                                              // | || [B.3.1] SB_GEN  ||
  sb.volume_uuid_lo = OMNI_CFS_UUID_LO;                                                                              // | || [B.3.1] SB_ULO  ||
  sb.volume_uuid_hi = OMNI_CFS_UUID_HI;                                                                              // | || [B.3.1] SB_UHI  ||
  sb.magic = (uint32_t)OMNI_FS_VFS_MAGIC;                                                                            // | || [B.3.1] SB_MAG  ||
  sb.interface_rev = (uint16_t)OMNI_CFS_TEST_REV;                                                                    // | || [B.3.1] SB_REV  ||
  sb.sector_bytes = (uint16_t)OMNI_FS_SECTOR_BYTES_ABS;                                                              // | || [B.3.1] SB_SEC  ||
  sb.slab_sectors = (uint16_t)OMNI_FS_SLAB_SECTORS_DEF;                                                              // | || [B.3.1] SB_SLB  ||
  ok = ok && (omni_fs_superblock_seal(&sb, &err) == OMNI_FS_SECTOR_PROCEED)                                          // | || [B.3.1] SB_SL   ||
      && (omni_fs_superblock_verify(&sb, &err) == OMNI_FS_SECTOR_PROCEED);                                           // | || [B.3.1] SB_VF   ||
  sb.generation ^= 1ULL;                                                                                             // | || [B.3.1] SB_FLP  ||
  ok = ok && (omni_fs_superblock_verify(&sb, &err) == OMNI_FS_SECTOR_HALT)                                           // | || [B.3.1] SB_HL   ||
      && (err == (uint16_t)OMNI_FS_SECTOR_ERR_SEAL_OR_LOCK);                                                         // | || [B.3.1] SB_HLE  ||
  g0.lba = OMNI_CFS_LBA_G0;                                                                                          // | || [B.3.1] G0_LB   ||
  g0.generation = 0ULL;                                                                                              // | || [B.3.1] G0_GN   ||
  g0.parent_hash = 0ULL;                                                                                             // | || [B.3.1] G0_PR   ||
  g0.self_hash = omni_fs_merkle_hash_node(0ULL, g0.lba, g0.generation, OMNI_CFS_DIGEST_0);                           // | || [B.3.1] G0_HS   ||
  ok = ok && (omni_fs_merkle_cow_advance(&g0, OMNI_CFS_LBA_G1, OMNI_CFS_DIGEST_1, &g1, &err)                         // | || [B.3.1] MK_AD1  ||
              == OMNI_FS_SECTOR_PROCEED)                                                                             // | || [B.3.1] MK_AD2  ||
      && (omni_fs_merkle_cow_verify_step(&g0, &g1, OMNI_CFS_DIGEST_1, &err)                                          // | || [B.3.1] MK_VF1  ||
          == OMNI_FS_SECTOR_PROCEED)                                                                                 // | || [B.3.1] MK_VF2  ||
      && (omni_fs_merkle_cow_rollback(&g0, &g1, &rev, &err) == OMNI_FS_SECTOR_AWAIT)                                 // | || [B.3.1] MK_RB   ||
      && (err == (uint16_t)OMNI_FS_SECTOR_ERR_AWAIT_HOLD) && (rev.self_hash == g0.self_hash);                        // | || [B.3.1] MK_RBE  ||
  g1.generation = OMNI_CFS_GEN_SKIP;                                                                                 // | || [B.3.1] MK_SKP  ||
  ok = ok && (omni_fs_merkle_cow_verify_step(&g0, &g1, OMNI_CFS_DIGEST_1, &err)                                      // | || [B.3.1] MK_SR1  ||
              == OMNI_FS_SECTOR_ROLLBACK)                                                                            // | || [B.3.1] MK_SR2  ||
      && (err == (uint16_t)OMNI_FS_SECTOR_ERR_MERKLE_GEN);                                                           // | || [B.3.1] MK_SRE  ||
  od.content_hash64 = OMNI_CFS_DIGEST_0;                                                                             // | || [B.3.1] OD_H64  ||
  od.created_epoch_s = (uint64_t)OMNI_FS_HEALTH_GOLDEN_EPOCH;                                                        // | || [B.3.1] OD_CRT  ||
  od.updated_epoch_s = (uint64_t)OMNI_FS_HEALTH_GOLDEN_EPOCH;                                                        // | || [B.3.1] OD_UPD  ||
  od.magic = (uint32_t)OMNI_FS_OFD_MAGIC;                                                                            // | || [B.3.1] OD_MAG  ||
  od.room_id_hash32 = OMNI_CFS_HASH32_A;                                                                             // | || [B.3.1] OD_RID  ||
  od.canon_verses = (uint32_t)OMNI_FS_OFD_CANON_VERSES_ABS;                                                          // | || [B.3.1] OD_VRS  ||
  od.child_count = OMNI_CFS_CHILDREN_3;                                                                              // | || [B.3.1] OD_CHD  ||
  od.total_records = OMNI_CFS_RECORDS_12;                                                                            // | || [B.3.1] OD_REC  ||
  od.schema_rev = (uint16_t)OMNI_FS_OFD_SCHEMA_REV_ABS;                                                              // | || [B.3.1] OD_SRV  ||
  od.interface_rev = (uint16_t)OMNI_CFS_TEST_REV;                                                                    // | || [B.3.1] OD_IRV  ||
  od.track_num = OMNI_CFS_TRACK_3;                                                                                   // | || [B.3.1] OD_TRK  ||
  od.t4_zone_state = (int8_t)OMNI_FS_ZONE_BEDROCK_ROM;                                                               // | || [B.3.1] OD_ZON  ||
  od.xattr_mask = (uint8_t)OMNI_FS_XATTR_ALL_MASK;                                                                   // | || [B.3.1] OD_XAT  ||
  od.flags = (uint8_t)(OMNI_FS_OFD_FLAG_SCRIPTURE_ROM                                                                // | || [B.3.1] OD_FL1  ||
                       | OMNI_FS_OFD_FLAG_SEAL_V2_OK | OMNI_FS_OFD_FLAG_WX_SAFE);                                    // | || [B.3.1] OD_FL2  ||
  od.order_root_hash32 = OMNI_CFS_HASH32_B;                                                                          // | || [B.3.1] OD_ORD  ||
  ok = ok && (omni_fs_ofd_seal(&od, &err) == OMNI_FS_OFD_PROCEED)                                                    // | || [B.3.1] OD_SL   ||
      && (omni_fs_ofd_validate(&od, &ocfg, &err) == OMNI_FS_OFD_PROCEED);                                            // | || [B.3.1] OD_VF   ||
  od.canon_verses = OMNI_CFS_VERSES_BAD;                                                                             // | || [B.3.1] OD_VBD  ||
  ok = ok && (omni_fs_ofd_validate(&od, &ocfg, &err) == OMNI_FS_OFD_ROLLBACK)                                        // | || [B.3.1] OD_VRB  ||
      && (err == (uint16_t)OMNI_FS_OFD_ERR_MAGIC_OR_SCHEMA);                                                         // | || [B.3.1] OD_VRE  ||
  dag[0].name_hash32 = OMNI_CFS_HASH32_A; dag[0].dep_mask32 = 0U;                                                    // | || [B.3.1] DG_0A   ||
  dag[0].step_rank = 0U; dag[0].node_idx = 0U; dag[0].ext_id = (uint8_t)OMNI_FS_EXT_TOML;                            // | || [B.3.1] DG_0B   ||
  dag[1].name_hash32 = OMNI_CFS_HASH32_B; dag[1].dep_mask32 = OMNI_CFS_DEP_BIT_0;                                    // | || [B.3.1] DG_1A   ||
  dag[1].step_rank = 1U; dag[1].node_idx = 1U; dag[1].ext_id = (uint8_t)OMNI_FS_EXT_TABLET;                          // | || [B.3.1] DG_1B   ||
  dag[OMNI_CFS_NODE_2].name_hash32 = OMNI_CFS_HASH32_C;                                                              // | || [B.3.1] DG_2A   ||
  dag[OMNI_CFS_NODE_2].dep_mask32 = OMNI_CFS_DEP_BIT_01;                                                             // | || [B.3.1] DG_2B   ||
  dag[OMNI_CFS_NODE_2].step_rank = OMNI_CFS_RANK_2;                                                                  // | || [B.3.1] DG_2C   ||
  dag[OMNI_CFS_NODE_2].node_idx = OMNI_CFS_NODE_2;                                                                   // | || [B.3.1] DG_2D   ||
  dag[OMNI_CFS_NODE_2].ext_id = (uint8_t)OMNI_FS_EXT_OFD;                                                            // | || [B.3.1] DG_2E   ||
  cyc[0].name_hash32 = OMNI_CFS_HASH32_A; cyc[0].dep_mask32 = OMNI_CFS_DEP_BIT_1;                                    // | || [B.3.1] CY_0A   ||
  cyc[0].step_rank = 0U; cyc[0].node_idx = 0U; cyc[0].ext_id = (uint8_t)OMNI_FS_EXT_TOML;                            // | || [B.3.1] CY_0B   ||
  cyc[1].name_hash32 = OMNI_CFS_HASH32_B; cyc[1].dep_mask32 = OMNI_CFS_DEP_BIT_0;                                    // | || [B.3.1] CY_1A   ||
  cyc[1].step_rank = 1U; cyc[1].node_idx = 1U; cyc[1].ext_id = (uint8_t)OMNI_FS_EXT_TABLET;                          // | || [B.3.1] CY_1B   ||
  ok = ok && (omni_fs_order_validate_acyclic(dag, OMNI_CFS_ORD_CNT_3, &err) == OMNI_FS_OFD_PROCEED)                  // | || [B.3.1] DG_OK   ||
      && (omni_fs_order_validate_acyclic(cyc, OMNI_CFS_ORD_CNT_2, &err) == OMNI_FS_OFD_HALT)                         // | || [B.3.1] CY_HL   ||
      && (err == (uint16_t)OMNI_FS_OFD_ERR_CYCLE_OR_LOCK);                                                           // | || [B.3.1] CY_HLE  ||
  for (xi = 0U; xi < (uint8_t)OMNI_FS_XATTR_COUNT_ABS; ++xi) {                                                       // | || [B.3.1] XA_LP   ||
    ok = ok && (omni_fs_xattr_key_name(xi) != (const char *)OMNI_NULL);                                              // | || [B.3.1] XA_NM   ||
  }                                                                                                                  // | || [B.3.1] XA_ELP  ||
  ok = ok && (omni_fs_xattr_key_name((uint8_t)OMNI_FS_XATTR_COUNT_ABS) == (const char *)OMNI_NULL);                  // | || [B.3.1] XA_OOB  ||
  sig.id_hash32 = OMNI_CFS_HASH32_A;                                                                                 // | || [B.3.1] SG_ID   ||
  sig.interface_rev = (uint16_t)OMNI_CFS_TEST_REV;                                                                   // | || [B.3.1] SG_RV   ||
  sig.tag_mask = (uint16_t)OMNI_VAULT_SIGNET_CORE_MASK;                                                              // | || [B.3.1] SG_TM   ||
  sig.seal_version = (uint8_t)OMNI_VAULT_SIGNET_SEAL_VER_V2;                                                         // | || [B.3.1] SG_SV   ||
  sig.wx_safe = 1U;                                                                                                  // | || [B.3.1] SG_WX   ||
  sig.flip_stone_ok = 1U;                                                                                            // | || [B.3.1] SG_FS   ||
  ok = ok && (omni_fs_xattr_project_from_signet(                                                                     // | || [B.3.1] XP_OK1  ||
                  &sig, OMNI_CFS_HASH32_C, (int8_t)OMNI_FS_ZONE_BEDROCK_ROM, &xat, &err)                             // | || [B.3.1] XP_OK2  ||
              == OMNI_FS_OFD_PROCEED)                                                                                // | || [B.3.1] XP_OK3  ||
      && (xat.tag_mask == (uint8_t)OMNI_FS_XATTR_ALL_MASK) && (xat.ofd_hash32 == OMNI_CFS_HASH32_C);                 // | || [B.3.1] XP_EQ   ||
  sig.flip_stone_ok = 0U;                                                                                            // | || [B.3.1] SG_BD   ||
  ok = ok && (omni_fs_xattr_project_from_signet(                                                                     // | || [B.3.1] XP_BD1  ||
                  &sig, OMNI_CFS_HASH32_C, (int8_t)OMNI_FS_ZONE_BEDROCK_ROM, &xat, &err)                             // | || [B.3.1] XP_BD2  ||
              == OMNI_FS_OFD_ROLLBACK)                                                                               // | || [B.3.1] XP_BD3  ||
      && (err == (uint16_t)OMNI_FS_OFD_ERR_XATTR_SEAL);                                                              // | || [B.3.1] XP_BDE  ||
  {                                                                                                                  // | || [B.3.1] VX_B    ||
    omnicode_vx02_capsule_hdr_t cap;                                                                                 // | || [B.3.1] VX_CP   ||
    omnicode_fs_ofd_desc_t rom_od;                                                                                   // | || [B.3.1] VX_OD   ||
    omni_memzero_fixed(&cap, sizeof(cap));                                                                           // | || [B.3.1] Z_CAP   ||
    omni_memzero_fixed(&rom_od, sizeof(rom_od));                                                                     // | || [B.3.1] Z_ROD   ||
    cap.magic = (uint32_t)OMNI_VAULT_SCRIPTURE_VX02_MAGIC;                                                           // | || [B.3.1] VX_MG   ||
    cap.rom_landmark = (uint32_t)OMNI_VAULT_SCRIPTURE_ROM_LANDMARK;                                                  // | || [B.3.1] VX_LN   ||
    cap.payload_bytes = (uint32_t)OMNI_VAULT_SCRIPTURE_SEC2_PAY_LEN;                                                 // | || [B.3.1] VX_PL   ||
    cap.crc32_guard = OMNI_VAULT_SCRIPTURE_PROBE_CRC;                                                                // | || [B.3.1] VX_CR   ||
    cap.interface_rev = (uint16_t)OMNI_VAULT_SCRIPTURE_INTERFACE_REV;                                                // | || [B.3.1] VX_RV   ||
    cap.canon_verses = (uint16_t)OMNI_VAULT_SCRIPTURE_CANON_VERSES_ABS;                                              // | || [B.3.1] VX_VR   ||
    cap.cube_count = (uint16_t)OMNI_VAULT_SCRIPTURE_CUBE_COUNT;                                                      // | || [B.3.1] VX_CB   ||
    cap.cube_stride = (uint16_t)OMNI_VAULT_SCRIPTURE_CUBE_STRIDE;                                                    // | || [B.3.1] VX_ST   ||
    cap.anchor_stride = (uint8_t)OMNI_VAULT_SCRIPTURE_ANCHOR_STRIDE;                                                 // | || [B.3.1] VX_AN   ||
    cap.seal_version = (uint8_t)OMNI_VAULT_SCRIPTURE_SEAL_VER_V2;                                                    // | || [B.3.1] VX_SV   ||
    ok = ok && (omni_fs_ofd_bind_vx02_capsule(                                                                       // | || [B.3.1] VX_OK1  ||
                    &cap, (uint32_t)OMNI_VAULT_SCRIPTURE_ROM_LANDMARK, OMNI_CFS_DIGEST_0,                            // | || [B.3.1] VX_OK2  ||
                    (uint64_t)OMNI_FS_HEALTH_GOLDEN_EPOCH, OMNI_CFS_HASH32_A, &rom_od, &err)                         // | || [B.3.1] VX_OK3  ||
                == OMNI_FS_OFD_PROCEED)                                                                              // | || [B.3.1] VX_OK4  ||
        && (omni_fs_ofd_validate(&rom_od, &ocfg, &err) == OMNI_FS_OFD_PROCEED)                                       // | || [B.3.1] VX_VF   ||
        && (rom_od.order_root_hash32 == OMNI_VAULT_SCRIPTURE_PROBE_CRC)                                              // | || [B.3.1] VX_OR   ||
        && (omni_fs_ofd_bind_vx02_capsule(                                                                           // | || [B.3.1] VX_BD1  ||
                &cap, OMNI_VAULT_SCRIPTURE_PROBE_BAD_LND, OMNI_CFS_DIGEST_0,                                         // | || [B.3.1] VX_BD2  ||
                (uint64_t)OMNI_FS_HEALTH_GOLDEN_EPOCH, OMNI_CFS_HASH32_A, &rom_od, &err)                             // | || [B.3.1] VX_BD3  ||
            == OMNI_FS_OFD_ROLLBACK) && (err == (uint16_t)OMNI_FS_OFD_ERR_MAGIC_OR_SCHEMA);                          // | || [B.3.1] VX_BD4  ||
  }                                                                                                                  // | || [B.3.1] VX_E    ||
  return ok;                                                                                                       // ==| || [B.3.1] S3_RET  ||
}                                                                                                                    // | || [B.3.1] END_S3  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// || +---[ B.4: {Circle} Leaf 3 Zone: Live Track 3 .health, @-8 Cap48, T4 Airlock & 0:word -> +1:tov | Z=0 ZONE ]------+ || [B.4] ZONE      ||
// || | DOC: WHAT - Verifies 8B LE Track 3 `.health`, @-8 Cap48, +1 ROM HALT, Academy CoW, -2 exec & 0->+1 promote.     | || [B.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms golden epoch 0x6939DA4D decodes cleanly & immutable ROM / Quarantine locks never relax.    | || [B.4] DOC_WHY   ||
// || | DOC: HOW  - Exercises health_decode/encode, RegBank @-8 Cap48, access_check & promote_word_to_tov cleanly.      | || [B.4] DOC_HOW   ||
// || | ---[ B.4.1: Track 3 .health LE8 Codec, @-8 Cap48 Attenuation, T4 Airlock & Atomic Promotion Tests ]------------ | || [B.4.1] ZON_FN  ||
/** @brief Suite 4: verify Leaf 3 .health wire, @-8 Cap48, T4 airlocks & 0:word -> +1:tov. */                        // | || [B.4.1] DOC_S4  ||
OMNI_NODISCARD static inline bool c_fs_test_leaf3_zone_(void) OMNI_NOEXCEPT {                                        // | || [B.4.1] FN_S4   ||
  uint8_t raw8[OMNI_FS_HEALTH_WIRE_BYTES];                                                                           // | || [B.4.1] RAW_8   ||
  uint8_t enc8[OMNI_FS_HEALTH_WIRE_BYTES];                                                                           // | || [B.4.1] ENC_8   ||
  omnicode_fs_health_wire8_t h;                                                                                      // | || [B.4.1] VAR_H   ||
  omnicode_fs_health_wire8_t bad_h;                                                                                  // | || [B.4.1] VAR_BH  ||
  omnicode_regbank_t bank;                                                                                           // | || [B.4.1] VAR_BK  ||
  omnicode_fs_mount_airlock_t mnt;                                                                                   // | || [B.4.1] VAR_MN  ||
  uint64_t granted = 0ULL;                                                                                           // | || [B.4.1] VAR_GR  ||
  uint64_t eff_lba = 0ULL;                                                                                           // | || [B.4.1] VAR_LB  ||
  uint16_t err = 0U;                                                                                                 // | || [B.4.1] VAR_ER  ||
  bool ok = true;                                                                                                    // | || [B.4.1] OK_V    ||
  omni_memzero_fixed(raw8, sizeof(raw8));                                                                            // | || [B.4.1] Z_RW8   ||
  omni_memzero_fixed(enc8, sizeof(enc8));                                                                            // | || [B.4.1] Z_EN8   ||
  omni_memzero_fixed(&h, sizeof(h));                                                                                 // | || [B.4.1] Z_H     ||
  omni_memzero_fixed(&bad_h, sizeof(bad_h));                                                                         // | || [B.4.1] Z_BH    ||
  omni_memzero_fixed(&mnt, sizeof(mnt));                                                                             // | || [B.4.1] Z_MNT   ||
  omni_regbank_init(&bank);                                                                                          // | || [B.4.1] I_BNK   ||
  raw8[OMNI_CFS_IDX_4] = OMNI_CFS_HLT_B4;                                                                            // | || [B.4.1] R_B4    ||
  raw8[OMNI_CFS_IDX_5] = OMNI_CFS_HLT_B5;                                                                            // | || [B.4.1] R_B5    ||
  raw8[OMNI_CFS_IDX_6] = OMNI_CFS_HLT_B6;                                                                            // | || [B.4.1] R_B6    ||
  raw8[OMNI_CFS_IDX_7] = OMNI_CFS_HLT_B7;                                                                            // | || [B.4.1] R_B7    ||
  ok = ok && (omni_fs_health_decode_le8(raw8, &h, &err) == OMNI_FS_ZONE_PROCEED)                                     // | || [B.4.1] H_DEC   ||
      && (h.status_word == 0U) && (h.checked_epoch_s == (uint32_t)OMNI_FS_HEALTH_GOLDEN_EPOCH)                       // | || [B.4.1] H_VAL   ||
      && (omni_fs_health_is_green(&h, &err) == OMNI_FS_ZONE_PROCEED)                                                 // | || [B.4.1] H_GRN   ||
      && (omni_fs_health_encode_le8(&h, enc8, &err) == OMNI_FS_ZONE_PROCEED)                                         // | || [B.4.1] H_ENC   ||
      && omni_ct_bytes_eq(raw8, enc8, sizeof(raw8));                                                                 // | || [B.4.1] H_EQ    ||
  ok = ok && omni_regbank_write(&bank, (int8_t)OMNI_REG_WHOSE, OMNI_CFS_CAP_R_PROMO)                                 // | || [B.4.1] BK_WR   ||
      && (omni_fs_zone_attenuate_cap48(&bank, (uint64_t)OMNI_FS_PERM_READ, &granted, &err)                           // | || [B.4.1] CP_OK1  ||
          == OMNI_FS_ZONE_PROCEED) && (granted == (uint64_t)OMNI_FS_PERM_READ)                                       // | || [B.4.1] CP_OK2  ||
      && (omni_fs_zone_attenuate_cap48(&bank, (uint64_t)OMNI_FS_PERM_WRITE, &granted, &err)                          // | || [B.4.1] CP_DN1  ||
          == OMNI_FS_ZONE_ROLLBACK) && (err == (uint16_t)OMNI_FS_ZONE_ERR_CAP48_DENIED)                              // | || [B.4.1] CP_DN2  ||
      && (omni_fs_zone_attenuate_cap48(&bank, OMNI_CFS_CAP_HI_POISON, &granted, &err)                                // | || [B.4.1] CP_HI1  ||
          == OMNI_FS_ZONE_ROLLBACK) && (err == (uint16_t)OMNI_FS_ZONE_ERR_CAP48_DENIED);                             // | || [B.4.1] CP_HI2  ||
  mnt.cap48_rights = OMNI_CFS_CAP_RW_PROMO;                                                                          // | || [B.4.1] MN_CP   ||
  mnt.cow_slab_lba = OMNI_CFS_COW_SLAB_LBA;                                                                          // | || [B.4.1] MN_CW   ||
  mnt.ofd_crc32c = OMNI_CFS_HASH32_A;                                                                                // | || [B.4.1] MN_CR   ||
  mnt.health_epoch_s = (uint32_t)OMNI_FS_HEALTH_GOLDEN_EPOCH;                                                        // | || [B.4.1] MN_EP   ||
  mnt.mount_id = 0U;                                                                                                 // | || [B.4.1] MN_ID   ||
  mnt.perm_mask = (uint8_t)OMNI_FS_PERM_READ;                                                                        // | || [B.4.1] MN_PR   ||
  mnt.zone_state = (int8_t)OMNI_FS_ZONE_BEDROCK_ROM;                                                                 // | || [B.4.1] MN_ZN   ||
  mnt.health_ok = 1U; mnt.seal_v2_ok = 1U; mnt.ofd_valid = 1U;                                                       // | || [B.4.1] MN_OK   ||
  ok = ok && (omni_fs_zone_access_check(&mnt, (uint8_t)OMNI_FS_PERM_WRITE, 0U, &eff_lba, &err)                       // | || [B.4.1] RM_HL1  ||
              == OMNI_FS_ZONE_HALT) && (err == (uint16_t)OMNI_FS_ZONE_ERR_AIRLOCK_OR_ROM)                            // | || [B.4.1] RM_HL2  ||
      && (omni_fs_zone_access_check(&mnt, (uint8_t)OMNI_FS_PERM_WRITE,                                               // | || [B.4.1] AC_AW1  ||
                                    (uint8_t)OMNI_MODE_ACADEMY_TRIAL, &eff_lba, &err)                                // | || [B.4.1] AC_AW2  ||
          == OMNI_FS_ZONE_AWAIT) && (eff_lba == OMNI_CFS_COW_SLAB_LBA)                                               // | || [B.4.1] AC_AW3  ||
      && (err == (uint16_t)OMNI_FS_ZONE_ERR_AWAIT_HOLD);                                                             // | || [B.4.1] AC_AW4  ||
  mnt.zone_state = (int8_t)OMNI_FS_ZONE_QUARANTINE;                                                                  // | || [B.4.1] QR_ST   ||
  ok = ok && (omni_fs_zone_access_check(&mnt, (uint8_t)OMNI_FS_PERM_EXEC, 0U, &eff_lba, &err)                        // | || [B.4.1] QR_HL1  ||
              == OMNI_FS_ZONE_HALT) && (err == (uint16_t)OMNI_FS_ZONE_ERR_AIRLOCK_OR_ROM);                           // | || [B.4.1] QR_HL2  ||
  mnt.zone_state = (int8_t)OMNI_FS_ZONE_ACTIVE_WORD;                                                                 // | || [B.4.1] PR_W0   ||
  mnt.perm_mask = OMNI_CFS_PERM_RW;                                                                                  // | || [B.4.1] PR_RW   ||
  bad_h.status_word = 1U;                                                                                            // | || [B.4.1] BH_ST   ||
  bad_h.checked_epoch_s = (uint32_t)OMNI_FS_HEALTH_GOLDEN_EPOCH;                                                     // | || [B.4.1] BH_EP   ||
  ok = ok && (omni_fs_zone_promote_word_to_tov(&mnt, &bad_h, OMNI_CFS_CAP_R_PROMO, &err)                             // | || [B.4.1] PR_DN1  ||
              == OMNI_FS_ZONE_ROLLBACK)                                                                              // | || [B.4.1] PR_DN2  ||
      && (err == (uint16_t)OMNI_FS_ZONE_ERR_HEALTH_PROMOTE)                                                          // | || [B.4.1] PR_DN3  ||
      && (mnt.zone_state == (int8_t)OMNI_FS_ZONE_ACTIVE_WORD)                                                        // | || [B.4.1] PR_DN4  ||
      && (omni_fs_zone_promote_word_to_tov(&mnt, &h, (uint64_t)OMNI_FS_PERM_READ, &err)                              // | || [B.4.1] PR_CP1  ||
          == OMNI_FS_ZONE_ROLLBACK) && (err == (uint16_t)OMNI_FS_ZONE_ERR_CAP48_DENIED)                              // | || [B.4.1] PR_CP2  ||
      && (omni_fs_zone_promote_word_to_tov(&mnt, &h, OMNI_CFS_CAP_R_PROMO, &err)                                     // | || [B.4.1] PR_OK1  ||
          == OMNI_FS_ZONE_PROCEED)                                                                                   // | || [B.4.1] PR_OK2  ||
      && (mnt.zone_state == (int8_t)OMNI_FS_ZONE_BEDROCK_ROM)                                                        // | || [B.4.1] PR_OK3  ||
      && ((mnt.perm_mask & (uint8_t)OMNI_FS_PERM_WRITE) == 0U);                                                      // | || [B.4.1] PR_OK4  ||
  {                                                                                                                  // | || [B.4.1] DAR_B   ||
    omnicode_trap_syndrome_t syn;                                                                                    // | || [B.4.1] D_SYN   ||
    omnicode_dar_ticket_t tkt;                                                                                       // | || [B.4.1] D_TKT   ||
    omni_memzero_fixed(&syn, sizeof(syn));                                                                           // | || [B.4.1] Z_SYN   ||
    omni_memzero_fixed(&tkt, sizeof(tkt));                                                                           // | || [B.4.1] Z_TKT   ||
    ok = ok && (omni_fs_zone_issue_dar_ticket(                                                                       // | || [B.4.1] D_G0A   ||
                    (uint16_t)OMNI_FS_ZONE_ERR_CAP48_DENIED, (int8_t)OMNI_FS_ZONE_ROLLBACK, 0U,                      // | || [B.4.1] D_G0B1  ||
                    (uint8_t)OMNI_MODE_ACADEMY_TRIAL,                                                                // | || [B.4.1] D_G0B2  ||
                    (uint8_t)OMNI_ARCH_X86_64, &syn, &tkt, &err) == OMNI_FS_ZONE_PROCEED)                            // | || [B.4.1] D_G0C   ||
        && (tkt.halt_class == (uint8_t)OMNI_ISA_HALT_SINGLE_HALT_ROLLBACK)                                           // | || [B.4.1] D_G0D   ||
        && (tkt.blast_ring == (uint8_t)OMNI_ISA_RING_MINOR)                                                          // | || [B.4.1] D_G0E   ||
        && ((tkt.mode_flags & (uint8_t)OMNI_MODE_ACADEMY_TRIAL) != 0U)                                               // | || [B.4.1] D_G0F   ||
        && (omni_fs_zone_issue_dar_ticket(                                                                           // | || [B.4.1] D_G3A   ||
                (uint16_t)OMNI_FS_ZONE_ERR_CAP48_DENIED, (int8_t)OMNI_FS_ZONE_ROLLBACK,                              // | || [B.4.1] D_G3B1  ||
                (uint8_t)OMNI_FS_ZONE_GRACE_EXHAUST, 0U,                                                             // | || [B.4.1] D_G3B2  ||
                (uint8_t)OMNI_ARCH_X86_64, &syn, &tkt, &err) == OMNI_FS_ZONE_HALT)                                   // | || [B.4.1] D_G3C   ||
        && (err == (uint16_t)OMNI_FS_ZONE_ERR_AIRLOCK_OR_ROM)                                                        // | || [B.4.1] D_G3D   ||
        && (tkt.halt_class == (uint8_t)OMNI_ISA_HALT_DOUBLE_HALT_LOCK)                                               // | || [B.4.1] D_G3E1  ||
        && (tkt.escalate_operator == 1U)                                                                             // | || [B.4.1] D_G3E2  ||
        && (omni_fs_zone_issue_dar_ticket(                                                                           // | || [B.4.1] D_H0A   ||
                (uint16_t)OMNI_FS_ZONE_ERR_AIRLOCK_OR_ROM, (int8_t)OMNI_FS_ZONE_HALT, 0U, 0U,                        // | || [B.4.1] D_H0B   ||
                (uint8_t)OMNI_ARCH_X86_64, &syn, &tkt, &err) == OMNI_FS_ZONE_HALT)                                   // | || [B.4.1] D_H0C   ||
        && (tkt.blast_ring == (uint8_t)OMNI_ISA_RING_MAJOR) && (tkt.escalate_operator == 1U)                         // | || [B.4.1] D_H0D   ||
        && (omni_fs_zone_issue_dar_ticket(                                                                           // | || [B.4.1] D_OB1   ||
                OMNI_CFS_BAD_ERR_OOB, (int8_t)OMNI_FS_ZONE_ROLLBACK, 0U, 0U,                                         // | || [B.4.1] D_OB2A  ||
                (uint8_t)OMNI_ARCH_X86_64, &syn, &tkt, &err)                                                         // | || [B.4.1] D_OB2   ||
            == OMNI_FS_ZONE_ROLLBACK) && (err == (uint16_t)OMNI_FS_ZONE_ERR_CFG_CORRIDOR);                           // | || [B.4.1] D_OB3   ||
  }                                                                                                                  // | || [B.4.1] DAR_E   ||
  return ok;                                                                                                       // ==| || [B.4.1] S4_RET  ||
}                                                                                                                    // | || [B.4.1] END_S4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.4] END       ||
// ||   + - [ B.5: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.5] WHY       ||
// ||   : For Everyday Builders: Runs four clean Floor 4B checks proving 13 safe file types, 512-byte sectors, CoW      : || [B.5] HUMAN     ||
// ||   :   rollbacks, tamper-proof OFD1 rooms, Track 3 `.health` bytes & `+1:tov` write locks hold with zero heap.     : || [B.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Executes 7-pass DAG staging (0x00..0x0F), 16-mask sweep (5 coherent),   : || [B.5] ENGINE    ||
// ||   :   128B VFS5 validation, 30 codes, UBSan-clean (src)99, canary preservation, CRC-32C, DAG cycles & Cap48.      : || [B.5] ENGINE+   ||
// ||   : @body_contract class=c_probe | domain=tests | archetype=operational | subsystems=4 | no_leak=true             : || [B.5] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.5] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Floor 4B Driver Bench   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Floor 4B Standalone Driver Bench (class=c_probe | A.0 -> A.1..A.6) | Z=0 BENCH ]------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 11 static compile-time ABI calipers (POD sizes, masks, 128B VFS5 & Rev 5).    | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : Live 4-suite driver self-audit joining B.1..B.4 in bottom-up order.           | || [A.0] STEP_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Compile-time OMNI_TRIPWIRE + 4-Signal Quad c_fs_triad_gate().                 | || [A.0] STEP_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward baton 0x0F -> Track 3 VaultFS & Wave D, 4-Signal Quad & DAR_MAP.      | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : VALID + SOUND convergence summary bound to Block 5 C.3 PROOF_CARD.            | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      WHY/Contract : Z=-1 dual WHY & @audit_contract (static_asserts=12, self_audit=true).         | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (11 Static ABI Calipers Across Leaves 0..3 & Hub) | Z=0 VERIFY ]------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 11 static compile-time ABI calipers covering POD sizes, masks, VFS5 magic & 64B/128B parity.  | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops any C99..C++23 struct padding or constant drift before the probe binary even links.           | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Emits 11 OMNI_STATIC_ASSERT pins matching data/abi/fs/fs.toml 1:1.                                  | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (11 calipers pass) | 0=AWAIT (hold) | -1=ROLLBACK (n/a) | NULL=HALT (compile fail)      | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Eleven Compile-Time Floor 4B ABI Size & Mask Calipers ]-------------------------------------------- | || [A.1.1] CALIPER ||
OMNI_STATIC_ASSERT(OMNI_FS_INTERFACE_REV == OMNI_CFS_TEST_REV, cfs_rev5, "Rev 5 lock");                              // | || [A.1] SA_01     ||
OMNI_STATIC_ASSERT(OMNI_FS_BEDROCK_LIMB_BIT == OMNI_U_CONST(0x0400), cfs_lmb, "Limb 0x0400");                        // | || [A.1] SA_02     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_dual_path_t) == OMNI_FS_DUAL_PATH_BYTES, cfs_dp16, "16B");                     // | || [A.1] SA_03     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_superblock_t) == OMNI_FS_SUPERBLOCK_BYTES, cfs_sb64, "64B");                   // | || [A.1] SA_04     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_merkle_ptr_t) == OMNI_FS_MERKLE_PTR_BYTES, cfs_mk32, "32B");                   // | || [A.1] SA_05     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_ofd_desc_t) == OMNI_FS_OFD_DESC_BYTES, cfs_od64, "64B");                       // | || [A.1] SA_06     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_order_entry_t) == OMNI_FS_ORDER_ENTRY_BYTES, cfs_oe16, "16B");                 // | || [A.1] SA_07     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_xattr_summary_t) == OMNI_FS_XATTR_SUMMARY_BYTES,                               // | || [A.1] SA_08A    ||
                   cfs_xa16, "16B");                                                                                 // | || [A.1] SA_08     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_health_wire8_t) == OMNI_FS_HEALTH_WIRE_BYTES, cfs_hw8, "8B");                  // | || [A.1] SA_09     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_mount_airlock_t) == OMNI_FS_MOUNT_AIRLOCK_BYTES,                               // | || [A.1] SA_10A    ||
                   cfs_ma32, "32B");                                                                                 // | || [A.1] SA_10     ||
OMNI_STATIC_ASSERT((OMNI_FS_SPEC_TABLE_MAGIC == OMNI_U_CONST(0x56465335))                                            // | || [A.1] SA_11A    ||
                       && (sizeof(omnicode_fs_spec_table_t) == OMNI_FS_SPEC_TABLE_BYTES)                             // | || [A.1] SA_11B    ||
                       && (sizeof(omnicode_fs_cfg_t) == OMNI_FS_POD_CFG_BYTES)                                       // | || [A.1] SA_11C    ||
                       && (sizeof(omnicode_fs_flight_card_t) == OMNI_FS_POD_FC_BYTES),                               // | || [A.1] SA_11D    ||
                   cfs_vfs5_128, "VFS5 128B+8B+20B");                                                                // | || [A.1] SA_11     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Live 4-Suite Driver Self-Audit) | Z=0 VALIDATE ]--------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Runs all four Floor 4B suites (B.1 Hub/DAG, B.2 Types, B.3 Sector/OFD, B.4 Zone Airlock).           | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Supplies one authoritative live SOUND witness consumed by A.3 triad gate and Block 5 main().        | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Executes B.1..B.4 in monotonic bottom-up order and supports optional VALIDATE_ONLY compile flag.    | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (4/4 suites pass) | 0=AWAIT (hold) | -1=ROLLBACK (suite err) | NULL=HALT (sa false)     | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Bottom-Up Four-Suite Live Driver Self-Audit ]------------------------------------------------------ | || [A.2.1] SELF_AD ||
/** @brief Live driver self-audit executing all 4 Floor 4B suites (Hub + Leaves 0..3). */                            // | || [A.2] DOC_SA    ||
OMNI_NODISCARD static inline bool c_fs_driver_self_audit(void) OMNI_NOEXCEPT {                                       // | || [A.2] FN_SA     ||
#ifdef OMNI_FS_TEST_VALIDATE_ONLY                                                                                    // | || [A.2] VAL_IF    ||
  return c_fs_test_staged_and_hub_() && c_fs_test_leaf0_types_()                                                     // | || [A.2] VAL_1     ||
      && c_fs_test_leaves1_2_sec_ofd_() && c_fs_test_leaf3_zone_();                                                  // | || [A.2] VAL_2     ||
#else                                                                                                                // | || [A.2] VAL_EL    ||
  return c_fs_test_staged_and_hub_() && c_fs_test_leaf0_types_()                                                     // | || [A.2] SA_1      ||
      && c_fs_test_leaves1_2_sec_ofd_() && c_fs_test_leaf3_zone_();                                                // ==| || [A.2] SA_2      ||
#endif                                                                                                               // | || [A.2] VAL_EN    ||
}                                                                                                                    // | || [A.2] END_SA    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live 4-Signal Quad Catch/Throw/Tripwire Gate | AUDIT --> CLOSING ]----------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks compile-time OMNI_TRIPWIRE and live 4-Signal Quad gate for Block 5 main() verdict.            | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Maps Floor 4B driver audit verdicts cleanly onto +1/0/-1/-2 so CTest sees exact failure causes.     | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Chains OMNI_TRIPWIRE_GATE, OMNI_THROW_IF, OMNI_CLEAR_IF & OMNI_CATCH_OR over driver self-audit.     | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (4 suites clear) | 0=AWAIT (hold) | -1=ROLLBACK (v==RBK) | NULL=HALT (sa false/HALT)    | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Compile-Time Sealed-Mask Tripwire & Live 4-Signal Quad Driver Gate ]------------------------------- | || [A.3.1] QUAD_GT ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_FS_SEALED == OMNI_U_CONST(1)) && (OMNI_FS_MASK_ALL == OMNI_U_CONST(0x0F)),                                 // | || [A.3] WIRE_2    ||
    c_fs_driver_sealed_wire,                                                                                         // | || [A.3] WIRE_3    ||
    "Tripwire: Standalone C VaultFS driver must verify Floor 4B 0x0F mask & SEALED=1"                                // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/** @brief Evaluate C VaultFS verdict through 4-Signal Quad (+1, 0, -1, -2). */                                      // | || [A.3] DOC_TG    ||
OMNI_NODISCARD static inline int c_fs_triad_gate(enum omnicode_c_fs_verdict v) OMNI_NOEXCEPT {                       // | || [A.3] FN_TG     ||
  OMNI_TRIPWIRE_GATE(c_fs_driver_self_audit(), (int)OMNI_CFS_HALT);                                                  // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(v == OMNI_CFS_HALT, (int)OMNI_CFS_HALT);                                                             // | || [A.3] TG_HALT   ||
  OMNI_THROW_IF(v == OMNI_CFS_ROLLBACK, (int)OMNI_CFS_ROLLBACK);                                                     // | || [A.3] TG_THROW  ||
  OMNI_CLEAR_IF(v == OMNI_CFS_PROCEED, (int)OMNI_CFS_PROCEED);                                                       // | || [A.3] TG_CLEAR  ||
  return OMNI_CATCH_OR(v == OMNI_CFS_AWAIT, (int)OMNI_CFS_AWAIT, (int)OMNI_CFS_ROLLBACK);                          // ==| || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] END_TG    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR_MAP | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Maps Floor 4B probe verdicts 1-layer-up to Track 3 VaultFS & Wave D and publishes DAR_MAP 1..4.     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Localizes W^X, CRC-32C, DAG cycle, .health/Cap48 or Hub DAG faults to shard error codes.            | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Binds 4-Signal Quad (0xF6/0xF5/0xF4/0xF3/0xF9) and 4 DAR_MAP entries covering T0.F4B.* cleanly.     | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (Floor 4B clear) | 0=AWAIT (hold/miss) | -1=ROLLBACK (0xF9) | NULL=HALT (0xF3/FF)       | || [A.4] T4_COND   ||
// || | ---[ A.4.1: 4-Signal Quad Mapping (0xF6 CLEAR / 0xF5 CATCH / 0xF4 THROW / 0xF3 TRIPWIRE) ]--------------------- | || [A.4.1] SIGNALS ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF4/F8/F9/FB RBK) | NULL:TRIP (0xF3/FF)    | || [A.4] SIG_QUD   ||
// || | ---[ A.4.2: DAR_MAP 1..4 Fault Localization Ledger (data/abi/error_codes/fs.toml T0.F4B.*) ]------------------- | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 | target=fs/types.h          | res=R20 | code=T0.F4B.TYPES.WX_OR_LOCK_BREACH | 0xF3          | || [A.4] DAR_VFY   ||
// || | DAR_MAP 2: sec=A.2 | target=fs/sector.h         | res=R10 | code=T0.F4B.SECTOR.SEAL_OR_LOCK_BREACH | 0xF3       | || [A.4] DAR_VAL   ||
// || | DAR_MAP 3: sec=A.3 | target=fs/ofd.h            | res=R15 | code=T0.F4B.OFD.CYCLE_OR_LOCK_BREACH | 0xF3         | || [A.4] DAR_ASR   ||
// || | DAR_MAP 4: sec=A.4 | target=fs/zone+fs.h        | res=R5  | code=T0.F4B.ZONE.AIRLOCK_OR_ROM_BREACH | 0xF3       | || [A.4] DAR_EMR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Summary (Valid vs Sound Verdict) | Z=0 PROOF ]-------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes A.1..A.4 driver verification into a single VALID + SOUND Proof Sheet for Block 5.       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Confirms static pins, Leaves 0..3 + Hub Flight Cards, .health & DAR map converge before exit 0.     | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Publishes live PROOF_SHEET verdict bound to C.3 PROOF_CARD and C.1 omni_c_fs_test_is_ready().       | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid + Sound Convergence Proof Sheet ]------------------------------------------------------------ | || [A.5.1] SHEET   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & @audit_contract Handshake (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms standalone Floor 4B VaultFS, OFD1, .health & T4 airlock checks pass 6 builds. : || [A.6] HUMAN     ||
// ||   : For Systems Programmers & Architects: External SOUND Floor 4B DAR cell locking 11 static pins, 1 tripwire,    : || [A.6] ENGINE    ||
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
// || | - [class]   c_probe      : Standalone Floor 4B polyglot probe closing (PLAY->PROJECT->RECORD->COMMIT->WITNESS). | || [C.0] CLASS     ||
// || | - [C.1]     [PLAY] [EXEC]: omni_c_fs_test_is_ready() & main() emitting TRACK0_C_FS_OK banner.                   | || [C.0] ITEM_1    ||
// || | - [C.2]     [PROJECT]    : 4 Safe-Stop T4 exits (Macro CPI- : Micro -SI) & Double/Triple-Rail reverse walk.     | || [C.0] ITEM_2    ||
// || | - [C.3]     [RECORD]     : PROOF_CARD, OMNI_C_FS_DRIVER_ID & OMNI_C_FS_TEST_SEALED latch.                       | || [C.0] ITEM_3    ||
// || | - [C.4]     [COMMIT]     : Commit Gate Law (pass_on/rest; non-zero exit on fault) & @closing_contract.          | || [C.0] ITEM_4    ||
// || | - [C.5]     [WITNESS]    : Dual-Audience WHY, 4 twin-rail witnesses & Triadic 3rd Key witness.                  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Readiness Probe & Standalone Polyglot Entrypoint | Z=+1 EXECUTION ]----------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Exports omni_c_fs_test_is_ready() & main() gating all 4 suites + Floor 4B Hub readiness.            | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives CTest floor4_fs one deterministic PASS/FAIL stdout witness token across 6 dialects.           | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Calls c_fs_triad_gate(PROCEED) & single-tip readiness probe, returning 0 on +1:PROCEED else 1.      | || [C.1] DOC_HOW   ||
/** @brief Live Block 5 probe proving Floor 4B 0x0F mask, SEALED=1, zone tip & Hub are ready. */                     // | || [C.1] DOC_RDY   ||
OMNI_NODISCARD static inline bool omni_c_fs_test_is_ready(void) OMNI_NOEXCEPT {                                      // | || [C.1] FN_RDY    ||
  return (OMNI_FS_ACTIVE_MASK == OMNI_FS_MASK_ALL)                                                                   // | || [C.1] RDY_1     ||
      && (OMNI_FS_SEALED == OMNI_U_CONST(1))                                                                         // | || [C.1] RDY_2     ||
      && omni_fs_is_ready();                                                                                       // ==| || [C.1] RDY_3     ||
}                                                                                                                    // | || [C.1] END_RDY   ||
/** @brief Execute standalone Floor 4B C/C++ VaultFS probe across 7 passes & 4 DAR suites. */                        // | || [C.1] DOC_MAIN  ||
int main(void) {                                                                                                     // | || [C.1] MAIN_FN   ||
  if ((c_fs_triad_gate(OMNI_CFS_PROCEED) != (int)OMNI_CFS_PROCEED)                                                   // | || [C.1] GATE_CK1  ||
      || !omni_c_fs_test_is_ready()) {                                                                               // | || [C.1] GATE_CK2  ||
    (void)printf("TRACK0_C_FS_FAIL gate=-2\n");                                                                      // | || [C.1] ERR_PRN   ||
    return 1;                                                                                                        // | || [C.1] ERR_RET   ||
  }                                                                                                                  // | || [C.1] END_CHK   ||
  (void)printf(                                                                                                      // | || [C.1] OK_PRN1   ||
      "TRACK0_C_FS_OK (+1:PROCEED | rev=%u | limb=0x%04X | leaves=%u | "                                             // | || [C.1] OK_PRN2A  ||
      "coh=%u/%u | ext=%u | spec=%uB)\n",                                                                            // | || [C.1] OK_PRN2B  ||
      (unsigned)OMNI_FS_INTERFACE_REV,                                                                               // | || [C.1] OK_PRN3   ||
      (unsigned)OMNI_FS_BEDROCK_LIMB_BIT,                                                                            // | || [C.1] OK_PRN4   ||
      (unsigned)OMNI_FS_LEAF_COUNT,                                                                                  // | || [C.1] OK_PRN5   ||
      (unsigned)OMNI_FS_COHERENT_STATES,                                                                             // | || [C.1] OK_PRN6   ||
      (unsigned)OMNI_FS_MASK_SPACE,                                                                                  // | || [C.1] OK_PRN7   ||
      (unsigned)OMNI_FS_SOVEREIGN_EXT_COUNT,                                                                         // | || [C.1] OK_PRN8   ||
      (unsigned)OMNI_FS_SPEC_TABLE_BYTES);                                                                           // | || [C.1] OK_PRN9   ||
  return 0;                                                                                                          // | || [C.1] OK_RET    ||
}                                                                                                                    // | || [C.1] END_MAIN  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 outcomes and couples Macro CPI- clarity with Micro -SI driver control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures CTest distinguishes partial 0:AWAIT holds from -1:ROLLBACK failures or NULL:HALT aborts.    | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 documents Double-Rail CPI-<->-SI & Triple-Rail reverse walk.        | || [C.2] DOC_HOW   ||
// || | - proceed_pos1  : +1:PROCEED  ( 7 staged passes 0x00..0x0F, Leaves 0..3 + Hub Cards & 6 C/C++ probes exit 0 )   | || [C.2] POS_1     ||
// || | - await_0       : 0:AWAIT     ( Partial stage 0x00..0x07 or fallback/Academy CoW holds calmly at 0:AWAIT )      | || [C.2] POS_2     ||
// || | - rollback_neg1 : -1:ROLLBACK ( Any ext, align, gen, OFD1, xattr, Cap48 or VFS5 table mismatch exits 1 )        | || [C.2] POS_3     ||
// || | - halt_null     : NULL:HALT   ( Static ABI pin, tripwire, W^X, CRC flip, DAG cycle or ROM write breach aborts ) | || [C.2] POS_4     ||
// || | - double_rail   : Macro CPI- (+1:CLEAR..NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) across Leaves 0..3+Hub.| || [C.2] DBL_RL    ||
// || | - triple_rail   : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler.         | || [C.2] TRP_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Driver Identity & Completion Latch | Z=0 RECORD ]---------------------------------+ || [C.3] RECORD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3, B.4] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                         | || [C.3] PC_REF    ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | BATONS=[ctest:floor4_fs, verify/playtest_abi.rs, tests/system/bedrock]        | || [C.3] PC_BAT    ||
/** @brief Canonical Track 0 Floor 4B standalone VaultFS probe identity matching Block 1 @id. */                     // | || [C.3] DOC_ID    ||
#define OMNI_C_FS_DRIVER_ID "omnicode.track0.tests.unit.bedrock.c_fs"                                                // | || [C.3] SEAL_ID   ||
/** @brief Compile-time standalone Floor 4B driver Block 5 completion latch (1 = sealed). */                         // | || [C.3] DOC_SL    ||
#define OMNI_C_FS_TEST_SEALED OMNI_U_CONST(1)                                                                        // | || [C.3] SEAL_FLAG ||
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
// ||   : WHY Everyday Builders: Prints one clear confirmation line once Floor 4B VaultFS extensions, 512B sectors,     : || [C.5] HUMAN     ||
// ||   :   CoW rollbacks, OFD1 rooms, Track 3 `.health` bytes & `+1:tov` write locks pass across 6 compilers.          : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Consumers: Returns exit 0 and TRACK0_C_FS_OK banner to CTest and Rust suites.       : || [C.5] ENGINE    ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 6 standards, 7 passes & Leaves 0..3 + Hub Cards clear.       : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR/CATCH:AWAIT; partial stage 0x00..0x07 or Academy CoW held calmly.     : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- THROW:ROLLBACK; ext, align, gen, OFD1, xattr, Cap48 or VFS5 fault exits 1.  : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; static pin, tripwire, W^X, CRC flip, DAG cycle or ROM aborts.    : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Jeremiah 44:30 (open:WEB) [C82.118[000-0]]                                               : || [C.5] THIRD_REF ||
// ||   :   "Thus says Yahweh, Behold, I will give Pharaoh Hophra king of Egypt into the hand of his enemies, and into  : || [C.5] THIRD_TXT ||
// ||   :    the hand of those who seek his life; as I gave Zedekiah king of Judah into the hand of Nebuchadnezzar      : || [C.5] THIRD_TX2 ||
// ||   :    king of Babylon, who was his enemy, and sought his life."                                                  : || [C.5] THIRD_TX3 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
