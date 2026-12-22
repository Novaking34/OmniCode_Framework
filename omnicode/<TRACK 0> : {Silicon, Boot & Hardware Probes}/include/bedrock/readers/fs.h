// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 5 Dual FS & OFD1 Reader   | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : Dual fs.{toml,tablet} -> 128B VFS5 POD & zero-copy 64B OFD1 wire reader.   | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Floor 5 Leaf 10 model.  | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/readers/fs.h                       | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.readers.fs.h                                                             | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 5 Polyglot C/C++ Dual FS & OFD1 Reader (Bit 0x00400, Limb 0x0400)        | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | zero_heap_dual_reader                                                           | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <operational> [ c_header ] | Option A 143+1 LF = 144 B | Dual FS & OFD1 Reader          | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-22                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-22                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation (Floor 5 Readers, Limb 0x4000)                    | || [M.4] SYSTEM    ||
// || | @role          Hydrate fs.{toml,tablet} Into 128B VFS5 POD & Validate Zero-Copy 64B OFD1 Wire Descriptors       | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 5 Dual FS & OFD1 Reader)                | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | ASM (pins) + C99/C11/C17/C23 + C++20/C++23 Freestanding | ALLOC_ZERO_HEAP            | || [M.5] PROFILE   ||
// || | @scale         O(N) streaming .toml/.tablet extraction into 128B VFS5 + 64B OFD1 wire; 8B cfg + 20B FC          | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_dual_reader | asm_safe                                              | || [EXT] FORMAT    ||
// || | @width_ladder  128B VFS5 | 64B OFD1 | Limb 0x0400 | Req 0x03CF | 4 leaves | 8B cfg | 20B FC | 0x052F..0x0532    | || [EXT] LADDER    ||
// || | @envelope      FLOOR5_FS | Limb 0x4000 | Bit 0x00400 | Target 0x0400 | 0x052F..0x0532                           | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:readers_fs subsystems:3 class:c_header floor:5 leaf:10                  | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude.h, readers/tablet.h, fs/fs.h | out: readers/readers.h, bedrock.h                     | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100-col C/ASM active; zero `\`).    | || [M.6] INVAR 1   ||
// || |                2. Zero libc headers; ALLOC_ZERO_HEAP; enforces W^X #! halt and OMNI_NULL pointer guards.        | || [M.6] INVAR 2   ||
// || |                3. Produces byte-identical 128B VFS5 POD & validates 64B OFD1 descriptors via omni_fs_ofd_valid. | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Kings 22:8                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "And Hilkiah the high priest said unto Shaphan the scribe, I have found the book of the law in the house."  : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Jeremiah 36:8                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "Baruch the son of Neriah did according to all that Jeremiah the prophet commanded him, reading in the book": || [Z:-1] LIGHT    ||
// ||   : @principle     VaultFS descriptors and OFD1 directory gates read faithfully from immutable sector records     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:8491f0a8f6161d3d8e9be7a9:edbc93eb18ec448858aff7114062d91176bbf14e4a013884      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Reads both fs.toml and fs.tablet into one 128-byte VaultFS spec table and checks     : || [M.8] HUMAN     ||
// ||   :     64-byte OFD1 wire directory headers so storage zones and file descriptors stay safe before mount.         : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Streams via readers/tablet.h helpers, hydrates VFS5 128B POD, and     : || [M.8] ENGINE    ||
// ||   :     exports omni_read_fs_ofd_wire() over omnicode_fs_ofd_desc_t + omni_fs_ofd_validate() with zero heap.      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 128B VFS5 + 64B OFD1 law & V2 seal locked; yielding Static Hemisphere X cleanly to Block 2.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Guard, Pins, Error Band & 8B/20B PODs              || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Pins | O.4 Cfg/FC PODs | O.5 Model | O.6 Gate        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 5 FS Reader Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]--------------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++20..23 + ASM Floor 5 dual FS/OFD1 reader.  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Floor 0/4B/5 Firewall        : Includes prelude.h, readers/tablet.h, fs/fs.h & extern "C".           | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, Bit 0x00400, Limb 0x0400, Req 0x03CF, 64B OFD1 & 0x052F..0532. | || [O.0] ITEM_3    ||
// || | - [O.4]    8B Cfg & 20B Flight Card POD : Portable zero-pad policy cfg & Flight Card PODs cleanly.              | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Everyday + Systems VFS5/OFD1 hydration model & verified intake gate.  | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Canonical Header Guard | Z=0 THRESHOLD ]------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds @file docstring and canonical Floor 5 FS reader once-guard closed at EOF.                     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Safe standalone or via readers.h / bedrock.h while exposing ASM pins cleanly.                       | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Defines OMNICODE_TRACK0_BEDROCK_READERS_FS_H outside !__ASSEMBLER__.                                | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 5 Dual .toml/.tablet VaultFS & 64B OFD1 Wire Reader. */                               // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_READERS_FS_H                                                                         // | || [O.1] GUARD     ||
/** @brief Header guard for Track 0 Floor 5 dual FS & OFD1 reader. */                                                // | || [O.1] DOC_GRD   ||
#define OMNICODE_TRACK0_BEDROCK_READERS_FS_H 1                                                                     // ==| || [PIN] DEFINE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Intake Dependencies & Zero-Libc Firewall | Z=0 FIREWALL ]----------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls prelude.h (all modes) + readers/tablet.h & fs/fs.h (!__ASSEMBLER__) + extern "C".             | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Zero libc headers; delegates streaming extraction to Leaf 0 and VFS5/OFD1 checks to Floor 4B hub.   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Keeps ASM-safe prelude outside !__ASSEMBLER__ and opens extern "C" closed in Block 5 C.5.           | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] TIER3_PRE ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.2] C_GUARD   ||
#include "bedrock/readers/tablet.h"                                                                                  // | || [O.2] TIER3_TAB ||
#include "bedrock/fs/fs.h"                                                                                           // | || [O.2] TIER3_FS  ||
#ifdef __cplusplus                                                                                                   // | || [O.2] CPP_OPEN  ||
extern "C" {                                                                                                       // ==| || [O.2] EXTERN_C  ||
#endif                                                                                                               // | || [O.2] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] END_C     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, Limb, OFD1 & Error Band Pins (0x052F..0x0532) | Z=0 AXIOMS ]---------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Pins Rev 5, Bit 0x00400, Limb 0x0400, Req 0x03CF, 4 leaves, 128B VFS5, 64B OFD1 & 0x052F..0x0532.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates all bare numeric literals > 1 from Block 3 and keeps ASM/C/C++ bounds locked.            | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Defines ASM-safe OMNI_U_CONST pins verified by OMNI_STATIC_ASSERT calipers in Block 4 A.1.          | || [O.3] DOC_HOW   ||
/** @brief Immutable Rev 5 interface revision for Floor 5 FS reader. */                                              // | || [O.3] DOC_REV   ||
#define OMNI_FS_READER_INTERFACE_REV OMNI_U_CONST(5)                                                               // ==| || [PIN] REV=5     ||
/** @brief Floor 5 reader mask bit assigned to fs.h (Bit 10 = 0x00400). */                                           // | || [O.3] DOC_BIT   ||
#define OMNI_FS_READER_BIT OMNI_U_CONST(0x00400)                                                                   // ==| || [PIN] BIT_0400  ||
/** @brief Floor 5 reader slot index for fs.h (slot 10 of 17). */                                                    // | || [O.3] DOC_SLT   ||
#define OMNI_FS_READER_SLOT OMNI_U_CONST(10)                                                                         // | || [PIN] SLOT_10   ||
/** @brief Target Floor 4B VaultFS Bedrock limb bit (0x0400). */                                                     // | || [O.3] DOC_LMB   ||
#define OMNI_FS_READER_LIMB_BIT OMNI_U_CONST(0x0400)                                                               // ==| || [PIN] LIMB_0400 ||
/** @brief Target Floor 4B VaultFS prerequisite limb mask (0x03CF). */                                               // | || [O.3] DOC_REQ   ||
#define OMNI_FS_READER_REQ_MASK OMNI_U_CONST(0x03CF)                                                                 // | || [PIN] REQ_03CF  ||
/** @brief Target Floor 4B VaultFS atomic leaf count (4). */                                                         // | || [O.3] DOC_LVS   ||
#define OMNI_FS_READER_LEAF_COUNT OMNI_U_CONST(4)                                                                    // | || [PIN] LEAVES_4  ||
/** @brief Fixed 8B cfg, 20B Flight Card, 128B VFS5 & 64B OFD1 POD widths. */                                        // | || [O.3] DOC_SIZ   ||
#define OMNI_FS_READER_CFG_BYTES OMNI_U_CONST(8)                                                                     // | || [PIN] CFG_8B    ||
#define OMNI_FS_READER_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                            // | || [PIN] FC_20B    ||
#define OMNI_FS_READER_SPEC_BYTES OMNI_U_CONST(128)                                                                  // | || [PIN] SPEC_128B ||
#define OMNI_FS_READER_OFD_WIRE_BYTES OMNI_U_CONST(64)                                                               // | || [PIN] OFD_64B   ||
/** @brief Floor 5 FS reader Rank-0 error codes (0x052F..0x0532). */                                                 // | || [O.3] DOC_ERR   ||
#define OMNI_READERS_ERR_FS_WX_OR_MAGIC OMNI_U_CONST(0x052F)                                                         // | || [ERR] 0x052F    ||
#define OMNI_READERS_ERR_FS_NULL_OR_CFG OMNI_U_CONST(0x0530)                                                         // | || [ERR] 0x0530    ||
#define OMNI_READERS_ERR_FS_SPEC_PARITY OMNI_U_CONST(0x0531)                                                         // | || [ERR] 0x0531    ||
#define OMNI_READERS_ERR_FS_FALLBACK_AWAIT OMNI_U_CONST(0x0532)                                                      // | || [ERR] 0x0532    ||
/** @brief Canonical [schema] / ROOM 2.1 identity string for data/abi/fs twin files. */                              // | || [O.3] DOC_SID   ||
#define OMNI_FS_DATA_SCHEMA_ID "omnicode.track0.data.abi.fs"                                                         // | || [PIN] SCHEMA_ID ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Portable 8B Cfg & 20B Flight Card PODs (!__ASSEMBLER__) | Z=0 SURFACE ]--------------------------------+ || [O.4] SURFACE   ||
// || | DOC: WHAT - Defines 8B omnicode_fs_reader_cfg_t & 20B omnicode_fs_reader_flight_card_t PODs.                    | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Aligns Floor 5 Leaf 10 with Track 0 Rev 5 zero-pad 8B/20B telemetry contracts across C99..C++23.    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Guarded by !__ASSEMBLER__; verified via OMNI_STATIC_ASSERT calipers in Block 4 A.1.                 | || [O.4] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4] C_GUARD   ||
/** @brief Portable 8B Floor 5 FS reader policy card POD (2B align, 0 pad). */                                       // | || [O.4] DOC_CFG   ||
typedef struct omnicode_fs_reader_cfg {                                                                              // | || [O.4] ST_CFG    ||
  uint16_t interface_rev;   /**< Pinned Rev 5 ABI interface revision (bytes 0..1). */                                // | || [POD] CF_REV    ||
  uint16_t target_limb_bit; /**< Target Floor 4B limb bit 0x0400 (bytes 2..3). */                                    // | || [POD] CF_LMB    ||
  uint8_t leaf_count;       /**< Expected Floor 4B leaves = 4 (byte 4). */                                           // | || [POD] CF_LVS    ||
  uint8_t reader_slot;      /**< Floor 5 reader slot index = 10 (byte 5). */                                         // | || [POD] CF_SLT    ||
  uint8_t enforce_wx_halt;  /**< Mandatory W^X lock == 1 (byte 6). */                                                // | || [POD] CF_WX     ||
  uint8_t reserved_pad;     /**< Zero-initialized ABI pad byte (byte 7). */                                          // | || [POD] CF_PAD    ||
} omnicode_fs_reader_cfg_t;                                                                                        // ==| || [POD] END_CFG   ||
/** @brief Portable 20B Floor 5 FS reader Flight Card POD (4B align, 0 pad). */                                      // | || [O.4] DOC_FC    ||
typedef struct omnicode_fs_reader_flight_card {                                                                      // | || [O.4] ST_FC     ||
  uint32_t interface_rev;   /**< Interface rev pinned at 5 (bytes 0..3). */                                          // | || [FC] REV        ||
  uint16_t target_limb_bit; /**< Target limb bit 0x0400 (bytes 4..5). */                                             // | || [FC] LMB        ||
  uint16_t last_err;        /**< Exact Rank-0 error 0x052F..0x0532 or 0 (bytes 6..7). */                             // | || [FC] ERR        ||
  uint8_t reader_slot;      /**< Floor 5 reader slot = 10 (byte 8). */                                               // | || [FC] SLT        ||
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
  uint8_t baton_mask;       /**< Floor 5 high-byte baton bit 0x04 (byte 19). */                                      // | || [FC] BTN        ||
} omnicode_fs_reader_flight_card_t;                                                                                // ==| || [FC] END_FC     ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4] END_NOASM ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Confirms fs.toml and fs.tablet agree on VaultFS limits AND inspects raw 64-byte OFD1   : || [O.5] HUMAN     ||
// ||   :   directory wire descriptors so broken storage blocks never mount into Track 0.                               : || [O.5] HUMAN2    ||
// ||   : For Systems Programmers & Architects: Reuses readers/tablet.h streaming helpers, validates 128B VFS5 spec     : || [O.5] ENGINE    ||
// ||   :   tables via omni_fs_table_validate(), and checks 64B wire OFD1 headers via omni_fs_ofd_validate().           : || [O.5] ENGINE2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] PROMISE1  ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | floor=5 | no_leak=true                       : || [O.6] PROMISE2  ||
// ||   : Limb 0x0400 pins, 64B OFD1 width, 0x052F..0x0532 & PODs anchored; yielding custody to Block 3 dual parsers.   : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Dual VFS5 Readers & 64B OFD1 Wire Verifier                 || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Map | [B.1] TOML Reader | [B.2] Tablet Reader | [B.3] Twin Parity + OFD1 Wire | [B.4] WHY       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Body Map (class=c_header | B.0 -> B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 COGS ]--------------+ || [B.0] Z=0 BOX   ||
// || | - [class]  c_header            : Pure freestanding zero-heap Floor 5 dual VaultFS & OFD1 wire reader.           | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   TOML Reader : Streams fs.toml [schema] + [fs_bounds] into validated 128B VFS5 POD.           | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> Tablet Rdr  : Streams fs.tablet 5-Block vault & ROOM 2.1/2.2 into validated 128B VFS5 POD.   | || [B.0] COG_2     ||
// || | - [B.3] {Circle}   Twin + OFD1 : Verifies 128B VFS5 twin parity & zero-copy 64B OFD1 wire descriptors.          | || [B.0] COG_3     ||
// || | - [B.4] {Circle}   WHY/Handoff : Everyday + Systems rationale & @body_contract (subsystems=3, no_leak=true).    | || [B.0] COG_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] Streaming fs.toml Hydrator Into 128B VFS5 POD | Z=0 COGS ]------------------------------------+ || [B.1] Z=0 BOX   ||
// || | DOC: WHAT - Parses data/abi/fs/fs.toml [schema] & [fs_bounds] into omnicode_fs_spec_table_t.                    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Rejects W^X shebangs, wrong schema IDs, or limb/req/leaf drift before emitting a VFS5 table.        | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Uses omni_rdr_find_toml_u64() + omni_fs_table_fallback() + omni_fs_table_validate() cleanly.        | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Zero-Heap fs.toml Extraction & VFS5 Validation ]--------------------------------------------------- | || [B.1.1] TOML    ||
/** @brief Hydrates and validates 128B VFS5 spec table from data/abi/fs/fs.toml cleanly. */                          // | || [B.1] DOC_PTM   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_fs_toml(                                           // | || [B.1] FN_PTM    ||
    const char *buf, size_t len, omnicode_fs_spec_table_t *out) OMNI_NOEXCEPT {                                      // | || [B.1] PTM_P1    ||
  omnicode_data_identity_t id;                                                                                       // | || [B.1] PTM_ID    ||
  omnicode_fs_spec_table_t tmp;                                                                                      // | || [B.1] PTM_TMP   ||
  uint64_t limb = 0ULL;                                                                                              // | || [B.1] PTM_LMB   ||
  uint64_t req = 0ULL;                                                                                               // | || [B.1] PTM_REQ   ||
  uint64_t leaves = 0ULL;                                                                                            // | || [B.1] PTM_LVS   ||
  enum omnicode_scan_status st;                                                                                      // | || [B.1] PTM_ST    ||
  omni_slice_t sl;                                                                                                   // | || [B.1] PTM_SL    ||
  size_t n = 0U;                                                                                                     // | || [B.1] PTM_N     ||
  if (buf == OMNI_NULL || len == 0U || out == OMNI_NULL) { return OMNI_SCAN_ERR_PARITY; }                            // | || [B.1] PTM_NUL   ||
  st = omni_parse_schema_identity_toml(buf, len, &id);                                                               // | || [B.1] PTM_PID   ||
  if (st != OMNI_SCAN_OK) { return st; }                                                                             // | || [B.1] PTM_EID   ||
  while (n < sizeof(id.id) && id.id[n] != '\0') { n += 1U; }                                                         // | || [B.1] PTM_LEN   ||
  sl.ptr = id.id;                                                                                                    // | || [B.1] PTM_SP    ||
  sl.len = n;                                                                                                        // | || [B.1] PTM_SLN   ||
  if (!omni_slice_eq(sl, OMNI_FS_DATA_SCHEMA_ID)) { return OMNI_SCAN_ERR_PARITY; }                                   // | || [B.1] PTM_EQ    ||
  st = omni_rdr_find_toml_u64(buf, len, OMNI_NULL, "bedrock_limb_bit_hex", &limb);                                   // | || [B.1] PTM_FL    ||
  if (st != OMNI_SCAN_OK) { return st; }                                                                             // | || [B.1] PTM_EL    ||
  st = omni_rdr_find_toml_u64(buf, len, OMNI_NULL, "req_limb_mask_hex", &req);                                       // | || [B.1] PTM_FR    ||
  if (st != OMNI_SCAN_OK) { return st; }                                                                             // | || [B.1] PTM_ER    ||
  st = omni_rdr_find_toml_u64(buf, len, OMNI_NULL, "leaf_count", &leaves);                                           // | || [B.1] PTM_FV    ||
  if (st != OMNI_SCAN_OK) { return st; }                                                                             // | || [B.1] PTM_EV    ||
  if (limb != (uint64_t)OMNI_FS_READER_LIMB_BIT || req != (uint64_t)OMNI_FS_READER_REQ_MASK ||                       // | || [B.1] PTM_C1    ||
      leaves != (uint64_t)OMNI_FS_READER_LEAF_COUNT) {                                                               // | || [B.1] PTM_C2    ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.1] PTM_EC    ||
  }                                                                                                                  // | || [B.1] PTM_ENDC  ||
  if (omni_fs_table_fallback(&tmp) != OMNI_FS_HUB_PROCEED) { return OMNI_SCAN_ERR_PARITY; }                          // | || [B.1] PTM_FB    ||
  tmp.bedrock_limb_bit = (uint16_t)limb;                                                                             // | || [B.1] PTM_SLB   ||
  tmp.leaf_count = (uint8_t)leaves;                                                                                  // | || [B.1] PTM_SLV   ||
  if (omni_fs_table_validate(&tmp) != OMNI_FS_HUB_PROCEED) { return OMNI_SCAN_ERR_PARITY; }                          // | || [B.1] PTM_VL    ||
  *out = tmp;                                                                                                        // | || [B.1] PTM_OUT   ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.1] PTM_OK    ||
}                                                                                                                    // | || [B.1] END_PTM   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Geometric Option A fs.tablet Hydrator Into 128B VFS5 POD | Z=0 COGS ]-----------------------+ || [B.2] Z=0 BOX   ||
// || | DOC: WHAT - Verifies 5-Block W^X vault & ROOM 2.1/2.2 of fs.tablet into omnicode_fs_spec_table_t.               | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces full Option A wall geometry and exact ROOM 2.2 limb/req/leaves agreement cleanly.          | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Streams via omni_rdr_verify_tablet_vault() & omni_rdr_find_tablet_u64() with zero heap.             | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Zero-Heap fs.tablet Vault Verification & VFS5 Hydration ]------------------------------------------ | || [B.2.1] TABLET  ||
/** @brief Hydrates and validates 128B VFS5 spec table from data/abi/fs/fs.tablet cleanly. */                        // | || [B.2] DOC_PTB   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_fs_tablet(                                         // | || [B.2] FN_PTB    ||
    const char *buf, size_t len, omnicode_fs_spec_table_t *out) OMNI_NOEXCEPT {                                      // | || [B.2] PTB_P1    ||
  omnicode_data_identity_t id;                                                                                       // | || [B.2] PTB_ID    ||
  omnicode_fs_spec_table_t tmp;                                                                                      // | || [B.2] PTB_TMP   ||
  uint64_t limb = 0ULL;                                                                                              // | || [B.2] PTB_LMB   ||
  uint64_t req = 0ULL;                                                                                               // | || [B.2] PTB_REQ   ||
  uint64_t leaves = 0ULL;                                                                                            // | || [B.2] PTB_LVS   ||
  enum omnicode_scan_status st;                                                                                      // | || [B.2] PTB_ST    ||
  omni_slice_t sl;                                                                                                   // | || [B.2] PTB_SL    ||
  size_t n = 0U;                                                                                                     // | || [B.2] PTB_N     ||
  if (buf == OMNI_NULL || len == 0U || out == OMNI_NULL) { return OMNI_SCAN_ERR_PARITY; }                            // | || [B.2] PTB_NUL   ||
  st = omni_rdr_verify_tablet_vault(buf, len, OMNI_NULL);                                                            // | || [B.2] PTB_VLT   ||
  if (st != OMNI_SCAN_OK) { return st; }                                                                             // | || [B.2] PTB_EVL   ||
  st = omni_parse_schema_identity_tablet(buf, len, &id);                                                             // | || [B.2] PTB_PID   ||
  if (st != OMNI_SCAN_OK) { return st; }                                                                             // | || [B.2] PTB_EID   ||
  while (n < sizeof(id.id) && id.id[n] != '\0') { n += 1U; }                                                         // | || [B.2] PTB_LEN   ||
  sl.ptr = id.id;                                                                                                    // | || [B.2] PTB_SP    ||
  sl.len = n;                                                                                                        // | || [B.2] PTB_SLN   ||
  if (!omni_slice_eq(sl, OMNI_FS_DATA_SCHEMA_ID)) { return OMNI_SCAN_ERR_PARITY; }                                   // | || [B.2] PTB_EQ    ||
  st = omni_rdr_find_tablet_u64(buf, len, "limb", &limb);                                                            // | || [B.2] PTB_FL    ||
  if (st != OMNI_SCAN_OK) { return st; }                                                                             // | || [B.2] PTB_EL    ||
  st = omni_rdr_find_tablet_u64(buf, len, "req", &req);                                                              // | || [B.2] PTB_FR    ||
  if (st != OMNI_SCAN_OK) { return st; }                                                                             // | || [B.2] PTB_ER    ||
  st = omni_rdr_find_tablet_u64(buf, len, "leaves", &leaves);                                                        // | || [B.2] PTB_FV    ||
  if (st != OMNI_SCAN_OK) { return st; }                                                                             // | || [B.2] PTB_EV    ||
  if (limb != (uint64_t)OMNI_FS_READER_LIMB_BIT || req != (uint64_t)OMNI_FS_READER_REQ_MASK ||                       // | || [B.2] PTB_C1    ||
      leaves != (uint64_t)OMNI_FS_READER_LEAF_COUNT) {                                                               // | || [B.2] PTB_C2    ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.2] PTB_EC    ||
  }                                                                                                                  // | || [B.2] PTB_ENDC  ||
  if (omni_fs_table_fallback(&tmp) != OMNI_FS_HUB_PROCEED) { return OMNI_SCAN_ERR_PARITY; }                          // | || [B.2] PTB_FB    ||
  tmp.bedrock_limb_bit = (uint16_t)limb;                                                                             // | || [B.2] PTB_SLB   ||
  tmp.leaf_count = (uint8_t)leaves;                                                                                  // | || [B.2] PTB_SLV   ||
  if (omni_fs_table_validate(&tmp) != OMNI_FS_HUB_PROCEED) { return OMNI_SCAN_ERR_PARITY; }                          // | || [B.2] PTB_VL    ||
  *out = tmp;                                                                                                        // | || [B.2] PTB_OUT   ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.2] PTB_OK    ||
}                                                                                                                    // | || [B.2] END_PTB   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Twin Parity Verifier & Zero-Copy 64B OFD1 Wire Descriptor Reader | Z=0 COGS ]-----------------+ || [B.3] Z=0 BOX   ||
// || | DOC: WHAT - Cross-verifies fs.{toml,tablet} 128B VFS5 parity & decodes raw 64B OFD1 wire descriptors.           | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Guards both VaultFS metadata twins and binary sector-level OFD1 directory headers cleanly.          | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Runs byte-level VFS5 equality and delegates 64B wire checks to omni_fs_ofd_validate().              | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Dual Witness Identity & 128B VFS5 Byte-Equality Gate ]--------------------------------------------- | || [B.3.1] PARITY  ||
/** @brief Parses both fs.toml & fs.tablet and proves byte-identical 128B VFS5 parity. */                            // | || [B.3] DOC_DUAL  ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_verify_fs_dual(                                          // | || [B.3] FN_DUAL   ||
    const char *toml_buf, size_t toml_len, const char *tab_buf, size_t tab_len,                                      // | || [B.3] DL_P1     ||
    omnicode_fs_spec_table_t *out, omnicode_data_identity_t *out_id) OMNI_NOEXCEPT {                                 // | || [B.3] DL_P2     ||
  omnicode_fs_spec_table_t tm;                                                                                       // | || [B.3] DL_TM     ||
  omnicode_fs_spec_table_t tb;                                                                                       // | || [B.3] DL_TB     ||
  const uint8_t *pa = OMNI_NULL;                                                                                     // | || [B.3] DL_PA     ||
  const uint8_t *pb = OMNI_NULL;                                                                                     // | || [B.3] DL_PB     ||
  size_t i = 0U;                                                                                                     // | || [B.3] DL_I      ||
  enum omnicode_scan_status st;                                                                                      // | || [B.3] DL_ST     ||
  if (out == OMNI_NULL) { return OMNI_SCAN_ERR_PARITY; }                                                             // | || [B.3] DL_NUL    ||
  st = omni_rdr_verify_twin_identity(                                                                                // | || [B.3] DL_TW1    ||
      toml_buf, toml_len, tab_buf, tab_len, OMNI_FS_DATA_SCHEMA_ID, out_id);                                         // | || [B.3] DL_TW2    ||
  if (st != OMNI_SCAN_OK) { return st; }                                                                             // | || [B.3] DL_ETW    ||
  st = omni_parse_fs_toml(toml_buf, toml_len, &tm);                                                                  // | || [B.3] DL_PTM    ||
  if (st != OMNI_SCAN_OK) { return st; }                                                                             // | || [B.3] DL_ETM    ||
  st = omni_parse_fs_tablet(tab_buf, tab_len, &tb);                                                                  // | || [B.3] DL_PTB    ||
  if (st != OMNI_SCAN_OK) { return st; }                                                                             // | || [B.3] DL_ETB    ||
  pa = (const uint8_t *)&tm;                                                                                         // | || [B.3] DL_CPA    ||
  pb = (const uint8_t *)&tb;                                                                                         // | || [B.3] DL_CPB    ||
  for (i = 0U; i < sizeof(omnicode_fs_spec_table_t); ++i) {                                                          // | || [B.3] DL_LP     ||
    if (pa[i] != pb[i]) { return OMNI_SCAN_ERR_PARITY; }                                                             // | || [B.3] DL_DIF    ||
  }                                                                                                                  // | || [B.3] DL_ELP    ||
  *out = tm;                                                                                                         // | || [B.3] DL_OUT    ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.3] DL_OK     ||
}                                                                                                                    // | || [B.3] END_DUAL  ||
// || | ---[ B.3.2: Zero-Copy 64B OFD1 Wire Descriptor Reader & Validator ]-------------------------------------------- | || [B.3.2] OFD1    ||
/** @brief Reads raw 64B OFD1 wire bytes into omnicode_fs_ofd_desc_t and validates cleanly. */                       // | || [B.3] DOC_OFD   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_read_fs_ofd_wire(                                        // | || [B.3] FN_OFD    ||
    const void *buf, size_t len, omnicode_fs_ofd_desc_t *out, uint16_t *out_err) OMNI_NOEXCEPT {                     // | || [B.3] OF_P1     ||
  omnicode_fs_ofd_desc_t tmp;                                                                                        // | || [B.3] OF_TMP    ||
  const uint8_t *src = OMNI_NULL;                                                                                    // | || [B.3] OF_SRC    ||
  uint8_t *dst = OMNI_NULL;                                                                                          // | || [B.3] OF_DST    ||
  size_t i = 0U;                                                                                                     // | || [B.3] OF_I      ||
  if (buf == OMNI_NULL || out == OMNI_NULL) { return OMNI_SCAN_ERR_PARITY; }                                         // | || [B.3] OF_NUL    ||
  if (len != sizeof(omnicode_fs_ofd_desc_t)) { return OMNI_SCAN_ERR_BOUNDS; }                                        // | || [B.3] OF_LEN    ||
  src = (const uint8_t *)buf;                                                                                        // | || [B.3] OF_CS     ||
  dst = (uint8_t *)&tmp;                                                                                             // | || [B.3] OF_CD     ||
  for (i = 0U; i < sizeof(omnicode_fs_ofd_desc_t); ++i) { dst[i] = src[i]; }                                         // | || [B.3] OF_CPY    ||
  if (omni_fs_ofd_validate(&tmp, OMNI_NULL, out_err) != OMNI_FS_OFD_PROCEED) {                                       // | || [B.3] OF_VAL1   ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.3] OF_VAL2   ||
  }                                                                                                                  // | || [B.3] OF_VAL3   ||
  *out = tmp;                                                                                                        // | || [B.3] OF_OUT    ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.3] OF_OK     ||
}                                                                                                                    // | || [B.3] END_OFD   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & @body_contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - -+ || [B.4] B.4 BOX   ||
// ||   : For Everyday Builders: Confirms fs.toml and fs.tablet share exact VaultFS rules and checks 64-byte OFD1       : || [Z:-1] HUMAN    ||
// ||   :   wire directory records before mounting any storage zone or Scripture capsule.                               : || [Z:-1] HUMAN2   ||
// ||   : For Systems Programmers & Architects: Zero-heap streaming over readers/tablet.h plus byte-copied 64B OFD1     : || [Z:-1] ENGINE   ||
// ||   :   alignment-safe validation keeps Floor 5 Leaf 10 freestanding across C99..C23, C++20..23, and GAS.           : || [Z:-1] ENGINE2  ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true          : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | FS Reader 4x4 Bench     | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Assert | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: FS Reader 4x4 Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]---------------+ || [A.0] QA_INDEX  ||
// || | - [A.1..A.6] 7 static calipers, runtime W^X/NULL/OFD1 self-audit, triad gate, DAR_MAP (0x052F..0x0532) & Proof. | || [A.0] MAP       ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (7 Static Calipers & POD Pins) | Z=0 VERIFY ]-------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 8B cfg, 20B FC, 128B VFS5, 64B OFD1, Limb 0x0400, Req 0x03CF & 0x052F..0x0532 pins.           | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero Floor 4B limb, OFD1 wire stride, or error-band drift survives compilation across C99..C++23.   | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates 6 OMNI_STATIC_ASSERT pins plus A.3 OMNI_TRIPWIRE (7 static asserts total).                | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (7 calipers green) | 0=AWAIT (held) | -1=ROLLBACK (pin drift) | NULL=HALT (ABI breach)  | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Floor 4B Limb + OFD1 Bounds ]------------------------------------------------ | || [A.1.1] VERIFY  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_reader_cfg_t) == 8U, fs_rdr_cfg_8b, "8B cfg");                                 // | || [A.1] SA1_CFG   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_reader_flight_card_t) == 20U, fs_rdr_fc_20b, "20B FC");                        // | || [A.1] SA2_FC    ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_spec_table_t) == 128U, fs_rdr_spec_128b, "128B VFS5");                         // | || [A.1] SA3_SPEC  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_ofd_desc_t) == 64U, fs_rdr_ofd_64b, "64B OFD1");                               // | || [A.1] SA4_OFD   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA5_OPEN  ||
    OMNI_FS_READER_LIMB_BIT == 0x0400U && OMNI_FS_READER_REQ_MASK == 0x03CFU &&                                      // | || [A.1] SA5_C1    ||
        OMNI_FS_READER_LEAF_COUNT == 4U,                                                                             // | || [A.1] SA5_C2    ||
    fs_rdr_limb_pins, "Floor 5 FS reader pins Limb 0x0400, Req 0x03CF, 4 leaves");                                   // | || [A.1] SA5_END   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA6_OPEN  ||
    OMNI_READERS_ERR_FS_WX_OR_MAGIC == 0x052FU && OMNI_READERS_ERR_FS_FALLBACK_AWAIT == 0x0532U,                     // | || [A.1] SA6_C1    ||
    fs_rdr_err_band, "Floor 5 FS reader error band must lock 0x052F..0x0532");                                       // | || [A.1] SA6_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Runtime Dual-Reader & OFD1 Self-Audit) | Z=0 BENCH ]----------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Probes fallback VFS5, OMNI_NULL guards, W^X #! halt, bad TOML & short/corrupt 64B OFD1 wire trap.   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures corrupted storage manifests or truncated OFD1 blocks fail deterministically on stack.       | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Runs omni_fs_table_{fallback,validate}, negative traps & omni_read_fs_ofd_wire() edge tests.        | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (audit ok) | 0=AWAIT (held) | -1=ROLLBACK (PARITY/BOUNDS) | NULL=HALT (W^X/NULL breach) | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Stack-Only Negative Traps, OFD1 Wire Guard & FS Self-Audit ]--------------------------------------- | || [A.2.1] VALID   ||
