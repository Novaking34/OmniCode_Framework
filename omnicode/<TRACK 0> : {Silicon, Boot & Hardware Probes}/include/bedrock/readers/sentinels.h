// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 5 Dual Sentinels Reader   | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : Dual sentinels.toml & sentinels.tablet parser into SentinelTable & trace.  | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Floor 5 Leaf 1 model.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/readers/sentinels.h                | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.sentinels.reader.h                                                       | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 5 Polyglot C/C++ Dual Sentinels Parser (Bit 0x00001)                     | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | zero_heap_dual_reader                                                           | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <operational> [ c_header ] | Option A 143+1 LF = 144 B | Dual Sentinels Reader          | || [M.2] ONTOLOGY  ||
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
// || | @system        OmniCode Tryte5 Control Plane (`243..255` / `0xF3..0xFF`, Floor 5 Readers Limb 0x4000)           | || [M.4] SYSTEM    ||
// || | @role          Parse Both sentinels.toml & sentinels.tablet Into C/C++ SentinelTable & Provenance Trace         | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 5 Dual Reader)                          | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | ASM (masks) + C99/C11/C17/C23 + C++20/C++23 Freestanding | ALLOC_ZERO_HEAP           | || [M.5] PROFILE   ||
// || | @scale         O(N) single-pass TOML & .tablet scan across 4 bands & 13 sentinel slots; 8B cfg + 20B FC         | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_dual_reader | asm_safe                                              | || [EXT] FORMAT    ||
// || | @width_ladder  4 bands | 13 sentinels | 0x0F/0x7F masks | 8B cfg | 20B FC | 0x0501..0x0504                      | || [EXT] LADDER    ||
// || | @envelope      FLOOR5_SENTINELS | Limb 0x4000 | Bit 0x00001 | 0x0501..0x0504                                    | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:readers_sentinels subsystems:3 class:c_header floor:5 leaf:1            | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         mirrors: bedrock/readers/sentinels.rs | deps: prelude, scan, sentinels | out: readers/readers.h  | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100-col C/ASM active).              | || [M.6] INVAR 1   ||
// || |                2. Zero <stdio.h>/<stdlib.h>/<string.h>; ALLOC_ZERO_HEAP; OMNI_NULL pointer guards.              | || [M.6] INVAR 2   ||
// || |                3. Produces byte-identical SentinelTable across .toml, .tablet & table.h comparators.            | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Isaiah 30:8                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "Now go, write it before them in a table, and note it in a book, that it may be for the time to come..."    : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Proverbs 16:17                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "The highway of the upright is to depart from evil. He who keeps his way preserves his soul." [C69.90]      : || [Z:-1] LIGHT    ||
// ||   : @principle     Dual TOML and tablet sentinel readers enforce one unyielding truth                             : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:e715eef6c35179ce35383f77:8bdd88c55748a98d43aa5ba4290c9b855fd741ceb2551dcb      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Reads both sentinels.toml and sentinels.tablet into one verified control table so    : || [M.8] HUMAN     ||
// ||   :     fault codes and exit verdicts always match before any higher OS layer boots.                              : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Delegates token/band lookup to dispatch.h, vault stepping to scan/    : || [M.8] ENGINE    ||
// ||   :     vault.h, and equality checks to table.h with zero heap allocations or duplicate logic.                    : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 13-sentinel dual parity law & V2 seal locked; yielding Static Hemisphere X cleanly to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Guard, Masks, Bounds & Trace PODs                  || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Masks/Pins | O.4 Trace/Cfg/FC | O.5 Model | O.6 Gate || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 5 Sentinels Reader Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]-------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++20..23 + ASM Floor 5 dual sentinels reader.| || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Floor 0/2A/2B Firewall       : Includes prelude.h, scan/scan.h, sentinels/sentinels.h & extern "C".  | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Completeness masks (0x0F/0x7F), field bits, room pins & 0x0501..0504. | || [O.0] ITEM_3    ||
// || | - [O.4]    Trace, Cfg & Flight Card POD : Zero-heap trace POD + 8B cfg & 20B Flight Card PODs.                  | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Everyday + Systems dual-witness model & verified intake seal.         | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Canonical Header Guard | Z=0 THRESHOLD ]------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds @file docstring and canonical Floor 5 sentinels reader once-guard closed at EOF.              | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Safe standalone or via readers.h / bedrock.h while exposing ASM parser mask pins cleanly.           | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Defines OMNICODE_TRACK0_BEDROCK_READERS_SENTINELS_H outside !__ASSEMBLER__.                         | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 5 Dual .toml & .tablet Sentinels Reader (13 Tryte5 Sentinels). */                     // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_READERS_SENTINELS_H                                                                  // | || [O.1] GUARD     ||
/** @brief Header guard for Track 0 Floor 5 dual sentinels reader. */                                                // | || [O.1] DOC_GRD   ||
#define OMNICODE_TRACK0_BEDROCK_READERS_SENTINELS_H 1                                                              // ==| || [PIN] DEFINE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Intake Dependencies & Zero-Libc Firewall | Z=0 FIREWALL ]----------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls prelude.h (all modes) + scan/scan.h & sentinels/sentinels.h (!__ASSEMBLER__) + extern "C".    | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Zero libc headers; delegates T4/band lookup & table comparators strictly downward to Floor 2A/2B.   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Keeps ASM-safe prelude outside !__ASSEMBLER__ and opens extern "C" closed in Block 5 C.5.           | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] TIER3_PRE ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.2] C_GUARD   ||
#include "bedrock/scan/scan.h"                                                                                       // | || [O.2] TIER3_SCN ||
#include "bedrock/sentinels/sentinels.h"                                                                             // | || [O.2] TIER3_SNT ||
#ifdef __cplusplus                                                                                                   // | || [O.2] CPP_OPEN  ||
extern "C" {                                                                                                       // ==| || [O.2] EXTERN_C  ||
#endif                                                                                                               // | || [O.2] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] END_C     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Completeness Masks, Section States, Room Pins & 0x0501..0x0504 | Z=0 AXIOMS ]--------------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Pins 0x0F/0x7F masks, bit flags, room/col bounds, line clamp & Rank-0 error codes 0x0501..0x0504.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates all bare numeric literals > 1 from Block 3 and synchronizes ASM & C/C++ parser masks.    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Defines ASM-safe OMNI_U_CONST / integer pins verified in Block 4 A.1.                               | || [O.3] DOC_HOW   ||
/** @brief Immutable Rev 5 interface revision for Floor 5 sentinels reader. */                                       // | || [O.3] DOC_REV   ||
#define OMNI_SENTINELS_READER_INTERFACE_REV OMNI_U_CONST(5)                                                        // ==| || [PIN] REV=5     ||
/** @brief Bitmask proving all 4 [[bands]] fields (id, byte_min, byte_max, slot_count) arrived. */                   // | || [O.3] DOC_BMSK  ||
#define OMNI_SENT_BAND_FIELD_MASK OMNI_U_CONST(0x0F)                                                               // ==| || [O.3] BMSK      ||
/** @brief Bitmask proving all 7 [[sentinels]] fields arrived cleanly before flush. */                               // | || [O.3] DOC_EMSK  ||
#define OMNI_SENT_ENTRY_FIELD_MASK OMNI_U_CONST(0x7F)                                                              // ==| || [O.3] EMSK      ||
/** @brief TOML section state when scanning outside [tryte5], [[bands]], and [[sentinels]]. */                       // | || [O.3] DOC_SO    ||
#define OMNI_SENT_TOML_SEC_OTHER 0                                                                                   // | || [O.3] SEC_OTHER ||
/** @brief TOML section state while scanning [tryte5] radix bounds. */                                               // | || [O.3] DOC_ST    ||
#define OMNI_SENT_TOML_SEC_TRYTE5 1                                                                                  // | || [O.3] SEC_TRYT5 ||
/** @brief TOML section state while accumulating one [[bands]] record. */                                            // | || [O.3] DOC_SB    ||
#define OMNI_SENT_TOML_SEC_BANDS 2                                                                                   // | || [O.3] SEC_BANDS ||
/** @brief TOML section state while accumulating one [[sentinels]] record. */                                        // | || [O.3] DOC_SS    ||
#define OMNI_SENT_TOML_SEC_SENTINELS 3                                                                               // | || [O.3] SEC_SENTS ||
/** @brief Hoisted field bits, line clamp & room/col coordinates (no bare literals in Body). */                      // | || [O.3] DOC_BITS  ||
#define OMNI_SENT_LINE_CLAMP_U16 OMNI_U_CONST(65535)                                                                 // | || [PIN] LN_CLMP   ||
#define OMNI_SENT_BIT_F0 OMNI_U_CONST(0x01)                                                                          // | || [PIN] BF_01     ||
#define OMNI_SENT_BIT_F1 OMNI_U_CONST(0x02)                                                                          // | || [PIN] BF_02     ||
#define OMNI_SENT_BIT_F2 OMNI_U_CONST(0x04)                                                                          // | || [PIN] BF_04     ||
#define OMNI_SENT_BIT_F3 OMNI_U_CONST(0x08)                                                                          // | || [PIN] BF_08     ||
#define OMNI_SENT_BIT_F4 OMNI_U_CONST(0x10)                                                                          // | || [PIN] BF_10     ||
#define OMNI_SENT_BIT_F5 OMNI_U_CONST(0x20)                                                                          // | || [PIN] BF_20     ||
#define OMNI_SENT_BIT_F6 OMNI_U_CONST(0x40)                                                                          // | || [PIN] BF_40     ||
#define OMNI_SENT_BLK_OPEN OMNI_U_CONST(2)                                                                           // | || [PIN] BLK_2     ||
#define OMNI_SENT_BLK_BODY OMNI_U_CONST(3)                                                                           // | || [PIN] BLK_3     ||
#define OMNI_SENT_RMIN_HDR OMNI_U_CONST(2)                                                                           // | || [PIN] RM_2      ||
#define OMNI_SENT_RMIN_BANDS OMNI_U_CONST(3)                                                                         // | || [PIN] RM_3      ||
#define OMNI_SENT_RMIN_MAX OMNI_U_CONST(4)                                                                           // | || [PIN] RM_4      ||
#define OMNI_SENT_COLS_HDR OMNI_U_CONST(2)                                                                           // | || [PIN] CL_2      ||
#define OMNI_SENT_COLS_BAND OMNI_U_CONST(4)                                                                          // | || [PIN] CL_4      ||
#define OMNI_SENT_COLS_ROW5 OMNI_U_CONST(5)                                                                          // | || [PIN] CL_5      ||
#define OMNI_SENT_COLS_ROW6 OMNI_U_CONST(6)                                                                          // | || [PIN] CL_6      ||
#define OMNI_SENT_COL_SYM OMNI_U_CONST(2)                                                                            // | || [PIN] CI_2      ||
#define OMNI_SENT_COL_MAC OMNI_U_CONST(3)                                                                            // | || [PIN] CI_3      ||
#define OMNI_SENT_COL_REC OMNI_U_CONST(4)                                                                            // | || [PIN] CI_4      ||
#define OMNI_READERS_ERR_SENTINELS_VOID_REV OMNI_U_CONST(0x0501)                                                     // | || [ERR] 0x0501    ||
#define OMNI_READERS_ERR_SENTINELS_WX_HALT OMNI_U_CONST(0x0502)                                                      // | || [ERR] 0x0502    ||
#define OMNI_READERS_ERR_SENTINELS_BOUNDS OMNI_U_CONST(0x0503)                                                       // | || [ERR] 0x0503    ||
#define OMNI_READERS_ERR_SENTINELS_PARITY OMNI_U_CONST(0x0504)                                                       // | || [ERR] 0x0504    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Read-Provenance Trace, 8B Cfg & 20B Flight Card PODs (!__ASSEMBLER__) | Z=0 SURFACE ]------------------+ || [O.4] SURFACE   ||
// || | DOC: WHAT - Defines omnicode_sentinel_trace_t, zero-init helper, 8B cfg & 20B Flight Card PODs.                 | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Tracks exact TOML & .tablet line/room provenance with zero heap allocation and Rev 5 POD parity.    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Guarded by !__ASSEMBLER__; verified by OMNI_STATIC_ASSERT calipers in Block 4 A.1.                  | || [O.4] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4] C_GUARD   ||
/** @brief Zero-heap trace storing source spans for Tryte5, 4 bands & 13 sentinels. */                               // | || [O.4] DOC_TRC   ||
struct omnicode_sentinel_trace {                                                                                     // | || [O.4] ST_TRC    ||
  uint8_t format;                                                                                                    // | || [O.4] TRC_FMT   ||
  uint16_t lines_scanned;                                                                                            // | || [O.4] TRC_LINES ||
  omnicode_source_origin_t header_origin;                                                                            // | || [O.4] TRC_HDR   ||
  omnicode_source_origin_t band_origins[OMNI_TRYTE5_BAND_COUNT];                                                     // | || [O.4] TRC_BNDS  ||
  omnicode_source_origin_t entry_origins[OMNI_TRYTE5_SENTINEL_COUNT];                                                // | || [O.4] TRC_ENTS  ||
};                                                                                                                   // | || [O.4] TRC_END   ||
typedef struct omnicode_sentinel_trace omnicode_sentinel_trace_t;                                                    // | || [O.4] TD_TRC    ||
/** @brief Portable 8B Floor 5 sentinels reader policy card POD (2B align, 0 pad). */                                // | || [O.4] DOC_CFG   ||
typedef struct omnicode_sentinels_reader_cfg {                                                                       // | || [O.4] ST_CFG    ||
  uint16_t interface_rev;   /**< Pinned Rev 5 ABI interface revision (bytes 0..1). */                                // | || [POD] CF_REV    ||
  uint8_t band_count;       /**< Expected Tryte5 bands = 4 (byte 2). */                                              // | || [POD] CF_BND    ||
  uint8_t sentinel_count;   /**< Expected Tryte5 sentinels = 13 (byte 3). */                                         // | || [POD] CF_SNT    ||
  uint8_t band_mask;        /**< Expected [[bands]] mask 0x0F (byte 4). */                                           // | || [POD] CF_BMSK   ||
  uint8_t entry_mask;       /**< Expected [[sentinels]] mask 0x7F (byte 5). */                                       // | || [POD] CF_EMSK   ||
  uint8_t enforce_wx_halt;  /**< Mandatory W^X lock == 1 (byte 6). */                                                // | || [POD] CF_WX     ||
  uint8_t reserved_pad;     /**< Zero-initialized ABI pad byte (byte 7). */                                          // | || [POD] CF_PAD    ||
} omnicode_sentinels_reader_cfg_t;                                                                                 // ==| || [POD] END_CFG   ||
/** @brief Portable 20B Floor 5 sentinels reader Flight Card POD (4B align, 0 pad). */                               // | || [O.4] DOC_FC    ||
typedef struct omnicode_sentinels_reader_flight_card {                                                               // | || [O.4] ST_FC     ||
  uint32_t interface_rev;   /**< Interface rev pinned at 5 (bytes 0..3). */                                          // | || [FC] REV        ||
  uint16_t sentinel_count;  /**< Verified sentinel count = 13 (bytes 4..5). */                                       // | || [FC] SCNT       ||
  uint16_t last_err;        /**< Exact Rank-0 error 0x0501..0x0504 or 0 (bytes 6..7). */                             // | || [FC] ERR        ||
  uint8_t band_count;       /**< Verified band count = 4 (byte 8). */                                                // | || [FC] BCNT       ||
  uint8_t wx_locked;        /**< W^X lock active == 1 (byte 9). */                                                   // | || [FC] WX         ||
  uint8_t source;           /**< Provenance tag 0..3 (byte 10). */                                                   // | || [FC] SRC        ||
  uint8_t commit_ok;        /**< Commit latch 1=pass, 0=refused (byte 11). */                                        // | || [FC] CMT        ||
  int8_t sec1_verify;       /**< Block 4 A.1 caliper verdict (byte 12). */                                           // | || [FC] S1         ||
  int8_t sec2_validate;     /**< Block 4 A.2 self-audit verdict (byte 13). */                                        // | || [FC] S2         ||
  int8_t sec3_triad;        /**< Block 4 A.3 triad gate verdict (byte 14). */                                        // | || [FC] S3         ||
  int8_t sec4_emerge;       /**< Block 4 A.4 emergence verdict (byte 15). */                                         // | || [FC] S4         ||
  int8_t macro_cpi;         /**< Macro CPI- clarity (+1/0/-1/-2, byte 16). */                                        // | || [FC] MAC        ||
  int8_t micro_si;          /**< Micro -SI control (+1/0/-1/-2, byte 17). */                                         // | || [FC] MIC        ||
  int8_t final_t4;          /**< Composite meet(macro, micro) (byte 18). */                                          // | || [FC] FIN        ||
  uint8_t baton_mask;       /**< Floor 5 sentinels bit 0x01 (byte 19). */                                            // | || [FC] BTN        ||
} omnicode_sentinels_reader_flight_card_t;                                                                         // ==| || [FC] END_FC     ||
/** @brief Zero-initializes a sentinel provenance trace stamped with source fmt. */                                  // | || [O.4] DOC_TZERO ||
static inline void omni_sentinel_trace_zero(                                                                         // | || [O.4] FN_TZ1    ||
    omnicode_sentinel_trace_t *t, uint8_t fmt) OMNI_NOEXCEPT {                                                       // | || [O.4] FN_TZ2    ||
  size_t i = 0U;                                                                                                     // | || [O.4] TZ_I      ||
  if (t == OMNI_NULL) { return; }                                                                                    // | || [O.4] TZ_NULL   ||
  t->format = fmt;                                                                                                   // | || [O.4] TZ_FMT    ||
  t->lines_scanned = 0U;                                                                                             // | || [O.4] TZ_LINES  ||
  t->header_origin = omni_origin_empty(fmt);                                                                         // | || [O.4] TZ_HDR    ||
  for (i = 0U; i < OMNI_TRYTE5_BAND_COUNT; ++i) { t->band_origins[i] = omni_origin_empty(fmt); }                     // | || [O.4] TZ_BLP    ||
  for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                                // | || [O.4] TZ_ELP    ||
    t->entry_origins[i] = omni_origin_empty(fmt);                                                                    // | || [O.4] TZ_ENT    ||
  }                                                                                                                  // | || [O.4] TZ_EEND   ||
}                                                                                                                    // | || [O.4] END_TZERO ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4] END_NOASM ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Treats both sentinels.toml and sentinels.tablet as two independent witnesses that      : || [O.5] HUMAN     ||
// ||   :   must spell the exact same 13 fault codes and 0xFF anchor without missing a single field.                    : || [O.5] HUMAN2    ||
// ||   : For Systems Programmers & Architects: Completeness masks (0x0F / 0x7F), TabletVaultCursor stepping, and       : || [O.5] ENGINE    ||
// ||   :   lower-layer delegation keep TOML == Tablet == table.h SentinelTable with zero dynamic heap memory.          : || [O.5] ENGINE2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] PROMISE1  ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | floor=5 | no_leak=true                       : || [O.6] PROMISE2  ||
// ||   : Dependencies, field masks, and trace/cfg/FC PODs anchored cleanly; yielding custody to Block 3 dual parsers.  : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Decoders & Dual Sentinels Readers                          || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Map | [B.1] Decoders/Flush | [B.2] TOML Reader | [B.3] Tablet Reader | [B.4] WHY                || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Body Map (class=c_header | B.0 -> B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 COGS ]--------------+ || [B.0] Z=0 BOX   ||
// || | - [class]  c_header            : Pure freestanding zero-heap Floor 5 dual sentinels parser.                     | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Decoders/Fl : T4/band adapters, validation & TOML band/entry flush helpers cleanly.          | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> TOML Reader : Single-pass sentinels.toml reader emitting SentinelTable & trace.              | || [B.0] COG_2     ||
// || | - [B.3] {Circle}   .tablet Rdr : TabletVaultCursor 5-Block/W^X geometric reader cleanly.                        | || [B.0] COG_3     ||
// || | - [B.4] {Circle}   WHY/Handoff : Table equality delegation to table.h & @body_contract (subsystems=3).          | || [B.0] COG_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] Verdict/Band Adapters, Table Validation & Flush Cogs | Z=0 COGS ]-----------------------------+ || [B.1] Z=0 BOX   ||
// || | DOC: WHAT - Wraps dispatch.h T4/band decoders, table.h validator & TOML band/entry flush accumulators.          | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees every [[bands]] and [[sentinels]] record arrives with full 0x0F/0x7F bitmasks.           | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Delegates byte lookup to Floor 2A dispatch.h and guards duplicate or OOB slots cleanly.             | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: T4/Band Adapters, Table Validation & TOML Band/Entry Flush Helpers ]------------------------------- | || [B.1.1] COGS    ||
/** @brief Parses T4 verdict token string ("NULL:HALT".."+1:PROCEED") via dispatch.h cleanly. */                     // | || [B.1] DOC_T4P   ||
OMNI_NODISCARD static inline bool omni_parse_t4_token(omni_slice_t s, uint8_t *out) OMNI_NOEXCEPT {                  // | || [B.1] FN_T4P    ||
  if (s.ptr == OMNI_NULL || out == OMNI_NULL) { return false; }                                                      // | || [B.1] T4_NULL   ||
  return omni_parse_t4_token_bytes(s.ptr, s.len, out);                                                               // | || [B.1] T4_DELEG  ||
}                                                                                                                    // | || [B.1] END_T4P   ||
/** @brief Parses schema sentinel sub-band identifier string via dispatch.h cleanly. */                              // | || [B.1] DOC_BID   ||
OMNI_NODISCARD static inline bool omni_parse_band_id(omni_slice_t s, uint8_t *out) OMNI_NOEXCEPT {                   // | || [B.1] FN_BID    ||
  if (s.ptr == OMNI_NULL || out == OMNI_NULL) { return false; }                                                      // | || [B.1] BID_NULL  ||
  return omni_parse_band_id_bytes(s.ptr, s.len, out);                                                                // | || [B.1] BID_DELEG ||
}                                                                                                                    // | || [B.1] END_BID   ||
/** @brief Delegates full SentinelTable invariant validation cleanly to sentinels.h. */                              // | || [B.1] DOC_VALC  ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_validate_sentinel_table_c(                               // | || [B.1] FN_VALC   ||
    const omnicode_sentinel_table_t *t) OMNI_NOEXCEPT {                                                              // | || [B.1] VLC_P1    ||
  return omni_sentinel_table_is_valid(t) ? OMNI_SCAN_OK : OMNI_SCAN_ERR_PARITY;                                      // | || [B.1] VLC_RET   ||
}                                                                                                                    // | || [B.1] END_VALC  ||
/** @brief Flushes one completed [[bands]] accumulator into table and trace cleanly. */                              // | || [B.1] DOC_FLB   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_sent_flush_band(                                         // | || [B.1] FN_FLB    ||
    const omnicode_sentinel_band_spec_t *bcur, uint8_t bmask, omnicode_source_origin_t borig,                        // | || [B.1] FLB_P1    ||
    bool bands_seen[OMNI_TRYTE5_BAND_COUNT], omnicode_sentinel_table_t *out,                                         // | || [B.1] FLB_P2    ||
    omnicode_sentinel_trace_t *trace) OMNI_NOEXCEPT {                                                                // | || [B.1] FLB_P3    ||
  if (bcur == OMNI_NULL || bands_seen == OMNI_NULL || out == OMNI_NULL || trace == OMNI_NULL) {                      // | || [B.1] FLB_NUL1  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.1] FLB_RET0  ||
  }                                                                                                                  // | || [B.1] FLB_ENDN  ||
  if (bmask != (uint8_t)OMNI_SENT_BAND_FIELD_MASK ||                                                                 // | || [B.1] FLB_CHK1  ||
      bcur->band >= OMNI_TRYTE5_BAND_COUNT || bands_seen[bcur->band]) {                                              // | || [B.1] FLB_CHK2  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.1] FLB_ERR   ||
  }                                                                                                                  // | || [B.1] FLB_E1    ||
  bands_seen[bcur->band] = true;                                                                                     // | || [B.1] FLB_MARK  ||
  out->bands[bcur->band] = *bcur;                                                                                    // | || [B.1] FLB_COPY  ||
  trace->band_origins[bcur->band] = borig;                                                                           // | || [B.1] FLB_ORIG  ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.1] FLB_OK    ||
}                                                                                                                    // | || [B.1] END_FLB   ||
/** @brief Flushes one completed [[sentinels]] accumulator into table and trace cleanly. */                          // | || [B.1] DOC_FLE   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_sent_flush_entry(                                        // | || [B.1] FN_FLE    ||
    const omnicode_sentinel_spec_t *scur, uint8_t smask, uint8_t shex,                                               // | || [B.1] FLE_P1    ||
    omnicode_source_origin_t sorig, bool sents_seen[OMNI_TRYTE5_SENTINEL_COUNT],                                     // | || [B.1] FLE_P2    ||
    omnicode_sentinel_table_t *out, omnicode_sentinel_trace_t *trace) OMNI_NOEXCEPT {                                // | || [B.1] FLE_P3    ||
  size_t slot = 0U;                                                                                                  // | || [B.1] FLE_SLOT  ||
  if (scur == OMNI_NULL || sents_seen == OMNI_NULL || out == OMNI_NULL || trace == OMNI_NULL) {                      // | || [B.1] FLE_NUL1  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.1] FLE_RET0  ||
  }                                                                                                                  // | || [B.1] FLE_ENDN  ||
  if (smask != (uint8_t)OMNI_SENT_ENTRY_FIELD_MASK || scur->byte_dec != shex ||                                      // | || [B.1] FLE_CHK1  ||
      scur->byte_dec < (uint8_t)OMNI_TRYTE5_SENTINEL_MIN) {                                                          // | || [B.1] FLE_CHK2  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.1] FLE_ERR1  ||
  }                                                                                                                  // | || [B.1] FLE_E1    ||
  slot = (size_t)(scur->byte_dec - (uint8_t)OMNI_TRYTE5_SENTINEL_MIN);                                               // | || [B.1] FLE_SIDX  ||
  if (slot >= OMNI_TRYTE5_SENTINEL_COUNT || sents_seen[slot]) { return OMNI_SCAN_ERR_PARITY; }                       // | || [B.1] FLE_CHK3  ||
  sents_seen[slot] = true;                                                                                           // | || [B.1] FLE_MARK  ||
  out->entries[slot] = *scur;                                                                                        // | || [B.1] FLE_COPY  ||
  trace->entry_origins[slot] = sorig;                                                                                // | || [B.1] FLE_ORIG  ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.1] FLE_OK    ||
}                                                                                                                    // | || [B.1] END_FLE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Single-Pass sentinels.toml Reader | Z=0 COGS ]----------------------------------------------+ || [B.2] Z=0 BOX   ||
// || | DOC: WHAT - Scans [tryte5], 4 [[bands]] & 13 [[sentinels]] into omnicode_sentinel_table_t + trace.              | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Rejects missing fields, duplicate slots or hex/dec drift in one zero-heap streaming pass.           | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Uses O.3 field bitmasks and validates the finished table via omni_validate_sentinel_table_c().      | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Single-Pass sentinels.toml Stream Reader With Optional Trace ]------------------------------------- | || [B.2.1] TOML    ||
/** @brief Parses sentinels.toml into out and optional trace_out with zero heap allocation. */                       // | || [B.2] DOC_TOMLT ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_sentinels_toml_with_trace(                         // | || [B.2] FN_TOMLT  ||
    const char *buf, size_t len, omnicode_sentinel_table_t *out,                                                     // | || [B.2] TM_P1     ||
    omnicode_sentinel_trace_t *trace_out) OMNI_NOEXCEPT {                                                            // | || [B.2] TM_P2     ||
  size_t cursor = 0U;                                                                                                // | || [B.2] TM_CUR    ||
  size_t line_no = 0U;                                                                                               // | || [B.2] TM_LNO    ||
  omni_slice_t line;                                                                                                 // | || [B.2] TM_LINE   ||
  int sec = OMNI_SENT_TOML_SEC_OTHER;                                                                                // | || [B.2] TM_SEC    ||
  bool band_open = false;                                                                                            // | || [B.2] TM_BOPEN  ||
  bool sent_open = false;                                                                                            // | || [B.2] TM_SOPEN  ||
  bool bands_seen[OMNI_TRYTE5_BAND_COUNT] = {false, false, false, false};                                            // | || [B.2] TM_BSEEN  ||
  bool sents_seen[OMNI_TRYTE5_SENTINEL_COUNT] = {false};                                                             // | || [B.2] TM_SSEEN  ||
  omnicode_sentinel_band_spec_t bcur = {0U, 0U, 0U, 0U};                                                             // | || [B.2] TM_BCUR   ||
  uint8_t bmask = 0U;                                                                                                // | || [B.2] TM_BMASK  ||
  omnicode_sentinel_spec_t scur;                                                                                     // | || [B.2] TM_SCUR   ||
  uint8_t smask = 0U;                                                                                                // | || [B.2] TM_SMASK  ||
  uint8_t shex = 0U;                                                                                                 // | || [B.2] TM_SHEX   ||
  omnicode_sentinel_trace_t trace;                                                                                   // | || [B.2] TM_TRACE  ||
  omnicode_source_origin_t borig = omni_origin_empty((uint8_t)OMNI_FMT_TOML);                                        // | || [B.2] TM_BORIG  ||
  omnicode_source_origin_t sorig = omni_origin_empty((uint8_t)OMNI_FMT_TOML);                                        // | || [B.2] TM_SORIG  ||
  enum omnicode_scan_status vst;                                                                                     // | || [B.2] TM_VST    ||
  size_t i = 0U;                                                                                                     // | || [B.2] TM_I      ||
  const size_t ln_cap = (size_t)OMNI_SENT_LINE_CLAMP_U16;                                                            // | || [B.2] TM_LCAP   ||
  if (!omni_validate_ascii_span(buf, len) || out == OMNI_NULL) { return OMNI_SCAN_ERR_PARITY; }                      // | || [B.2] TM_NULL   ||
  omni_sentinel_table_zero(out);                                                                                     // | || [B.2] TM_ZOUT   ||
  omni_sentinel_trace_zero(&trace, (uint8_t)OMNI_FMT_TOML);                                                          // | || [B.2] TM_ZTRC   ||
  trace.header_origin.zone = (uint8_t)OMNI_ZONE_TOML_SECTION;                                                        // | || [B.2] TM_HZONE  ||
  omni_set_sentinel_entry(&scur, 0U, 0U, OMNI_NULL, OMNI_NULL, 0U, false);                                           // | || [B.2] TM_ZSCUR  ||
  while (omni_next_line(buf, len, &cursor, &line)) {                                                                 // | || [B.2] TM_LOOP   ||
    omni_slice_t k;                                                                                                  // | || [B.2] TM_KEY    ||
    omni_slice_t v;                                                                                                  // | || [B.2] TM_VAL    ||
    omni_slice_t uq;                                                                                                 // | || [B.2] TM_UQ     ||
    line_no += 1U;                                                                                                   // | || [B.2] TM_LINC   ||
    trace.lines_scanned = (line_no > ln_cap) ? (uint16_t)ln_cap : (uint16_t)line_no;                                 // | || [B.2] TM_LSCAN  ||
    line = omni_strip_toml_comment(line);                                                                            // | || [B.2] TM_STRIP  ||
    if (line.len == 0U) { continue; }                                                                                // | || [B.2] TM_EMP    ||
    if (line.ptr[0] == '[' && line.ptr[line.len - 1U] == ']') {                                                      // | || [B.2] TM_HDR    ||
      if (band_open) {                                                                                               // | || [B.2] TM_BF1    ||
        if (omni_sent_flush_band(&bcur, bmask, borig, bands_seen, out, &trace) != OMNI_SCAN_OK) {                    // | || [B.2] TM_BF1C1  ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.2] TM_BF1R   ||
        }                                                                                                            // | || [B.2] TM_BF1E   ||
        band_open = false;                                                                                           // | || [B.2] TM_BF1CL  ||
      }                                                                                                              // | || [B.2] TM_EBF1   ||
      if (sent_open) {                                                                                               // | || [B.2] TM_SF1    ||
        if (omni_sent_flush_entry(&scur, smask, shex, sorig, sents_seen, out, &trace) !=                             // | || [B.2] TM_SF1C1  ||
            OMNI_SCAN_OK) {                                                                                          // | || [B.2] TM_SF1C2  ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.2] TM_SF1R   ||
        }                                                                                                            // | || [B.2] TM_SF1E   ||
        sent_open = false;                                                                                           // | || [B.2] TM_SF1CL  ||
      }                                                                                                              // | || [B.2] TM_ESF1   ||
      if (omni_slice_eq(line, "[tryte5]")) {                                                                         // | || [B.2] TM_ST5    ||
        sec = OMNI_SENT_TOML_SEC_TRYTE5;                                                                             // | || [B.2] TM_SET5   ||
        trace.header_origin = omni_origin_toml(line_no, line_no);                                                    // | || [B.2] TM_OR5    ||
      } else if (omni_slice_eq(line, "[[bands]]")) {                                                                 // | || [B.2] TM_SBN    ||
        sec = OMNI_SENT_TOML_SEC_BANDS;                                                                              // | || [B.2] TM_SEBN   ||
        band_open = true;                                                                                            // | || [B.2] TM_BOP    ||
        bmask = 0U;                                                                                                  // | || [B.2] TM_BMSK0  ||
        borig = omni_origin_toml(line_no, line_no);                                                                  // | || [B.2] TM_BOR    ||
      } else if (omni_slice_eq(line, "[[sentinels]]")) {                                                             // | || [B.2] TM_SSN    ||
        sec = OMNI_SENT_TOML_SEC_SENTINELS;                                                                          // | || [B.2] TM_SESN   ||
        sent_open = true;                                                                                            // | || [B.2] TM_SOP    ||
        smask = 0U;                                                                                                  // | || [B.2] TM_SMSK0  ||
        shex = 0U;                                                                                                   // | || [B.2] TM_SHEX0  ||
        sorig = omni_origin_toml(line_no, line_no);                                                                  // | || [B.2] TM_SOR    ||
        omni_set_sentinel_entry(&scur, 0U, 0U, OMNI_NULL, OMNI_NULL, 0U, false);                                     // | || [B.2] TM_SCRST  ||
      } else {                                                                                                       // | || [B.2] TM_SOTH   ||
        sec = OMNI_SENT_TOML_SEC_OTHER;                                                                              // | || [B.2] TM_SEOT   ||
      }                                                                                                              // | || [B.2] TM_EHDR   ||
      continue;                                                                                                      // | || [B.2] TM_CONT2  ||
    }                                                                                                                // | || [B.2] TM_EHDIF  ||
    if (!omni_split_once_char(line, '=', &k, &v)) { continue; }                                                      // | || [B.2] TM_KVSP   ||
    k = omni_slice_trim(k);                                                                                          // | || [B.2] TM_KTRM   ||
    v = omni_slice_trim(v);                                                                                          // | || [B.2] TM_VTRM   ||
    if (sec == OMNI_SENT_TOML_SEC_TRYTE5) {                                                                          // | || [B.2] TM_C1     ||
      omni_origin_record_line(&trace.header_origin, line_no);                                                        // | || [B.2] TM_C1REC  ||
      if (omni_slice_eq(k, "trits_per_tryte") && !omni_parse_u8_slice(v, &out->trits_per_tryte)) {                   // | || [B.2] TM_T1A    ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_T1R    ||
      } else if (omni_slice_eq(k, "radix_states") && !omni_parse_u16_slice(v, &out->radix_states)) {                 // | || [B.2] TM_T2A    ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_T2R    ||
      } else if (omni_slice_eq(k, "data_byte_min") &&                                                                // | || [B.2] TM_T3A    ||
                 !omni_parse_u8_slice(v, &out->data_byte_min)) {                                                     // | || [B.2] TM_T3B    ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_T3R    ||
      } else if (omni_slice_eq(k, "data_byte_max") &&                                                                // | || [B.2] TM_T4A    ||
                 !omni_parse_u8_slice(v, &out->data_byte_max)) {                                                     // | || [B.2] TM_T4B    ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_T4R    ||
      } else if (omni_slice_eq(k, "sentinel_byte_min") &&                                                            // | || [B.2] TM_T5A    ||
                 !omni_parse_u8_slice(v, &out->sentinel_byte_min)) {                                                 // | || [B.2] TM_T5B    ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_T5R    ||
      } else if (omni_slice_eq(k, "sentinel_byte_max") &&                                                            // | || [B.2] TM_T6A    ||
                 !omni_parse_u8_slice(v, &out->sentinel_byte_max)) {                                                 // | || [B.2] TM_T6B    ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_T6R    ||
      } else if (omni_slice_eq(k, "binary_bridge_trits_per_byte") &&                                                 // | || [B.2] TM_T7A    ||
                 !omni_parse_u8_slice(v, &out->binary_bridge_trits)) {                                               // | || [B.2] TM_T7B    ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_T7R    ||
      } else if (omni_slice_eq(k, "binary_bridge_states") &&                                                         // | || [B.2] TM_T8A    ||
                 !omni_parse_u16_slice(v, &out->binary_bridge_states)) {                                             // | || [B.2] TM_T8B    ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_T8R    ||
      }                                                                                                              // | || [B.2] TM_EC1K   ||
    } else if (sec == OMNI_SENT_TOML_SEC_BANDS) {                                                                    // | || [B.2] TM_C2     ||
      omni_origin_record_line(&borig, line_no);                                                                      // | || [B.2] TM_C2REC  ||
      if (omni_slice_eq(k, "id")) {                                                                                  // | || [B.2] TM_B1     ||
        if (!omni_unquote_toml(v, &uq) || !omni_parse_band_id(uq, &bcur.band)) {                                     // | || [B.2] TM_B1C    ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.2] TM_B1R    ||
        }                                                                                                            // | || [B.2] TM_B1E    ||
        bmask |= (uint8_t)OMNI_SENT_BIT_F0;                                                                          // | || [B.2] TM_B1M    ||
      } else if (omni_slice_eq(k, "byte_min")) {                                                                     // | || [B.2] TM_B2     ||
        if (!omni_parse_u8_slice(v, &bcur.byte_min)) { return OMNI_SCAN_ERR_PARITY; }                                // | || [B.2] TM_B2C    ||
        bmask |= (uint8_t)OMNI_SENT_BIT_F1;                                                                          // | || [B.2] TM_B2M    ||
      } else if (omni_slice_eq(k, "byte_max")) {                                                                     // | || [B.2] TM_B3     ||
        if (!omni_parse_u8_slice(v, &bcur.byte_max)) { return OMNI_SCAN_ERR_PARITY; }                                // | || [B.2] TM_B3C    ||
        bmask |= (uint8_t)OMNI_SENT_BIT_F2;                                                                          // | || [B.2] TM_B3M    ||
      } else if (omni_slice_eq(k, "slot_count")) {                                                                   // | || [B.2] TM_B4     ||
        if (!omni_parse_u8_slice(v, &bcur.slot_count)) { return OMNI_SCAN_ERR_PARITY; }                              // | || [B.2] TM_B4C    ||
        bmask |= (uint8_t)OMNI_SENT_BIT_F3;                                                                          // | || [B.2] TM_B4M    ||
      }                                                                                                              // | || [B.2] TM_EC2K   ||
    } else if (sec == OMNI_SENT_TOML_SEC_SENTINELS) {                                                                // | || [B.2] TM_C3     ||
      omni_origin_record_line(&sorig, line_no);                                                                      // | || [B.2] TM_C3REC  ||
      if (omni_slice_eq(k, "byte_dec")) {                                                                            // | || [B.2] TM_S1     ||
        if (!omni_parse_u8_slice(v, &scur.byte_dec)) { return OMNI_SCAN_ERR_PARITY; }                                // | || [B.2] TM_S1C    ||
        smask |= (uint8_t)OMNI_SENT_BIT_F0;                                                                          // | || [B.2] TM_S1M    ||
      } else if (omni_slice_eq(k, "byte_hex")) {                                                                     // | || [B.2] TM_S2     ||
        if (!omni_unquote_toml(v, &uq) || !omni_parse_hex_u8_slice(uq, &shex)) {                                     // | || [B.2] TM_S2C    ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.2] TM_S2R    ||
        }                                                                                                            // | || [B.2] TM_S2E    ||
        smask |= (uint8_t)OMNI_SENT_BIT_F1;                                                                          // | || [B.2] TM_S2M    ||
      } else if (omni_slice_eq(k, "band")) {                                                                         // | || [B.2] TM_S3     ||
        if (!omni_unquote_toml(v, &uq) || !omni_parse_band_id(uq, &scur.band)) {                                     // | || [B.2] TM_S3C    ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.2] TM_S3R    ||
        }                                                                                                            // | || [B.2] TM_S3E    ||
        smask |= (uint8_t)OMNI_SENT_BIT_F2;                                                                          // | || [B.2] TM_S3M    ||
      } else if (omni_slice_eq(k, "symbol")) {                                                                       // | || [B.2] TM_S4     ||
        if (!omni_unquote_toml(v, &uq)) { return OMNI_SCAN_ERR_BOUNDS; }                                             // | || [B.2] TM_S4C    ||
        scur.symbol_len = omni_copy_slice_fixed(scur.symbol, OMNI_SENTINEL_SYMBOL_CAP, uq);                          // | || [B.2] TM_S4CP   ||
        if (scur.symbol_len == 0U) { return OMNI_SCAN_ERR_BOUNDS; }                                                  // | || [B.2] TM_S4Z    ||
        smask |= (uint8_t)OMNI_SENT_BIT_F3;                                                                          // | || [B.2] TM_S4M    ||
      } else if (omni_slice_eq(k, "c_macro")) {                                                                      // | || [B.2] TM_S5     ||
        if (!omni_unquote_toml(v, &uq)) { return OMNI_SCAN_ERR_BOUNDS; }                                             // | || [B.2] TM_S5C    ||
        scur.c_macro_len = omni_copy_slice_fixed(scur.c_macro, OMNI_SENTINEL_MACRO_CAP, uq);                         // | || [B.2] TM_S5CP   ||
        if (scur.c_macro_len == 0U) { return OMNI_SCAN_ERR_BOUNDS; }                                                 // | || [B.2] TM_S5Z    ||
        smask |= (uint8_t)OMNI_SENT_BIT_F4;                                                                          // | || [B.2] TM_S5M    ||
      } else if (omni_slice_eq(k, "t4_state")) {                                                                     // | || [B.2] TM_S6     ||
        if (!omni_unquote_toml(v, &uq) || !omni_parse_t4_token(uq, &scur.t4_state)) {                                // | || [B.2] TM_S6C    ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.2] TM_S6R    ||
        }                                                                                                            // | || [B.2] TM_S6E    ||
        smask |= (uint8_t)OMNI_SENT_BIT_F5;                                                                          // | || [B.2] TM_S6M    ||
      } else if (omni_slice_eq(k, "recoverable")) {                                                                  // | || [B.2] TM_S7     ||
        if (!omni_parse_bool_slice(v, &scur.recoverable)) { return OMNI_SCAN_ERR_PARITY; }                           // | || [B.2] TM_S7C    ||
        smask |= (uint8_t)OMNI_SENT_BIT_F6;                                                                          // | || [B.2] TM_S7M    ||
      }                                                                                                              // | || [B.2] TM_EC3K   ||
    }                                                                                                                // | || [B.2] TM_ESEC   ||
  }                                                                                                                  // | || [B.2] TM_ENDLP  ||
  if (band_open &&                                                                                                   // | || [B.2] TM_EOFB   ||
      omni_sent_flush_band(&bcur, bmask, borig, bands_seen, out, &trace) != OMNI_SCAN_OK) {                          // | || [B.2] TM_EOFB1  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.2] TM_EOFBR  ||
  }                                                                                                                  // | || [B.2] TM_EOFBE  ||
  if (sent_open &&                                                                                                   // | || [B.2] TM_EOFS   ||
      omni_sent_flush_entry(&scur, smask, shex, sorig, sents_seen, out, &trace) != OMNI_SCAN_OK) {                   // | || [B.2] TM_EOFS1  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.2] TM_EOFSR  ||
  }                                                                                                                  // | || [B.2] TM_EOFSE  ||
  for (i = 0U; i < OMNI_TRYTE5_BAND_COUNT; ++i) {                                                                    // | || [B.2] TM_BCHKLP ||
    if (!bands_seen[i]) { return OMNI_SCAN_ERR_PARITY; }                                                             // | || [B.2] TM_BCHK   ||
  }                                                                                                                  // | || [B.2] TM_BENDLP ||
  for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                                // | || [B.2] TM_SCHKLP ||
    if (!sents_seen[i]) { return OMNI_SCAN_ERR_PARITY; }                                                             // | || [B.2] TM_SCHK   ||
  }                                                                                                                  // | || [B.2] TM_SENDLP ||
  vst = omni_validate_sentinel_table_c(out);                                                                         // | || [B.2] TM_VAL    ||
  if (vst == OMNI_SCAN_OK && trace_out != OMNI_NULL) { *trace_out = trace; }                                         // | || [B.2] TM_OUT    ||
  return vst;                                                                                                        // | || [B.2] TM_RET    ||
}                                                                                                                    // | || [B.2] END_TOMLT ||
/** @brief Parses sentinels.toml into omnicode_sentinel_table_t without trace output. */                             // | || [B.2] DOC_TOML  ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_sentinels_toml(                                    // | || [B.2] FN_TOML   ||
    const char *buf, size_t len, omnicode_sentinel_table_t *out) OMNI_NOEXCEPT {                                     // | || [B.2] TM2_P1    ||
  return omni_parse_sentinels_toml_with_trace(buf, len, out, OMNI_NULL);                                             // | || [B.2] TM2_CALL  ||
}                                                                                                                    // | || [B.2] END_TOML  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Geometric sentinels.tablet Vault Reader | Z=0 COGS ]------------------------------------------+ || [B.3] Z=0 BOX   ||
// || | DOC: WHAT - Walks sentinels.tablet via TabletVaultCursor decoding ROOM 2.2/2.3 & 3.1..3.4 rows + gutter T4.     | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces 5-Block W^X vault structure and exact 1:1 parity with sentinels.toml & table.h.            | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Uses O.3 room/column constants and verifies all 4 bands + 13 sentinels before returning OK.         | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: ROOM 2.2 Cell Parser & Option A sentinels.tablet Vault Reader ]------------------------------------ | || [B.3.1] TABLET  ||
/** @brief Parses one ROOM 2.2 Tryte5 scalar or byte-range cell pair cleanly (NULL-safe). */                         // | || [B.3] DOC_R22   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_sent_r22(                                          // | || [B.3] FN_R22    ||
    omni_slice_t pair, omnicode_sentinel_table_t *out) OMNI_NOEXCEPT {                                               // | || [B.3] R22_P1    ||
  omni_slice_t k;                                                                                                    // | || [B.3] R22_K     ||
  omni_slice_t v;                                                                                                    // | || [B.3] R22_V     ||
  omni_slice_t lo;                                                                                                   // | || [B.3] R22_LO    ||
  omni_slice_t hi;                                                                                                   // | || [B.3] R22_HI    ||
  if (out == OMNI_NULL) { return OMNI_SCAN_ERR_PARITY; }                                                             // | || [B.3] R22_NULL  ||
  if (!omni_split_once_char(pair, ':', &k, &v)) { return OMNI_SCAN_OK; }                                             // | || [B.3] R22_SP    ||
  k = omni_slice_trim(k);                                                                                            // | || [B.3] R22_KTRM  ||
  v = omni_slice_trim(v);                                                                                            // | || [B.3] R22_VTRM  ||
  if (omni_slice_eq(k, "trits_per_tryte") && !omni_parse_u8_slice(v, &out->trits_per_tryte)) {                       // | || [B.3] R22_F1    ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.3] R22_F1R   ||
  } else if (omni_slice_eq(k, "radix_states") && !omni_parse_u16_slice(v, &out->radix_states)) {                     // | || [B.3] R22_F2    ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.3] R22_F2R   ||
  } else if (omni_slice_eq(k, "binary_bridge_trits") &&                                                              // | || [B.3] R22_F3A   ||
             !omni_parse_u8_slice(v, &out->binary_bridge_trits)) {                                                   // | || [B.3] R22_F3B   ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.3] R22_F3R   ||
  } else if (omni_slice_eq(k, "binary_bridge_states") &&                                                             // | || [B.3] R22_F4A   ||
             !omni_parse_u16_slice(v, &out->binary_bridge_states)) {                                                 // | || [B.3] R22_F4B   ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.3] R22_F4R   ||
  } else if (omni_slice_eq(k, "data_byte_range")) {                                                                  // | || [B.3] R22_F5    ||
    if (!omni_split_once_dots(v, &lo, &hi) || !omni_parse_u8_slice(lo, &out->data_byte_min) ||                       // | || [B.3] R22_F5C1  ||
        !omni_parse_u8_slice(hi, &out->data_byte_max)) {                                                             // | || [B.3] R22_F5C2  ||
      return OMNI_SCAN_ERR_PARITY;                                                                                   // | || [B.3] R22_F5R   ||
    }                                                                                                                // | || [B.3] R22_F5E   ||
  } else if (omni_slice_eq(k, "sentinel_byte_range")) {                                                              // | || [B.3] R22_F6    ||
    if (!omni_split_once_dots(v, &lo, &hi) || !omni_parse_u8_slice(lo, &out->sentinel_byte_min) ||                   // | || [B.3] R22_F6C1  ||
        !omni_parse_u8_slice(hi, &out->sentinel_byte_max)) {                                                         // | || [B.3] R22_F6C2  ||
      return OMNI_SCAN_ERR_PARITY;                                                                                   // | || [B.3] R22_F6R   ||
    }                                                                                                                // | || [B.3] R22_F6E   ||
  }                                                                                                                  // | || [B.3] R22_EF    ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.3] R22_OK    ||
}                                                                                                                    // | || [B.3] END_R22   ||
/** @brief Parses geometric sentinels.tablet into out and optional trace_out cleanly. */                             // | || [B.3] DOC_TABT  ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_sentinels_tablet_with_trace(                       // | || [B.3] FN_TABT   ||
    const char *buf, size_t len, omnicode_sentinel_table_t *out,                                                     // | || [B.3] TB_P1     ||
    omnicode_sentinel_trace_t *trace_out) OMNI_NOEXCEPT {                                                            // | || [B.3] TB_P2     ||
  size_t cursor = 0U;                                                                                                // | || [B.3] TB_CUR    ||
  size_t line_no = 0U;                                                                                               // | || [B.3] TB_LNO    ||
  omni_slice_t line;                                                                                                 // | || [B.3] TB_LINE   ||
  omnicode_tablet_vault_cursor_t vcur;                                                                               // | || [B.3] TB_VCUR   ||
  bool bands_seen[OMNI_TRYTE5_BAND_COUNT] = {false, false, false, false};                                            // | || [B.3] TB_BSEEN  ||
  bool sents_seen[OMNI_TRYTE5_SENTINEL_COUNT] = {false};                                                             // | || [B.3] TB_SSEEN  ||
  omnicode_sentinel_trace_t trace;                                                                                   // | || [B.3] TB_TRACE  ||
  enum omnicode_scan_status vst;                                                                                     // | || [B.3] TB_VST    ||
  size_t i = 0U;                                                                                                     // | || [B.3] TB_I      ||
  const size_t ln_cap = (size_t)OMNI_SENT_LINE_CLAMP_U16;                                                            // | || [B.3] TB_LCAP   ||
  if (!omni_validate_ascii_span(buf, len) || out == OMNI_NULL) { return OMNI_SCAN_ERR_PARITY; }                      // | || [B.3] TB_NULL   ||
  omni_sentinel_table_zero(out);                                                                                     // | || [B.3] TB_ZOUT   ||
  omni_sentinel_trace_zero(&trace, (uint8_t)OMNI_FMT_TABLET);                                                        // | || [B.3] TB_ZTRC   ||
  omni_tablet_vault_cursor_init(&vcur);                                                                              // | || [B.3] TB_VINIT  ||
  while (omni_next_line(buf, len, &cursor, &line)) {                                                                 // | || [B.3] TB_LOOP   ||
    omni_slice_t inner;                                                                                              // | || [B.3] TB_INR    ||
    omni_slice_t gutter;                                                                                             // | || [B.3] TB_GTR    ||
    bool is_data_row = false;                                                                                        // | || [B.3] TB_DROW   ||
    enum omnicode_scan_status st;                                                                                    // | || [B.3] TB_ST     ||
    line_no += 1U;                                                                                                   // | || [B.3] TB_LINC   ||
    trace.lines_scanned = (line_no > ln_cap) ? (uint16_t)ln_cap : (uint16_t)line_no;                                 // | || [B.3] TB_LSCAN  ||
    if (line.len == 0U && cursor > len) { continue; }                                                                // | || [B.3] TB_EOFNL  ||
    st = omni_tablet_vault_cursor_step(&vcur, line, line_no, &inner, &gutter, &is_data_row);                         // | || [B.3] TB_VSTEP  ||
    if (st != OMNI_SCAN_OK) { return st; }                                                                           // | || [B.3] TB_STCHK  ||
    if (!is_data_row) { continue; }                                                                                  // | || [B.3] TB_NDROW  ||
    if (vcur.cur_block == (uint8_t)OMNI_SENT_BLK_OPEN && vcur.rmaj == (uint8_t)OMNI_SENT_BLK_OPEN &&                 // | || [B.3] TB_R22A   ||
        vcur.rmin == (uint8_t)OMNI_SENT_RMIN_HDR) {                                                                  // | || [B.3] TB_R22    ||
      omni_slice_t c[OMNI_SENT_COLS_HDR];                                                                            // | || [B.3] TB_C2     ||
      if (omni_split_pipes(inner, c, (size_t)OMNI_SENT_COLS_HDR)) {                                                  // | || [B.3] TB_C2SP   ||
        if (omni_parse_sent_r22(c[0], out) != OMNI_SCAN_OK ||                                                        // | || [B.3] TB_R22C1  ||
            omni_parse_sent_r22(c[1], out) != OMNI_SCAN_OK) {                                                        // | || [B.3] TB_R22C2  ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.3] TB_R22R   ||
        }                                                                                                            // | || [B.3] TB_R22E   ||
        if (trace.header_origin.line_start == 0U) {                                                                  // | || [B.3] TB_H0IF   ||
          trace.header_origin = omni_origin_tablet(                                                                  // | || [B.3] TB_HOR1   ||
              (uint8_t)OMNI_ZONE_TABLET_INNER, vcur.cur_block, vcur.rmaj, vcur.rmin, line_no);                       // | || [B.3] TB_HOR2   ||
        } else {                                                                                                     // | || [B.3] TB_H0EL   ||
          omni_origin_record_line(&trace.header_origin, line_no);                                                    // | || [B.3] TB_HREC   ||
        }                                                                                                            // | || [B.3] TB_H0EN   ||
      }                                                                                                              // | || [B.3] TB_EC2    ||
    } else if (vcur.cur_block == (uint8_t)OMNI_SENT_BLK_OPEN &&                                                      // | || [B.3] TB_R23A   ||
               vcur.rmaj == (uint8_t)OMNI_SENT_BLK_OPEN &&                                                           // | || [B.3] TB_R23B   ||
               vcur.rmin == (uint8_t)OMNI_SENT_RMIN_BANDS) {                                                         // | || [B.3] TB_R23    ||
      omni_slice_t c[OMNI_SENT_COLS_BAND];                                                                           // | || [B.3] TB_C4     ||
      if (omni_split_pipes(inner, c, (size_t)OMNI_SENT_COLS_BAND)) {                                                 // | || [B.3] TB_C4SP   ||
        uint8_t b_id = 0U;                                                                                           // | || [B.3] TB_BID    ||
        omni_slice_t lo;                                                                                             // | || [B.3] TB_BLO    ||
        omni_slice_t hi;                                                                                             // | || [B.3] TB_BHI    ||
        uint8_t bmin = 0U;                                                                                           // | || [B.3] TB_BMIN   ||
        uint8_t bmax = 0U;                                                                                           // | || [B.3] TB_BMAX   ||
        uint8_t scnt = 0U;                                                                                           // | || [B.3] TB_BCNT   ||
        if (omni_slice_eq(c[0], "BAND")) { continue; }                                                               // | || [B.3] TB_BHDR   ||
        if (!omni_parse_band_id(c[0], &b_id) || !omni_split_once_dots(c[1], &lo, &hi) ||                             // | || [B.3] TB_BP1    ||
            !omni_parse_u8_slice(lo, &bmin) || !omni_parse_u8_slice(hi, &bmax) ||                                    // | || [B.3] TB_BP2    ||
            !omni_parse_u8_slice(c[OMNI_SENT_COL_SYM], &scnt) || b_id >= OMNI_TRYTE5_BAND_COUNT ||                   // | || [B.3] TB_BP3    ||
            bands_seen[b_id]) {                                                                                      // | || [B.3] TB_BP4    ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.3] TB_BPRE   ||
        }                                                                                                            // | || [B.3] TB_BPEN   ||
        bands_seen[b_id] = true;                                                                                     // | || [B.3] TB_BSEEN1 ||
        out->bands[b_id].band = b_id;                                                                                // | || [B.3] TB_SETB   ||
        out->bands[b_id].byte_min = bmin;                                                                            // | || [B.3] TB_SETMN  ||
        out->bands[b_id].byte_max = bmax;                                                                            // | || [B.3] TB_SETMX  ||
        out->bands[b_id].slot_count = scnt;                                                                          // | || [B.3] TB_SETSC  ||
        trace.band_origins[b_id] = omni_origin_tablet(                                                               // | || [B.3] TB_BOR1   ||
            (uint8_t)OMNI_ZONE_TABLET_INNER, vcur.cur_block, vcur.rmaj, vcur.rmin, line_no);                         // | || [B.3] TB_BOR2   ||
      }                                                                                                              // | || [B.3] TB_BROW   ||
    } else if (vcur.cur_block == (uint8_t)OMNI_SENT_BLK_BODY &&                                                      // | || [B.3] TB_R3A    ||
               vcur.rmaj == (uint8_t)OMNI_SENT_BLK_BODY &&                                                           // | || [B.3] TB_R3B    ||
               vcur.rmin >= 1U && vcur.rmin <= (uint8_t)OMNI_SENT_RMIN_MAX) {                                        // | || [B.3] TB_R3     ||
      omni_slice_t c6[OMNI_SENT_COLS_ROW6];                                                                          // | || [B.3] TB_C6     ||
      omni_slice_t c[OMNI_SENT_COLS_ROW5];                                                                           // | || [B.3] TB_C5     ||
      bool has_row = omni_split_pipes(inner, c6, (size_t)OMNI_SENT_COLS_ROW6);                                       // | || [B.3] TB_C6SP   ||
      if (has_row) {                                                                                                 // | || [B.3] TB_HAS6   ||
        size_t ci = 0U;                                                                                              // | || [B.3] TB_CI     ||
        for (ci = 0U; ci < (size_t)OMNI_SENT_COLS_ROW5; ++ci) { c[ci] = c6[ci]; }                                    // | || [B.3] TB_CILOOP ||
      } else {                                                                                                       // | || [B.3] TB_NO6    ||
        has_row = omni_split_pipes(inner, c, (size_t)OMNI_SENT_COLS_ROW5);                                           // | || [B.3] TB_C5SP   ||
      }                                                                                                              // | || [B.3] TB_EHAS   ||
      if (has_row) {                                                                                                 // | || [B.3] TB_ROWIF  ||
        uint8_t dec = 0U;                                                                                            // | || [B.3] TB_DEC    ||
        uint8_t hex = 0U;                                                                                            // | || [B.3] TB_HEX    ||
        uint8_t t4 = 0U;                                                                                             // | || [B.3] TB_T4     ||
        bool rec = false;                                                                                            // | || [B.3] TB_REC    ||
        omni_slice_t gtok;                                                                                           // | || [B.3] TB_GTOK   ||
        omnicode_sentinel_spec_t sp;                                                                                 // | || [B.3] TB_SP     ||
        size_t slot = 0U;                                                                                            // | || [B.3] TB_SLOT   ||
        if (omni_slice_eq(c[0], "DEC")) { continue; }                                                                // | || [B.3] TB_RHDR   ||
        if (!omni_parse_u8_slice(c[0], &dec) || !omni_parse_hex_u8_slice(c[1], &hex) ||                              // | || [B.3] TB_RP1    ||
            dec != hex || dec < (uint8_t)OMNI_TRYTE5_SENTINEL_MIN ||                                                 // | || [B.3] TB_RP2    ||
            !omni_extract_gutter_bracket(gutter, &gtok) || !omni_parse_t4_token(gtok, &t4) ||                        // | || [B.3] TB_RP3    ||
            !omni_parse_bool_slice(c[OMNI_SENT_COL_REC], &rec)) {                                                    // | || [B.3] TB_RP4    ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.3] TB_RPRE   ||
        }                                                                                                            // | || [B.3] TB_RPEN   ||
        slot = (size_t)(dec - (uint8_t)OMNI_TRYTE5_SENTINEL_MIN);                                                    // | || [B.3] TB_RSLOT  ||
        if (slot >= OMNI_TRYTE5_SENTINEL_COUNT || sents_seen[slot]) { return OMNI_SCAN_ERR_PARITY; }                 // | || [B.3] TB_RSCHK  ||
        sents_seen[slot] = true;                                                                                     // | || [B.3] TB_RSEEN1 ||
        omni_set_sentinel_entry(                                                                                     // | || [B.3] TB_SPSET1 ||
            &sp, dec, (uint8_t)(vcur.rmin - 1U), OMNI_NULL, OMNI_NULL, t4, rec);                                     // | || [B.3] TB_SPSET2 ||
        sp.symbol_len =                                                                                              // | || [B.3] TB_S_SYM1 ||
            omni_copy_slice_fixed(sp.symbol, OMNI_SENTINEL_SYMBOL_CAP, c[OMNI_SENT_COL_SYM]);                        // | || [B.3] TB_S_SYM2 ||
        sp.c_macro_len =                                                                                             // | || [B.3] TB_S_MAC1 ||
            omni_copy_slice_fixed(sp.c_macro, OMNI_SENTINEL_MACRO_CAP, c[OMNI_SENT_COL_MAC]);                        // | || [B.3] TB_S_MAC2 ||
        if (sp.symbol_len == 0U || sp.c_macro_len == 0U) { return OMNI_SCAN_ERR_BOUNDS; }                            // | || [B.3] TB_LCHK1  ||
        out->entries[slot] = sp;                                                                                     // | || [B.3] TB_RSET   ||
        trace.entry_origins[slot] = omni_origin_tablet(                                                              // | || [B.3] TB_ROR1   ||
            (uint8_t)OMNI_ZONE_TABLET_INNER_GUTTER, vcur.cur_block, vcur.rmaj, vcur.rmin, line_no);                  // | || [B.3] TB_ROR2   ||
      }                                                                                                              // | || [B.3] TB_ROWEND ||
    }                                                                                                                // | || [B.3] TB_R3END  ||
  }                                                                                                                  // | || [B.3] TB_ENDLP  ||
  if (omni_tablet_vault_cursor_finish(&vcur) != OMNI_SCAN_OK) { return OMNI_SCAN_ERR_WX_HALT; }                      // | || [B.3] TB_VFIN   ||
  for (i = 0U; i < OMNI_TRYTE5_BAND_COUNT; ++i) {                                                                    // | || [B.3] TB_BCHKLP ||
    if (!bands_seen[i]) { return OMNI_SCAN_ERR_PARITY; }                                                             // | || [B.3] TB_BCHK   ||
  }                                                                                                                  // | || [B.3] TB_BENDLP ||
  for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                                // | || [B.3] TB_RCHKLP ||
    if (!sents_seen[i]) { return OMNI_SCAN_ERR_PARITY; }                                                             // | || [B.3] TB_RCHK   ||
  }                                                                                                                  // | || [B.3] TB_RENDLP ||
  vst = omni_validate_sentinel_table_c(out);                                                                         // | || [B.3] TB_VAL    ||
  if (vst == OMNI_SCAN_OK && trace_out != OMNI_NULL) { *trace_out = trace; }                                         // | || [B.3] TB_OUT    ||
  return vst;                                                                                                        // | || [B.3] TB_RET    ||
}                                                                                                                    // | || [B.3] END_TABT  ||
/** @brief Parses geometric sentinels.tablet into omnicode_sentinel_table_t without trace output. */                 // | || [B.3] DOC_TAB   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_sentinels_tablet(                                  // | || [B.3] FN_TAB    ||
    const char *buf, size_t len, omnicode_sentinel_table_t *out) OMNI_NOEXCEPT {                                     // | || [B.3] TB2_P1    ||
  return omni_parse_sentinels_tablet_with_trace(buf, len, out, OMNI_NULL);                                           // | || [B.3] TB2_CALL  ||
}                                                                                                                    // | || [B.3] END_TAB   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & @body_contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - -+ || [B.4] B.4 BOX   ||
// ||   : For Everyday Builders: Parses both .toml and .tablet sentinel tables into one checked map so neither          : || [Z:-1] HUMAN    ||
// ||   :   witness can silently drop a fault code or shift a byte behind the scenes.                                   : || [Z:-1] HUMAN2   ||
// ||   : For Systems Programmers & Architects: Delegates dispatch lookup to dispatch.h, cursor state to scan/vault.h,  : || [Z:-1] ENGINE   ||
// ||   :   and bitwise equality directly to sentinels/table.h without duplicate comparators or dynamic heap memory.    : || [Z:-1] ENGINE2  ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true          : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Sentinels Reader 4x4    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Assert | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: Sentinels Reader 4x4 Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]--------+ || [A.0] QA_INDEX  ||
// || | - [A.1..A.6] 6 calipers, runtime dual-reader self-audit, triad gate, DAR_MAP (0x0501..0x0504) & Proof Sheet.    | || [A.0] MAP       ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Static Calipers & POD Pins) | Z=0 VERIFY ]-------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 13 sentinels, 4 bands, 0x0F/0x7F masks, 8B cfg, 20B FC & SentinelTable POD size.              | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero Tryte5 slot or bitmask drift survives compilation across freestanding C99..C++23 builds.       | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates 5 OMNI_STATIC_ASSERT pins plus A.3 OMNI_TRIPWIRE (6 static asserts total).                | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (6 calipers green) | 0=AWAIT (held) | -1=ROLLBACK (mask drift) | NULL=HALT (ABI breach) | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Sentinel Mask Bounds ]------------------------------------------------------  | || [A.1.1] VERIFY  ||
/** @brief Verifies 13 Tryte5 sentinel slots across 4 contiguous bands at compile time. */                           // | || [A.1] DOC_SA1   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA1_OPEN  ||
    OMNI_TRYTE5_SENTINEL_COUNT == 13U && OMNI_TRYTE5_BAND_COUNT == 4U,                                               // | || [A.1] SA1_COND  ||
    sentinels_reader_slot_bounds,                                                                                    // | || [A.1] SA1_NAME  ||
    "Sentinels reader expects 13 Tryte5 sentinels across 4 bands"                                                    // | || [A.1] SA1_MSG   ||
);                                                                                                                   // | || [A.1] SA1_END   ||
/** @brief Verifies TOML field bitmasks and section discriminators fit dual-reader invariants. */                    // | || [A.1] DOC_SA2   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA2_OPEN  ||
    OMNI_SENT_BAND_FIELD_MASK == 0x0FU && OMNI_SENT_ENTRY_FIELD_MASK == 0x7FU &&                                     // | || [A.1] SA2_C1    ||
        OMNI_SENT_TOML_SEC_SENTINELS == 3,                                                                           // | || [A.1] SA2_C2    ||
    sentinels_reader_masks_match,                                                                                    // | || [A.1] SA2_NAME  ||
    "Sentinels reader bitmasks and TOML section discriminators must match"                                           // | || [A.1] SA2_MSG   ||
);                                                                                                                   // | || [A.1] SA2_END   ||
/** @brief Verifies SentinelTable storage accommodates all 4 band specs and 13 sentinel specs. */                    // | || [A.1] DOC_SA3   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA3_OPEN  ||
    sizeof(omnicode_sentinel_table_t) >= (sizeof(omnicode_sentinel_spec_t) * 13U),                                   // | || [A.1] SA3_COND  ||
    sentinels_reader_pod_size,                                                                                       // | || [A.1] SA3_NAME  ||
    "SentinelTable struct must hold at least 13 sentinel specs"                                                      // | || [A.1] SA3_MSG   ||
);                                                                                                                   // | || [A.1] SA3_END   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_sentinels_reader_cfg_t) == 8U, snt_rdr_cfg_8b, "8B cfg");                         // | || [A.1] SA4_CFG   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_sentinels_reader_flight_card_t) == 20U, snt_fc20, "20B");                         // | || [A.1] SA5_FC    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Runtime Dual-Reader Self-Audit) | Z=0 BENCH ]-----------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Exercises canonical parity, OMNI_NULL guards, W^X halt, & T4/band decoders cleanly in zero heap.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees broken sentinel files and W^X shebangs reject deterministically before load.             | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Probes canonical table, empty TOML, W^X tablet, NULL inputs & dispatch decoders on stack.           | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (audit ok) | 0=AWAIT (held) | -1=ROLLBACK (PARITY/BOUNDS) | NULL=HALT (W^X/NULL breach) | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Stack-Only Negative Traps & Sentinels Self-Audit ]------------------------------------------------  | || [A.2.1] VALID   ||
/** @brief Runs non-destructive self-audit of sentinel readers, decoders & OMNI_NULL guards. */                      // | || [A.2] DOC_AUDIT ||
OMNI_NODISCARD static inline bool omni_sentinels_reader_self_audit(void) OMNI_NOEXCEPT {                             // | || [A.2] FN_AUDIT  ||
  omnicode_sentinel_table_t tbl;                                                                                     // | || [A.2] AUD_TBL   ||
  omnicode_sentinel_trace_t tr;                                                                                      // | || [A.2] AUD_TR    ||
  uint8_t tok = 0U;                                                                                                  // | || [A.2] AUD_TOK   ||
  uint8_t bnd = 0U;                                                                                                  // | || [A.2] AUD_BND   ||
  omni_slice_t s_t4;                                                                                                 // | || [A.2] AUD_ST4   ||
  omni_slice_t s_bnd;                                                                                                // | || [A.2] AUD_SBND  ||
  const char wx_buf[] = "#!/bin/sh\n";                                                                               // | || [A.2] AUD_WX    ||
  const char empty_buf[] = " \n";                                                                                    // | || [A.2] AUD_EMP   ||
  omni_sentinel_table_canonical(&tbl);                                                                               // | || [A.2] AUD_CAN   ||
  if (omni_validate_sentinel_table_c(&tbl) != OMNI_SCAN_OK) { return false; }                                        // | || [A.2] AUD_VAL   ||
  if (!omni_sentinel_tables_equal(&tbl, &tbl) ||                                                                     // | || [A.2] AUD_EQ1   ||
      omni_sentinel_tables_equal(&tbl, OMNI_NULL)) { return false; }                                                 // | || [A.2] AUD_EQ2   ||
  if (omni_validate_sentinel_table_c(OMNI_NULL) == OMNI_SCAN_OK) { return false; }                                   // | || [A.2] AUD_VNUL  ||
  omni_sentinel_trace_zero(OMNI_NULL, 0U);                                                                           // | || [A.2] AUD_TZ0   ||
  omni_sentinel_trace_zero(&tr, 1U);                                                                                 // | || [A.2] AUD_TZ1   ||
  if (tr.format != 1U || tr.lines_scanned != 0U) { return false; }                                                   // | || [A.2] AUD_TZC   ||
  if (omni_parse_sentinels_toml(empty_buf, sizeof(empty_buf) - 1U, &tbl) == OMNI_SCAN_OK) {                          // | || [A.2] AUD_TEMP1 ||
    return false;                                                                                                    // | || [A.2] AUD_TEMP2 ||
  }                                                                                                                  // | || [A.2] AUD_TEMP3 ||
  if (omni_parse_sentinels_tablet(wx_buf, sizeof(wx_buf) - 1U, &tbl) == OMNI_SCAN_OK) {                              // | || [A.2] AUD_TBW1  ||
    return false;                                                                                                    // | || [A.2] AUD_TBW2  ||
  }                                                                                                                  // | || [A.2] AUD_TBW3  ||
  if (omni_parse_sentinels_toml(OMNI_NULL, 0U, &tbl) == OMNI_SCAN_OK) { return false; }                              // | || [A.2] AUD_TNUL  ||
  s_t4.ptr = "+1:PROCEED";                                                                                           // | || [A.2] AUD_T41   ||
  s_t4.len = 10U;                                                                                                    // | || [A.2] AUD_T42   ||
  if (!omni_parse_t4_token(s_t4, &tok) || tok != (uint8_t)OMNI_T4_PROCEED) { return false; }                         // | || [A.2] AUD_T4C   ||
  if (omni_parse_t4_token(s_t4, OMNI_NULL)) { return false; }                                                        // | || [A.2] AUD_T4N   ||
  s_bnd.ptr = "hardware_traps";                                                                                      // | || [A.2] AUD_BN1   ||
  s_bnd.len = 14U;                                                                                                   // | || [A.2] AUD_BN2   ||
  if (!omni_parse_band_id(s_bnd, &bnd) ||                                                                            // | || [A.2] AUD_BNC1  ||
      bnd != (uint8_t)OMNI_BAND_HARDWARE_TRAPS) { return false; }                                                    // | || [A.2] AUD_BNC2  ||
  if (omni_parse_band_id(s_bnd, OMNI_NULL)) { return false; }                                                        // | || [A.2] AUD_BNN   ||
  return true;                                                                                                       // | || [A.2] AUD_OK    ||
}                                                                                                                    // | || [A.2] END_AUDIT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Assertions & T4 Signal Triad Gate | Z=0 TRIAD ]------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Evaluates sentinel scan status via OMNI_TRIPWIRE_GATE, OMNI_THROW_IF & OMNI_CATCH_OR.               | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Promotes W^X halt and self-audit faults to -2 (NULL:HALT) and parity misses to -1 cleanly.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Declares OMNI_TRIPWIRE on 13 sentinels / 4 bands and exports omni_sentinels_reader_triad_gate().    | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (OMNI_SCAN_OK) | 0=AWAIT (held) | -1=ROLLBACK (PARITY/BOUNDS) | NULL=HALT (W^X/audit)   | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Compile-Time Tripwire & Live Signal Quad Triad Gate ]---------------------------------------------  | || [A.3.1] TRIAD   ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    OMNI_TRYTE5_SENTINEL_COUNT == 13U && OMNI_TRYTE5_BAND_COUNT == 4U,                                               // | || [A.3] WIRE_2    ||
    sentinels_reader_bounds_wire,                                                                                    // | || [A.3] WIRE_3    ||
    "Tripwire: Floor 5 sentinels reader requires 13 sentinels across 4 bands"                                        // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/** @brief Evaluates sentinel @ref omnicode_scan_status cleanly (+1, -1, -2). */                                     // | || [A.3] DOC_TRD   ||
