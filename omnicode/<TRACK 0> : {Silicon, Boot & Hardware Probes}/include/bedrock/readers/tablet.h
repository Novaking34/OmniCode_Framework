// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 5 Leaf 0 Surface Stream   | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : Stage-0 TOML/.tablet stream + shared zero-heap domain extraction helpers.  | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Floor 5 Leaf 0 model.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/readers/tablet.h                   | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.tablet_reader.h                                                          | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 5 Leaf 0 Stage-0 TOML, .tablet Stream & Shared Extractor (C ABI)         | || [M.2] LAYER     ||
// || | @archetype     operational | c_header | generic_fallback_reader                                                 | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <operational> [ c_header ] | Option A 143+1 LF = 144 B | Fallback Reader                | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-28                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-22                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation (Floor 5 Readers, Limb 0x4000)                    | || [M.4] SYSTEM    ||
// || | @role          Floor 5 Leaf 0 Stage-0 TOML & .tablet Stream + Shared Zero-Heap Domain Extraction Helpers        | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; 6-std C99..C23 / C++20..23 / __ASSEMBLER__ clean)             | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | zero libc headers | ALLOC_ZERO_HEAP | zero_float | OMNI_NULL-safe | stack POD        | || [M.5] PROFILE   ||
// || | @scale         O(N) streaming visitor + 64-record generic doc + shared TOML/tablet KV/u64/identity extractors   | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_surface_stream | asm_safe                                           | || [EXT] FORMAT    ||
// || | @width_ladder  64B sec/key | 128B val | 64 rec | 24 cols | 8B cfg | 20B FC | 0x0509..0x050C                     | || [EXT] LADDER    ||
// || | @envelope      FLOOR5_LEAF0 | Limb 0x4000 | Bit 0x00004 | REQ 0x0003 | 0x0509..0x050C                           | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:readers_tablet subsystems:4 class:c_header floor:5 leaf:0               | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude.h, scan/scan.h | out: readers/{14_domain_readers,readers}.h, bedrock.h, tablet.rs    | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100-col active code; zero `\`).     | || [M.6] INVAR 1   ||
// || |                2. Strictly enforces 7-bit ASCII, #! W^X halt on TOML/tablet, and 143/140/100 Vault walls.       | || [M.6] INVAR 2   ||
// || |                3. Preserves omnicode.track0.bedrock.tablet_reader.h & supplies shared KV/u64/twin helpers.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Proverbs 9:1                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "Wisdom hath builded her house, she hath hewn out her seven pillars:" [C72.18]                              : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Nehemiah 8:8                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "They read in the book, in the law of God, distinctly; and they gave the sense, so that they understood"    : || [Z:-1] LIGHT    ||
// ||   :   "the reading." [C91.42]                                                                                     : || [Z:-1] LIGHT+   ||
// ||   : @principle     Measured pillars read any TOML or carved tablet distinctly when specialists step aside         : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:987b6df80baf07f4b386dd05:c8e7b13b19d8e32f57cf41d44be96fbfaaf2f94349c94108      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Floor 5 Leaf 0 reads Stage-0 .toml and pre-seed .tablet surfaces as uniform          : || [M.8] HUMAN     ||
// ||   :     records and powers every specialized domain reader with shared zero-heap lookup & identity checks.        : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Pure zero-heap POD surface stream over scan/scan.h yielding keys,     : || [M.8] ENGINE    ||
// ||   :     cells, rows, and streaming KV/u64/twin extractors for all 14 specialized Floor 5 domain readers.          : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, Floor 5 Leaf 0 stream law, shared extractor contracts & V2 seal locked; yielding cleanly to Block 2.: || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Guards, Bounds Constants, PODs & Intake            || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 PODs | O.5 Model | O.6 Intake Gate      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 5 Leaf 0 Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]-----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++20..23 + ASM Floor 5 Leaf 0 stream.        | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard & legacy compat alias.         | || [O.0] ITEM_1    ||
// || | - [O.2]    Floor 0/2B Intake Firewall   : Includes prelude.h (all modes), scan/scan.h (!ASM) & extern "C".      | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, Limb 0x4000, generic caps, ASCII/radix pins & 0x0509..0x050C.  | || [O.0] ITEM_3    ||
// || | - [O.4]    Fixed Cfg & Flight Card PODs : Zero-pad 8B omnicode_tablet_reader_cfg_t & 20B flight_card_t PODs.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Everyday + Systems surface stream model & verified intake seal.       | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring, Header Guard & Movement-Resilient ID | Z=0 THRESHOLD ]-----------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Anchors @file docstring, canonical Floor 5 Leaf 0 guard & legacy bedrock/tablet_reader.h alias.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves backward compatibility while preventing re-entry cycles across 17 Floor 5 reader leaves.  | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Defines guards outside !__ASSEMBLER__ so GAS probes observe canonical IDs without C structs.        | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 5 Leaf 0 Stage-0 TOML, .tablet Stream & Shared Domain Extractor. */                   // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_READERS_TABLET_H                                                                     // | || [O.1] GUARD_IF  ||
/** @brief Header guard for Track 0 Floor 5 Leaf 0 Stage-0 TOML and .tablet surface stream. */                       // | || [O.1] DOC_GUARD ||
#define OMNICODE_TRACK0_BEDROCK_READERS_TABLET_H 1                                                                 // ==| || [PIN] GUARD_SET ||
#ifndef OMNICODE_TRACK0_BEDROCK_TABLET_READER_H                                                                      // | || [O.1] COMPAT_IF ||
/** @brief Legacy compat macro preserved from `bedrock/tablet_reader.h` path. */                                     // | || [O.1] DOC_CMPT  ||
#define OMNICODE_TRACK0_BEDROCK_TABLET_READER_H 1                                                                    // | || [O.1] COMPAT_DF ||
#endif                                                                                                               // | || [O.1] COMPAT_EN ||
/** @brief Movement-resilient canonical header identifier preserved across umbrella promotion. */                    // | || [O.1] DOC_HID   ||
#define OMNI_TABLET_READER_HEADER_ID "omnicode.track0.bedrock.tablet_reader.h"                                       // | || [O.1] HDR_ID    ||
/** @brief Floor 5 alias resolving to @ref OMNI_TABLET_READER_HEADER_ID cleanly. */                                  // | || [O.1] DOC_AL    ||
#define OMNI_READERS_TABLET_HEADER_ID OMNI_TABLET_READER_HEADER_ID                                                   // | || [O.1] ALIAS_ID  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0 Prelude & Floor 2B Scanner Intake Firewall | Z=0 FIREWALL ]------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Includes prelude.h for all modes, scan/scan.h under !__ASSEMBLER__ & opens extern "C" linkage.      | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees zero libc headers (<stdio.h>/<stdlib.h>/<string.h>) and strict downward Floor 5 -> 2B.   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Keeps prelude.h outside !__ASSEMBLER__ and wraps scan/scan.h + C++ linkage cleanly.                 | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] INC_PREL  ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.2] NOASM     ||
#include "bedrock/scan/scan.h"                                                                                       // | || [O.2] INC_SCAN  ||
#ifdef __cplusplus                                                                                                   // | || [O.2] CPP_IF    ||
extern "C" {                                                                                                       // ==| || [O.2] CPP_OPEN  ||
#endif                                                                                                               // | || [O.2] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] END_NOASM ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, Limb 0x4000, Record Caps, Numeric Pins & 0x0509..0x050C | Z=0 AXIOMS ]-----------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Pins Rev 5, Limb 0x4000, generic caps, radix/formatting constants & Rank-0 error band 0x0509..0C.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates all bare magic numbers in Block 3 and keeps ASM/C/C++ bounds strictly synchronized.      | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Defines ASM-safe integer pins with overridable generic capacities clamped at compile time.          | || [O.3] DOC_HOW   ||
#ifndef OMNI_READERS_BEDROCK_LIMB_BIT                                                                                // | || [O.3] IF_LMB    ||
/** @brief Track 0 Floor 5 Readers Bedrock limb bit (Bit 14 = 0x4000). */                                            // | || [O.3] DOC_LMB   ||
#define OMNI_READERS_BEDROCK_LIMB_BIT OMNI_U_CONST(0x4000)                                                         // ==| || [PIN] LIMB_4000 ||
#endif                                                                                                               // | || [O.3] END_LMB   ||
#ifndef OMNI_READERS_REQ_LIMB_MASK                                                                                   // | || [O.3] IF_REQ    ||
/** @brief Track 0 Floor 5 Readers prerequisite mask (sentinels 0x01 | scan 0x02 = 0x0003). */                       // | || [O.3] DOC_REQ   ||
#define OMNI_READERS_REQ_LIMB_MASK OMNI_U_CONST(0x0003)                                                            // ==| || [PIN] REQ_0003  ||
#endif                                                                                                               // | || [O.3] END_REQ   ||
/** @brief Immutable Rev 5 interface revision for Floor 5 Leaf 0 tablet stream reader. */                            // | || [O.3] DOC_REV   ||
#define OMNI_TABLET_READER_INTERFACE_REV OMNI_U_CONST(5)                                                           // ==| || [PIN] REV=5     ||
/** @brief Floor 5 Leaf 0 fixed cfg POD size (8 B). */                                                               // | || [O.3] DOC_CFGB  ||
#define OMNI_TABLET_READER_CFG_BYTES OMNI_U_CONST(8)                                                                 // | || [PIN] CFG_8B    ||
/** @brief Floor 5 Leaf 0 fixed Flight Card POD size (20 B). */                                                      // | || [O.3] DOC_FCB   ||
#define OMNI_TABLET_READER_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                        // | || [PIN] FC_20B    ||
/** @brief Floor 5 Leaf 0 error codes (0x0509..0x050C). */                                                           // | || [O.3] DOC_ERR   ||
#define OMNI_READERS_ERR_TABLET_VOID_REV OMNI_U_CONST(0x0509)                                                        // | || [ERR] 0x0509    ||
#define OMNI_READERS_ERR_TABLET_WX_HALT OMNI_U_CONST(0x050A)                                                         // | || [ERR] 0x050A    ||
#define OMNI_READERS_ERR_TABLET_WALL_BOUNDS OMNI_U_CONST(0x050B)                                                     // | || [ERR] 0x050B    ||
#define OMNI_READERS_ERR_TABLET_EMPTY_PARITY OMNI_U_CONST(0x050C)                                                    // | || [ERR] 0x050C    ||
#ifndef OMNI_GENERIC_SEC_CAP                                                                                         // | || [O.3] IF_SCAP   ||
/** @brief Fixed capacity (bytes incl. NUL) for parsed fallback section names (default 64). */                       // | || [O.3] DOC_SCAP  ||
#define OMNI_GENERIC_SEC_CAP 64U                                                                                     // | || [O.3] SEC_CAP   ||
#endif /* OMNI_GENERIC_SEC_CAP */                                                                                    // | || [O.3] EN_SCAP   ||
#ifndef OMNI_GENERIC_KEY_CAP                                                                                         // | || [O.3] IF_KCAP   ||
/** @brief Fixed capacity (bytes incl. NUL) for parsed fallback record keys (default 64). */                         // | || [O.3] DOC_KCAP  ||
#define OMNI_GENERIC_KEY_CAP 64U                                                                                     // | || [O.3] KEY_CAP   ||
#endif /* OMNI_GENERIC_KEY_CAP */                                                                                    // | || [O.3] EN_KCAP   ||
#ifndef OMNI_GENERIC_VAL_CAP                                                                                         // | || [O.3] IF_VCAP   ||
/** @brief Fixed capacity (bytes incl. NUL) for parsed fallback record values (default 128). */                      // | || [O.3] DOC_VCAP  ||
#define OMNI_GENERIC_VAL_CAP 128U                                                                                    // | || [O.3] VAL_CAP   ||
#endif /* OMNI_GENERIC_VAL_CAP */                                                                                    // | || [O.3] EN_VCAP   ||
#ifndef OMNI_GENERIC_MAX_RECORDS                                                                                     // | || [O.3] IF_MREC   ||
/** @brief Max inline generic records stored inside @ref omnicode_generic_doc_t (default 64). */                     // | || [O.3] DOC_MREC  ||
#define OMNI_GENERIC_MAX_RECORDS 64U                                                                                 // | || [O.3] MAX_REC   ||
#endif /* OMNI_GENERIC_MAX_RECORDS */                                                                                // | || [O.3] EN_MREC   ||
#ifndef OMNI_GENERIC_MAX_COLS                                                                                        // | || [O.3] IF_MCOL   ||
/** @brief Maximum pipe-delimited columns scanned on one .tablet data row cleanly (default 24). */                   // | || [O.3] DOC_MCOL  ||
#define OMNI_GENERIC_MAX_COLS 24U                                                                                    // | || [O.3] MAX_COL   ||
#endif /* OMNI_GENERIC_MAX_COLS */                                                                                   // | || [O.3] EN_MCOL   ||
/** @brief Hoisted Block 3 formatting & lexer pins (zero bare numeric literals > 1 in Body). */                      // | || [O.3] DOC_PINS  ||
#define OMNI_RDR_PAIR_MIN_LEN OMNI_U_CONST(2)                                                                        // | || [PIN] PAIR_2    ||
#define OMNI_RDR_IDENT_KEY_MAX_LEN OMNI_U_CONST(36)                                                                  // | || [PIN] IDK_36    ||
#define OMNI_RDR_ROOM_TAIL_RESERVE OMNI_U_CONST(8)                                                                   // | || [PIN] RM_RSV8   ||
#define OMNI_RDR_DEC_RADIX OMNI_U_CONST(10)                                                                          // | || [PIN] DEC_10    ||
#define OMNI_RDR_HEX_PFX_LEN OMNI_U_CONST(2)                                                                         // | || [PIN] HEX_2     ||
#define OMNI_RDR_REC_KIND_TOML OMNI_U_CONST(1)                                                                       // | || [PIN] RK_1      ||
#define OMNI_RDR_REC_KIND_CELL OMNI_U_CONST(2)                                                                       // | || [PIN] RK_2      ||
#define OMNI_RDR_REC_KIND_ROW OMNI_U_CONST(3)                                                                        // | || [PIN] RK_3      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Portable 8B Policy Cfg & 20B Flight Card PODs (!__ASSEMBLER__) | Z=0 PODS ]----------------------------+ || [O.4] PODS      ||
// || | DOC: WHAT - Defines portable 8B cfg and 20B Flight Card PODs alongside generic record/document structures.      | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Aligns Floor 5 Leaf 0 with Track 0 Rev 5 8B/20B zero-pad POD contracts across C99..C++23.           | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Guarded by !__ASSEMBLER__; verified via OMNI_STATIC_ASSERT calipers in Block 4 A.1.                 | || [O.4] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4] NO_ASM    ||
/** @brief Portable 8B Floor 5 Leaf 0 surface stream policy card POD (2B align, 0 pad). */                           // | || [O.4] DOC_CFG   ||
typedef struct omnicode_tablet_reader_cfg {                                                                          // | || [O.4] ST_CFG    ||
  uint16_t interface_rev;   /**< Pinned Rev 5 ABI interface revision (bytes 0..1). */                                // | || [POD] CF_REV    ||
  uint16_t max_records;     /**< Inline generic record cap (bytes 2..3). */                                          // | || [POD] CF_MREC   ||
  uint8_t max_cols;         /**< Max pipe-delimited columns per row (byte 4). */                                     // | || [POD] CF_MCOL   ||
  uint8_t val_cap;          /**< Clamped value buffer capacity (byte 5). */                                          // | || [POD] CF_VCAP   ||
  uint8_t enforce_wx_halt;  /**< Mandatory #! W^X halt latch == 1 (byte 6). */                                       // | || [POD] CF_WX     ||
  uint8_t reserved_pad;     /**< Zero-initialized ABI pad byte (byte 7). */                                          // | || [POD] CF_PAD    ||
} omnicode_tablet_reader_cfg_t;                                                                                    // ==| || [POD] END_CFG   ||
/** @brief Portable 20B Floor 5 Leaf 0 Flight Card POD carrying T4 posture & 0x04 bit (4B align). */                 // | || [O.4] DOC_FC    ||
typedef struct omnicode_tablet_reader_flight_card {                                                                  // | || [O.4] ST_FC     ||
  uint32_t interface_rev;   /**< Interface rev pinned at 5 (bytes 0..3). */                                          // | || [FC] REV        ||
  uint16_t max_records;     /**< Inline generic record ceiling (bytes 4..5). */                                      // | || [FC] MREC       ||
  uint16_t last_err;        /**< Exact Rank-0 error 0x0509..0x050C or 0 (bytes 6..7). */                             // | || [FC] ERR        ||
  uint8_t max_cols;         /**< Max columns per tablet row (byte 8). */                                             // | || [FC] MCOL       ||
  uint8_t wx_locked;        /**< W^X shebang lock active == 1 (byte 9). */                                           // | || [FC] WX         ||
  uint8_t source;           /**< Provenance tag 0..3 (byte 10). */                                                   // | || [FC] SRC        ||
  uint8_t commit_ok;        /**< Commit latch 1=pass, 0=refused (byte 11). */                                        // | || [FC] CMT        ||
  int8_t sec1_verify;       /**< Block 4 A.1 caliper verdict (byte 12). */                                           // | || [FC] S1         ||
  int8_t sec2_validate;     /**< Block 4 A.2 self-audit verdict (byte 13). */                                        // | || [FC] S2         ||
  int8_t sec3_triad;        /**< Block 4 A.3 triad gate verdict (byte 14). */                                        // | || [FC] S3         ||
  int8_t sec4_emerge;       /**< Block 4 A.4 emergence verdict (byte 15). */                                         // | || [FC] S4         ||
  int8_t macro_cpi;         /**< Macro CPI- clarity (+1/0/-1/-2, byte 16). */                                        // | || [FC] MAC        ||
  int8_t micro_si;          /**< Micro -SI control (+1/0/-1/-2, byte 17). */                                         // | || [FC] MIC        ||
  int8_t final_t4;          /**< Composite meet(macro, micro) (byte 18). */                                          // | || [FC] FIN        ||
  uint8_t baton_mask;       /**< Floor 5 Leaf 0 bit 0x04 (byte 19). */                                               // | || [FC] BTN        ||
} omnicode_tablet_reader_flight_card_t;                                                                            // ==| || [FC] END_FC     ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4] END_NOASM ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Reads any Stage-0 .toml or .tablet surface cleanly and supplies shared key/number/id   : || [Z:-1] HUMAN    ||
// ||   :   lookup helpers for every specialized Track 0 domain reader without duplicating parsing logic.               : || [Z:-1] HUMAN2   ||
// ||   : For Systems Programmers & Architects: Streaming callback handles arbitrarily large configs with fixed stack;  : || [Z:-1] ENGINE   ||
// ||   :   shared omni_rdr_* helpers enforce ASCII, W^X #! halt, 5-Block tablet walls, and [schema] twin parity.       : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | zero_deps=true | zero_heap=true | no_libc=true | omni_null=true              : || [O.6] PROMISE   ||
// ||   : @intake_posture+ wx_safe=true | asm_safe=true | polyglot=true | extern_c=true | no_leak=true                  : || [O.6] PROMISE+  ||
// ||   : Header IDs, record caps, 8B/20B PODs & scan.h facade staged; yielding cleanly to Block 3 Body.                : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Generic POD, Parsers & Shared Domain Extractors            || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Map | [B.1] PODs | [B.2] TOML | [B.3] Tablet/Any | [B.4] Shared Extractors | [B.5] WHY          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Architecture Map (class=c_header | B.0 -> B.1..B.4 -> B.5 | BODY --> AUDIT) | Z=0 ATLAS ]-----+ || [B.0] Z=0 BOX   ||
// || | - [class]  c_header            : Freestanding zero-heap Floor 5 Leaf 0 surface stream & extractor library.      | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Generic POD : Record kinds, zero-heap document POD & bounded copy/bracket helpers.           | || [B.0] MAP_1     ||
// || | - [B.2] [Square]   TOML Stream : Format detector & generic quote-aware .toml stream / document fallback parser. | || [B.0] MAP_2     ||
// || | - [B.3] <Triangle> Tablet/Any  : Geometric Option A .tablet fallback parser, unified dispatch & key lookup.     | || [B.0] MAP_3     ||
// || | - [B.4] {Circle}   Extractors  : Shared zero-heap TOML/tablet KV, u64, section & twin-identity extractors.      | || [B.0] MAP_4     ||
// || | - [B.5] {Circle}   Dual WHY    : Everyday + Systems rationale & @body_contract (subsystems=4, no_leak=true).    | || [B.0] MAP_5     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] Generic Record Kinds, Document POD & Clamped Copy Helpers | Z=0 COGS ]------------------------+ || [B.1] Z=0 BOX   ||
// || | DOC: WHAT - Defines omnicode_generic_record_t, omnicode_generic_doc_t & zero-heap clamped buffer/bracket cogs.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps worst-case stack strictly fixed while flagging truncation cleanly without libc string ops.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Copies byte-by-byte with NUL closure and tracks quote-aware '['/']' nesting across TOML arrays.     | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Generic Record/Document PODs, Clamped Copy & Quote-Aware Bracket Helpers ]------------------------- | || [B.1.1] PODS    ||
/** @brief Classifies how a fallback record was parsed from `.toml` or `.tablet`. */                                 // | || [B.1] DOC_KIND  ||
enum omnicode_generic_record_kind {                                                                                  // | || [B.1] EN_KIND   ||
  OMNI_GENERIC_REC_TOML_KV = OMNI_RDR_REC_KIND_TOML,                                                                 // | || [B.1] EK_TOML   ||
  OMNI_GENERIC_REC_TABLET_CELL = OMNI_RDR_REC_KIND_CELL,                                                             // | || [B.1] EK_CELL   ||
  OMNI_GENERIC_REC_TABLET_ROW = OMNI_RDR_REC_KIND_ROW                                                                // | || [B.1] EK_ROW    ||
};                                                                                                                   // | || [B.1] EN_END    ||
/** @brief Fixed-capacity C99 POD holding one normalized fallback record. */                                         // | || [B.1] DOC_REC   ||
struct omnicode_generic_record {                                                                                     // | || [B.1] ST_REC    ||
  uint8_t kind;                                                                                                      // | || [B.1] F_KIND    ||
  uint8_t block;                                                                                                     // | || [B.1] F_BLK     ||
  uint8_t room_major;                                                                                                // | || [B.1] F_RMAJ    ||
  uint8_t room_minor;                                                                                                // | || [B.1] F_RMIN    ||
  uint32_t line_no;                                                                                                  // | || [B.1] F_LNO     ||
  uint8_t key_len;                                                                                                   // | || [B.1] F_KLEN    ||
  uint8_t val_len;                                                                                                   // | || [B.1] F_VLEN    ||
  uint8_t section_len;                                                                                               // | || [B.1] F_SLEN    ||
  uint8_t truncated;                                                                                                 // | || [B.1] F_TRUNC   ||
  char section[OMNI_GENERIC_SEC_CAP];                                                                                // | || [B.1] F_SEC     ||
  char key[OMNI_GENERIC_KEY_CAP];                                                                                    // | || [B.1] F_KEY     ||
  char value[OMNI_GENERIC_VAL_CAP];                                                                                  // | || [B.1] F_VAL     ||
};                                                                                                                   // | || [B.1] ST_REC_E  ||
/** @brief Public typedef for @ref omnicode_generic_record. */                                                       // | || [B.1] DOC_RECT  ||
typedef struct omnicode_generic_record omnicode_generic_record_t;                                                    // | || [B.1] TY_REC    ||
/** @brief Stack-bounded doc holding format, identity & up to OMNI_GENERIC_MAX_RECORDS records. */                   // | || [B.1] DOC_DOC   ||
struct omnicode_generic_doc {                                                                                        // | || [B.1] ST_DOC    ||
  uint8_t format;                                                                                                    // | || [B.1] D_FMT     ||
  uint8_t has_identity;                                                                                              // | || [B.1] D_HASID   ||
  uint8_t truncated;                                                                                                 // | || [B.1] D_TRUNC   ||
  uint8_t reserved;                                                                                                  // | || [B.1] D_RES     ||
  uint16_t section_count;                                                                                            // | || [B.1] D_SECS    ||
  uint16_t record_count;                                                                                             // | || [B.1] D_RCNT    ||
  uint32_t total_records_seen;                                                                                       // | || [B.1] D_TOT     ||
  uint32_t lines_scanned;                                                                                            // | || [B.1] D_LSCAN   ||
  omnicode_data_identity_t identity;                                                                                 // | || [B.1] D_ID      ||
  omnicode_generic_record_t records[OMNI_GENERIC_MAX_RECORDS];                                                       // | || [B.1] D_RECS    ||
};                                                                                                                   // | || [B.1] ST_DOC_E  ||
/** @brief Public typedef for @ref omnicode_generic_doc. */                                                          // | || [B.1] DOC_DOCT  ||
typedef struct omnicode_generic_doc omnicode_generic_doc_t;                                                          // | || [B.1] TY_DOC    ||
/** @brief Streaming callback; returns true to continue or false to stop early. */                                   // | || [B.1] DOC_CB    ||
typedef bool (*omni_generic_record_cb_t)(const omnicode_generic_record_t *rec, void *ctx);                           // | || [B.1] TY_CB     ||
/** @brief Zero-initializes a generic document POD cleanly without libc `memset`. */                                 // | || [B.1] DOC_ZERO  ||
static inline void omni_generic_doc_zero(omnicode_generic_doc_t *doc, uint8_t fmt) OMNI_NOEXCEPT {                   // | || [B.1] FN_ZERO   ||
  size_t i = 0U;                                                                                                     // | || [B.1] Z_I       ||
  if (doc == OMNI_NULL) { return; }                                                                                  // | || [B.1] Z_NULL    ||
  doc->format = fmt;                                                                                                 // | || [B.1] Z_FMT     ||
  doc->has_identity = 0U;                                                                                            // | || [B.1] Z_HID     ||
  doc->truncated = 0U;                                                                                               // | || [B.1] Z_TRN     ||
  doc->reserved = 0U;                                                                                                // | || [B.1] Z_RES     ||
  doc->section_count = 0U;                                                                                           // | || [B.1] Z_SCNT    ||
  doc->record_count = 0U;                                                                                            // | || [B.1] Z_RCNT    ||
  doc->total_records_seen = 0U;                                                                                      // | || [B.1] Z_TOT     ||
  doc->lines_scanned = 0U;                                                                                           // | || [B.1] Z_LSCN    ||
  omni_data_identity_zero(&doc->identity);                                                                           // | || [B.1] Z_IDZ     ||
  for (i = 0U; i < OMNI_GENERIC_MAX_RECORDS; ++i) {                                                                  // | || [B.1] Z_LOOP    ||
    omnicode_generic_record_t *r = &doc->records[i];                                                                 // | || [B.1] Z_RP      ||
    r->kind = 0U;                                                                                                    // | || [B.1] Z_RK      ||
    r->block = 0U;                                                                                                   // | || [B.1] Z_RB      ||
    r->room_major = 0U;                                                                                              // | || [B.1] Z_RMJ     ||
    r->room_minor = 0U;                                                                                              // | || [B.1] Z_RMN     ||
    r->line_no = 0U;                                                                                                 // | || [B.1] Z_RLN     ||
    r->key_len = 0U;                                                                                                 // | || [B.1] Z_RKL     ||
    r->val_len = 0U;                                                                                                 // | || [B.1] Z_RVL     ||
    r->section_len = 0U;                                                                                             // | || [B.1] Z_RSL     ||
    r->truncated = 0U;                                                                                               // | || [B.1] Z_RTR     ||
    r->section[0] = '\0';                                                                                            // | || [B.1] Z_RS0     ||
    r->key[0] = '\0';                                                                                                // | || [B.1] Z_RK0     ||
    r->value[0] = '\0';                                                                                              // | || [B.1] Z_RV0     ||
  }                                                                                                                  // | || [B.1] Z_ELOOP   ||
}                                                                                                                    // | || [B.1] FN_ZEROE  ||
/** @brief Copies a slice into a fixed buffer, NUL-terminating and flagging truncation safely. */                    // | || [B.1] DOC_CLMP  ||
static inline void omni_copy_clamped(                                                                                // | || [B.1] FN_CLMP   ||
    char *dst, size_t cap, omni_slice_t src,                                                                         // | || [B.1] CL_P1     ||
    uint8_t *out_len, uint8_t *trunc_flag) OMNI_NOEXCEPT {                                                           // | || [B.1] CL_P2     ||
  size_t copy_n = 0U;                                                                                                // | || [B.1] CL_N      ||
  size_t i = 0U;                                                                                                     // | || [B.1] CL_I      ||
  if (dst == OMNI_NULL || cap == 0U) { return; }                                                                     // | || [B.1] CL_NULL   ||
  copy_n = (src.len < (cap - 1U)) ? src.len : (cap - 1U);                                                            // | || [B.1] CL_MIN    ||
  if (src.len >= cap && trunc_flag != OMNI_NULL) { *trunc_flag = 1U; }                                               // | || [B.1] CL_TRN    ||
  for (i = 0U; i < copy_n; ++i) { dst[i] = src.ptr[i]; }                                                             // | || [B.1] CL_CPY    ||
  dst[copy_n] = '\0';                                                                                                // | || [B.1] CL_NUL    ||
  if (out_len != OMNI_NULL) { *out_len = (uint8_t)copy_n; }                                                          // | || [B.1] CL_OL     ||
}                                                                                                                    // | || [B.1] FN_CLMPE  ||
/** @brief Appends separator + piece into a fixed value buffer safely without exceeding capacity. */                 // | || [B.1] DOC_APND  ||
static inline void omni_append_clamped_sep(                                                                          // | || [B.1] FN_APND   ||
    char *dst, size_t cap, uint8_t *cur_len, const char *sep,                                                        // | || [B.1] AP_P1     ||
    omni_slice_t piece, uint8_t *trunc_flag) OMNI_NOEXCEPT {                                                         // | || [B.1] AP_P2     ||
  size_t pos = 0U;                                                                                                   // | || [B.1] AP_POS    ||
  size_t s_i = 0U;                                                                                                   // | || [B.1] AP_SI     ||
  size_t p_i = 0U;                                                                                                   // | || [B.1] AP_PI     ||
  if (dst == OMNI_NULL || cur_len == OMNI_NULL || cap == 0U) { return; }                                             // | || [B.1] AP_NULL   ||
  pos = (size_t)(*cur_len);                                                                                          // | || [B.1] AP_GP     ||
  if (sep != OMNI_NULL && pos > 0U) {                                                                                // | || [B.1] AP_SEPIF  ||
    while (sep[s_i] != '\0') {                                                                                       // | || [B.1] AP_SW     ||
      if (pos < (cap - 1U)) {                                                                                        // | || [B.1] AP_SFIT   ||
        dst[pos++] = sep[s_i];                                                                                       // | || [B.1] AP_SCH    ||
      } else if (trunc_flag != OMNI_NULL) {                                                                          // | || [B.1] AP_STEL   ||
        *trunc_flag = 1U;                                                                                            // | || [B.1] AP_STF    ||
      }                                                                                                              // | || [B.1] AP_ESF    ||
      s_i += 1U;                                                                                                     // | || [B.1] AP_SINC   ||
    }                                                                                                                // | || [B.1] AP_ESW    ||
  }                                                                                                                  // | || [B.1] AP_ESEP   ||
  while (p_i < piece.len) {                                                                                          // | || [B.1] AP_PW     ||
    if (pos < (cap - 1U)) {                                                                                          // | || [B.1] AP_PFIT   ||
      dst[pos++] = piece.ptr[p_i];                                                                                   // | || [B.1] AP_PCH    ||
    } else if (trunc_flag != OMNI_NULL) {                                                                            // | || [B.1] AP_PTEL   ||
      *trunc_flag = 1U;                                                                                              // | || [B.1] AP_PTF    ||
    }                                                                                                                // | || [B.1] AP_EPF    ||
    p_i += 1U;                                                                                                       // | || [B.1] AP_PINC   ||
  }                                                                                                                  // | || [B.1] AP_EPW    ||
  dst[pos] = '\0';                                                                                                   // | || [B.1] AP_NUL    ||
  *cur_len = (uint8_t)pos;                                                                                           // | || [B.1] AP_SETL   ||
}                                                                                                                    // | || [B.1] FN_APNDE  ||
/** @brief Tracks quote-aware `[` vs `]` depth across multi-line TOML array assignments cleanly. */                  // | || [B.1] DOC_BRK   ||
static inline void omni_update_toml_brackets(omni_slice_t s, int32_t *depth) OMNI_NOEXCEPT {                         // | || [B.1] FN_BRK    ||
  bool in_dq = false;                                                                                                // | || [B.1] BK_DQ     ||
  bool in_sq = false;                                                                                                // | || [B.1] BK_SQ     ||
  bool esc = false;                                                                                                  // | || [B.1] BK_ESC    ||
  size_t i = 0U;                                                                                                     // | || [B.1] BK_I      ||
  if (depth == OMNI_NULL) { return; }                                                                                // | || [B.1] BK_NULL   ||
  for (i = 0U; i < s.len; ++i) {                                                                                     // | || [B.1] BK_LP     ||
    char ch = s.ptr[i];                                                                                              // | || [B.1] BK_CH     ||
    if (esc) { esc = false; continue; }                                                                              // | || [B.1] BK_ESCIF  ||
    if (in_dq) {                                                                                                     // | || [B.1] BK_INDQ   ||
      if (ch == '\\') { esc = true; }                                                                                // | || [B.1] BK_BS     ||
      else if (ch == '"') { in_dq = false; }                                                                         // | || [B.1] BK_DQE    ||
      continue;                                                                                                      // | || [B.1] BK_DQCT   ||
    }                                                                                                                // | || [B.1] BK_EINDQ  ||
    if (in_sq) {                                                                                                     // | || [B.1] BK_INSQ   ||
      if (ch == '\'') { in_sq = false; }                                                                             // | || [B.1] BK_SQE    ||
      continue;                                                                                                      // | || [B.1] BK_SQCT   ||
    }                                                                                                                // | || [B.1] BK_EINSQ  ||
    if (ch == '"') { in_dq = true; }                                                                                 // | || [B.1] BK_ODQ    ||
    else if (ch == '\'') { in_sq = true; }                                                                           // | || [B.1] BK_OSQ    ||
    else if (ch == '[') { *depth += 1; }                                                                             // | || [B.1] BK_LB     ||
    else if (ch == ']' && *depth > 0) { *depth -= 1; }                                                               // | || [B.1] BK_RB     ||
  }                                                                                                                  // | || [B.1] BK_ELP    ||
}                                                                                                                    // | || [B.1] FN_BRKE   ||
/** @brief Emits one fallback record into bounded doc and callback safely. */                                        // | || [B.1] DOC_EMIT  ||
static inline bool omni_generic_emit_record(                                                                         // | || [B.1] FN_EMIT   ||
    const omnicode_generic_record_t *rec, omnicode_generic_doc_t *doc_out,                                           // | || [B.1] EM_P1     ||
    omni_generic_record_cb_t cb, void *ctx, bool *stop_requested) OMNI_NOEXCEPT {                                    // | || [B.1] EM_P2     ||
  if (rec == OMNI_NULL) { return false; }                                                                            // | || [B.1] EM_NULL   ||
  if (doc_out != OMNI_NULL) {                                                                                        // | || [B.1] EM_DOC    ||
    doc_out->total_records_seen += 1U;                                                                               // | || [B.1] EM_TOT    ||
    if (doc_out->record_count < (uint16_t)OMNI_GENERIC_MAX_RECORDS) {                                                // | || [B.1] EM_FIT    ||
      doc_out->records[doc_out->record_count] = *rec;                                                                // | || [B.1] EM_PUT    ||
      doc_out->record_count += 1U;                                                                                   // | || [B.1] EM_INC    ||
    } else {                                                                                                         // | || [B.1] EM_OVER   ||
      doc_out->truncated = 1U;                                                                                       // | || [B.1] EM_TRF    ||
    }                                                                                                                // | || [B.1] EM_EFIT   ||
  }                                                                                                                  // | || [B.1] EM_EDOC   ||
  if (cb != OMNI_NULL && !cb(rec, ctx)) {                                                                            // | || [B.1] EM_CB     ||
    if (stop_requested != OMNI_NULL) { *stop_requested = true; }                                                     // | || [B.1] EM_STP    ||
    return false;                                                                                                    // | || [B.1] EM_CBF    ||
  }                                                                                                                  // | || [B.1] EM_ECB    ||
  return true;                                                                                                       // | || [B.1] EM_OK     ||
}                                                                                                                    // | || [B.1] FN_EMITE  ||
/** @brief Returns true if slice starts cleanly with `#!` executable shebang prefix. */                              // | || [B.1] DOC_SHB   ||
static inline bool omni_is_wx_shebang_slice(omni_slice_t s) OMNI_NOEXCEPT {                                          // | || [B.1] FN_SHB    ||
  omni_slice_t t = omni_slice_trim(s);                                                                               // | || [B.1] SHB_T     ||
  return (t.len >= (size_t)OMNI_RDR_PAIR_MIN_LEN && t.ptr[0] == '#' && t.ptr[1] == '!');                             // | || [B.1] SHB_RET   ||
}                                                                                                                    // | || [B.1] FN_SHBE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: [Square] Format Auto-Detector & Generic `.toml` Fallback Parser | Z=0 COGS ]---------------------------+ || [B.2] Z=0 BOX   ||
// || | DOC: WHAT - Auto-detects .toml vs Option A .tablet and streams arbitrary .toml buffers into generic records.    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Rejects #! W^X shebangs and empty files while preserving multi-line array bracket scope cleanly.    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Probes [schema] identity via scan.h and streams sections/KV lines using zero heap allocations.      | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Format Auto-Detector & Generic Quote-Aware `.toml` Stream Parser ]--------------------------------- | || [B.2.1] TOML    ||
/** @brief Auto-detects whether raw text looks like Option A `.tablet` or traditional `.toml`. */                    // | || [B.2] DOC_DET   ||
OMNI_NODISCARD static inline uint8_t omni_detect_document_format(                                                    // | || [B.2] FN_DET    ||
    const char *buf, size_t len) OMNI_NOEXCEPT {                                                                     // | || [B.2] DT_P1     ||
  size_t cursor = 0U;                                                                                                // | || [B.2] DT_CUR    ||
  omni_slice_t line;                                                                                                 // | || [B.2] DT_LINE   ||
  if (buf == OMNI_NULL || len == 0U) { return (uint8_t)OMNI_FMT_TOML; }                                              // | || [B.2] DT_NULL   ||
  while (omni_next_line(buf, len, &cursor, &line)) {                                                                 // | || [B.2] DT_LP     ||
    omni_slice_t t = omni_slice_trim(line);                                                                          // | || [B.2] DT_TRM    ||
    if (t.len == 0U || t.ptr[0] == '#') { continue; }                                                                // | || [B.2] DT_SKP    ||
    if (omni_slice_starts_with(t, "+===") || omni_slice_starts_with(t, "+---") ||                                    // | || [B.2] DT_T1     ||
        omni_slice_starts_with(t, "||") || t.ptr[0] == '|') {                                                        // | || [B.2] DT_T2     ||
      return (uint8_t)OMNI_FMT_TABLET;                                                                               // | || [B.2] DT_RETT   ||
    }                                                                                                                // | || [B.2] DT_ET     ||
    return (uint8_t)OMNI_FMT_TOML;                                                                                   // | || [B.2] DT_RETTOM ||
  }                                                                                                                  // | || [B.2] DT_ELP    ||
  return (uint8_t)OMNI_FMT_TOML;                                                                                     // | || [B.2] DT_DEF    ||
}                                                                                                                    // | || [B.2] FN_DETE   ||
/** @brief Extracts clean section name from `[sec]` or `[[tbl]]` slice and copies into cur_sec. */                   // | || [B.2] DOC_SEC   ||
static inline bool omni_parse_toml_section_hdr(                                                                      // | || [B.2] FN_SEC    ||
    omni_slice_t line, char *cur_sec, uint8_t *cur_sec_len) OMNI_NOEXCEPT {                                          // | || [B.2] SC_P1     ||
  omni_slice_t inner;                                                                                                // | || [B.2] SC_IN     ||
  uint8_t trunc = 0U;                                                                                                // | || [B.2] SC_TR     ||
  const size_t pair_n = (size_t)OMNI_RDR_PAIR_MIN_LEN;                                                               // | || [B.2] SC_PRN    ||
  if (line.len < pair_n || line.ptr[0] != '[' || line.ptr[line.len - 1U] != ']') {                                   // | || [B.2] SC_CHK    ||
    return false;                                                                                                    // | || [B.2] SC_RET0   ||
  }                                                                                                                  // | || [B.2] SC_ECHK   ||
  inner.ptr = line.ptr + 1U;                                                                                         // | || [B.2] SC_P      ||
  inner.len = line.len - pair_n;                                                                                     // | || [B.2] SC_L      ||
  if (inner.len >= pair_n && inner.ptr[0] == '[' && inner.ptr[inner.len - 1U] == ']') {                              // | || [B.2] SC_ARR    ||
    inner.ptr += 1U;                                                                                                 // | || [B.2] SC_AP     ||
    inner.len -= pair_n;                                                                                             // | || [B.2] SC_AL     ||
  }                                                                                                                  // | || [B.2] SC_EARR   ||
  inner = omni_slice_trim(inner);                                                                                    // | || [B.2] SC_TRM    ||
  omni_copy_clamped(cur_sec, OMNI_GENERIC_SEC_CAP, inner, cur_sec_len, &trunc);                                      // | || [B.2] SC_CPY    ||
  return true;                                                                                                       // | || [B.2] SC_OK     ||
}                                                                                                                    // | || [B.2] FN_SECE   ||
/** @brief Parses any 7-bit ASCII `.toml` stream into records and doc summary. */                                    // | || [B.2] DOC_TOMLS ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_generic_toml_stream(                               // | || [B.2] FN_TOMLS  ||
    const char *buf, size_t len, omnicode_generic_doc_t *doc_out,                                                    // | || [B.2] TS_P1     ||
    omni_generic_record_cb_t cb, void *ctx) OMNI_NOEXCEPT {                                                          // | || [B.2] TS_P2     ||
  size_t cursor = 0U;                                                                                                // | || [B.2] TS_CUR    ||
  size_t line_no = 0U;                                                                                               // | || [B.2] TS_LNO    ||
  omni_slice_t line;                                                                                                 // | || [B.2] TS_LINE   ||
  omni_slice_t k;                                                                                                    // | || [B.2] TS_KEY    ||
  omni_slice_t v;                                                                                                    // | || [B.2] TS_VALS   ||
  int32_t brk_depth = 0;                                                                                             // | || [B.2] TS_BRK    ||
  uint16_t sec_cnt = 0U;                                                                                             // | || [B.2] TS_SCNT   ||
  uint32_t seen_cnt = 0U;                                                                                            // | || [B.2] TS_TOT    ||
  char cur_sec[OMNI_GENERIC_SEC_CAP];                                                                                // | || [B.2] TS_SEC    ||
  uint8_t cur_sec_len = 0U;                                                                                          // | || [B.2] TS_SECL   ||
  bool stop_req = false;                                                                                             // | || [B.2] TS_STP    ||
  omnicode_data_identity_t probed_id;                                                                                // | || [B.2] TS_PID    ||
  if (!omni_validate_ascii_span(buf, len) || len == 0U) { return OMNI_SCAN_ERR_PARITY; }                             // | || [B.2] TS_VAL    ||
  if (doc_out != OMNI_NULL) {                                                                                        // | || [B.2] TS_DOCZ   ||
    omni_generic_doc_zero(doc_out, (uint8_t)OMNI_FMT_TOML);                                                          // | || [B.2] TS_DZ     ||
    omni_data_identity_zero(&probed_id);                                                                             // | || [B.2] TS_IDZ    ||
    if (omni_parse_schema_identity_toml(buf, len, &probed_id) == OMNI_SCAN_OK) {                                     // | || [B.2] TS_PRB    ||
      doc_out->identity = probed_id;                                                                                 // | || [B.2] TS_SETID  ||
      doc_out->has_identity = 1U;                                                                                    // | || [B.2] TS_HID    ||
    }                                                                                                                // | || [B.2] TS_EPRB   ||
  }                                                                                                                  // | || [B.2] TS_EDOCZ  ||
  cur_sec[0] = '\0';                                                                                                 // | || [B.2] TS_ZSEC   ||
  while (omni_next_line(buf, len, &cursor, &line)) {                                                                 // | || [B.2] TS_LOOP   ||
    omni_slice_t raw_t = omni_slice_trim(line);                                                                      // | || [B.2] TS_RTRM   ||
    line_no += 1U;                                                                                                   // | || [B.2] TS_LINC   ||
    if (doc_out != OMNI_NULL) { doc_out->lines_scanned = (uint32_t)line_no; }                                        // | || [B.2] TS_LSCN   ||
    if (omni_is_wx_shebang_slice(raw_t)) { return OMNI_SCAN_ERR_WX_HALT; }                                           // | || [B.2] TS_SHB    ||
    line = omni_slice_trim(omni_strip_toml_comment(line));                                                           // | || [B.2] TS_CLN    ||
    if (line.len == 0U) { continue; }                                                                                // | || [B.2] TS_EMP    ||
    if (brk_depth > 0) { omni_update_toml_brackets(line, &brk_depth); continue; }                                    // | || [B.2] TS_BKD    ||
    if (omni_parse_toml_section_hdr(line, cur_sec, &cur_sec_len)) {                                                  // | || [B.2] TS_SECIF  ||
      sec_cnt += 1U;                                                                                                 // | || [B.2] TS_SCINC  ||
      if (doc_out != OMNI_NULL) { doc_out->section_count = sec_cnt; }                                                // | || [B.2] TS_SDSET  ||
      continue;                                                                                                      // | || [B.2] TS_CONT2  ||
    }                                                                                                                // | || [B.2] TS_ESECIF ||
    if (omni_split_once_char(line, '=', &k, &v)) {                                                                   // | || [B.2] TS_KVIF   ||
      omnicode_generic_record_t rec;                                                                                 // | || [B.2] TS_REC    ||
      omni_slice_t uq;                                                                                               // | || [B.2] TS_UQ     ||
      omni_slice_t sec_slice;                                                                                        // | || [B.2] TS_SS     ||
      uint8_t dummy_len = 0U;                                                                                        // | || [B.2] TS_DL     ||
      k = omni_slice_trim(k);                                                                                        // | || [B.2] TS_KT     ||
      v = omni_slice_trim(v);                                                                                        // | || [B.2] TS_VT     ||
      if (!omni_unquote_toml(v, &uq)) { uq = v; }                                                                    // | || [B.2] TS_UQIF   ||
      rec.kind = (uint8_t)OMNI_GENERIC_REC_TOML_KV;                                                                  // | || [B.2] TS_RKND   ||
      rec.block = 0U;                                                                                                // | || [B.2] TS_RBLK   ||
      rec.room_major = 0U;                                                                                           // | || [B.2] TS_RMJ    ||
      rec.room_minor = 0U;                                                                                           // | || [B.2] TS_RMN    ||
      rec.line_no = (uint32_t)line_no;                                                                               // | || [B.2] TS_RLN    ||
      rec.truncated = 0U;                                                                                            // | || [B.2] TS_RTRN   ||
      sec_slice.ptr = cur_sec;                                                                                       // | || [B.2] TS_SP     ||
      sec_slice.len = (size_t)cur_sec_len;                                                                           // | || [B.2] TS_SL     ||
      omni_copy_clamped(                                                                                             // | || [B.2] TS_SCP1   ||
          rec.section, OMNI_GENERIC_SEC_CAP, sec_slice, &rec.section_len, &dummy_len);                               // | || [B.2] TS_SCP2   ||
      omni_copy_clamped(rec.key, OMNI_GENERIC_KEY_CAP, k, &rec.key_len, &rec.truncated);                             // | || [B.2] TS_KCP    ||
      omni_copy_clamped(rec.value, OMNI_GENERIC_VAL_CAP, uq, &rec.val_len, &rec.truncated);                          // | || [B.2] TS_VCP    ||
      seen_cnt += 1U;                                                                                                // | || [B.2] TS_SEEN   ||
      omni_update_toml_brackets(v, &brk_depth);                                                                      // | || [B.2] TS_VBK    ||
      if (!omni_generic_emit_record(&rec, doc_out, cb, ctx, &stop_req) && stop_req) { break; }                       // | || [B.2] TS_EMIT   ||
    }                                                                                                                // | || [B.2] TS_EKVIF  ||
  }                                                                                                                  // | || [B.2] TS_ELOOP  ||
  if (sec_cnt == 0U && seen_cnt == 0U && !stop_req) { return OMNI_SCAN_ERR_PARITY; }                                 // | || [B.2] TS_ECHK   ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.2] TS_OK     ||
}                                                                                                                    // | || [B.2] FN_TOMLSE ||
/** @brief Parses any valid `.toml` bytes into bounded generic doc cleanly. */                                       // | || [B.2] DOC_TOML  ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_generic_toml(                                      // | || [B.2] FN_TOML   ||
    const char *buf, size_t len, omnicode_generic_doc_t *out) OMNI_NOEXCEPT {                                        // | || [B.2] TM_P1     ||
  if (out == OMNI_NULL) { return OMNI_SCAN_ERR_PARITY; }                                                             // | || [B.2] TM_NULL   ||
  return omni_parse_generic_toml_stream(buf, len, out, OMNI_NULL, OMNI_NULL);                                        // | || [B.2] TM_CALL   ||
}                                                                                                                    // | || [B.2] FN_TOMLE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: <Triangle> Geometric `.tablet` Fallback Parser, Dispatch & Key Lookup | Z=0 COGS ]---------------------+ || [B.3] Z=0 BOX   ||
// || | DOC: WHAT - Walks Option A 5-Block .tablet vaults via scan/vault.h, dispatching cells/rows & auto-format reads. | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Verifies 143/140/100 vault walls, ROOM coordinates & W^X passivity before emitting any surface row. | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Splits pipe columns cleanly, classifies KV cells vs data rows, and provides bounded key lookup.     | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Option A `.tablet` Row Classifier, Stream Parser & Unified Dispatch ]------------------------------ | || [B.3.1] TABLET  ||
/** @brief Returns true if slice is a compact identifier usable in `.tablet` cells. */                               // | || [B.3] DOC_IDK   ||
static inline bool omni_is_tablet_ident_key(omni_slice_t s) OMNI_NOEXCEPT {                                          // | || [B.3] FN_IDK    ||
  size_t i = 0U;                                                                                                     // | || [B.3] IK_I      ||
  if (s.len == 0U || s.len > (size_t)OMNI_RDR_IDENT_KEY_MAX_LEN ||                                                   // | || [B.3] IK_PRE1   ||
      omni_slice_starts_with(s, "http") || omni_slice_starts_with(s, "//")) {                                        // | || [B.3] IK_PRE2   ||
    return false;                                                                                                    // | || [B.3] IK_RET0   ||
  }                                                                                                                  // | || [B.3] IK_EPRE   ||
  for (i = 0U; i < s.len; ++i) {                                                                                     // | || [B.3] IK_LP     ||
    unsigned char ch = (unsigned char)s.ptr[i];                                                                      // | || [B.3] IK_CH     ||
    bool is_alpha = (ch >= 'a' && ch <= 'z') || (ch >= 'A' && ch <= 'Z');                                            // | || [B.3] IK_ALP    ||
    bool is_num = (ch >= '0' && ch <= '9');                                                                          // | || [B.3] IK_NUM    ||
    bool is_sym = (ch == '_' || ch == '.' || ch == '-' || ch == '@');                                                // | || [B.3] IK_SYM    ||
    if (!is_alpha && !is_num && !is_sym) { return false; }                                                           // | || [B.3] IK_CHK    ||
  }                                                                                                                  // | || [B.3] IK_ELP    ||
  return true;                                                                                                       // | || [B.3] IK_OK     ||
}                                                                                                                    // | || [B.3] FN_IDKE   ||
/** @brief Filters decorative dividers and ROOM headers from fallback rows cleanly. */                               // | || [B.3] DOC_SKP   ||
static inline bool omni_should_skip_tablet_inner(omni_slice_t s) OMNI_NOEXCEPT {                                     // | || [B.3] FN_SKP    ||
  return (s.len == 0U || s.ptr[0] == '+' || omni_slice_starts_with(s, "---") ||                                      // | || [B.3] SK_1      ||
          omni_slice_starts_with(s, "===") || omni_slice_starts_with(s, "ROOM "));                                   // | || [B.3] SK_2      ||
}                                                                                                                    // | || [B.3] FN_SKPE   ||
/** @brief Formats `"ROOM X.Y"` or `"BLOCK M"` cleanly into a fixed buffer. */                                       // | || [B.3] DOC_RMFMT ||
static inline void omni_format_room_label(                                                                           // | || [B.3] FN_RMFMT  ||
    uint8_t block, uint8_t rmaj, uint8_t rmin, char *dst, uint8_t *out_len) OMNI_NOEXCEPT {                          // | || [B.3] RF_P1     ||
  size_t pos = 0U;                                                                                                   // | || [B.3] RF_POS    ||
  const char *pfx = (rmaj > 0U) ? "ROOM " : "BLOCK ";                                                                // | || [B.3] RF_PFX    ||
  uint8_t primary = (rmaj > 0U) ? rmaj : block;                                                                      // | || [B.3] RF_PRM    ||
  const uint8_t rdx = (uint8_t)OMNI_RDR_DEC_RADIX;                                                                   // | || [B.3] RF_RDX    ||
  size_t i = 0U;                                                                                                     // | || [B.3] RF_I      ||
  if (dst == OMNI_NULL || out_len == OMNI_NULL) { return; }                                                          // | || [B.3] RF_NULL   ||
  while (pfx[i] != '\0' && pos < (OMNI_GENERIC_SEC_CAP - (size_t)OMNI_RDR_ROOM_TAIL_RESERVE)) {                      // | || [B.3] RF_LP     ||
    dst[pos++] = pfx[i++];                                                                                           // | || [B.3] RF_CH     ||
  }                                                                                                                  // | || [B.3] RF_ELP    ||
  if (primary >= rdx) { dst[pos++] = (char)('0' + (primary / rdx)); }                                                // | || [B.3] RF_D10    ||
  dst[pos++] = (char)('0' + (primary % rdx));                                                                        // | || [B.3] RF_C1     ||
  if (rmaj > 0U) {                                                                                                   // | || [B.3] RF_MINIF  ||
    dst[pos++] = '.';                                                                                                // | || [B.3] RF_DOT    ||
    if (rmin >= rdx) { dst[pos++] = (char)('0' + (rmin / rdx)); }                                                    // | || [B.3] RF_M10    ||
    dst[pos++] = (char)('0' + (rmin % rdx));                                                                         // | || [B.3] RF_MC1    ||
  }                                                                                                                  // | || [B.3] RF_EMIN   ||
  dst[pos] = '\0';                                                                                                   // | || [B.3] RF_NUL    ||
  *out_len = (uint8_t)pos;                                                                                           // | || [B.3] RF_LEN    ||
}                                                                                                                    // | || [B.3] FN_RMFMTE ||
/** @brief Splits trimmed inner tablet line on `|` dividers into non-empty tokens cleanly. */                        // | || [B.3] DOC_SPL   ||
static inline size_t omni_split_generic_pipes(                                                                       // | || [B.3] FN_SPL    ||
    omni_slice_t inner, omni_slice_t *cols, size_t cap) OMNI_NOEXCEPT {                                              // | || [B.3] SP_P1     ||
  omni_slice_t rem = omni_slice_trim(inner);                                                                         // | || [B.3] SP_REM    ||
  size_t count = 0U;                                                                                                 // | || [B.3] SP_CNT    ||
  omni_slice_t left;                                                                                                 // | || [B.3] SP_L      ||
  omni_slice_t right;                                                                                                // | || [B.3] SP_R      ||
  if (cols == OMNI_NULL || cap == 0U) { return 0U; }                                                                 // | || [B.3] SP_NULL   ||
  if (rem.len > 0U && rem.ptr[0] == '|') {                                                                           // | || [B.3] SP_LBAR   ||
    rem.ptr += 1U;                                                                                                   // | || [B.3] SP_LP     ||
    rem.len -= 1U;                                                                                                   // | || [B.3] SP_LL     ||
    rem = omni_slice_trim(rem);                                                                                      // | || [B.3] SP_LT     ||
  }                                                                                                                  // | || [B.3] SP_ELBAR  ||
  if (rem.len > 0U && rem.ptr[rem.len - 1U] == '|') {                                                                // | || [B.3] SP_RBAR   ||
    rem.len -= 1U;                                                                                                   // | || [B.3] SP_RL     ||
    rem = omni_slice_trim(rem);                                                                                      // | || [B.3] SP_RT     ||
  }                                                                                                                  // | || [B.3] SP_ERBAR  ||
  while (omni_split_once_char(rem, '|', &left, &right)) {                                                            // | || [B.3] SP_LOOP   ||
    omni_slice_t tok = omni_slice_trim(left);                                                                        // | || [B.3] SP_TOK    ||
    if (tok.len > 0U && count < cap) { cols[count++] = tok; }                                                        // | || [B.3] SP_ADD    ||
    rem = right;                                                                                                     // | || [B.3] SP_NEXT   ||
  }                                                                                                                  // | || [B.3] SP_ELOOP  ||
  rem = omni_slice_trim(rem);                                                                                        // | || [B.3] SP_TAIL   ||
  if (rem.len > 0U && count < cap) { cols[count++] = rem; }                                                          // | || [B.3] SP_TADD   ||
  return count;                                                                                                      // | || [B.3] SP_RET    ||
}                                                                                                                    // | || [B.3] FN_SPLE   ||
/** @brief Parses one Option A `.tablet` data row into cell or row records. */                                       // | || [B.3] DOC_TROW  ||
static inline bool omni_process_generic_tablet_row(                                                                  // | || [B.3] FN_TROW   ||
    omni_slice_t inner, uint8_t block, uint8_t rmaj, uint8_t rmin, uint32_t line_no,                                 // | || [B.3] TR_P1     ||
    omnicode_generic_doc_t *doc_out, omni_generic_record_cb_t cb, void *ctx,                                         // | || [B.3] TR_P2     ||
    bool *stop_req) OMNI_NOEXCEPT {                                                                                  // | || [B.3] TR_P3     ||
  omni_slice_t trimmed = omni_slice_trim(inner);                                                                     // | || [B.3] TR_TRM    ||
  omnicode_generic_record_t base;                                                                                    // | || [B.3] TR_BASE   ||
  if (omni_should_skip_tablet_inner(trimmed)) { return true; }                                                       // | || [B.3] TR_SKP    ||
  base.block = block;                                                                                                // | || [B.3] TR_BBLK   ||
  base.room_major = rmaj;                                                                                            // | || [B.3] TR_BRMJ   ||
  base.room_minor = rmin;                                                                                            // | || [B.3] TR_BRMN   ||
  base.line_no = line_no;                                                                                            // | || [B.3] TR_BLN    ||
  base.truncated = 0U;                                                                                               // | || [B.3] TR_BTRN   ||
  omni_format_room_label(block, rmaj, rmin, base.section, &base.section_len);                                        // | || [B.3] TR_BSEC   ||
  if (omni_slice_find_char(trimmed, '|') >= 0) {                                                                     // | || [B.3] TR_PIPIF  ||
    omni_slice_t cols[OMNI_GENERIC_MAX_COLS];                                                                        // | || [B.3] TR_COLS   ||
    size_t n = omni_split_generic_pipes(trimmed, cols, OMNI_GENERIC_MAX_COLS);                                       // | || [B.3] TR_N      ||
    bool all_kv = true;                                                                                              // | || [B.3] TR_AKV    ||
    size_t i = 0U;                                                                                                   // | || [B.3] TR_I      ||
    if (n == 0U || omni_should_skip_tablet_inner(cols[0])) { return true; }                                          // | || [B.3] TR_N0     ||
    for (i = 0U; i < n; ++i) {                                                                                       // | || [B.3] TR_CHKLP  ||
      omni_slice_t ck;                                                                                               // | || [B.3] TR_CK     ||
      omni_slice_t cv;                                                                                               // | || [B.3] TR_CV     ||
      if (!omni_split_once_char(cols[i], ':', &ck, &cv)) { all_kv = false; break; }                                  // | || [B.3] TR_CSPL   ||
      ck = omni_slice_trim(ck);                                                                                      // | || [B.3] TR_CKT    ||
      cv = omni_slice_trim(cv);                                                                                      // | || [B.3] TR_CVT    ||
      if (!omni_is_tablet_ident_key(ck) || cv.len == 0U) { all_kv = false; break; }                                  // | || [B.3] TR_CKV    ||
    }                                                                                                                // | || [B.3] TR_ECHKLP ||
    if (all_kv) {                                                                                                    // | || [B.3] TR_AKVIF  ||
      for (i = 0U; i < n; ++i) {                                                                                     // | || [B.3] TR_KLP    ||
        omni_slice_t ck;                                                                                             // | || [B.3] TR_KK     ||
        omni_slice_t cv;                                                                                             // | || [B.3] TR_KV     ||
        omnicode_generic_record_t rec = base;                                                                        // | || [B.3] TR_KREC   ||
        if (!omni_split_once_char(cols[i], ':', &ck, &cv)) { continue; }                                             // | || [B.3] TR_KSPL   ||
        ck = omni_slice_trim(ck);                                                                                    // | || [B.3] TR_KKT    ||
        cv = omni_slice_trim(cv);                                                                                    // | || [B.3] TR_KVT    ||
        rec.kind = (uint8_t)OMNI_GENERIC_REC_TABLET_CELL;                                                            // | || [B.3] TR_KKND   ||
        omni_copy_clamped(rec.key, OMNI_GENERIC_KEY_CAP, ck, &rec.key_len, &rec.truncated);                          // | || [B.3] TR_KKCP   ||
        omni_copy_clamped(rec.value, OMNI_GENERIC_VAL_CAP, cv, &rec.val_len, &rec.truncated);                        // | || [B.3] TR_KVCP   ||
        if (!omni_generic_emit_record(&rec, doc_out, cb, ctx, stop_req)) { return false; }                           // | || [B.3] TR_KEMT   ||
      }                                                                                                              // | || [B.3] TR_EKLP   ||
      return true;                                                                                                   // | || [B.3] TR_AKVOK  ||
    }                                                                                                                // | || [B.3] TR_EAKV   ||
    base.kind = (uint8_t)OMNI_GENERIC_REC_TABLET_ROW;                                                                // | || [B.3] TR_RKND   ||
    omni_copy_clamped(base.key, OMNI_GENERIC_KEY_CAP, cols[0], &base.key_len, &base.truncated);                      // | || [B.3] TR_RKCP   ||
    base.val_len = 0U;                                                                                               // | || [B.3] TR_RVL0   ||
    base.value[0] = '\0';                                                                                            // | || [B.3] TR_RV0    ||
    for (i = 1U; i < n; ++i) {                                                                                       // | || [B.3] TR_JLP    ||
      omni_append_clamped_sep(                                                                                       // | || [B.3] TR_JAP1   ||
          base.value, OMNI_GENERIC_VAL_CAP, &base.val_len, " | ", cols[i], &base.truncated);                         // | || [B.3] TR_JAP2   ||
    }                                                                                                                // | || [B.3] TR_EJLP   ||
    return omni_generic_emit_record(&base, doc_out, cb, ctx, stop_req);                                              // | || [B.3] TR_REMT   ||
  }                                                                                                                  // | || [B.3] TR_EPIPIF ||
  if (trimmed.len > 0U && trimmed.ptr[0] == ':') {                                                                   // | || [B.3] TR_SCNL   ||
    trimmed.ptr += 1U;                                                                                               // | || [B.3] TR_SCNLP  ||
    trimmed.len -= 1U;                                                                                               // | || [B.3] TR_SCNLL  ||
    trimmed = omni_slice_trim(trimmed);                                                                              // | || [B.3] TR_SCNLT  ||
  }                                                                                                                  // | || [B.3] TR_ESCNL  ||
  if (trimmed.len > 0U && trimmed.ptr[trimmed.len - 1U] == ':') {                                                    // | || [B.3] TR_SCNR   ||
    trimmed.len -= 1U;                                                                                               // | || [B.3] TR_SCNRL  ||
    trimmed = omni_slice_trim(trimmed);                                                                              // | || [B.3] TR_SCNRT  ||
  }                                                                                                                  // | || [B.3] TR_ESCNR  ||
  {                                                                                                                  // | || [B.3] TR_BLK    ||
    omni_slice_t ck;                                                                                                 // | || [B.3] TR_CK2    ||
    omni_slice_t cv;                                                                                                 // | || [B.3] TR_CV2    ||
    if (omni_split_once_char(trimmed, ':', &ck, &cv) ||                                                              // | || [B.3] TR_CSPL2A ||
        omni_split_once_char(trimmed, '=', &ck, &cv)) {                                                              // | || [B.3] TR_CSPL2B ||
      ck = omni_slice_trim(ck);                                                                                      // | || [B.3] TR_CK2T   ||
      cv = omni_slice_trim(cv);                                                                                      // | || [B.3] TR_CV2T   ||
      if (ck.len > 0U && cv.len > 0U) {                                                                              // | || [B.3] TR_CKV2   ||
        base.kind = (uint8_t)OMNI_GENERIC_REC_TABLET_CELL;                                                           // | || [B.3] TR_CKND2  ||
        omni_copy_clamped(                                                                                           // | || [B.3] TR_KKCP2A ||
            base.key, OMNI_GENERIC_KEY_CAP, ck, &base.key_len, &base.truncated);                                     // | || [B.3] TR_KKCP2B ||
        omni_copy_clamped(                                                                                           // | || [B.3] TR_KVCP2A ||
            base.value, OMNI_GENERIC_VAL_CAP, cv, &base.val_len, &base.truncated);                                   // | || [B.3] TR_KVCP2B ||
        return omni_generic_emit_record(&base, doc_out, cb, ctx, stop_req);                                          // | || [B.3] TR_CEMT2  ||
      }                                                                                                              // | || [B.3] TR_ECKV2  ||
    }                                                                                                                // | || [B.3] TR_ECSPL2 ||
  }                                                                                                                  // | || [B.3] TR_EBLK   ||
  return true;                                                                                                       // | || [B.3] TR_RET    ||
}                                                                                                                    // | || [B.3] FN_TROWE  ||
/** @brief Parses any Option A `.tablet` vault stream via callback and optional document summary. */                 // | || [B.3] DOC_TABS  ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_generic_tablet_stream(                             // | || [B.3] FN_TABS   ||
    const char *buf, size_t len, omnicode_generic_doc_t *doc_out,                                                    // | || [B.3] TB_P1     ||
    omni_generic_record_cb_t cb, void *ctx) OMNI_NOEXCEPT {                                                          // | || [B.3] TB_P2     ||
  size_t cursor = 0U;                                                                                                // | || [B.3] TB_CUR    ||
  size_t line_no = 0U;                                                                                               // | || [B.3] TB_LNO    ||
  omni_slice_t line;                                                                                                 // | || [B.3] TB_LINE   ||
  omnicode_tablet_vault_cursor_t vcur;                                                                               // | || [B.3] TB_VCUR   ||
  uint8_t last_blk = 0U;                                                                                             // | || [B.3] TB_LBLK   ||
  uint8_t last_rmj = 0U;                                                                                             // | || [B.3] TB_LRMJ   ||
  uint8_t last_rmn = 0U;                                                                                             // | || [B.3] TB_LRMN   ||
  bool stop_req = false;                                                                                             // | || [B.3] TB_STP    ||
  omnicode_data_identity_t probed_id;                                                                                // | || [B.3] TB_PID    ||
  if (!omni_validate_ascii_span(buf, len) || len == 0U) { return OMNI_SCAN_ERR_PARITY; }                             // | || [B.3] TB_VAL    ||
  if (doc_out != OMNI_NULL) {                                                                                        // | || [B.3] TB_DOCZ   ||
    omni_generic_doc_zero(doc_out, (uint8_t)OMNI_FMT_TABLET);                                                        // | || [B.3] TB_DZ     ||
    omni_data_identity_zero(&probed_id);                                                                             // | || [B.3] TB_IDZ    ||
    if (omni_parse_schema_identity_tablet(buf, len, &probed_id) == OMNI_SCAN_OK) {                                   // | || [B.3] TB_PRB    ||
      doc_out->identity = probed_id;                                                                                 // | || [B.3] TB_SETID  ||
      doc_out->has_identity = 1U;                                                                                    // | || [B.3] TB_HID    ||
    }                                                                                                                // | || [B.3] TB_EPRB   ||
  }                                                                                                                  // | || [B.3] TB_EDOCZ  ||
  omni_tablet_vault_cursor_init(&vcur);                                                                              // | || [B.3] TB_VINIT  ||
  while (omni_next_line(buf, len, &cursor, &line)) {                                                                 // | || [B.3] TB_LOOP   ||
    omni_slice_t inner;                                                                                              // | || [B.3] TB_INR    ||
    omni_slice_t gutter;                                                                                             // | || [B.3] TB_GTR    ||
    bool is_data_row = false;                                                                                        // | || [B.3] TB_DROW   ||
    enum omnicode_scan_status st;                                                                                    // | || [B.3] TB_ST     ||
    line_no += 1U;                                                                                                   // | || [B.3] TB_LINC   ||
    if (doc_out != OMNI_NULL) { doc_out->lines_scanned = (uint32_t)line_no; }                                        // | || [B.3] TB_LSCN   ||
    st = omni_tablet_vault_cursor_step(&vcur, line, line_no, &inner, &gutter, &is_data_row);                         // | || [B.3] TB_VSTEP  ||
    if (st != OMNI_SCAN_OK) { return st; }                                                                           // | || [B.3] TB_STCHK  ||
    if (!is_data_row) { continue; }                                                                                  // | || [B.3] TB_NDROW  ||
    if (vcur.cur_block != last_blk || vcur.rmaj != last_rmj || vcur.rmin != last_rmn) {                              // | || [B.3] TB_RMIF   ||
      last_blk = vcur.cur_block;                                                                                     // | || [B.3] TB_LBS    ||
      last_rmj = vcur.rmaj;                                                                                          // | || [B.3] TB_LRJS   ||
      last_rmn = vcur.rmin;                                                                                          // | || [B.3] TB_LRNS   ||
      if (doc_out != OMNI_NULL) { doc_out->section_count += 1U; }                                                    // | || [B.3] TB_SCINC  ||
    }                                                                                                                // | || [B.3] TB_ERMIF  ||
    if (!stop_req) {                                                                                                 // | || [B.3] TB_STPIF  ||
      uint32_t ln32 = (uint32_t)line_no;                                                                             // | || [B.3] TB_LN32   ||
      (void)omni_process_generic_tablet_row(                                                                         // | || [B.3] TB_PRC1   ||
          inner, vcur.cur_block, vcur.rmaj, vcur.rmin, ln32, doc_out, cb, ctx, &stop_req);                           // | || [B.3] TB_PRC2   ||
    }                                                                                                                // | || [B.3] TB_ESTP   ||
  }                                                                                                                  // | || [B.3] TB_ELOOP  ||
  if (omni_tablet_vault_cursor_finish(&vcur) != OMNI_SCAN_OK) { return OMNI_SCAN_ERR_WX_HALT; }                      // | || [B.3] TB_VFIN   ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.3] TB_OK     ||
}                                                                                                                    // | || [B.3] FN_TABSE  ||
/** @brief Parses any Option A `.tablet` file into bounded @ref omnicode_generic_doc_t cleanly. */                   // | || [B.3] DOC_TAB   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_generic_tablet(                                    // | || [B.3] FN_TAB    ||
    const char *buf, size_t len, omnicode_generic_doc_t *out) OMNI_NOEXCEPT {                                        // | || [B.3] TB2_P1    ||
  if (out == OMNI_NULL) { return OMNI_SCAN_ERR_PARITY; }                                                             // | || [B.3] TB2_NULL  ||
  return omni_parse_generic_tablet_stream(buf, len, out, OMNI_NULL, OMNI_NULL);                                      // | || [B.3] TB2_CALL  ||
}                                                                                                                    // | || [B.3] FN_TABE   ||
/** @brief Auto-detects `.toml` vs `.tablet` and parses any fallback stream cleanly via callback. */                 // | || [B.3] DOC_ANYS  ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_any_document_stream(                               // | || [B.3] FN_ANYS   ||
    const char *buf, size_t len, omnicode_generic_doc_t *doc_out,                                                    // | || [B.3] AN_P1     ||
    omni_generic_record_cb_t cb, void *ctx) OMNI_NOEXCEPT {                                                          // | || [B.3] AN_P2     ||
  if (omni_detect_document_format(buf, len) == (uint8_t)OMNI_FMT_TABLET) {                                           // | || [B.3] AN_MAT    ||
    return omni_parse_generic_tablet_stream(buf, len, doc_out, cb, ctx);                                             // | || [B.3] AN_TB     ||
  }                                                                                                                  // | || [B.3] AN_ELSE   ||
  return omni_parse_generic_toml_stream(buf, len, doc_out, cb, ctx);                                                 // | || [B.3] AN_TM     ||
}                                                                                                                    // | || [B.3] FN_ANYSE  ||
/** @brief Auto-detects format and parses any `.toml`/`.tablet` into bounded doc. */                                 // | || [B.3] DOC_ANY   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_any_document(                                      // | || [B.3] FN_ANY    ||
    const char *buf, size_t len, omnicode_generic_doc_t *out) OMNI_NOEXCEPT {                                        // | || [B.3] AN2_P1    ||
  if (out == OMNI_NULL) { return OMNI_SCAN_ERR_PARITY; }                                                             // | || [B.3] AN2_NULL  ||
  return omni_parse_any_document_stream(buf, len, out, OMNI_NULL, OMNI_NULL);                                        // | || [B.3] AN2_CALL  ||
}                                                                                                                    // | || [B.3] FN_ANYE   ||
/** @brief Finds first retained record matching `key` and optional `section_opt`. */                                 // | || [B.3] DOC_FIND  ||
OMNI_NODISCARD static inline const omnicode_generic_record_t *omni_generic_doc_find_key(                             // | || [B.3] FN_FIND   ||
    const omnicode_generic_doc_t *doc, const char *section_opt, const char *key) OMNI_NOEXCEPT {                     // | || [B.3] FN_P1     ||
  uint16_t i = 0U;                                                                                                   // | || [B.3] FN_I      ||
  if (doc == OMNI_NULL || key == OMNI_NULL) { return OMNI_NULL; }                                                    // | || [B.3] FN_NULL   ||
  for (i = 0U; i < doc->record_count && i < (uint16_t)OMNI_GENERIC_MAX_RECORDS; ++i) {                               // | || [B.3] FN_LP     ||
    const omnicode_generic_record_t *r = &doc->records[i];                                                           // | || [B.3] FN_REC    ||
    omni_slice_t rk;                                                                                                 // | || [B.3] FN_RK     ||
    rk.ptr = r->key;                                                                                                 // | || [B.3] FN_RKP    ||
    rk.len = (size_t)r->key_len;                                                                                     // | || [B.3] FN_RKL    ||
    if (!omni_slice_eq(rk, key)) { continue; }                                                                       // | || [B.3] FN_KM     ||
    if (section_opt != OMNI_NULL && section_opt[0] != '\0') {                                                        // | || [B.3] FN_SIF    ||
      omni_slice_t rs;                                                                                               // | || [B.3] FN_RS     ||
      rs.ptr = r->section;                                                                                           // | || [B.3] FN_RSP    ||
      rs.len = (size_t)r->section_len;                                                                               // | || [B.3] FN_RSL    ||
      if (!omni_slice_eq(rs, section_opt)) { continue; }                                                             // | || [B.3] FN_SM     ||
    }                                                                                                                // | || [B.3] FN_ESIF   ||
    return r;                                                                                                        // | || [B.3] FN_HIT    ||
  }                                                                                                                  // | || [B.3] FN_ELP    ||
  return OMNI_NULL;                                                                                                  // | || [B.3] FN_MISS   ||
}                                                                                                                    // | || [B.3] FN_FINDE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// || +---[ B.4: {Circle} Shared Zero-Heap Domain Streaming Extractors (TOML, .tablet & Twin ID) | Z=0 EXTRACT ]--------+ || [B.4] EXTRACT   ||
// || | DOC: WHAT - Supplies streaming KV, u64/hex, section-count & twin-identity helpers for all 14 domain readers.    | || [B.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps all 14 specialized readers strictly DRY, stack-bounded & immune to W^X/ASCII/vault drift.     | || [B.4] DOC_WHY   ||
// || | DOC: HOW  - Streams lines directly over caller buffers via scan/parse.h & scan/vault.h with zero heap allocs.   | || [B.4] DOC_HOW   ||
// || | ---[ B.4.1: Shared Zero-Heap Numeric, TOML, `.tablet` & Twin-Identity Extractors ]----------------------------- | || [B.4.1] EXTRACT ||
/** @brief Parses decimal or `0x`-hex u64 from leading numeric token (e.g. `128B`, `0x0F/16`). */                    // | || [B.4] DOC_PU64  ||
OMNI_NODISCARD static inline bool omni_rdr_parse_u64_auto(                                                           // | || [B.4] FN_PU64   ||
    omni_slice_t s, uint64_t *out_v) OMNI_NOEXCEPT {                                                                 // | || [B.4] PU_P1     ||
  omni_slice_t uq;                                                                                                   // | || [B.4] PU_UQ     ||
  omni_slice_t tok;                                                                                                  // | || [B.4] PU_TOK    ||
  size_t i = 0U;                                                                                                     // | || [B.4] PU_I      ||
  if (out_v == OMNI_NULL) { return false; }                                                                          // | || [B.4] PU_NUL    ||
  s = omni_slice_trim(s);                                                                                            // | || [B.4] PU_TRM    ||
  if (omni_unquote_toml(s, &uq)) { s = omni_slice_trim(uq); }                                                        // | || [B.4] PU_UNQ    ||
  if (s.len == 0U || s.ptr == OMNI_NULL) { return false; }                                                           // | || [B.4] PU_EMP    ||
  if (s.len > (size_t)OMNI_RDR_HEX_PFX_LEN && s.ptr[0] == '0' &&                                                     // | || [B.4] PU_HXIF1  ||
      (s.ptr[1] == 'x' || s.ptr[1] == 'X')) {                                                                        // | || [B.4] PU_HXIF2  ||
    i = (size_t)OMNI_RDR_HEX_PFX_LEN;                                                                                // | || [B.4] PU_HXI    ||
    while (i < s.len) {                                                                                              // | || [B.4] PU_HXLP   ||
      char c = s.ptr[i];                                                                                             // | || [B.4] PU_HXC    ||
      bool is_hx = (c >= '0' && c <= '9') || (c >= 'a' && c <= 'f') || (c >= 'A' && c <= 'F');                       // | || [B.4] PU_HXT    ||
      if (!is_hx) { break; }                                                                                         // | || [B.4] PU_HXBK   ||
      i += 1U;                                                                                                       // | || [B.4] PU_HXIN   ||
    }                                                                                                                // | || [B.4] PU_HXEL   ||
    if (i < s.len) {                                                                                                 // | || [B.4] PU_HXCK   ||
      char c = s.ptr[i];                                                                                             // | || [B.4] PU_HXT2   ||
      bool bad_tail = (c >= 'g' && c <= 'z') || (c >= 'G' && c <= 'Z') || (c == '_');                                // | || [B.4] PU_HXBD   ||
      if (bad_tail) { return false; }                                                                                // | || [B.4] PU_HXRT   ||
    }                                                                                                                // | || [B.4] PU_HXCE   ||
    tok.ptr = s.ptr;                                                                                                 // | || [B.4] PU_HXP    ||
    tok.len = i;                                                                                                     // | || [B.4] PU_HXL    ||
    return omni_parse_hex_u64_slice(tok, out_v);                                                                     // | || [B.4] PU_HXGO   ||
  }                                                                                                                  // | || [B.4] PU_HXEN   ||
  while (i < s.len && s.ptr[i] >= '0' && s.ptr[i] <= '9') { i += 1U; }                                               // | || [B.4] PU_DLP    ||
  if (i == 0U) { return false; }                                                                                     // | || [B.4] PU_D0     ||
  if (i < s.len) {                                                                                                   // | || [B.4] PU_DCK    ||
    char c = s.ptr[i];                                                                                               // | || [B.4] PU_DC     ||
    bool is_unit_b = (c == 'B') && ((i + 1U == s.len) || (s.ptr[i + 1U] == ' ') ||                                   // | || [B.4] PU_DUB1   ||
                                    (s.ptr[i + 1U] == ')') || (s.ptr[i + 1U] == ',') ||                              // | || [B.4] PU_DUB2   ||
                                    (s.ptr[i + 1U] == ';') || (s.ptr[i + 1U] == '/'));                               // | || [B.4] PU_DUB3   ||
    bool is_sep = (c == ' ') || (c == '/') || (c == '(') || (c == ')') || (c == ',') || (c == ';');                  // | || [B.4] PU_DSEP   ||
    if (!is_unit_b && !is_sep) { return false; }                                                                     // | || [B.4] PU_DBAD   ||
  }                                                                                                                  // | || [B.4] PU_DCE    ||
  tok.ptr = s.ptr;                                                                                                   // | || [B.4] PU_DP     ||
  tok.len = i;                                                                                                       // | || [B.4] PU_DL     ||
  return omni_parse_u64_slice(tok, out_v);                                                                           // | || [B.4] PU_DGO    ||
}                                                                                                                    // | || [B.4] FN_PU64E  ||
/** @brief Finds first TOML `key = val` (optional `[sec_opt]`), enforcing ASCII & W^X `#!` halt. */                  // | || [B.4] DOC_FTV   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_rdr_find_toml_value(                                     // | || [B.4] FN_FTV    ||
    const char *buf, size_t len, const char *sec_opt, const char *key,                                               // | || [B.4] FTV_P1    ||
    char *out_val, size_t out_cap) OMNI_NOEXCEPT {                                                                   // | || [B.4] FTV_P2    ||
  size_t cursor = 0U;                                                                                                // | || [B.4] FTV_CUR   ||
  omni_slice_t line;                                                                                                 // | || [B.4] FTV_LN    ||
  int32_t brk_depth = 0;                                                                                             // | || [B.4] FTV_BRK   ||
  char cur_sec[OMNI_GENERIC_SEC_CAP];                                                                                // | || [B.4] FTV_SEC   ||
  uint8_t cur_sec_len = 0U;                                                                                          // | || [B.4] FTV_SECL  ||
  bool found = false;                                                                                                // | || [B.4] FTV_FND   ||
  if (!omni_validate_ascii_span(buf, len) || len == 0U || key == OMNI_NULL ||                                        // | || [B.4] FTV_NUL1  ||
      out_val == OMNI_NULL || out_cap == 0U) {                                                                       // | || [B.4] FTV_NUL2  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.4] FTV_NULR  ||
  }                                                                                                                  // | || [B.4] FTV_ENUL  ||
  cur_sec[0] = '\0';                                                                                                 // | || [B.4] FTV_ZSC   ||
  out_val[0] = '\0';                                                                                                 // | || [B.4] FTV_ZOV   ||
  while (omni_next_line(buf, len, &cursor, &line)) {                                                                 // | || [B.4] FTV_LP    ||
    omni_slice_t raw_t = omni_slice_trim(line);                                                                      // | || [B.4] FTV_RT    ||
    omni_slice_t k;                                                                                                  // | || [B.4] FTV_K     ||
    omni_slice_t v;                                                                                                  // | || [B.4] FTV_V     ||
    if (omni_is_wx_shebang_slice(raw_t)) { return OMNI_SCAN_ERR_WX_HALT; }                                           // | || [B.4] FTV_WX    ||
    if (found) { continue; }                                                                                         // | || [B.4] FTV_SKP   ||
    line = omni_slice_trim(omni_strip_toml_comment(line));                                                           // | || [B.4] FTV_CLN   ||
    if (line.len == 0U) { continue; }                                                                                // | || [B.4] FTV_EMP   ||
    if (brk_depth > 0) { omni_update_toml_brackets(line, &brk_depth); continue; }                                    // | || [B.4] FTV_BKD   ||
    if (omni_parse_toml_section_hdr(line, cur_sec, &cur_sec_len)) { continue; }                                      // | || [B.4] FTV_SHD   ||
    if (omni_split_once_char(line, '=', &k, &v)) {                                                                   // | || [B.4] FTV_SPL   ||
      omni_slice_t uq;                                                                                               // | || [B.4] FTV_UQ    ||
      bool sec_ok = true;                                                                                            // | || [B.4] FTV_SOK   ||
      k = omni_slice_trim(k);                                                                                        // | || [B.4] FTV_KT    ||
      v = omni_slice_trim(v);                                                                                        // | || [B.4] FTV_VT    ||
      omni_update_toml_brackets(v, &brk_depth);                                                                      // | || [B.4] FTV_VBK   ||
      if (sec_opt != OMNI_NULL && sec_opt[0] != '\0') {                                                              // | || [B.4] FTV_SOIF  ||
        omni_slice_t ss;                                                                                             // | || [B.4] FTV_SS    ||
        ss.ptr = cur_sec;                                                                                            // | || [B.4] FTV_SSP   ||
        ss.len = (size_t)cur_sec_len;                                                                                // | || [B.4] FTV_SSL   ||
        sec_ok = omni_slice_eq(ss, sec_opt);                                                                         // | || [B.4] FTV_SSQ   ||
      }                                                                                                              // | || [B.4] FTV_ESOF  ||
      if (sec_ok && omni_slice_eq(k, key)) {                                                                         // | || [B.4] FTV_HIT   ||
        uint8_t fl = 0U;                                                                                             // | || [B.4] FTV_FL    ||
        uint8_t tr = 0U;                                                                                             // | || [B.4] FTV_TR    ||
        if (!omni_unquote_toml(v, &uq)) { uq = v; }                                                                  // | || [B.4] FTV_UNQ   ||
        omni_copy_clamped(out_val, out_cap, uq, &fl, &tr);                                                           // | || [B.4] FTV_CPY   ||
        found = true;                                                                                                // | || [B.4] FTV_SET   ||
      }                                                                                                              // | || [B.4] FTV_EHIT  ||
    }                                                                                                                // | || [B.4] FTV_ESPL  ||
  }                                                                                                                  // | || [B.4] FTV_ELP   ||
  return found ? OMNI_SCAN_OK : OMNI_SCAN_ERR_PARITY;                                                                // | || [B.4] FTV_RET   ||
}                                                                                                                    // | || [B.4] FN_FTVE   ||
/** @brief Finds first TOML numeric/hex `key = val` and parses into `*out_v` cleanly. */                             // | || [B.4] DOC_FTU   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_rdr_find_toml_u64(                                       // | || [B.4] FN_FTU    ||
    const char *buf, size_t len, const char *sec_opt,                                                                // | || [B.4] FTU_P1    ||
    const char *key, uint64_t *out_v) OMNI_NOEXCEPT {                                                                // | || [B.4] FTU_P2    ||
  char tmp[OMNI_GENERIC_VAL_CAP];                                                                                    // | || [B.4] FTU_TMP   ||
  enum omnicode_scan_status st;                                                                                      // | || [B.4] FTU_ST    ||
  omni_slice_t sl;                                                                                                   // | || [B.4] FTU_SL    ||
  size_t n = 0U;                                                                                                     // | || [B.4] FTU_N     ||
  if (out_v == OMNI_NULL) { return OMNI_SCAN_ERR_PARITY; }                                                           // | || [B.4] FTU_NUL   ||
  st = omni_rdr_find_toml_value(buf, len, sec_opt, key, tmp, sizeof(tmp));                                           // | || [B.4] FTU_FND   ||
  if (st != OMNI_SCAN_OK) { return st; }                                                                             // | || [B.4] FTU_ERR   ||
  while (n < sizeof(tmp) && tmp[n] != '\0') { n += 1U; }                                                             // | || [B.4] FTU_LEN   ||
  sl.ptr = tmp;                                                                                                      // | || [B.4] FTU_SP    ||
  sl.len = n;                                                                                                        // | || [B.4] FTU_SLN   ||
  return omni_rdr_parse_u64_auto(sl, out_v) ? OMNI_SCAN_OK : OMNI_SCAN_ERR_PARITY;                                   // | || [B.4] FTU_RET   ||
}                                                                                                                    // | || [B.4] FN_FTUE   ||
/** @brief Verifies full Option A 5-Block `.tablet` vault structure, ASCII & W^X passivity. */                       // | || [B.4] DOC_VTV   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_rdr_verify_tablet_vault(                                 // | || [B.4] FN_VTV    ||
    const char *buf, size_t len, uint32_t *out_lines) OMNI_NOEXCEPT {                                                // | || [B.4] VTV_P1    ||
  size_t cursor = 0U;                                                                                                // | || [B.4] VTV_CUR   ||
  size_t line_no = 0U;                                                                                               // | || [B.4] VTV_LNO   ||
  omni_slice_t line;                                                                                                 // | || [B.4] VTV_LN    ||
  omnicode_tablet_vault_cursor_t vcur;                                                                               // | || [B.4] VTV_VC    ||
  if (!omni_validate_ascii_span(buf, len) || len == 0U) { return OMNI_SCAN_ERR_PARITY; }                             // | || [B.4] VTV_NUL   ||
  omni_tablet_vault_cursor_init(&vcur);                                                                              // | || [B.4] VTV_INI   ||
  while (omni_next_line(buf, len, &cursor, &line)) {                                                                 // | || [B.4] VTV_LP    ||
    omni_slice_t inner;                                                                                              // | || [B.4] VTV_IN    ||
    omni_slice_t gutter;                                                                                             // | || [B.4] VTV_GT    ||
    bool is_data_row = false;                                                                                        // | || [B.4] VTV_DR    ||
    enum omnicode_scan_status st;                                                                                    // | || [B.4] VTV_ST    ||
    line_no += 1U;                                                                                                   // | || [B.4] VTV_INC   ||
    st = omni_tablet_vault_cursor_step(&vcur, line, line_no, &inner, &gutter, &is_data_row);                         // | || [B.4] VTV_STP   ||
    if (st != OMNI_SCAN_OK) { return st; }                                                                           // | || [B.4] VTV_ERR   ||
  }                                                                                                                  // | || [B.4] VTV_ELP   ||
  if (omni_tablet_vault_cursor_finish(&vcur) != OMNI_SCAN_OK) { return OMNI_SCAN_ERR_WX_HALT; }                      // | || [B.4] VTV_FIN   ||
  if (out_lines != OMNI_NULL) { *out_lines = (uint32_t)line_no; }                                                    // | || [B.4] VTV_OUT   ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.4] VTV_OK    ||
}                                                                                                                    // | || [B.4] FN_VTVE   ||
/** @brief Extracts first matching `key : val` or `key=val` cell from a full Option A `.tablet`. */                  // | || [B.4] DOC_FKV   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_rdr_find_tablet_kv(                                      // | || [B.4] FN_FKV    ||
    const char *buf, size_t len, const char *key, char *out_val, size_t out_cap) OMNI_NOEXCEPT {                     // | || [B.4] FKV_P1    ||
  size_t cursor = 0U;                                                                                                // | || [B.4] FKV_CUR   ||
  size_t line_no = 0U;                                                                                               // | || [B.4] FKV_LNO   ||
  omni_slice_t line;                                                                                                 // | || [B.4] FKV_LN    ||
  omnicode_tablet_vault_cursor_t vcur;                                                                               // | || [B.4] FKV_VC    ||
  bool found = false;                                                                                                // | || [B.4] FKV_FND   ||
  if (!omni_validate_ascii_span(buf, len) || len == 0U || key == OMNI_NULL ||                                        // | || [B.4] FKV_NUL1  ||
      out_val == OMNI_NULL || out_cap == 0U) {                                                                       // | || [B.4] FKV_NUL2  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.4] FKV_NULR  ||
  }                                                                                                                  // | || [B.4] FKV_ENUL  ||
  out_val[0] = '\0';                                                                                                 // | || [B.4] FKV_ZOV   ||
  omni_tablet_vault_cursor_init(&vcur);                                                                              // | || [B.4] FKV_INI   ||
  while (omni_next_line(buf, len, &cursor, &line)) {                                                                 // | || [B.4] FKV_LP    ||
    omni_slice_t inner;                                                                                              // | || [B.4] FKV_IN    ||
    omni_slice_t gutter;                                                                                             // | || [B.4] FKV_GT    ||
    bool is_data_row = false;                                                                                        // | || [B.4] FKV_DR    ||
    enum omnicode_scan_status st;                                                                                    // | || [B.4] FKV_ST    ||
    line_no += 1U;                                                                                                   // | || [B.4] FKV_INC   ||
    st = omni_tablet_vault_cursor_step(&vcur, line, line_no, &inner, &gutter, &is_data_row);                         // | || [B.4] FKV_STP   ||
    if (st != OMNI_SCAN_OK) { return st; }                                                                           // | || [B.4] FKV_ERR   ||
    if (!is_data_row || found) { continue; }                                                                         // | || [B.4] FKV_SKP   ||
    {                                                                                                                // | || [B.4] FKV_BLK   ||
      omni_slice_t cols[OMNI_GENERIC_MAX_COLS];                                                                      // | || [B.4] FKV_CLS   ||
      size_t n = omni_split_generic_pipes(inner, cols, OMNI_GENERIC_MAX_COLS);                                       // | || [B.4] FKV_N     ||
      size_t i = 0U;                                                                                                 // | || [B.4] FKV_I     ||
      for (i = 0U; i < n && !found; ++i) {                                                                           // | || [B.4] FKV_CLP   ||
        omni_slice_t ck;                                                                                             // | || [B.4] FKV_CK    ||
        omni_slice_t cv;                                                                                             // | || [B.4] FKV_CV    ||
        uint8_t fl = 0U;                                                                                             // | || [B.4] FKV_FL    ||
        uint8_t tr = 0U;                                                                                             // | || [B.4] FKV_TR    ||
        if (omni_split_once_char(cols[i], ':', &ck, &cv)) {                                                          // | || [B.4] FKV_CLN   ||
          ck = omni_slice_trim(ck);                                                                                  // | || [B.4] FKV_CKT   ||
          cv = omni_slice_trim(cv);                                                                                  // | || [B.4] FKV_CVT   ||
          if (omni_slice_eq(ck, key) && cv.len > 0U) {                                                               // | || [B.4] FKV_HT1   ||
            omni_copy_clamped(out_val, out_cap, cv, &fl, &tr);                                                       // | || [B.4] FKV_CP1   ||
            found = true;                                                                                            // | || [B.4] FKV_ST1   ||
          } else {                                                                                                   // | || [B.4] FKV_EL1   ||
            omni_slice_t sk;                                                                                         // | || [B.4] FKV_SK    ||
            omni_slice_t sv;                                                                                         // | || [B.4] FKV_SV    ||
            if (omni_split_once_char(cv, '=', &sk, &sv)) {                                                           // | || [B.4] FKV_EQ1   ||
              sk = omni_slice_trim(sk);                                                                              // | || [B.4] FKV_SKT   ||
              sv = omni_slice_trim(sv);                                                                              // | || [B.4] FKV_SVT   ||
              if (omni_slice_eq(sk, key) && sv.len > 0U) {                                                           // | || [B.4] FKV_HT2   ||
                omni_copy_clamped(out_val, out_cap, sv, &fl, &tr);                                                   // | || [B.4] FKV_CP2   ||
                found = true;                                                                                        // | || [B.4] FKV_ST2   ||
              }                                                                                                      // | || [B.4] FKV_EHT2  ||
            }                                                                                                        // | || [B.4] FKV_EEQ1  ||
          }                                                                                                          // | || [B.4] FKV_EEL1  ||
        } else if (omni_split_once_char(cols[i], '=', &ck, &cv)) {                                                   // | || [B.4] FKV_EQ2   ||
          ck = omni_slice_trim(ck);                                                                                  // | || [B.4] FKV_CK2   ||
          cv = omni_slice_trim(cv);                                                                                  // | || [B.4] FKV_CV2   ||
          if (omni_slice_eq(ck, key) && cv.len > 0U) {                                                               // | || [B.4] FKV_HT3   ||
            omni_copy_clamped(out_val, out_cap, cv, &fl, &tr);                                                       // | || [B.4] FKV_CP3   ||
            found = true;                                                                                            // | || [B.4] FKV_ST3   ||
          }                                                                                                          // | || [B.4] FKV_EHT3  ||
        }                                                                                                            // | || [B.4] FKV_ECLN  ||
      }                                                                                                              // | || [B.4] FKV_ECLP  ||
    }                                                                                                                // | || [B.4] FKV_EBLK  ||
  }                                                                                                                  // | || [B.4] FKV_ELP   ||
  if (omni_tablet_vault_cursor_finish(&vcur) != OMNI_SCAN_OK) { return OMNI_SCAN_ERR_WX_HALT; }                      // | || [B.4] FKV_FIN   ||
  return found ? OMNI_SCAN_OK : OMNI_SCAN_ERR_PARITY;                                                                // | || [B.4] FKV_RET   ||
}                                                                                                                    // | || [B.4] FN_FKVE   ||
/** @brief Extracts first numeric/hex value for `key` from a full Option A `.tablet` vault. */                       // | || [B.4] DOC_FTBU  ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_rdr_find_tablet_u64(                                     // | || [B.4] FN_FTBU   ||
    const char *buf, size_t len, const char *key, uint64_t *out_v) OMNI_NOEXCEPT {                                   // | || [B.4] FBU_P1    ||
  char tmp[OMNI_GENERIC_VAL_CAP];                                                                                    // | || [B.4] FBU_TMP   ||
  enum omnicode_scan_status st;                                                                                      // | || [B.4] FBU_ST    ||
  omni_slice_t sl;                                                                                                   // | || [B.4] FBU_SL    ||
  size_t n = 0U;                                                                                                     // | || [B.4] FBU_N     ||
  if (out_v == OMNI_NULL) { return OMNI_SCAN_ERR_PARITY; }                                                           // | || [B.4] FBU_NUL   ||
  st = omni_rdr_find_tablet_kv(buf, len, key, tmp, sizeof(tmp));                                                     // | || [B.4] FBU_FND   ||
  if (st != OMNI_SCAN_OK) { return st; }                                                                             // | || [B.4] FBU_ERR   ||
  while (n < sizeof(tmp) && tmp[n] != '\0') { n += 1U; }                                                             // | || [B.4] FBU_LEN   ||
  sl.ptr = tmp;                                                                                                      // | || [B.4] FBU_SP    ||
  sl.len = n;                                                                                                        // | || [B.4] FBU_SLN   ||
  return omni_rdr_parse_u64_auto(sl, out_v) ? OMNI_SCAN_OK : OMNI_SCAN_ERR_PARITY;                                   // | || [B.4] FBU_RET   ||
}                                                                                                                    // | || [B.4] FN_FTBUE  ||
/** @brief Verifies `.toml` & `.tablet` twin `[schema]`/`ROOM 2.1` identity & expected ID. */                        // | || [B.4] DOC_TWIN  ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_rdr_verify_twin_identity(                                // | || [B.4] FN_TWIN   ||
    const char *toml_buf, size_t toml_len, const char *tab_buf, size_t tab_len,                                      // | || [B.4] TW_P1     ||
    const char *expected_id, omnicode_data_identity_t *out_id) OMNI_NOEXCEPT {                                       // | || [B.4] TW_P2     ||
  omnicode_data_identity_t id_tm;                                                                                    // | || [B.4] TW_ITM    ||
  omnicode_data_identity_t id_tb;                                                                                    // | || [B.4] TW_ITB    ||
  enum omnicode_scan_status st;                                                                                      // | || [B.4] TW_ST     ||
  omni_data_identity_zero(&id_tm);                                                                                   // | || [B.4] TW_Z1     ||
  omni_data_identity_zero(&id_tb);                                                                                   // | || [B.4] TW_Z2     ||
  st = omni_parse_schema_identity_toml(toml_buf, toml_len, &id_tm);                                                  // | || [B.4] TW_PTM    ||
  if (st != OMNI_SCAN_OK) { return st; }                                                                             // | || [B.4] TW_ETM    ||
  st = omni_parse_schema_identity_tablet(tab_buf, tab_len, &id_tb);                                                  // | || [B.4] TW_PTB    ||
  if (st != OMNI_SCAN_OK) { return st; }                                                                             // | || [B.4] TW_ETB    ||
  if (!omni_data_identities_equal(&id_tm, &id_tb)) { return OMNI_SCAN_ERR_PARITY; }                                  // | || [B.4] TW_EQ     ||
  if (expected_id != OMNI_NULL && expected_id[0] != '\0') {                                                          // | || [B.4] TW_EXIF   ||
    omni_slice_t sl;                                                                                                 // | || [B.4] TW_SL     ||
    size_t n = 0U;                                                                                                   // | || [B.4] TW_N      ||
    while (n < sizeof(id_tm.id) && id_tm.id[n] != '\0') { n += 1U; }                                                 // | || [B.4] TW_LP     ||
    sl.ptr = id_tm.id;                                                                                               // | || [B.4] TW_SP     ||
    sl.len = n;                                                                                                      // | || [B.4] TW_SLN    ||
    if (!omni_slice_eq(sl, expected_id)) { return OMNI_SCAN_ERR_PARITY; }                                            // | || [B.4] TW_EXEQ   ||
  }                                                                                                                  // | || [B.4] TW_EEX    ||
  if (out_id != OMNI_NULL) { *out_id = id_tm; }                                                                      // | || [B.4] TW_OUT    ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.4] TW_OK     ||
}                                                                                                                    // | || [B.4] FN_TWINE  ||
/** @brief Counts `[section]` / `[[table]]` headers in a W^X-safe `.toml` buffer. */                                 // | || [B.4] DOC_CST   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_rdr_count_toml_sections(                                 // | || [B.4] FN_CST    ||
    const char *buf, size_t len, uint16_t *out_count) OMNI_NOEXCEPT {                                                // | || [B.4] CS_P1     ||
  size_t cursor = 0U;                                                                                                // | || [B.4] CS_CUR    ||
  omni_slice_t line;                                                                                                 // | || [B.4] CS_LN     ||
  int32_t brk_depth = 0;                                                                                             // | || [B.4] CS_BRK    ||
  char cur_sec[OMNI_GENERIC_SEC_CAP];                                                                                // | || [B.4] CS_SEC    ||
  uint8_t cur_sec_len = 0U;                                                                                          // | || [B.4] CS_SL     ||
  uint16_t cnt = 0U;                                                                                                 // | || [B.4] CS_CNT    ||
  if (!omni_validate_ascii_span(buf, len) || len == 0U || out_count == OMNI_NULL) {                                  // | || [B.4] CS_NUL    ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.4] CS_NULR   ||
  }                                                                                                                  // | || [B.4] CS_ENUL   ||
  cur_sec[0] = '\0';                                                                                                 // | || [B.4] CS_ZSC    ||
  while (omni_next_line(buf, len, &cursor, &line)) {                                                                 // | || [B.4] CS_LP     ||
    omni_slice_t raw_t = omni_slice_trim(line);                                                                      // | || [B.4] CS_RT     ||
    omni_slice_t k;                                                                                                  // | || [B.4] CS_K      ||
    omni_slice_t v;                                                                                                  // | || [B.4] CS_V      ||
    if (omni_is_wx_shebang_slice(raw_t)) { return OMNI_SCAN_ERR_WX_HALT; }                                           // | || [B.4] CS_WX     ||
    line = omni_slice_trim(omni_strip_toml_comment(line));                                                           // | || [B.4] CS_CLN    ||
    if (line.len == 0U) { continue; }                                                                                // | || [B.4] CS_EMP    ||
    if (brk_depth > 0) { omni_update_toml_brackets(line, &brk_depth); continue; }                                    // | || [B.4] CS_BKD    ||
    if (omni_parse_toml_section_hdr(line, cur_sec, &cur_sec_len)) { cnt += 1U; continue; }                           // | || [B.4] CS_SHD    ||
    if (omni_split_once_char(line, '=', &k, &v)) { omni_update_toml_brackets(v, &brk_depth); }                       // | || [B.4] CS_KV     ||
  }                                                                                                                  // | || [B.4] CS_ELP    ||
  *out_count = cnt;                                                                                                  // | || [B.4] CS_OUT    ||
  return (cnt > 0U) ? OMNI_SCAN_OK : OMNI_SCAN_ERR_PARITY;                                                           // | || [B.4] CS_RET    ||
}                                                                                                                    // | || [B.4] FN_CSTE   ||
/** @brief Returns OMNI_SCAN_OK iff `[section_name]` exists inside a W^X-safe `.toml` buffer. */                     // | || [B.4] DOC_FSEC  ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_rdr_find_toml_section(                                   // | || [B.4] FN_FSEC   ||
    const char *buf, size_t len, const char *section_name) OMNI_NOEXCEPT {                                           // | || [B.4] FS_P1     ||
  size_t cursor = 0U;                                                                                                // | || [B.4] FS_CUR    ||
  omni_slice_t line;                                                                                                 // | || [B.4] FS_LN     ||
  int32_t brk_depth = 0;                                                                                             // | || [B.4] FS_BRK    ||
  char cur_sec[OMNI_GENERIC_SEC_CAP];                                                                                // | || [B.4] FS_SEC    ||
  uint8_t cur_sec_len = 0U;                                                                                          // | || [B.4] FS_SL     ||
  bool found = false;                                                                                                // | || [B.4] FS_FND    ||
  if (!omni_validate_ascii_span(buf, len) || len == 0U || section_name == OMNI_NULL) {                               // | || [B.4] FS_NUL    ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.4] FS_NULR   ||
  }                                                                                                                  // | || [B.4] FS_ENUL   ||
  cur_sec[0] = '\0';                                                                                                 // | || [B.4] FS_ZSC    ||
  while (omni_next_line(buf, len, &cursor, &line)) {                                                                 // | || [B.4] FS_LP     ||
    omni_slice_t raw_t = omni_slice_trim(line);                                                                      // | || [B.4] FS_RT     ||
    omni_slice_t k;                                                                                                  // | || [B.4] FS_K      ||
    omni_slice_t v;                                                                                                  // | || [B.4] FS_V      ||
    if (omni_is_wx_shebang_slice(raw_t)) { return OMNI_SCAN_ERR_WX_HALT; }                                           // | || [B.4] FS_WX     ||
    if (found) { continue; }                                                                                         // | || [B.4] FS_SKP    ||
    line = omni_slice_trim(omni_strip_toml_comment(line));                                                           // | || [B.4] FS_CLN    ||
    if (line.len == 0U) { continue; }                                                                                // | || [B.4] FS_EMP    ||
    if (brk_depth > 0) { omni_update_toml_brackets(line, &brk_depth); continue; }                                    // | || [B.4] FS_BKD    ||
    if (omni_parse_toml_section_hdr(line, cur_sec, &cur_sec_len)) {                                                  // | || [B.4] FS_SHD    ||
      omni_slice_t ss;                                                                                               // | || [B.4] FS_SS     ||
      ss.ptr = cur_sec;                                                                                              // | || [B.4] FS_SSP    ||
      ss.len = (size_t)cur_sec_len;                                                                                  // | || [B.4] FS_SSL    ||
      if (omni_slice_eq(ss, section_name)) { found = true; }                                                         // | || [B.4] FS_HIT    ||
      continue;                                                                                                      // | || [B.4] FS_CT     ||
    }                                                                                                                // | || [B.4] FS_ESHD   ||
    if (omni_split_once_char(line, '=', &k, &v)) { omni_update_toml_brackets(v, &brk_depth); }                       // | || [B.4] FS_KV     ||
  }                                                                                                                  // | || [B.4] FS_ELP    ||
  return found ? OMNI_SCAN_OK : OMNI_SCAN_ERR_PARITY;                                                                // | || [B.4] FS_RET    ||
}                                                                                                                    // | || [B.4] FN_FSECE  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.4] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.4] END       ||
// ||   + - [ B.5: {Circle} Generic Fallback Rationale & @body_contract Sanctuary | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [B.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Parses any .toml/.tablet surface and supplies shared lookup cogs to all 14 domain      : || [B.5] HUMAN     ||
// ||   :   readers without duplicating line scanning, ASCII/W^X validation, or Option A vault cursor rules.            : || [B.5] HUMAN2    ||
// ||   : For Systems Programmers & Architects: Zero-heap streaming parsers & shared omni_rdr_* helpers keep stack      : || [B.5] ENGINE    ||
// ||   :   deterministic across C99..C23, C++20..23, and GAS with zero bare numeric literals in Block 3.               : || [B.5] ENGINE2   ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=4 | no_leak=true          : || [B.5] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.5] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 0 4x4 Bench       | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Assert | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: Surface Stream 4x4 Proof Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]----+ || [A.0] QA_INDEX  ||
// || | - [A.1..A.6] 6 static calipers, runtime W^X/extractor self-audit, triad gate, DAR_MAP & Proof Sheet.            | || [A.0] MAP       ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Static Calipers & POD Pins) | Z=0 VERIFY ]-------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 6 compile-time POD, record-cap, rev & limb calipers for Floor 5 Leaf 0.                       | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero ABI size or capacity drift survives compilation across 32-bit or 64-bit freestanding hosts.    | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Static asserts pin 8B cfg, 20B FC, generic doc caps & Limb 0x4000 cleanly.                          | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (6 calipers green) | 0=AWAIT (held) | -1=ROLLBACK (cap drift) | NULL=HALT (ABI breach)  | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Record/POD Bounds ]---------------------------------------------------------  | || [A.1.1] VERIFY  ||
/** @brief Verifies inline fallback document record/column caps lie within O.3 corridor. */                          // | || [A.1] DOC_SA1   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA1_OPEN  ||
    (OMNI_GENERIC_MAX_RECORDS >= 8U) && (OMNI_GENERIC_MAX_RECORDS <= 128U)                                           // | || [A.1] SA1_CND1  ||
        && (OMNI_GENERIC_MAX_COLS >= 4U) && (OMNI_GENERIC_MAX_COLS <= 32U),                                          // | || [A.1] SA1_COND  ||
    tablet_reader_record_cap_match,                                                                                  // | || [A.1] SA1_NAME  ||
    "Generic fallback doc must store [8..128] inline records and scan [4..32] columns"                               // | || [A.1] SA1_MSG   ||
);                                                                                                                   // | || [A.1] SA1_END   ||
/** @brief Verifies fixed string field capacities fit aligned O.3 corridor bounds cleanly. */                        // | || [A.1] DOC_SA2   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA2_OPEN  ||
    (OMNI_GENERIC_SEC_CAP >= 16U) && (OMNI_GENERIC_SEC_CAP <= 128U)                                                  // | || [A.1] SA2_CND1  ||
        && (OMNI_GENERIC_KEY_CAP >= 16U) && (OMNI_GENERIC_KEY_CAP <= 128U)                                           // | || [A.1] SA2_CND2  ||
        && (OMNI_GENERIC_VAL_CAP >= 32U) && (OMNI_GENERIC_VAL_CAP <= 255U),                                          // | || [A.1] SA2_COND  ||
    tablet_reader_field_caps_match,                                                                                  // | || [A.1] SA2_NAME  ||
    "Generic fallback sec/key caps must stay [16..128]B and value cap [32..255]B"                                    // | || [A.1] SA2_MSG   ||
);                                                                                                                   // | || [A.1] SA2_END   ||
/** @brief Verifies generic document storage holds OMNI_GENERIC_MAX_RECORDS inline structs. */                       // | || [A.1] DOC_SA3   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA3_OPEN  ||
    sizeof(omnicode_generic_doc_t)                                                                                   // | || [A.1] SA3_CND1  ||
        >= (sizeof(omnicode_generic_record_t) * OMNI_GENERIC_MAX_RECORDS),                                           // | || [A.1] SA3_COND  ||
    tablet_reader_doc_pod_size,                                                                                      // | || [A.1] SA3_NAME  ||
    "Generic document struct must contain OMNI_GENERIC_MAX_RECORDS record structs"                                   // | || [A.1] SA3_MSG   ||
);                                                                                                                   // | || [A.1] SA3_END   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_tablet_reader_cfg_t) == 8U, tab_rdr_cfg_8b, "8B cfg");                            // | || [A.1] SA4_CFG   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_tablet_reader_flight_card_t) == 20U, tab_rdr_fc_20b, "20B FC");                   // | || [A.1] SA5_FC    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (W^X, Wall, Array Scope & Shared Extractors) | Z=0 VALIDATE ]--------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Probes W^X #! halt, empty/NULL rejection, wall fracture, TOML array scope & omni_rdr_* helpers.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms malformed inputs fail closed before any specialized domain reader hydrates a 128B POD.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Runs zero-heap stack fixtures covering both generic dispatch and shared u64/KV/section lookup.      | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (traps & helpers ok) | 0=AWAIT (standby) | -1=ROLLBACK (bad input) | NULL=HALT (W^X)    | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Stack-Only Negative Traps & Shared Extractor Self-Audit ]-----------------------------------------  | || [A.2.1] VALID   ||
/** @brief Probes W^X shebangs, empty traps, TOML array scope & shared extractors cleanly. */                        // | || [A.2] DOC_AUDIT ||
OMNI_NODISCARD static inline bool omni_tablet_reader_self_audit(void) OMNI_NOEXCEPT {                                // | || [A.2] FN_AUDIT  ||
  static const char k_toml[] = "# || BLOCK 1 ||\n[trit]\n"                                                           // | || [A.2] SA_TOML1  ||
      "arr = [\n  \"[fake]\",\n]\nrung = 5\nlimb = \"0x4000\"\n";                                                    // | || [A.2] SA_TOML2  ||
  static const char k_shb[] = "#!/bin/sh\n";                                                                         // | || [A.2] SA_SHB    ||
  static const char k_wall[] = "| bad_width |\n";                                                                    // | || [A.2] SA_WALL   ||
  omnicode_generic_doc_t doc;                                                                                        // | || [A.2] SA_DOC    ||
  const omnicode_generic_record_t *found = OMNI_NULL;                                                                // | || [A.2] SA_FOUND  ||
  uint64_t val64 = 0U;                                                                                               // | || [A.2] SA_V64    ||
  uint16_t scnt = 0U;                                                                                                // | || [A.2] SA_SCNT   ||
  if (omni_parse_generic_toml(OMNI_NULL, 0U, &doc) != OMNI_SCAN_ERR_PARITY ||                                        // | || [A.2] SA_E1A    ||
      omni_parse_generic_toml("", 0U, OMNI_NULL) != OMNI_SCAN_ERR_PARITY ||                                          // | || [A.2] SA_E1B    ||
      omni_parse_generic_tablet(k_shb, sizeof(k_shb) - 1U, &doc) != OMNI_SCAN_ERR_WX_HALT ||                         // | || [A.2] SA_WX1    ||
      omni_parse_any_document(k_shb, sizeof(k_shb) - 1U, &doc) != OMNI_SCAN_ERR_WX_HALT ||                           // | || [A.2] SA_WX2    ||
      omni_parse_any_document(k_wall, sizeof(k_wall) - 1U, &doc) != OMNI_SCAN_ERR_BOUNDS) {                          // | || [A.2] SA_WALLA  ||
    return false;                                                                                                    // | || [A.2] SA_RETF1  ||
  }                                                                                                                  // | || [A.2] SA_EE1    ||
  if (omni_detect_document_format(k_toml, sizeof(k_toml) - 1U) != (uint8_t)OMNI_FMT_TOML) {                          // | || [A.2] SA_DFCHK  ||
    return false;                                                                                                    // | || [A.2] SA_RETF2  ||
  }                                                                                                                  // | || [A.2] SA_EDF    ||
  if (omni_parse_any_document(k_toml, sizeof(k_toml) - 1U, &doc) != OMNI_SCAN_OK) { return false; }                  // | || [A.2] SA_PRS    ||
  found = omni_generic_doc_find_key(&doc, "trit", "rung");                                                           // | || [A.2] SA_FND    ||
  if (doc.section_count != 1U || found == OMNI_NULL ||                                                               // | || [A.2] SA_CHK1   ||
      found->value[0] != '5' || found->val_len != 1U) {                                                              // | || [A.2] SA_CHK2   ||
    return false;                                                                                                    // | || [A.2] SA_RETF4  ||
  }                                                                                                                  // | || [A.2] SA_ECHK   ||
  if (omni_rdr_find_toml_u64(k_toml, sizeof(k_toml) - 1U, "trit", "limb", &val64) != OMNI_SCAN_OK ||                 // | || [A.2] SA_EX1    ||
      val64 != (uint64_t)OMNI_READERS_BEDROCK_LIMB_BIT ||                                                            // | || [A.2] SA_EX2    ||
      omni_rdr_count_toml_sections(k_toml, sizeof(k_toml) - 1U, &scnt) != OMNI_SCAN_OK ||                            // | || [A.2] SA_EX3A   ||
      scnt != 1U ||                                                                                                  // | || [A.2] SA_EX3B   ||
      omni_rdr_find_toml_section(k_toml, sizeof(k_toml) - 1U, "trit") != OMNI_SCAN_OK) {                             // | || [A.2] SA_EX4    ||
    return false;                                                                                                    // | || [A.2] SA_RETF5  ||
  }                                                                                                                  // | || [A.2] SA_EEX    ||
  return true;                                                                                                       // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_AUDITE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Assertions & T4 Signal Triad Gate | Z=0 TRIAD ]------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Evaluates fallback scan status via OMNI_TRIPWIRE_GATE, OMNI_THROW_IF & OMNI_CATCH_OR.               | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Promotes W^X shebangs and self-audit faults to -2 (NULL:HALT) and parity misses to -1.              | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Runs compile-time OMNI_TRIPWIRE and exports omni_tablet_reader_triad_gate() + macro.                | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (OMNI_SCAN_OK) | 0=AWAIT (standby) | -1=ROLLBACK (PARITY/BOUNDS) | NULL=HALT (W^X)      | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Compile-Time Tripwire & Live Signal Quad Triad Gate ]---------------------------------------------  | || [A.3.1] TRIAD   ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_GENERIC_MAX_RECORDS >= 8U) && (OMNI_GENERIC_VAL_CAP >= 32U),                                               // | || [A.3] WIRE_2    ||
    tablet_reader_caps_wire,                                                                                         // | || [A.3] WIRE_3    ||
    "Tripwire: Floor 5 Leaf 0 surface caps must remain inside O.3 corridor bounds"                                   // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/** @brief Evaluates fallback @ref omnicode_scan_status cleanly (+1, -1, -2). */                                     // | || [A.3] DOC_TRIAD ||
OMNI_NODISCARD static inline int                                                                                     // | || [A.3] FN_TRD_A  ||
omni_tablet_reader_triad_gate(enum omnicode_scan_status st) OMNI_NOEXCEPT {                                          // | || [A.3] FN_TRD_B  ||
  OMNI_TRIPWIRE_GATE(omni_tablet_reader_self_audit(), -2);                                                           // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(st == OMNI_SCAN_ERR_WX_HALT, -2);                                                                    // | || [A.3] TG_HALT   ||
  OMNI_CLEAR_IF(st == OMNI_SCAN_OK, 1);                                                                              // | || [A.3] TG_CLEAR  ||
  return OMNI_CATCH_OR(st == OMNI_SCAN_OK, 1, -1);                                                                   // | || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] FN_TRIADE ||
/** @brief Compile-and-runtime T4 tripwire macro gating fallback dispatch cleanly. */                                // | || [A.3] DOC_TRIP  ||
#define OMNI_READERS_TABLET_TRIPWIRE() omni_tablet_reader_triad_gate(OMNI_SCAN_OK)                                   // | || [A.3] MAC_TRIP  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Emergence, Signal Quad & DAR Table (0x0509..0x050C) | Z=0 EMERGE ]----------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Maps Floor 5 Leaf 0 emergence into all 14 specialized domain readers & readers.h hub.               | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Localizes W^X shebangs, wall fractures & parity misses cleanly to 0x0509..0x050C.                   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Binds SIGNAL_QUAD and DAR_MAP 1..4 for DAR Assess triangulation without weakening guards.           | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (shared helpers ok) | 0=AWAIT (fallback) | -1=ROLLBACK (0x050B..C) | NULL=HALT (0x050A) | || [A.4] T4_COND   ||
// || | ---[ A.4.1: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 0x0509..0x050C) ]----------------------  | || [A.4.1] DAR_MAP ||
// || | SIGNAL_QUAD: +1:CLEAR -> surface ok | 0:CATCH -> fallback standby | -1:THROW -> bounds/empty | NULL:TRIP -> W^X | || [A.4] QUAD_1    ||
// || | DAR_MAP 1: sec=A.1 | tgt=tablet.h:O.3..4   | res=R20 | code=T0.F5.TABLET.ERR_WX_SHEBANG_HALT | 0xF3             | || [A.4] DAR_A1    ||
// || | DAR_MAP 2: sec=A.2 | tgt=tablet.h:B.2..B.4 | res=R10 | code=T0.F5.TABLET.ERR_NULL_BUF_OR_SINK | 0xF4            | || [A.4] DAR_A2    ||
// || | DAR_MAP 3: sec=A.3 | tgt=tablet.h:B.3      | res=R15 | code=T0.F5.TABLET.ERR_BOUNDS_OR_WALL | 0xF9              | || [A.4] DAR_A3    ||
// || | DAR_MAP 4: sec=A.4 | tgt=readers/readers.h | res=R5  | code=T0.F5.TABLET.ERR_FRAMING_PARITY | 0xFB              | || [A.4] DAR_A4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - Proof Sheet Summary | Z=0 PROOF_SHEET ]--------------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Block 4 A.1..A.4 surface stream verification into a VALID+SOUND proof sheet.            | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 5 C.3 PROOF_CARD a verified zero-escalation verdict before Leaf 0 seals.                | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Locks SEC1..SEC4 clarity and T4_VERDICT=+1:PROCEED cleanly in A.5.1.                                | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid + Sound Proof Sheet Verdict Summary ]-------------------------------------------------------  | || [A.5.1] PROOF   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_1      ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_2      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms empty files, scripts, and broken walls fail before any domain reader loads.   : || [A.6] HUMAN     ||
// ||   : For Systems Programmers & Architects: 6 static pins + self_audit + T4 triad lock Floor 5 Leaf 0 parity.       : || [A.6] ENGINE    ||
// ||   : @audit_contract class=c_header | domain=bedrock | subsystems=4 | archetype=operational                        : || [A.6] CONTRACT  ||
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
// || | - [class]  c_header : Freestanding Floor 5 Leaf 0 surface stream & shared domain extractor closing port.        | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Readiness Probe        : Exports omni_tablet_reader_is_ready() gated by Block 4.       | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & reverse walk.          | || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Seal      : PROOF_CARD & OMNI_TABLET_READER_SEALED latch.                 | || [C.0] ITEM_3    ||
// || | - [C.4..5] [COMMIT/WIT]  Commit Gate & 3rd Key  : @closing_contract, Dual WHY, 3rd key, extern "C" & #endif.    | || [C.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Readiness Probe | Z=0 EXECUTION ]----------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Exposes omni_tablet_reader_is_ready() executing Block 4 triad verification cleanly.                 | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 0 fallback + shared extractors are healthy before specialized readers hydrate PODs.   | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Calls omni_tablet_reader_triad_gate(OMNI_SCAN_OK) inside !__ASSEMBLER__ with zero heap.             | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
/** @brief Synthesizes 20B Floor 5 Leaf 0 Flight Card gated by Block 4 audit cleanly. */                             // | || [C.1] DOC_FC    ||
OMNI_NODISCARD static inline int omni_tablet_reader_flight_card(                                                     // | || [C.1] FN_FC1    ||
    omnicode_tablet_reader_flight_card_t *out_card) OMNI_NOEXCEPT {                                                  // | || [C.1] FN_FC2    ||
  const int v = omni_tablet_reader_triad_gate(OMNI_SCAN_OK);                                                         // | || [C.1] FC_V      ||
  if (out_card == OMNI_NULL) { return -1; }                                                                          // | || [C.1] FC_NUL    ||
  out_card->interface_rev = (uint32_t)OMNI_TABLET_READER_INTERFACE_REV;                                              // | || [C.1] FC_REV    ||
  out_card->max_records = (uint16_t)OMNI_GENERIC_MAX_RECORDS;                                                        // | || [C.1] FC_MR     ||
  out_card->last_err = (v == 1) ? 0U : (uint16_t)OMNI_READERS_ERR_TABLET_VOID_REV;                                   // | || [C.1] FC_ER     ||
  out_card->max_cols = (uint8_t)OMNI_GENERIC_MAX_COLS;                                                               // | || [C.1] FC_MC     ||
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
  out_card->baton_mask = (v == 1) ? (uint8_t)OMNI_U_CONST(0x04) : 0U;                                                // | || [C.1] FC_BT     ||
  return v;                                                                                                        // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] END_FC    ||
/** @brief Returns true when Floor 5 Leaf 0 stream & extractors pass Block 4 cleanly. */                             // | || [C.1] DOC_RDY   ||
OMNI_NODISCARD static inline bool omni_tablet_reader_is_ready(void) OMNI_NOEXCEPT {                                  // | || [C.1] FN_RDY    ||
  omnicode_tablet_reader_flight_card_t card;                                                                         // | || [C.1] RDY_CD    ||
  return (omni_tablet_reader_flight_card(&card) == 1) && (card.commit_ok != 0U);                                   // ==| || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] END_RDY   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | - proceed_pos1  : +1:PROCEED  ( 6 static pins + self_audit green; surface stream & shared extractors active )   | || [C.2] POS_1     ||
// || | - await_0       : 0:AWAIT     ( Fallback stream standing by whenever specialized readers decline unknown data ) | || [C.2] POS_2     ||
// || | - rollback_neg1 : -1:ROLLBACK ( Empty bytes, OMNI_NULL, short wall, or missing KV returns OMNI_SCAN_ERR_* )     | || [C.2] POS_3     ||
// || | - halt_null     : NULL:HALT   ( W^X #! shebang or missing BLOCK 1..5 returns OMNI_SCAN_ERR_WX_HALT )            | || [C.2] POS_4     ||
// || | - double_rail   : Macro CPI- (+1:CLEAR..NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via T4 triad gate.     | || [C.2] DBL_RL    ||
// || | - triple_rail   : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler.         | || [C.2] TRP_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches | Z=0 RECORD ]--------------------------------------------+ || [C.3] RECORD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3, B.4] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                         | || [C.3] PC_REF    ||
/** @brief Sealing flag affirming Floor 5 Leaf 0 surface stream & extractors readiness. */                           // | || [C.3] DOC_SEAL  ||
#define OMNI_TABLET_READER_SEALED OMNI_U_CONST(1)                                                                  // ==| || [PIN] SEAL_MAC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Passes Floor 5 Leaf 0 baton (0x00004) strictly on verified ASCII/W^X-safe stream readiness.       : || [C.4] LAW_1     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=atomic_leaf | seal_macro=true                 : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | flight_card=true | commit_mode=pass_on          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ witness_states=4 | third_key=true | zero_heap=true | omni_null=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Confirms every .toml or .tablet file has a checked surface reader & shared extractor.  : || [C.5] HUMAN     ||
// ||   : WHY Systems Programmers & Consumers: Exports PODs, visitors, omni_rdr_* helpers & OMNI_TABLET_READER_SEALED.  : || [C.5] ENGINE    ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 6 calipers + self_audit + extractors verified cleanly.       : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR/CATCH:AWAIT; Leaf 0 fallback standing by for unknown Stage-0 inputs.  : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- THROW:ROLLBACK; empty input, OMNI_NULL, wall bounds, or missing KV key.     : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; W^X #! shebang or missing BLOCK 1..5 traps OMNI_SCAN_ERR_WX_HALT.: || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Matthew 17:22 (open:WEB) [C97.159[0+++-]]                                                : || [C.5] THIRD_REF ||
// ||   :   "While they were staying in Galilee, Jesus said to them, \"The Son of Man is about to be delivered up into" : || [C.5] THIRD_TX1 ||
// ||   :   "the hands of men,\""                                                                                       : || [C.5] THIRD_TX2 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.5] NO_ASM    ||
#ifdef __cplusplus                                                                                                   // | || [C.5] CPP_IF    ||
}                                                                                                                  // ==| || [C.5] CPP_CL    ||
#endif /* __cplusplus */                                                                                             // | || [C.5] CPP_EN    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.5] ASM_EN    ||
#endif /* OMNICODE_TRACK0_BEDROCK_READERS_TABLET_H */                                                              // ==| || [C.5] END_GUARD ||
// +======================================================================================================================+===================+