/** @brief Runs non-destructive self-audit of Floor 5 FS & OFD1 wire reader guards. */                               // | || [A.2] DOC_AUD   ||
OMNI_NODISCARD static inline bool omni_fs_reader_self_audit(void) OMNI_NOEXCEPT {                                    // | || [A.2] FN_AUD    ||
  omnicode_fs_spec_table_t tbl;                                                                                      // | || [A.2] AUD_TBL   ||
  omnicode_fs_ofd_desc_t ofd;                                                                                        // | || [A.2] AUD_OFD   ||
  uint8_t zero_wire[64] = {0U};                                                                                      // | || [A.2] AUD_ZW    ||
  uint16_t ofd_err = 0U;                                                                                             // | || [A.2] AUD_OER   ||
  const char wx_buf[] = "#!/bin/sh\n";                                                                               // | || [A.2] AUD_WX    ||
  const char bad_buf[] = "[schema]\nid = \"wrong\"\n";                                                               // | || [A.2] AUD_BAD   ||
  if (omni_fs_table_fallback(&tbl) != OMNI_FS_HUB_PROCEED) { return false; }                                         // | || [A.2] AUD_FB    ||
  if (omni_fs_table_validate(&tbl) != OMNI_FS_HUB_PROCEED) { return false; }                                         // | || [A.2] AUD_VL    ||
  if (omni_parse_fs_toml(OMNI_NULL, 0U, &tbl) == OMNI_SCAN_OK) { return false; }                                     // | || [A.2] AUD_TNUL  ||
  if (omni_parse_fs_tablet(OMNI_NULL, 0U, &tbl) == OMNI_SCAN_OK) { return false; }                                   // | || [A.2] AUD_BNUL  ||
  if (omni_parse_fs_toml(wx_buf, sizeof(wx_buf) - 1U, &tbl) !=                                                       // | || [A.2] AUD_TWX1  ||
      OMNI_SCAN_ERR_WX_HALT) { return false; }                                                                       // | || [A.2] AUD_TWX2  ||
  if (omni_parse_fs_tablet(wx_buf, sizeof(wx_buf) - 1U, &tbl) !=                                                     // | || [A.2] AUD_BWX1  ||
      OMNI_SCAN_ERR_WX_HALT) { return false; }                                                                       // | || [A.2] AUD_BWX2  ||
  if (omni_parse_fs_toml(bad_buf, sizeof(bad_buf) - 1U, &tbl) == OMNI_SCAN_OK) { return false; }                     // | || [A.2] AUD_TBAD  ||
  if (omni_verify_fs_dual(bad_buf, sizeof(bad_buf) - 1U,                                                             // | || [A.2] AUD_DL1   ||
          wx_buf, sizeof(wx_buf) - 1U, &tbl, OMNI_NULL) == OMNI_SCAN_OK) { return false; }                           // | || [A.2] AUD_DL2   ||
  if (omni_read_fs_ofd_wire(OMNI_NULL, sizeof(zero_wire), &ofd, &ofd_err) == OMNI_SCAN_OK) {                         // | || [A.2] AUD_ON1   ||
    return false;                                                                                                    // | || [A.2] AUD_ON2   ||
  }                                                                                                                  // | || [A.2] AUD_ON3   ||
  if (omni_read_fs_ofd_wire(zero_wire, 8U, &ofd, &ofd_err) != OMNI_SCAN_ERR_BOUNDS) {                                // | || [A.2] AUD_OSH1  ||
    return false;                                                                                                    // | || [A.2] AUD_OSH2  ||
  }                                                                                                                  // | || [A.2] AUD_OSH3  ||
  if (omni_read_fs_ofd_wire(zero_wire, sizeof(zero_wire), &ofd, &ofd_err) == OMNI_SCAN_OK) {                         // | || [A.2] AUD_OZ1   ||
    return false;                                                                                                    // | || [A.2] AUD_OZ2   ||
  }                                                                                                                  // | || [A.2] AUD_OZ3   ||
  return true;                                                                                                       // | || [A.2] AUD_OK    ||
}                                                                                                                    // | || [A.2] END_AUD   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Assertions & T4 Signal Triad Gate | Z=0 TRIAD ]------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Evaluates FS reader scan status via OMNI_TRIPWIRE_GATE, OMNI_THROW_IF, CLEAR_IF & CATCH_OR.         | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Promotes W^X shebangs and self-audit faults to -2 (NULL:HALT) and parity/bounds to -1 cleanly.      | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Declares OMNI_TRIPWIRE on Bit 0x00400/128B VFS5/64B OFD1 and exports omni_fs_reader_triad_gate().   | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (OMNI_SCAN_OK) | 0=AWAIT (held) | -1=ROLLBACK (PARITY/BOUNDS) | NULL=HALT (W^X/audit)   | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Compile-Time Tripwire & Live Signal Quad Triad Gate ]---------------------------------------------- | || [A.3.1] TRIAD   ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    OMNI_FS_READER_BIT == 0x00400U && OMNI_FS_READER_OFD_WIRE_BYTES == 64U,                                          // | || [A.3] WIRE_2    ||
    fs_reader_bit_wire, "Tripwire: Floor 5 FS reader pins Bit 0x00400 & 64B OFD1 wire");                           // ==| || [A.3] WIRE_3    ||