OMNI_NODISCARD static inline int                                                                                     // | || [A.3] FN_TRD_A  ||
omni_sentinels_reader_triad_gate(enum omnicode_scan_status st) OMNI_NOEXCEPT {                                       // | || [A.3] FN_TRD_B  ||
  OMNI_TRIPWIRE_GATE(omni_sentinels_reader_self_audit(), -2);                                                        // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(st == OMNI_SCAN_ERR_WX_HALT, -2);                                                                    // | || [A.3] TG_HALT   ||
  OMNI_CLEAR_IF(st == OMNI_SCAN_OK, 1);                                                                              // | || [A.3] TG_CLEAR  ||
  return OMNI_CATCH_OR(st == OMNI_SCAN_OK, 1, -1);                                                                   // | || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] FN_TRD_E  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Emergence, Signal Quad & DAR Table (0x0501..0x0504) | Z=0 EMERGE ]----------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Binds Floor 5 sentinels reader emergence into readers.h hub & DAR_MAP 0x0501..0x0504.               | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Localizes mask/W^X/bounds/parity faults deterministically without weakening validation.             | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Records SIGNAL_QUAD and DAR_MAP 1..4 mapping each audit section to exact 0x0501..0x0504 codes.      | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (13/13 match) | 0=AWAIT (held) | -1=ROLLBACK (0x0503..4) | NULL=HALT (0x0501..2)        | || [A.4] T4_COND   ||
// || | ---[ A.4.1: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 0x0501..0x0504) ]----------------------  | || [A.4.1] DAR_MAP ||
// || | SIGNAL_QUAD: +1:CLEAR -> 13/13 match | 0:CATCH -> trace held | -1:THROW -> PARITY/BOUNDS | NULL:TRIP -> W^X     | || [A.4] QUAD_1    ||
// || | DAR_MAP 1: sec=A.1 | tgt=sentinels.h:O.3..4 | res=R20 | code=T0.F5.SENT_RDR.ERR_WX_SHEBANG_HALT | 0xF3          | || [A.4] DAR_A1    ||
// || | DAR_MAP 2: sec=A.2 | tgt=sentinels.h:B.2..3 | res=R10 | code=T0.F5.SENT_RDR.ERR_NULL_BUF_OR_TABLE | 0xF4        | || [A.4] DAR_A2    ||
// || | DAR_MAP 3: sec=A.3 | tgt=sentinels.h:B.1    | res=R15 | code=T0.F5.SENT_RDR.ERR_BAND_OR_SLOT_OOB | 0xF9         | || [A.4] DAR_A3    ||
// || | DAR_MAP 4: sec=A.4 | tgt=readers/readers.h  | res=R5  | code=T0.F5.SENT_RDR.ERR_FLUSH_OR_TRYTE5 | 0xFB          | || [A.4] DAR_A4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - Proof Sheet Summary | Z=0 PROOF_SHEET ]--------------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Block 4 A.1..A.4 dual sentinels verification into a VALID+SOUND proof sheet.            | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 5 C.3 PROOF_CARD a verified zero-escalation verdict before Bit 0x00001 seals.           | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Locks SEC1..SEC4 clarity and T4_VERDICT=+1:PROCEED cleanly in A.5.1.                                | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid + Sound Proof Sheet Verdict Summary ]-------------------------------------------------------  | || [A.5.1] PROOF   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_1      ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_2      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms at compile and load time that broken sentinel files fail before harm.         : || [A.6] HUMAN     ||
// ||   : For Systems Programmers & Architects: 6 static asserts & runtime self-audit lock 0x0F/0x7F masks & zero heap. : || [A.6] ENGINE    ||
// ||   : @audit_contract class=c_header | domain=bedrock | subsystems=3 | archetype=operational                        : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=6 | self_audit=true             : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | signal_quad=true | t4_tripwires=true | t4_conditions=true                : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ four_sections=true | live_assertions=true | proof_sheet=true | dar_table=true                : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ bounds_checked=true | dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true   : || [A.6] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY+EXEC | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding Floor 5 dual sentinels reader closing port (Bit 0x00001 -> readers.h).       | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Readiness Probe        : Exports omni_sentinels_reader_is_ready() gated by Block 4.    | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & reverse walk.          | || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Seal      : PROOF_CARD, OMNI_SENTINELS_READER_HEADER_ID & SEALED latch.   | || [C.0] ITEM_3    ||
// || | - [C.4..5] [COMMIT/WIT]  Commit Gate & 3rd Key  : @closing_contract, Dual WHY, 3rd key, extern "C" & #endif.    | || [C.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Readiness Probe | Z=0 EXECUTION ]----------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Exposes omni_sentinels_reader_is_ready() gated by Block 4 triad verification cleanly.               | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Confirms dual sentinel parsers and masks pass before readers.h emits its Bit 0x00001 seal.          | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates omni_sentinels_reader_triad_gate(OMNI_SCAN_OK) == 1 inside !__ASSEMBLER__.                | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
/** @brief Synthesizes 20B Floor 5 sentinels reader Flight Card cleanly. */                                          // | || [C.1] DOC_FC    ||
OMNI_NODISCARD static inline int omni_sentinels_reader_flight_card(                                                  // | || [C.1] FN_FC1    ||
    omnicode_sentinels_reader_flight_card_t *out_card) OMNI_NOEXCEPT {                                               // | || [C.1] FN_FC2    ||
  const int v = omni_sentinels_reader_triad_gate(OMNI_SCAN_OK);                                                      // | || [C.1] FC_V      ||
  if (out_card == OMNI_NULL) { return -1; }                                                                          // | || [C.1] FC_NUL    ||
  out_card->interface_rev = (uint32_t)OMNI_SENTINELS_READER_INTERFACE_REV;                                           // | || [C.1] FC_REV    ||
  out_card->sentinel_count = (uint16_t)OMNI_TRYTE5_SENTINEL_COUNT;                                                   // | || [C.1] FC_SC     ||
  out_card->last_err = (v == 1) ? 0U : (uint16_t)OMNI_READERS_ERR_SENTINELS_VOID_REV;                                // | || [C.1] FC_ER     ||
  out_card->band_count = (uint8_t)OMNI_TRYTE5_BAND_COUNT;                                                            // | || [C.1] FC_BC     ||
  out_card->wx_locked = 1U;                                                                                          // | || [C.1] FC_WX     ||
  out_card->source = 0U;                                                                                             // | || [C.1] FC_SR     ||
  out_card->commit_ok = (v == 1) ? 1U : 0U;                                                                          // | || [C.1] FC_CM     ||
  out_card->sec1_verify = (int8_t)v;                                                                                 // | || [C.1] FC_S1     ||
  out_card->sec2_validate = (int8_t)v;                                                                               // | || [C.1] FC_S2     ||
  out_card->sec3_triad = (int8_t)v;                                                                                  // | || [C.1] FC_S3     ||
  out_card->sec4_emerge = (int8_t)v;                                                                                 // | || [C.1] FC_S4     ||
  out_card->macro_cpi = (int8_t)v;                                                                                   // | || [C.1] FC_MC2    ||
  out_card->micro_si = (int8_t)v;                                                                                    // | || [C.1] FC_MI     ||
  out_card->final_t4 = (int8_t)v;                                                                                    // | || [C.1] FC_FN     ||
  out_card->baton_mask = (v == 1) ? (uint8_t)OMNI_U_CONST(0x01) : 0U;                                                // | || [C.1] FC_BT     ||
  return v;                                                                                                        // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] END_FC    ||
/** @brief Returns true when Floor 5 dual sentinels reader passes Block 4 triad audit cleanly. */                    // | || [C.1] DOC_RDY   ||
OMNI_NODISCARD static inline bool omni_sentinels_reader_is_ready(void) OMNI_NOEXCEPT {                               // | || [C.1] FN_RDY    ||
  omnicode_sentinels_reader_flight_card_t card;                                                                      // | || [C.1] RDY_CD    ||
  return (omni_sentinels_reader_flight_card(&card) == 1) && (card.commit_ok != 0U);                                // ==| || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] END_RDY   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | - proceed_pos1  : +1:PROCEED  ( Dual readers, 0x0F/0x7F masks & self-audit hold clean under standalone & hub )  | || [C.2] POS_1     ||
// || | - await_0       : 0:AWAIT     ( Holds baton cleanly while Floor 5 hub/consumers bind readers/sentinels.h )      | || [C.2] POS_2     ||
// || | - rollback_neg1 : -1:ROLLBACK ( Rejects incomplete TOML masks 0x0F/0x7F, bounds, or dual-table parity drift )   | || [C.2] POS_3     ||
// || | - halt_null     : NULL:HALT   ( Traps W^X shebangs, null buffers & broken 5-Block vaults before memory access ) | || [C.2] POS_4     ||
// || | - double_rail   : Macro CPI- (+1:CLEAR..NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via T4 triad gate.     | || [C.2] DBL_RL    ||
// || | - triple_rail   : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler.         | || [C.2] TRP_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Header Identity & Seal Latches | Z=0 RECORD ]-------------------------------------+ || [C.3] RECORD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3] PC_REF    ||
/** @brief Canonical sovereign header identifier for bedrock/readers/sentinels.h. */                                 // | || [C.3] DOC_ID    ||
#define OMNI_SENTINELS_READER_HEADER_ID "omnicode.track0.bedrock.sentinels.reader.h"                                 // | || [C.3] HDR_ID    ||
/** @brief Sealing flag affirming Floor 5 dual sentinels reader readiness cleanly. */                                // | || [C.3] DOC_SEAL  ||
#define OMNI_SENTINELS_READER_SEALED OMNI_U_CONST(1)                                                               // ==| || [PIN] SEAL_MAC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Passes Floor 5 Bit 0x00001 baton strictly on verified 13-sentinel / 4-band TOML+tablet parity.    : || [C.4] LAW_1     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=atomic_leaf | seal_macro=true                 : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | flight_card=true | commit_mode=pass_on          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ witness_states=4 | third_key=true | zero_heap=true | omni_null=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Leaves four clear exit lights (+1 go, 0 pause, -1 reject, NULL halt) at handoff.       : || [C.5] HUMAN     ||
// ||   : WHY Systems Programmers & Consumers: Releases Bit 0x00001 baton & extern "C"/!__ASSEMBLER__ closure cleanly.  : || [C.5] ENGINE    ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 13 sentinels & 4 bands verified byte-identical.              : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR/CATCH:AWAIT; Floor 5 sentinels leaf staged for hub mount.             : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- THROW:ROLLBACK; missing field bitmask, bounds or dual-table parity drift.   : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; W^X #! shebang, vault breach or self-audit fault traps -2.       : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key 2 Kings 22:3 (open:WEB) [C41.186[+-++-]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "It happened in the eighteenth year of king Josiah, that the king sent Shaphan, the son of Azaliah the son  : || [C.5] 3RD_TXT   ||
// ||   :    of Meshullam, the scribe, to the house of Yahweh, saying,"                                                 : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.5] NO_ASM    ||
#ifdef __cplusplus                                                                                                   // | || [C.5] CPP_CHK   ||
}                                                                                                                  // ==| || [C.5] EXTERN_END||
#endif                                                                                                               // | || [C.5] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.5] ASM_END   ||
#endif /* OMNICODE_TRACK0_BEDROCK_READERS_SENTINELS_H */                                                           // ==| || [C.5] SENTINEL  ||
// +======================================================================================================================+===================+