/** @brief Evaluates FS reader @ref omnicode_scan_status cleanly (+1, -1, -2). */                                    // | || [A.3] DOC_TRD   ||
OMNI_NODISCARD static inline int                                                                                     // | || [A.3] FN_TRD_A  ||
omni_fs_reader_triad_gate(enum omnicode_scan_status st) OMNI_NOEXCEPT {                                              // | || [A.3] FN_TRD_B  ||
  OMNI_TRIPWIRE_GATE(omni_fs_reader_self_audit(), -2);                                                               // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(st == OMNI_SCAN_ERR_WX_HALT, -2);                                                                    // | || [A.3] TG_HALT   ||
  OMNI_CLEAR_IF(st == OMNI_SCAN_OK, 1);                                                                              // | || [A.3] TG_CLEAR  ||
  return OMNI_CATCH_OR(st == OMNI_SCAN_OK, 1, -1);                                                                   // | || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] FN_TRD_E  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Emergence, Signal Quad & DAR Table (0x052F..0x0532) | Z=0 EMERGE ]----------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Binds Floor 5 FS reader emergence into readers.h hub & DAR_MAP 0x052F..0x0532.                      | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Localizes W^X/magic, null/cfg, parity/OFD1, and fallback hold states without weakening assertions.  | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Records SIGNAL_QUAD and DAR_MAP 1..4 matching data/abi/error_codes/readers.toml Room B.12.          | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (VFS5/OFD1 ok) | 0=AWAIT (0x0532) | -1=ROLLBACK (0x0530..1) | NULL=HALT (0x052F)        | || [A.4] T4_COND   ||
// || | ---[ A.4.1: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 0x052F..0x0532) ]----------------------- | || [A.4.1] DAR_MAP ||
// || | SIGNAL_QUAD: +1:CLEAR -> VFS5/OFD1 ok | 0:CATCH -> fallback held | -1:THROW -> PARITY/LEN | NULL:TRIP -> W^X    | || [A.4] QUAD_1    ||
// || | DAR_MAP 1: sec=A.1 | tgt=readers/fs.h:O.3  | res=R20 | code=T0.F5.FS_RDR.ERR_WX_OR_MAGIC_HALT | 0xF3            | || [A.4] DAR_A1    ||
// || | DAR_MAP 2: sec=A.2 | tgt=readers/fs.h:B.1  | res=R15 | code=T0.F5.FS_RDR.ERR_NULL_OR_CFG      | 0xF4            | || [A.4] DAR_A2    ||
// || | DAR_MAP 3: sec=A.3 | tgt=readers/fs.h:B.3  | res=R10 | code=T0.F5.FS_RDR.ERR_SPEC_PARITY      | 0xFB            | || [A.4] DAR_A3    ||
// || | DAR_MAP 4: sec=A.4 | tgt=readers/readers.h | res=R5  | code=T0.F5.FS_RDR.HOLD_FALLBACK_AWAIT  | 0xF5            | || [A.4] DAR_A4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - Proof Sheet Summary | Z=0 PROOF_SHEET ]--------------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Block 4 A.1..A.4 Floor 5 FS & OFD1 verification into a VALID+SOUND proof sheet.         | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 5 C.3 PROOF_CARD a verified zero-escalation verdict before Bit 0x00400 seals.           | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Locks SEC1..SEC4 clarity and T4_VERDICT=+1:PROCEED cleanly in A.5.1.                                | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid + Sound Proof Sheet Verdict Summary ]-------------------------------------------------------- | || [A.5.1] PROOF   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_1      ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_2      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms at compile and load time that broken FS/OFD1 records fail safely before use.  : || [A.6] HUMAN     ||
// ||   : For Systems Programmers & Architects: 7 static asserts & runtime self-audit lock VFS5, 64B OFD1 & zero heap.  : || [A.6] ENGINE    ||
// ||   : @audit_contract class=c_header | domain=bedrock | subsystems=3 | archetype=operational                        : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=7 | self_audit=true             : || [A.6] CONTRACT+ ||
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
// || | - [class]  c_header : Freestanding Floor 5 dual FS & OFD1 reader closing port (Bit 0x00400 -> readers.h).       | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Flight Card & Probe    : Exports omni_fs_reader_flight_card() & is_ready().            | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & reverse walk.          | || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Seal      : PROOF_CARD, OMNI_FS_READER_HEADER_ID & SEALED latch.          | || [C.0] ITEM_3    ||
// || | - [C.4..5] [COMMIT/WIT]  Commit Gate & 3rd Key  : @closing_contract, Dual WHY, 3rd key, extern "C" & #endif.    | || [C.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probe | Z=0 EXECUTION ]--------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Floor 5 FS reader Flight Card & readiness probe gated by Block 4 triad audit.       | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Confirms VFS5/OFD1 hydration and W^X guards pass before readers.h emits its Bit 0x00400 seal.       | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates omni_fs_reader_triad_gate(OMNI_SCAN_OK) == 1 inside !__ASSEMBLER__.                       | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
/** @brief Synthesizes 20B Floor 5 FS reader Flight Card cleanly. */                                                 // | || [C.1] DOC_FC    ||
OMNI_NODISCARD static inline int omni_fs_reader_flight_card(                                                         // | || [C.1] FN_FC1    ||
    omnicode_fs_reader_flight_card_t *out_card) OMNI_NOEXCEPT {                                                      // | || [C.1] FN_FC2    ||
  const int v = omni_fs_reader_triad_gate(OMNI_SCAN_OK);                                                             // | || [C.1] FC_V      ||
  if (out_card == OMNI_NULL) { return -1; }                                                                          // | || [C.1] FC_NUL    ||
  out_card->interface_rev = (uint32_t)OMNI_FS_READER_INTERFACE_REV;                                                  // | || [C.1] FC_REV    ||
  out_card->target_limb_bit = (uint16_t)OMNI_FS_READER_LIMB_BIT;                                                     // | || [C.1] FC_LMB    ||
  out_card->last_err = (v == 1) ? 0U : (uint16_t)OMNI_READERS_ERR_FS_WX_OR_MAGIC;                                    // | || [C.1] FC_ER     ||
  out_card->reader_slot = (uint8_t)OMNI_FS_READER_SLOT;                                                              // | || [C.1] FC_SLT    ||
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
/** @brief Returns true when Floor 5 dual FS reader passes Block 4 triad audit cleanly. */                           // | || [C.1] DOC_RDY   ||
OMNI_NODISCARD static inline bool omni_fs_reader_is_ready(void) OMNI_NOEXCEPT {                                      // | || [C.1] FN_RDY    ||
  omnicode_fs_reader_flight_card_t card;                                                                             // | || [C.1] RDY_CD    ||
  return (omni_fs_reader_flight_card(&card) == 1) && (card.commit_ok != 0U);                                       // ==| || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] END_RDY   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | - proceed_pos1  : +1:PROCEED  ( Dual fs.{toml,tablet} -> 128B VFS5 & valid 64B OFD1 wire descriptors )          | || [C.2] POS_1     ||
// || | - await_0       : 0:AWAIT     ( Holds baton cleanly while Floor 5 hub/consumers bind readers/fs.h )             | || [C.2] POS_2     ||
// || | - rollback_neg1 : -1:ROLLBACK ( Rejects OMNI_NULL, short OFD1 length, wrong schema ID or twin drift )           | || [C.2] POS_3     ||
// || | - halt_null     : NULL:HALT   ( Traps W^X #! shebangs, bad vault walls & self-audit faults before load )        | || [C.2] POS_4     ||
// || | - double_rail   : Macro CPI- (+1:CLEAR..NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via T4 triad gate.     | || [C.2] DBL_RL    ||
// || | - triple_rail   : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler.         | || [C.2] TRP_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Header Identity & Seal Latches | Z=0 RECORD ]-------------------------------------+ || [C.3] RECORD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3] PC_REF    ||
/** @brief Canonical sovereign header identifier for bedrock/readers/fs.h. */                                        // | || [C.3] DOC_ID    ||
#define OMNI_FS_READER_HEADER_ID "omnicode.track0.bedrock.readers.fs.h"                                              // | || [C.3] HDR_ID    ||
/** @brief Sealing flag affirming Floor 5 dual FS & OFD1 reader readiness cleanly. */                                // | || [C.3] DOC_SEAL  ||
#define OMNI_FS_READER_SEALED OMNI_U_CONST(1)                                                                      // ==| || [PIN] SEAL_MAC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Passes Floor 5 Bit 0x00400 baton strictly on verified 128B VFS5 parity & 64B OFD1 gate.           : || [C.4] LAW_1     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=atomic_leaf | seal_macro=true                 : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | flight_card=true | commit_mode=pass_on          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ witness_states=4 | third_key=true | zero_heap=true | omni_null=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Leaves four clear exit lights (+1 go, 0 pause, -1 reject, NULL halt) at handoff.       : || [C.5] HUMAN     ||
// ||   : WHY Systems Programmers & Consumers: Releases Bit 0x00400 baton & extern "C"/!__ASSEMBLER__ closure cleanly.  : || [C.5] ENGINE    ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 128B VFS5 & 64B OFD1 wire gates verified clean.              : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR/CATCH:AWAIT; Floor 5 FS leaf staged for hub mount (0x0532).           : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- THROW:ROLLBACK; OMNI_NULL, short OFD1 or parity drift (0x0530..0x0531).     : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; W^X #! shebang, vault breach or audit fault traps -2 (0x052F).   : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key 1 Samuel 9:19 (open:WEB) [C30.121[00000]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "Samuel answered Saul, and said, I am the seer; go up before me to the high place, for you shall eat with"  : || [C.5] 3RD_TX1   ||
// ||   :   "me today: and in the morning I will let you go, and will tell you all that is in your heart."              : || [C.5] 3RD_TX2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.5] NO_ASM    ||
#ifdef __cplusplus                                                                                                   // | || [C.5] CPP_CHK   ||
}                                                                                                                  // ==| || [C.5] EXTERN_END||
#endif                                                                                                               // | || [C.5] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.5] ASM_END   ||
#endif /* OMNICODE_TRACK0_BEDROCK_READERS_FS_H */                                                                  // ==| || [C.5] SENTINEL  ||
// +======================================================================================================================+===================+
