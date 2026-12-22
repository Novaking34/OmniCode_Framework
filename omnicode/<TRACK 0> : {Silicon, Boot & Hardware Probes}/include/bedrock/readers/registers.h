// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 5 Dual Registers Reader   | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : Dual registers.toml & registers.tablet parser into 27-slot RegisterTable.  | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Floor 5 Leaf 2 model.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/readers/registers.h                | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.registers.reader.h                                                       | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 5 Polyglot C/C++ Dual Registers Parser (Bit 0x00002)                     | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | zero_heap_dual_reader                                                           | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <operational> [ c_header ] | Option A 143+1 LF = 144 B | Dual Registers Reader          | || [M.2] ONTOLOGY  ||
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
// || | @system        OmniCode Track 0 Silicon ABI (`omnicode_regbank_t` -13..0..+13, Floor 5 Readers Limb 0x4000)     | || [M.4] SYSTEM    ||
// || | @role          Parse Both registers.toml & registers.tablet Into Verified C Structs & Provenance Trace          | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 5 Dual Registers Reader)                | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | C99..C23 + C++20..23 + Rust #[repr(C)] + Go CGO + __ASSEMBLER__ Guard                | || [M.5] PROFILE   ||
// || | @scale         O(N) single-pass stack-only scan over caller-owned buffers; 8B cfg + 20B FC + O(1) trace POD     | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_dual_reader | asm_safe                                              | || [EXT] FORMAT    ||
// || | @width_ladder  4 planes | 27 regs | 208B RegBank | 0x0F/0x7FF masks | 8B cfg | 20B FC | 0x0505..0x0508          | || [EXT] LADDER    ||
// || | @envelope      FLOOR5_REGISTERS | Limb 0x4000 | Bit 0x00002 | 0x0505..0x0508                                    | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:readers_registers subsystems:3 class:c_header floor:5 leaf:2            | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         mirrors: bedrock/readers/registers.rs | deps: prelude, scan, registers | out: readers/readers.h  | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | || [M.6] INVAR 1   ||
// || |                2. Zero <stdio.h>, <stdlib.h>, or <string.h>; ALLOC_ZERO_HEAP; 7-bit printable ASCII.            | || [M.6] INVAR 2   ||
// || |                3. Verifies 208B RegBank bounds, 13/13 tribble negation, W^X passivity, and exact 1:1 parity.    | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Exodus 32:15                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "And Moses turned, and went down from the mount, and the two tables of the testimony were in his hand..."   : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Exodus 24:12                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "Yahweh said to Moses, \"Come up to me on the mountain, and stay here, and I will give you the..."          : || [Z:-1] LIGHT    ||
// ||   : @principle     Two-sided TOML and tablet tables decode identically into one verified register contract        : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:30535134b2efde644a9fa2fe:358dac435e76ea9f6db3e72eb14308d0d27746d607a212f8      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Reads both registers.toml and registers.tablet into one checked map so neither       : || [M.8] HUMAN     ||
// ||   :     document can ever drift out of agreement across 4 planes and 27 registers.                                : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Delegates plane IDs to registers/types.h, 2-token/i8-range/cursor to  : || [M.8] ENGINE    ||
// ||   :     scan/, and equality/validation to registers/table.h cleanly with zero heap or duplicated logic.           : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 27-register dual parity law & V2 seal locked; yielding Static Hemisphere X cleanly to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Guard, Masks, Bounds & Trace PODs                  || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Masks/Pins | O.4 Trace/Cfg/FC | O.5 Model | O.6 Gate || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 5 Registers Reader Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]-------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++20..23 + ASM Floor 5 dual registers reader.| || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Floor 0/2B/3A Firewall       : Includes prelude.h, scan/scan.h, registers/registers.h & extern "C".  | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Completeness masks (0x0F/0x7FF), field bits, cols & 0x0505..0x0508.   | || [O.0] ITEM_3    ||
// || | - [O.4]    Trace, Cfg & Flight Card POD : Zero-heap trace POD + 8B cfg & 20B Flight Card PODs.                  | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Everyday + Systems dual-witness model & verified intake seal.         | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Canonical Header Guard | Z=0 THRESHOLD ]------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds @file docstring and canonical Floor 5 registers reader once-guard closed at EOF.              | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Safe standalone or via readers.h / bedrock.h while exposing ASM parser mask pins cleanly.           | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Defines OMNICODE_TRACK0_BEDROCK_READERS_REGISTERS_H outside !__ASSEMBLER__.                         | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 5 Dual .toml & .tablet Registers Reader (27 Symmetric Registers). */                  // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_READERS_REGISTERS_H                                                                  // | || [O.1] GUARD     ||
/** @brief Header guard for Track 0 Floor 5 dual registers reader. */                                                // | || [O.1] DOC_GRD   ||
#define OMNICODE_TRACK0_BEDROCK_READERS_REGISTERS_H 1                                                              // ==| || [PIN] DEFINE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Intake Dependencies & Zero-Libc Firewall | Z=0 FIREWALL ]----------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls prelude.h (all modes) + scan/scan.h & registers/registers.h (!__ASSEMBLER__) + extern "C".    | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Zero libc headers; delegates plane IDs & table comparators strictly downward to Floor 2B/3A.        | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Keeps ASM-safe prelude outside !__ASSEMBLER__ and opens extern "C" closed in Block 5 C.5.           | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] TIER3_PRE ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.2] C_GUARD   ||
#include "bedrock/scan/scan.h"                                                                                       // | || [O.2] TIER3_SCN ||
#include "bedrock/registers/registers.h"                                                                             // | || [O.2] TIER3_REG ||
#ifdef __cplusplus                                                                                                   // | || [O.2] CPP_OPEN  ||
extern "C" {                                                                                                       // ==| || [O.2] EXTERN_C  ||
#endif                                                                                                               // | || [O.2] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] END_C     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Completeness Masks, Section States, Room/Col Pins & 0x0505..0x0508 | Z=0 AXIOMS ]----------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Pins 0x0F/0x7FF masks, field bits, string caps, room/col indices & Rank-0 error codes 0x0505..08.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates all bare numeric literals > 1 from Block 3 and synchronizes ASM & C/C++ parser masks.    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Defines ASM-safe OMNI_U_CONST / integer pins verified in Block 4 A.1.                               | || [O.3] DOC_HOW   ||
/** @brief Immutable Rev 5 interface revision for Floor 5 registers reader. */                                       // | || [O.3] DOC_REV   ||
#define OMNI_REGISTERS_READER_INTERFACE_REV OMNI_U_CONST(5)                                                        // ==| || [PIN] REV=5     ||
/** @brief Bitmask proving all 4 [[planes]] fields (id, polarity, min, max) arrived. */                              // | || [O.3] DOC_PMSK  ||
#define OMNI_REG_PLANE_FIELD_MASK OMNI_U_CONST(0x0F)                                                               // ==| || [O.3] PMSK      ||
/** @brief Bitmask proving all 11 [[registers]] fields (with alias) arrived before flush. */                         // | || [O.3] DOC_EMSK  ||
#define OMNI_REG_ENTRY_FIELD_MASK OMNI_U_CONST(0x7FF)                                                              // ==| || [O.3] EMSK      ||
/** @brief TOML section state when scanning outside [layout], [[planes]], and [[registers]]. */                      // | || [O.3] DOC_SO    ||
#define OMNI_REG_TOML_SEC_OTHER 0                                                                                    // | || [O.3] SEC_OTHER ||
/** @brief TOML section state while scanning [layout] ABI footprint fields. */                                       // | || [O.3] DOC_SL    ||
#define OMNI_REG_TOML_SEC_LAYOUT 1                                                                                   // | || [O.3] SEC_LAY   ||
/** @brief TOML section state while accumulating one [[planes]] record. */                                           // | || [O.3] DOC_SP    ||
#define OMNI_REG_TOML_SEC_PLANES 2                                                                                   // | || [O.3] SEC_PLN   ||
/** @brief TOML section state while accumulating one [[registers]] record. */                                        // | || [O.3] DOC_SR    ||
#define OMNI_REG_TOML_SEC_REGISTERS 3                                                                                // | || [O.3] SEC_REG   ||
/** @brief Hoisted field bits, string caps & room/col pins (no bare literals in Body). */                            // | || [O.3] DOC_BITS  ||
#define OMNI_REG_LINE_CLAMP_U16 OMNI_U_CONST(65535)                                                                  // | || [PIN] LN_CLMP   ||
#define OMNI_REG_TRIBBLE_LEN OMNI_U_CONST(3)                                                                         // | || [PIN] TRI_3     ||
#define OMNI_REG_TRIBBLE_CAP OMNI_U_CONST(4)                                                                         // | || [PIN] TRI_4     ||
#define OMNI_REG_CODE_CAP OMNI_U_CONST(8)                                                                            // | || [PIN] COD_8     ||
#define OMNI_REG_FIELD_CAP OMNI_U_CONST(16)                                                                          // | || [PIN] FLD_16    ||
#define OMNI_REG_SIZE_TAG_LEN OMNI_U_CONST(5)                                                                        // | || [PIN] SZ_5      ||
#define OMNI_REG_BIT_F0 OMNI_U_CONST(0x001)                                                                          // | || [PIN] BF_001    ||
#define OMNI_REG_BIT_F1 OMNI_U_CONST(0x002)                                                                          // | || [PIN] BF_002    ||
#define OMNI_REG_BIT_F2 OMNI_U_CONST(0x004)                                                                          // | || [PIN] BF_004    ||
#define OMNI_REG_BIT_F3 OMNI_U_CONST(0x008)                                                                          // | || [PIN] BF_008    ||
#define OMNI_REG_BIT_F4 OMNI_U_CONST(0x010)                                                                          // | || [PIN] BF_010    ||
#define OMNI_REG_BIT_F5 OMNI_U_CONST(0x020)                                                                          // | || [PIN] BF_020    ||
#define OMNI_REG_BIT_F6 OMNI_U_CONST(0x040)                                                                          // | || [PIN] BF_040    ||
#define OMNI_REG_BIT_F7 OMNI_U_CONST(0x080)                                                                          // | || [PIN] BF_080    ||
#define OMNI_REG_BIT_F8 OMNI_U_CONST(0x100)                                                                          // | || [PIN] BF_100    ||
#define OMNI_REG_BIT_F9 OMNI_U_CONST(0x200)                                                                          // | || [PIN] BF_200    ||
#define OMNI_REG_BIT_F10 OMNI_U_CONST(0x400)                                                                         // | || [PIN] BF_400    ||
#define OMNI_REG_BLK_OPEN OMNI_U_CONST(2)                                                                            // | || [PIN] BLK_2     ||
#define OMNI_REG_BLK_BODY OMNI_U_CONST(3)                                                                            // | || [PIN] BLK_3     ||
#define OMNI_REG_RMIN_HDR OMNI_U_CONST(2)                                                                            // | || [PIN] RM_2      ||
#define OMNI_REG_RMIN_PLANES OMNI_U_CONST(3)                                                                         // | || [PIN] RM_3      ||
#define OMNI_REG_RMIN_MAX OMNI_U_CONST(4)                                                                            // | || [PIN] RM_4      ||
#define OMNI_REG_COLS_HDR OMNI_U_CONST(2)                                                                            // | || [PIN] CL_2      ||
#define OMNI_REG_COLS_PLANE OMNI_U_CONST(5)                                                                          // | || [PIN] CL_5      ||
#define OMNI_REG_COLS_ROW OMNI_U_CONST(9)                                                                            // | || [PIN] CL_9      ||
#define OMNI_REG_COL_RANGE OMNI_U_CONST(2)                                                                           // | || [PIN] CI_2      ||
#define OMNI_REG_COL_NAME OMNI_U_CONST(2)                                                                            // | || [PIN] CN_2      ||
#define OMNI_REG_COL_ALIAS OMNI_U_CONST(3)                                                                           // | || [PIN] CN_3      ||
#define OMNI_REG_COL_OFF OMNI_U_CONST(4)                                                                             // | || [PIN] CN_4      ||
#define OMNI_REG_COL_X86 OMNI_U_CONST(5)                                                                             // | || [PIN] CN_5      ||
#define OMNI_REG_COL_ARM OMNI_U_CONST(6)                                                                             // | || [PIN] CN_6      ||
#define OMNI_REG_COL_RV OMNI_U_CONST(7)                                                                              // | || [PIN] CN_7      ||
#define OMNI_READERS_ERR_REGISTERS_VOID_REV OMNI_U_CONST(0x0505)                                                     // | || [ERR] 0x0505    ||
#define OMNI_READERS_ERR_REGISTERS_WX_HALT OMNI_U_CONST(0x0506)                                                      // | || [ERR] 0x0506    ||
#define OMNI_READERS_ERR_REGISTERS_BOUNDS OMNI_U_CONST(0x0507)                                                       // | || [ERR] 0x0507    ||
#define OMNI_READERS_ERR_REGISTERS_PARITY OMNI_U_CONST(0x0508)                                                       // | || [ERR] 0x0508    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Read-Provenance Trace, 8B Cfg & 20B Flight Card PODs (!__ASSEMBLER__) | Z=0 SURFACE ]------------------+ || [O.4] SURFACE   ||
// || | DOC: WHAT - Defines omnicode_reg_trace_t, zero-init helper, 8B cfg & 20B Flight Card PODs.                      | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Tracks exact TOML & .tablet line/room provenance for all 27 slots with zero heap & Rev 5 PODs.      | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Guarded by !__ASSEMBLER__; verified via OMNI_STATIC_ASSERT calipers in Block 4 A.1.                 | || [O.4] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4] C_GUARD   ||
/** @brief Zero-heap provenance trace recording source spans for layout, 4 planes & 27 registers. */                 // | || [O.4] DOC_TRC   ||
struct omnicode_reg_trace {                                                                                          // | || [O.4] ST_TRC    ||
  uint8_t format;                                                                                                    // | || [O.4] TRC_FMT   ||
  uint16_t lines_scanned;                                                                                            // | || [O.4] TRC_LINES ||
  omnicode_source_origin_t header_origin;                                                                            // | || [O.4] TRC_HDR   ||
  omnicode_source_origin_t plane_origins[OMNI_REG_PLANE_COUNT];                                                      // | || [O.4] TRC_PLNS  ||
  omnicode_source_origin_t entry_origins[OMNI_REG_SLOTS_TOTAL];                                                      // | || [O.4] TRC_ENTS  ||
};                                                                                                                   // | || [O.4] TRC_END   ||
typedef struct omnicode_reg_trace omnicode_reg_trace_t;                                                              // | || [O.4] TD_TRC    ||
/** @brief Portable 8B Floor 5 registers reader policy card POD (2B align, 0 pad). */                                // | || [O.4] DOC_CFG   ||
typedef struct omnicode_registers_reader_cfg {                                                                       // | || [O.4] ST_CFG    ||
  uint16_t interface_rev;   /**< Pinned Rev 5 ABI interface revision (bytes 0..1). */                                // | || [POD] CF_REV    ||
  uint16_t entry_mask;      /**< Expected [[registers]] mask 0x07FF (bytes 2..3). */                                 // | || [POD] CF_EMSK   ||
  uint8_t plane_count;      /**< Expected plane count = 4 (byte 4). */                                               // | || [POD] CF_PLN    ||
  uint8_t slot_count;       /**< Expected register slot count = 27 (byte 5). */                                      // | || [POD] CF_SLT    ||
  uint8_t enforce_wx_halt;  /**< Mandatory W^X lock == 1 (byte 6). */                                                // | || [POD] CF_WX     ||
  uint8_t reserved_pad;     /**< Zero-initialized ABI pad byte (byte 7). */                                          // | || [POD] CF_PAD    ||
} omnicode_registers_reader_cfg_t;                                                                                 // ==| || [POD] END_CFG   ||
/** @brief Portable 20B Floor 5 registers reader Flight Card POD (4B align, 0 pad). */                               // | || [O.4] DOC_FC    ||
typedef struct omnicode_registers_reader_flight_card {                                                               // | || [O.4] ST_FC     ||
  uint32_t interface_rev;   /**< Interface rev pinned at 5 (bytes 0..3). */                                          // | || [FC] REV        ||
  uint16_t regbank_bytes;   /**< Verified RegBank width = 208 B (bytes 4..5). */                                     // | || [FC] RBNK       ||
  uint16_t last_err;        /**< Exact Rank-0 error 0x0505..0x0508 or 0 (bytes 6..7). */                             // | || [FC] ERR        ||
  uint8_t slot_count;       /**< Verified register count = 27 (byte 8). */                                           // | || [FC] SCNT       ||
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
  uint8_t baton_mask;       /**< Floor 5 registers bit 0x02 (byte 19). */                                            // | || [FC] BTN        ||
} omnicode_registers_reader_flight_card_t;                                                                         // ==| || [FC] END_FC     ||
/** @brief Zero-initializes a register provenance trace stamped with source format fmt. */                           // | || [O.4] DOC_TZERO ||
static inline void omni_reg_trace_zero(omnicode_reg_trace_t *t, uint8_t fmt) OMNI_NOEXCEPT {                         // | || [O.4] FN_TZERO  ||
  size_t i = 0U;                                                                                                     // | || [O.4] TZ_I      ||
  if (t == OMNI_NULL) { return; }                                                                                    // | || [O.4] TZ_NULL   ||
  t->format = fmt;                                                                                                   // | || [O.4] TZ_FMT    ||
  t->lines_scanned = 0U;                                                                                             // | || [O.4] TZ_LINES  ||
  t->header_origin = omni_origin_empty(fmt);                                                                         // | || [O.4] TZ_HDR    ||
  for (i = 0U; i < OMNI_REG_PLANE_COUNT; ++i) { t->plane_origins[i] = omni_origin_empty(fmt); }                      // | || [O.4] TZ_PLP    ||
  for (i = 0U; i < OMNI_REG_SLOTS_TOTAL; ++i) { t->entry_origins[i] = omni_origin_empty(fmt); }                      // | || [O.4] TZ_ELP    ||
}                                                                                                                    // | || [O.4] END_TZERO ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4] END_NOASM ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Treats both the .toml list and .tablet stone diagram as two witnesses for the same     : || [O.5] HUMAN     ||
// ||   :   27 registers -- if either file skips a field or drifts by 1 byte, the parser halts cleanly.                 : || [O.5] HUMAN2    ||
// ||   : For Systems Programmers & Architects: Fixed bitmasks (0x0F / 0x7FF), TabletVaultCursor stepping, and lower    : || [O.5] ENGINE    ||
// ||   :   layer delegation verify TOML == Tablet == table.h canonical ABI with zero dynamic heap memory.              : || [O.5] ENGINE2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] PROMISE1  ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | floor=5 | no_leak=true                       : || [O.6] PROMISE2  ||
// ||   : Dependencies, field masks, and trace/cfg/FC PODs anchored cleanly; yielding custody to Block 3 dual parsers.  : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Decoders & Dual Registers Readers                          || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Map | [B.1] Decoders/Flush | [B.2] TOML Reader | [B.3] Tablet Reader | [B.4] WHY                || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=c_header | B.0 -> B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 HEAD ]-------------+ || [B.0] Z=0 BOX   ||
// || | - [class]  c_header            : Pure freestanding zero-heap Floor 5 dual registers parser.                     | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Decoders/Fl : Plane/tribble adapters, validation & TOML flush helpers cleanly.               | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> TOML Reader : Single-pass registers.toml reader emitting RegisterTable & trace.              | || [B.0] COG_2     ||
// || | - [B.3] {Circle}   Tablet Rdr  : TabletVaultCursor 5-Block/W^X geometric reader cleanly.                        | || [B.0] COG_3     ||
// || | - [B.4] {Circle}   WHY/Handoff : Table equality delegation to table.h & @body_contract (subsystems=3).          | || [B.0] COG_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] Plane/Tribble Adapters, Validation & Flush Helpers | Z=0 COGS ]-------------------------------+ || [B.1] Z=0 BOX   ||
// || | DOC: WHAT - Delegates plane_id to registers/types.h, 2-token split to scan/parse.h & validation to table.h.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Enforces exact 3-trit balanced tribbles, 0x0F/0x7FF field masks & zero duplicate slots.             | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Uses O.3 hoisted constants with zero bare literals > 1 and zero heap allocations.                   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Plane/Tribble Decoders, Table Validation & TOML Plane/Entry Flush Helpers ]------------------------ | || [B.1.1] COGS    ||
/** @brief Parses schema plane identifier string into enum byte via registers/types.h cleanly. */                    // | || [B.1] DOC_PID   ||
OMNI_NODISCARD static inline bool omni_parse_plane_id(omni_slice_t s, uint8_t *out) OMNI_NOEXCEPT {                  // | || [B.1] FN_PID    ||
  if (s.ptr == OMNI_NULL || out == OMNI_NULL) { return false; }                                                      // | || [B.1] PID_NULL  ||
  return omni_parse_plane_id_bytes(s.ptr, s.len, out);                                                               // | || [B.1] PID_DELEG ||
}                                                                                                                    // | || [B.1] END_PID   ||
/** @brief Parses 3-trit balanced tribble composed solely of '-', '0', '+' into out[4]. */                           // | || [B.1] DOC_TRI   ||
OMNI_NODISCARD static inline bool omni_parse_tribble_slice(                                                          // | || [B.1] FN_TRI    ||
    omni_slice_t s, char out[OMNI_REG_TRIBBLE_CAP]) OMNI_NOEXCEPT {                                                  // | || [B.1] TRI_P1    ||
  size_t i = 0U;                                                                                                     // | || [B.1] TRI_I     ||
  if (out == OMNI_NULL) { return false; }                                                                            // | || [B.1] TRI_NULL  ||
  s = omni_slice_trim(s);                                                                                            // | || [B.1] TRI_TRIM  ||
  if (s.len != (size_t)OMNI_REG_TRIBBLE_LEN) { return false; }                                                       // | || [B.1] TRI_LEN   ||
  for (i = 0U; i < (size_t)OMNI_REG_TRIBBLE_LEN; ++i) {                                                              // | || [B.1] TRI_LOOP  ||
    if (s.ptr[i] != '-' && s.ptr[i] != '0' && s.ptr[i] != '+') { return false; }                                     // | || [B.1] TRI_CHK   ||
    out[i] = s.ptr[i];                                                                                               // | || [B.1] TRI_COPY  ||
  }                                                                                                                  // | || [B.1] TRI_ENDLP ||
  out[OMNI_REG_TRIBBLE_LEN] = '\0';                                                                                  // | || [B.1] TRI_NUL   ||
  return true;                                                                                                       // | || [B.1] TRI_OK    ||
}                                                                                                                    // | || [B.1] END_TRI   ||
/** @brief Splits gutter tag into exactly 2 tokens via scan/parse.h `omni_split_two_tokens`. */                      // | || [B.1] DOC_SCG   ||
OMNI_NODISCARD static inline bool omni_split_code_group(                                                             // | || [B.1] FN_SCG    ||
    omni_slice_t tag, omni_slice_t *code, omni_slice_t *grp) OMNI_NOEXCEPT {                                         // | || [B.1] SCG_P1    ||
  return omni_split_two_tokens(tag, code, grp);                                                                      // | || [B.1] SCG_DELEG ||
}                                                                                                                    // | || [B.1] END_SCG   ||
/** @brief Delegates full register table invariant validation cleanly to registers.h. */                             // | || [B.1] DOC_VALC  ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_validate_reg_table_c(                                    // | || [B.1] FN_VALC   ||
    const omnicode_reg_table_t *t) OMNI_NOEXCEPT {                                                                   // | || [B.1] VLC_P1    ||
  return omni_reg_table_is_valid(t) ? OMNI_SCAN_OK : OMNI_SCAN_ERR_PARITY;                                           // | || [B.1] VLC_RET   ||
}                                                                                                                    // | || [B.1] END_VALC  ||
/** @brief Flushes one completed [[planes]] accumulator into table and trace cleanly. */                             // | || [B.1] DOC_FLP   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_reg_flush_plane(                                         // | || [B.1] FN_FLP    ||
    const omnicode_plane_spec_t *pcur, uint8_t pmask, omnicode_source_origin_t porig,                                // | || [B.1] FLP_P1    ||
    bool planes_seen[OMNI_REG_PLANE_COUNT], omnicode_reg_table_t *out,                                               // | || [B.1] FLP_P2    ||
    omnicode_reg_trace_t *trace) OMNI_NOEXCEPT {                                                                     // | || [B.1] FLP_P3    ||
  if (pcur == OMNI_NULL || planes_seen == OMNI_NULL || out == OMNI_NULL || trace == OMNI_NULL) {                     // | || [B.1] FLP_NUL1  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.1] FLP_RETN  ||
  }                                                                                                                  // | || [B.1] FLP_ENDN  ||
  if (pmask != (uint8_t)OMNI_REG_PLANE_FIELD_MASK || pcur->plane >= OMNI_REG_PLANE_COUNT ||                          // | || [B.1] FLP_CHK1  ||
      planes_seen[pcur->plane]) {                                                                                    // | || [B.1] FLP_CHK2  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.1] FLP_RETE  ||
  }                                                                                                                  // | || [B.1] FLP_ENDE  ||
  planes_seen[pcur->plane] = true;                                                                                   // | || [B.1] FLP_SEEN  ||
  out->planes[pcur->plane] = *pcur;                                                                                  // | || [B.1] FLP_SET   ||
  trace->plane_origins[pcur->plane] = porig;                                                                         // | || [B.1] FLP_ORIG  ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.1] FLP_OK    ||
}                                                                                                                    // | || [B.1] END_FLP   ||
/** @brief Flushes one completed [[registers]] accumulator into table and trace cleanly. */                          // | || [B.1] DOC_FLE   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_reg_flush_entry(                                         // | || [B.1] FN_FLE    ||
    const omnicode_reg_spec_t *rcur, uint16_t rmask, omnicode_source_origin_t rorig,                                 // | || [B.1] FLE_P1    ||
    bool regs_seen[OMNI_REG_SLOTS_TOTAL], omnicode_reg_table_t *out,                                                 // | || [B.1] FLE_P2    ||
    omnicode_reg_trace_t *trace) OMNI_NOEXCEPT {                                                                     // | || [B.1] FLE_P3    ||
  int slot = -1;                                                                                                     // | || [B.1] FLE_SLOT  ||
  if (rcur == OMNI_NULL || regs_seen == OMNI_NULL || out == OMNI_NULL || trace == OMNI_NULL) {                       // | || [B.1] FLE_NUL1  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.1] FLE_RETN  ||
  }                                                                                                                  // | || [B.1] FLE_ENDN  ||
  slot = omni_reg_canonical_slot(rcur->index);                                                                       // | || [B.1] FLE_CSLOT ||
  if (rmask != (uint16_t)OMNI_REG_ENTRY_FIELD_MASK || slot < 0 || regs_seen[(size_t)slot]) {                         // | || [B.1] FLE_CHK   ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.1] FLE_RETE  ||
  }                                                                                                                  // | || [B.1] FLE_ENDE  ||
  regs_seen[(size_t)slot] = true;                                                                                    // | || [B.1] FLE_SEEN  ||
  out->entries[(size_t)slot] = *rcur;                                                                                // | || [B.1] FLE_SET   ||
  trace->entry_origins[(size_t)slot] = rorig;                                                                        // | || [B.1] FLE_ORIG  ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.1] FLE_OK    ||
}                                                                                                                    // | || [B.1] END_FLE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Traditional .toml Registers Reader | Z=0 COGS ]---------------------------------------------+ || [B.2] Z=0 BOX   ||
// || | DOC: WHAT - Single-pass stack-only parser for registers.toml extracting layout, 4 planes, 27 slots & spans.     | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Rejects any missing field across 0x0F/0x7FF bitmasks or duplicate slot index cleanly.               | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Uses O.3 field caps/bits and delegates final validation to omni_validate_reg_table_c().             | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Single-Pass registers.toml Stream Reader With Optional Trace ]------------------------------------- | || [B.2.1] TOML    ||
/** @brief Parses registers.toml into omnicode_reg_table_t and optional provenance trace. */                         // | || [B.2] DOC_TOMLT ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_registers_toml_with_trace(                         // | || [B.2] FN_TOMLT  ||
    const char *buf, size_t len, omnicode_reg_table_t *out,                                                          // | || [B.2] TM_P1     ||
    omnicode_reg_trace_t *trace_out) OMNI_NOEXCEPT {                                                                 // | || [B.2] TM_P2     ||
  size_t cursor = 0U;                                                                                                // | || [B.2] TM_CUR    ||
  size_t line_no = 0U;                                                                                               // | || [B.2] TM_LNO    ||
  omni_slice_t line;                                                                                                 // | || [B.2] TM_LINE   ||
  int sec = OMNI_REG_TOML_SEC_OTHER;                                                                                 // | || [B.2] TM_SEC    ||
  bool plane_open = false;                                                                                           // | || [B.2] TM_POPEN  ||
  bool reg_open = false;                                                                                             // | || [B.2] TM_ROPEN  ||
  bool planes_seen[OMNI_REG_PLANE_COUNT] = {false, false, false, false};                                             // | || [B.2] TM_PSEEN  ||
  bool regs_seen[OMNI_REG_SLOTS_TOTAL] = {false};                                                                    // | || [B.2] TM_RSEEN  ||
  omnicode_plane_spec_t pcur = {0U, 0, 0, 0};                                                                        // | || [B.2] TM_PCUR   ||
  uint8_t pmask = 0U;                                                                                                // | || [B.2] TM_PMASK  ||
  omnicode_reg_spec_t rcur;                                                                                          // | || [B.2] TM_RCUR   ||
  uint16_t rmask = 0U;                                                                                               // | || [B.2] TM_RMASK  ||
  omnicode_reg_trace_t trace;                                                                                        // | || [B.2] TM_TRC    ||
  omnicode_source_origin_t porig = omni_origin_empty((uint8_t)OMNI_FMT_TOML);                                        // | || [B.2] TM_PORIG  ||
  omnicode_source_origin_t rorig = omni_origin_empty((uint8_t)OMNI_FMT_TOML);                                        // | || [B.2] TM_RORIG  ||
  enum omnicode_scan_status vst;                                                                                     // | || [B.2] TM_VST    ||
  size_t i = 0U;                                                                                                     // | || [B.2] TM_I      ||
  const size_t ln_cap = (size_t)OMNI_REG_LINE_CLAMP_U16;                                                             // | || [B.2] TM_LCAP   ||
  const size_t code_cap = (size_t)OMNI_REG_CODE_CAP;                                                                 // | || [B.2] TM_CCAP   ||
  const size_t fld_cap = (size_t)OMNI_REG_FIELD_CAP;                                                                 // | || [B.2] TM_FCAP   ||
  if (!omni_validate_ascii_span(buf, len) || out == OMNI_NULL) { return OMNI_SCAN_ERR_PARITY; }                      // | || [B.2] TM_NULL   ||
  omni_reg_table_zero(out);                                                                                          // | || [B.2] TM_ZOUT   ||
  omni_reg_trace_zero(&trace, (uint8_t)OMNI_FMT_TOML);                                                               // | || [B.2] TM_ZTRC   ||
  trace.header_origin.zone = (uint8_t)OMNI_ZONE_TOML_SECTION;                                                        // | || [B.2] TM_ZONE   ||
  omni_set_reg_entry(&rcur, 0, "000", "", "", "", 0U, "", -1, "", "", "");                                           // | || [B.2] TM_ZRCUR  ||
  while (omni_next_line(buf, len, &cursor, &line)) {                                                                 // | || [B.2] TM_LOOP   ||
    omni_slice_t k;                                                                                                  // | || [B.2] TM_K      ||
    omni_slice_t v;                                                                                                  // | || [B.2] TM_V      ||
    omni_slice_t uq;                                                                                                 // | || [B.2] TM_UQ     ||
    line_no += 1U;                                                                                                   // | || [B.2] TM_INC    ||
    trace.lines_scanned = (line_no > ln_cap) ? (uint16_t)ln_cap : (uint16_t)line_no;                                 // | || [B.2] TM_SCNT   ||
    line = omni_strip_toml_comment(line);                                                                            // | || [B.2] TM_STRIP  ||
    if (line.len == 0U) { continue; }                                                                                // | || [B.2] TM_EMPTY  ||
    if (line.ptr[0] == '[' && line.ptr[line.len - 1U] == ']') {                                                      // | || [B.2] TM_SECHDR ||
      if (plane_open) {                                                                                              // | || [B.2] TM_FLPIF  ||
        if (omni_reg_flush_plane(&pcur, pmask, porig, planes_seen, out, &trace) != OMNI_SCAN_OK) {                   // | || [B.2] TM_FLPA   ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.2] TM_FLPR   ||
        }                                                                                                            // | || [B.2] TM_FLPE   ||
        plane_open = false;                                                                                          // | || [B.2] TM_FLPO   ||
      }                                                                                                              // | || [B.2] TM_FLPEN  ||
      if (reg_open) {                                                                                                // | || [B.2] TM_FLRIF  ||
        if (omni_reg_flush_entry(&rcur, rmask, rorig, regs_seen, out, &trace) != OMNI_SCAN_OK) {                     // | || [B.2] TM_FLRA   ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.2] TM_FLRR   ||
        }                                                                                                            // | || [B.2] TM_FLRE   ||
        reg_open = false;                                                                                            // | || [B.2] TM_FLRO   ||
      }                                                                                                              // | || [B.2] TM_FLREN  ||
      if (omni_slice_eq(line, "[layout]")) {                                                                         // | || [B.2] TM_SLAY   ||
        sec = OMNI_REG_TOML_SEC_LAYOUT;                                                                              // | || [B.2] TM_SETL   ||
        trace.header_origin = omni_origin_toml(line_no, line_no);                                                    // | || [B.2] TM_HDROR  ||
      } else if (omni_slice_eq(line, "[[planes]]")) {                                                                // | || [B.2] TM_SPLN   ||
        sec = OMNI_REG_TOML_SEC_PLANES;                                                                              // | || [B.2] TM_SETP   ||
        plane_open = true;                                                                                           // | || [B.2] TM_PO1    ||
        pmask = 0U;                                                                                                  // | || [B.2] TM_PM0    ||
        porig = omni_origin_toml(line_no, line_no);                                                                  // | || [B.2] TM_POR    ||
      } else if (omni_slice_eq(line, "[[registers]]")) {                                                             // | || [B.2] TM_SREG   ||
        sec = OMNI_REG_TOML_SEC_REGISTERS;                                                                           // | || [B.2] TM_SETR   ||
        reg_open = true;                                                                                             // | || [B.2] TM_RO1    ||
        rmask = 0U;                                                                                                  // | || [B.2] TM_RM0    ||
        rorig = omni_origin_toml(line_no, line_no);                                                                  // | || [B.2] TM_ROR    ||
        omni_set_reg_entry(&rcur, 0, "000", "", "", "", 0U, "", -1, "", "", "");                                     // | || [B.2] TM_RZERO  ||
      } else {                                                                                                       // | || [B.2] TM_SOTH   ||
        sec = OMNI_REG_TOML_SEC_OTHER;                                                                               // | || [B.2] TM_SETO   ||
      }                                                                                                              // | || [B.2] TM_ENDSC  ||
      continue;                                                                                                      // | || [B.2] TM_CONT2  ||
    }                                                                                                                // | || [B.2] TM_ENDHDR ||
    if (!omni_split_once_char(line, '=', &k, &v)) { continue; }                                                      // | || [B.2] TM_KV     ||
    k = omni_slice_trim(k);                                                                                          // | || [B.2] TM_KTRM   ||
    v = omni_slice_trim(v);                                                                                          // | || [B.2] TM_VTRM   ||
    if (sec == OMNI_REG_TOML_SEC_LAYOUT) {                                                                           // | || [B.2] TM_INL    ||
      omni_origin_record_line(&trace.header_origin, line_no);                                                        // | || [B.2] TM_LREC   ||
      if (omni_slice_eq(k, "register_address_min") && !omni_parse_i8_slice(v, &out->address_min)) {                  // | || [B.2] TM_L1     ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_L1R    ||
      } else if (omni_slice_eq(k, "register_address_max") &&                                                         // | || [B.2] TM_L2A    ||
                 !omni_parse_i8_slice(v, &out->address_max)) {                                                       // | || [B.2] TM_L2B    ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_L2R    ||
      } else if (omni_slice_eq(k, "register_slots_total") &&                                                         // | || [B.2] TM_L3A    ||
                 !omni_parse_u8_slice(v, &out->slots_total)) {                                                       // | || [B.2] TM_L3B    ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_L3R    ||
      } else if (omni_slice_eq(k, "stored_slots") && !omni_parse_u8_slice(v, &out->stored_slots)) {                  // | || [B.2] TM_L4     ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_L4R    ||
      } else if (omni_slice_eq(k, "word_bytes") && !omni_parse_u8_slice(v, &out->word_bytes)) {                      // | || [B.2] TM_L5     ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_L5R    ||
      } else if (omni_slice_eq(k, "regbank_size_bytes") &&                                                           // | || [B.2] TM_L6A    ||
                 !omni_parse_u16_slice(v, &out->regbank_size_bytes)) {                                               // | || [B.2] TM_L6B    ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_L6R    ||
      }                                                                                                              // | || [B.2] TM_LEND   ||
    } else if (sec == OMNI_REG_TOML_SEC_PLANES) {                                                                    // | || [B.2] TM_INP    ||
      omni_origin_record_line(&porig, line_no);                                                                      // | || [B.2] TM_PREC   ||
      if (omni_slice_eq(k, "id")) {                                                                                  // | || [B.2] TM_PID    ||
        if (!omni_unquote_toml(v, &uq) || !omni_parse_plane_id(uq, &pcur.plane)) {                                   // | || [B.2] TM_PIDC   ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.2] TM_PIDR   ||
        }                                                                                                            // | || [B.2] TM_PIDE   ||
        pmask |= (uint8_t)OMNI_REG_BIT_F0;                                                                           // | || [B.2] TM_PM1    ||
      } else if (omni_slice_eq(k, "polarity")) {                                                                     // | || [B.2] TM_PPOL   ||
        if (!omni_parse_i8_slice(v, &pcur.polarity)) { return OMNI_SCAN_ERR_PARITY; }                                // | || [B.2] TM_PPOLC  ||
        pmask |= (uint8_t)OMNI_REG_BIT_F1;                                                                           // | || [B.2] TM_PM2    ||
      } else if (omni_slice_eq(k, "index_min")) {                                                                    // | || [B.2] TM_PMIN   ||
        if (!omni_parse_i8_slice(v, &pcur.index_min)) { return OMNI_SCAN_ERR_PARITY; }                               // | || [B.2] TM_PMINC  ||
        pmask |= (uint8_t)OMNI_REG_BIT_F2;                                                                           // | || [B.2] TM_PM4    ||
      } else if (omni_slice_eq(k, "index_max")) {                                                                    // | || [B.2] TM_PMAX   ||
        if (!omni_parse_i8_slice(v, &pcur.index_max)) { return OMNI_SCAN_ERR_PARITY; }                               // | || [B.2] TM_PMAXC  ||
        pmask |= (uint8_t)OMNI_REG_BIT_F3;                                                                           // | || [B.2] TM_PM8    ||
      }                                                                                                              // | || [B.2] TM_PEND   ||
    } else if (sec == OMNI_REG_TOML_SEC_REGISTERS) {                                                                 // | || [B.2] TM_INR    ||
      omni_origin_record_line(&rorig, line_no);                                                                      // | || [B.2] TM_RREC   ||
      if (omni_slice_eq(k, "index")) {                                                                               // | || [B.2] TM_RIDX   ||
        if (!omni_parse_i8_slice(v, &rcur.index)) { return OMNI_SCAN_ERR_PARITY; }                                   // | || [B.2] TM_RIDXC  ||
        rmask |= (uint16_t)OMNI_REG_BIT_F0;                                                                          // | || [B.2] TM_RM1    ||
      } else if (omni_slice_eq(k, "tribble")) {                                                                      // | || [B.2] TM_RTRI   ||
        if (!omni_unquote_toml(v, &uq) || !omni_parse_tribble_slice(uq, rcur.tribble)) {                             // | || [B.2] TM_RTRIC  ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.2] TM_RTRIR  ||
        }                                                                                                            // | || [B.2] TM_RTRIE  ||
        rmask |= (uint16_t)OMNI_REG_BIT_F1;                                                                          // | || [B.2] TM_RM2    ||
      } else if (omni_slice_eq(k, "code")) {                                                                         // | || [B.2] TM_RCOD   ||
        if (!omni_unquote_toml(v, &uq)) { return OMNI_SCAN_ERR_BOUNDS; }                                             // | || [B.2] TM_RCODU  ||
        rcur.code_len = omni_copy_slice_fixed(rcur.code, code_cap, uq);                                              // | || [B.2] TM_RCODC  ||
        if (rcur.code_len == 0U) { return OMNI_SCAN_ERR_BOUNDS; }                                                    // | || [B.2] TM_RCODZ  ||
        rmask |= (uint16_t)OMNI_REG_BIT_F2;                                                                          // | || [B.2] TM_RM4    ||
      } else if (omni_slice_eq(k, "name")) {                                                                         // | || [B.2] TM_RNAM   ||
        if (!omni_unquote_toml(v, &uq)) { return OMNI_SCAN_ERR_BOUNDS; }                                             // | || [B.2] TM_RNAMU  ||
        rcur.name_len = omni_copy_slice_fixed(rcur.name, fld_cap, uq);                                               // | || [B.2] TM_RNAMC  ||
        if (rcur.name_len == 0U) { return OMNI_SCAN_ERR_BOUNDS; }                                                    // | || [B.2] TM_RNAMZ  ||
        rmask |= (uint16_t)OMNI_REG_BIT_F3;                                                                          // | || [B.2] TM_RM8    ||
      } else if (omni_slice_eq(k, "alias")) {                                                                        // | || [B.2] TM_RALS   ||
        if (!omni_unquote_toml(v, &uq)) { return OMNI_SCAN_ERR_BOUNDS; }                                             // | || [B.2] TM_RALSU  ||
        rcur.alias_len = omni_copy_slice_fixed(rcur.alias, fld_cap, uq);                                             // | || [B.2] TM_RALSC  ||
        if (rcur.alias_len == 0U) { return OMNI_SCAN_ERR_BOUNDS; }                                                   // | || [B.2] TM_RALSZ  ||
        rmask |= (uint16_t)OMNI_REG_BIT_F10;                                                                         // | || [B.2] TM_RM400  ||
      } else if (omni_slice_eq(k, "plane")) {                                                                        // | || [B.2] TM_RPLN   ||
        if (!omni_unquote_toml(v, &uq) || !omni_parse_plane_id(uq, &rcur.plane)) {                                   // | || [B.2] TM_RPLNC  ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.2] TM_RPLNR  ||
        }                                                                                                            // | || [B.2] TM_RPLNE  ||
        rmask |= (uint16_t)OMNI_REG_BIT_F4;                                                                          // | || [B.2] TM_RM10   ||
      } else if (omni_slice_eq(k, "group")) {                                                                        // | || [B.2] TM_RGRP   ||
        if (!omni_unquote_toml(v, &uq)) { return OMNI_SCAN_ERR_BOUNDS; }                                             // | || [B.2] TM_RGRPU  ||
        rcur.group_len = omni_copy_slice_fixed(rcur.group, fld_cap, uq);                                             // | || [B.2] TM_RGRPC  ||
        if (rcur.group_len == 0U) { return OMNI_SCAN_ERR_BOUNDS; }                                                   // | || [B.2] TM_RGRPZ  ||
        rmask |= (uint16_t)OMNI_REG_BIT_F5;                                                                          // | || [B.2] TM_RM20   ||
      } else if (omni_slice_eq(k, "storage_offset_bytes")) {                                                         // | || [B.2] TM_ROFF   ||
        if (!omni_parse_i16_slice(v, &rcur.storage_offset_bytes)) { return OMNI_SCAN_ERR_PARITY; }                   // | || [B.2] TM_ROFFC  ||
        rmask |= (uint16_t)OMNI_REG_BIT_F6;                                                                          // | || [B.2] TM_RM40   ||
      } else if (omni_slice_eq(k, "x86_64")) {                                                                       // | || [B.2] TM_RX86   ||
        if (!omni_unquote_toml(v, &uq)) { return OMNI_SCAN_ERR_BOUNDS; }                                             // | || [B.2] TM_RX86U  ||
        rcur.x86_64_len = omni_copy_slice_fixed(rcur.x86_64, fld_cap, uq);                                           // | || [B.2] TM_RX86C  ||
        if (rcur.x86_64_len == 0U) { return OMNI_SCAN_ERR_BOUNDS; }                                                  // | || [B.2] TM_RX86Z  ||
        rmask |= (uint16_t)OMNI_REG_BIT_F7;                                                                          // | || [B.2] TM_RM80   ||
      } else if (omni_slice_eq(k, "arm64")) {                                                                        // | || [B.2] TM_RARM   ||
        if (!omni_unquote_toml(v, &uq)) { return OMNI_SCAN_ERR_BOUNDS; }                                             // | || [B.2] TM_RARMU  ||
        rcur.arm64_len = omni_copy_slice_fixed(rcur.arm64, fld_cap, uq);                                             // | || [B.2] TM_RARMC  ||
        if (rcur.arm64_len == 0U) { return OMNI_SCAN_ERR_BOUNDS; }                                                   // | || [B.2] TM_RARMZ  ||
        rmask |= (uint16_t)OMNI_REG_BIT_F8;                                                                          // | || [B.2] TM_RM100  ||
      } else if (omni_slice_eq(k, "riscv64")) {                                                                      // | || [B.2] TM_RRV    ||
        if (!omni_unquote_toml(v, &uq)) { return OMNI_SCAN_ERR_BOUNDS; }                                             // | || [B.2] TM_RRVU   ||
        rcur.riscv64_len = omni_copy_slice_fixed(rcur.riscv64, fld_cap, uq);                                         // | || [B.2] TM_RRVC   ||
        if (rcur.riscv64_len == 0U) { return OMNI_SCAN_ERR_BOUNDS; }                                                 // | || [B.2] TM_RRVZ   ||
        rmask |= (uint16_t)OMNI_REG_BIT_F9;                                                                          // | || [B.2] TM_RM200  ||
      }                                                                                                              // | || [B.2] TM_REND   ||
    }                                                                                                                // | || [B.2] TM_ENDSEC ||
  }                                                                                                                  // | || [B.2] TM_ENDLP  ||
  if (plane_open &&                                                                                                  // | || [B.2] TM_EOFP   ||
      omni_reg_flush_plane(&pcur, pmask, porig, planes_seen, out, &trace) != OMNI_SCAN_OK) {                         // | || [B.2] TM_EOFP1  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.2] TM_EOFPR  ||
  }                                                                                                                  // | || [B.2] TM_EOFPE  ||
  if (reg_open &&                                                                                                    // | || [B.2] TM_EOFR   ||
      omni_reg_flush_entry(&rcur, rmask, rorig, regs_seen, out, &trace) != OMNI_SCAN_OK) {                           // | || [B.2] TM_EOFR1  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.2] TM_EOFRR  ||
  }                                                                                                                  // | || [B.2] TM_EOFRE  ||
  for (i = 0U; i < OMNI_REG_PLANE_COUNT; ++i) {                                                                      // | || [B.2] TM_CHKPLP ||
    if (!planes_seen[i]) { return OMNI_SCAN_ERR_PARITY; }                                                            // | || [B.2] TM_CHKP   ||
  }                                                                                                                  // | || [B.2] TM_ENDPLP ||
  for (i = 0U; i < OMNI_REG_SLOTS_TOTAL; ++i) {                                                                      // | || [B.2] TM_CHKRLP ||
    if (!regs_seen[i]) { return OMNI_SCAN_ERR_PARITY; }                                                              // | || [B.2] TM_CHKR   ||
  }                                                                                                                  // | || [B.2] TM_ENDRLP ||
  vst = omni_validate_reg_table_c(out);                                                                              // | || [B.2] TM_VAL    ||
  if (vst == OMNI_SCAN_OK && trace_out != OMNI_NULL) { *trace_out = trace; }                                         // | || [B.2] TM_OUT    ||
  return vst;                                                                                                        // | || [B.2] TM_RET    ||
}                                                                                                                    // | || [B.2] END_TOMLT ||
/** @brief Parses registers.toml into omnicode_reg_table_t without trace output. */                                  // | || [B.2] DOC_TOML  ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_registers_toml(                                    // | || [B.2] FN_TOML   ||
    const char *buf, size_t len, omnicode_reg_table_t *out) OMNI_NOEXCEPT {                                          // | || [B.2] T_P1      ||
  return omni_parse_registers_toml_with_trace(buf, len, out, OMNI_NULL);                                             // | || [B.2] T_CALL    ||
}                                                                                                                    // | || [B.2] END_TOML  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Geometric .tablet Registers Vault Reader | Z=0 COGS ]-----------------------------------------+ || [B.3] Z=0 BOX   ||
// || | DOC: WHAT - Walks registers.tablet via TabletVaultCursor decoding ROOM 2.2/2.3 & 3.1..3.4 + 2-token gutter.     | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees 5-Block W^X vault structure and byte-identical 27-slot RegisterTable parity.             | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Uses O.3 room/col indices and delegates table verification to omni_validate_reg_table_c().          | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: ROOM 2.2 Layout Parser & Option A registers.tablet Vault Reader ]---------------------------------- | || [B.3.1] TABLET  ||
/** @brief Parses one ROOM 2.2 layout cell pair and optional gutter RegBank byte size. */                            // | || [B.3] DOC_R22   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_reg_r22(                                           // | || [B.3] FN_R22    ||
    omni_slice_t pair, omni_slice_t gutter, omnicode_reg_table_t *out) OMNI_NOEXCEPT {                               // | || [B.3] R22_P1    ||
  omni_slice_t k;                                                                                                    // | || [B.3] R22_K     ||
  omni_slice_t v;                                                                                                    // | || [B.3] R22_V     ||
  int sz_pos = -1;                                                                                                   // | || [B.3] R22_SZ    ||
  const size_t sz_len = (size_t)OMNI_REG_SIZE_TAG_LEN;                                                               // | || [B.3] R22_SZL   ||
  if (out == OMNI_NULL) { return OMNI_SCAN_ERR_PARITY; }                                                             // | || [B.3] R22_NULL  ||
  sz_pos = omni_slice_find_str(gutter, "size:");                                                                     // | || [B.3] R22_FSZ   ||
  if (sz_pos >= 0) {                                                                                                 // | || [B.3] R22_GSZ   ||
    omni_slice_t gs;                                                                                                 // | || [B.3] R22_GS    ||
    gs.ptr = gutter.ptr + (size_t)sz_pos + sz_len;                                                                   // | || [B.3] R22_GSP   ||
    gs.len = gutter.len - (size_t)sz_pos - sz_len;                                                                   // | || [B.3] R22_GSL   ||
    if (!omni_parse_u16_slice(omni_leading_token(gs), &out->regbank_size_bytes)) {                                   // | || [B.3] R22_GSCHK ||
      return OMNI_SCAN_ERR_PARITY;                                                                                   // | || [B.3] R22_GSRET ||
    }                                                                                                                // | || [B.3] R22_GSEND ||
  }                                                                                                                  // | || [B.3] R22_ENDG  ||
  if (!omni_split_once_char(pair, ':', &k, &v)) { return OMNI_SCAN_OK; }                                             // | || [B.3] R22_SPLIT ||
  k = omni_slice_trim(k);                                                                                            // | || [B.3] R22_KTRM  ||
  v = omni_slice_trim(v);                                                                                            // | || [B.3] R22_VTRM  ||
  if (omni_slice_eq(k, "register_address")) {                                                                        // | || [B.3] R22_ADDR  ||
    if (!omni_parse_i8_range(v, &out->address_min, &out->address_max)) {                                             // | || [B.3] R22_RNG1  ||
      return OMNI_SCAN_ERR_PARITY;                                                                                   // | || [B.3] R22_RNG2  ||
    }                                                                                                                // | || [B.3] R22_RNG3  ||
  } else if (omni_slice_eq(k, "total_slots")) {                                                                      // | || [B.3] R22_TOT   ||
    if (!omni_parse_u8_slice(omni_leading_token(v), &out->slots_total)) {                                            // | || [B.3] R22_TOT1  ||
      return OMNI_SCAN_ERR_PARITY;                                                                                   // | || [B.3] R22_TOT2  ||
    }                                                                                                                // | || [B.3] R22_TOT3  ||
  } else if (omni_slice_eq(k, "stored_slots")) {                                                                     // | || [B.3] R22_STOR  ||
    if (!omni_parse_u8_slice(omni_leading_token(v), &out->stored_slots)) {                                           // | || [B.3] R22_STR1  ||
      return OMNI_SCAN_ERR_PARITY;                                                                                   // | || [B.3] R22_STR2  ||
    }                                                                                                                // | || [B.3] R22_STR3  ||
  } else if (omni_slice_eq(k, "word_width")) {                                                                       // | || [B.3] R22_WW    ||
    int lp = omni_slice_find_char(v, '(');                                                                           // | || [B.3] R22_LP    ||
    if (lp >= 0) {                                                                                                   // | || [B.3] R22_LPIF  ||
      omni_slice_t tail;                                                                                             // | || [B.3] R22_TAIL  ||
      int bp = -1;                                                                                                   // | || [B.3] R22_BP    ||
      tail.ptr = v.ptr + (size_t)lp + 1U;                                                                            // | || [B.3] R22_TP    ||
      tail.len = v.len - (size_t)lp - 1U;                                                                            // | || [B.3] R22_TL    ||
      bp = omni_slice_find_char(tail, 'B');                                                                          // | || [B.3] R22_FBP   ||
      if (bp > 0) {                                                                                                  // | || [B.3] R22_BPIF  ||
        tail.len = (size_t)bp;                                                                                       // | || [B.3] R22_SETL  ||
        if (!omni_parse_u8_slice(tail, &out->word_bytes)) { return OMNI_SCAN_ERR_PARITY; }                           // | || [B.3] R22_WBCK  ||
      }                                                                                                              // | || [B.3] R22_BEND  ||
    }                                                                                                                // | || [B.3] R22_LPEND ||
  }                                                                                                                  // | || [B.3] R22_ENDK  ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.3] R22_OK    ||
}                                                                                                                    // | || [B.3] END_R22   ||
/** @brief Parses geometric registers.tablet into omnicode_reg_table_t and optional trace. */                        // | || [B.3] DOC_TABT  ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_registers_tablet_with_trace(                       // | || [B.3] FN_TABT   ||
    const char *buf, size_t len, omnicode_reg_table_t *out,                                                          // | || [B.3] TB_P1     ||
    omnicode_reg_trace_t *trace_out) OMNI_NOEXCEPT {                                                                 // | || [B.3] TB_P2     ||
  size_t cursor = 0U;                                                                                                // | || [B.3] TB_CUR    ||
  size_t line_no = 0U;                                                                                               // | || [B.3] TB_LNO    ||
  omni_slice_t line;                                                                                                 // | || [B.3] TB_LINE   ||
  omnicode_tablet_vault_cursor_t vcur;                                                                               // | || [B.3] TB_VCUR   ||
  bool planes_seen[OMNI_REG_PLANE_COUNT] = {false, false, false, false};                                             // | || [B.3] TB_PSEEN  ||
  bool regs_seen[OMNI_REG_SLOTS_TOTAL] = {false};                                                                    // | || [B.3] TB_RSEEN  ||
  omnicode_reg_trace_t trace;                                                                                        // | || [B.3] TB_TRC    ||
  enum omnicode_scan_status vst;                                                                                     // | || [B.3] TB_VST    ||
  size_t i = 0U;                                                                                                     // | || [B.3] TB_I      ||
  const size_t ln_cap = (size_t)OMNI_REG_LINE_CLAMP_U16;                                                             // | || [B.3] TB_LCAP   ||
  const size_t code_cap = (size_t)OMNI_REG_CODE_CAP;                                                                 // | || [B.3] TB_CCAP   ||
  const size_t fld_cap = (size_t)OMNI_REG_FIELD_CAP;                                                                 // | || [B.3] TB_FCAP   ||
  if (!omni_validate_ascii_span(buf, len) || out == OMNI_NULL) { return OMNI_SCAN_ERR_PARITY; }                      // | || [B.3] TB_NULL   ||
  omni_reg_table_zero(out);                                                                                          // | || [B.3] TB_ZOUT   ||
  omni_reg_trace_zero(&trace, (uint8_t)OMNI_FMT_TABLET);                                                             // | || [B.3] TB_ZTRC   ||
  omni_tablet_vault_cursor_init(&vcur);                                                                              // | || [B.3] TB_VINIT  ||
  while (omni_next_line(buf, len, &cursor, &line)) {                                                                 // | || [B.3] TB_LOOP   ||
    omni_slice_t inner;                                                                                              // | || [B.3] TB_INN    ||
    omni_slice_t gutter;                                                                                             // | || [B.3] TB_GUT    ||
    bool is_data_row = false;                                                                                        // | || [B.3] TB_DROW   ||
    enum omnicode_scan_status st;                                                                                    // | || [B.3] TB_ST     ||
    line_no += 1U;                                                                                                   // | || [B.3] TB_INC    ||
    trace.lines_scanned = (line_no > ln_cap) ? (uint16_t)ln_cap : (uint16_t)line_no;                                 // | || [B.3] TB_SCNT   ||
    if (line.len == 0U && cursor > len) { continue; }                                                                // | || [B.3] TB_EOF    ||
    st = omni_tablet_vault_cursor_step(&vcur, line, line_no, &inner, &gutter, &is_data_row);                         // | || [B.3] TB_VSTEP  ||
    if (st != OMNI_SCAN_OK) { return st; }                                                                           // | || [B.3] TB_STERR  ||
    if (!is_data_row) { continue; }                                                                                  // | || [B.3] TB_NDROW  ||
    if (vcur.cur_block == (uint8_t)OMNI_REG_BLK_OPEN && vcur.rmaj == (uint8_t)OMNI_REG_BLK_OPEN &&                   // | || [B.3] TB_R22A   ||
        vcur.rmin == (uint8_t)OMNI_REG_RMIN_HDR) {                                                                   // | || [B.3] TB_R22IF  ||
      omni_slice_t c[OMNI_REG_COLS_HDR];                                                                             // | || [B.3] TB_R22C   ||
      if (omni_split_pipes(inner, c, (size_t)OMNI_REG_COLS_HDR)) {                                                   // | || [B.3] TB_R22SP  ||
        if (omni_parse_reg_r22(c[0], gutter, out) != OMNI_SCAN_OK ||                                                 // | || [B.3] TB_R22P0  ||
            omni_parse_reg_r22(c[1], gutter, out) != OMNI_SCAN_OK) {                                                 // | || [B.3] TB_R22P1  ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.3] TB_R22RE  ||
        }                                                                                                            // | || [B.3] TB_R22EN  ||
        if (trace.header_origin.line_start == 0U) {                                                                  // | || [B.3] TB_R22OR1 ||
          trace.header_origin = omni_origin_tablet(                                                                  // | || [B.3] TB_R22OR2 ||
              (uint8_t)OMNI_ZONE_TABLET_INNER_GUTTER,                                                                // | || [B.3] TB_R22OR3 ||
              vcur.cur_block, vcur.rmaj, vcur.rmin, line_no);                                                        // | || [B.3] TB_R22OR4 ||
        } else {                                                                                                     // | || [B.3] TB_R22OR5 ||
          omni_origin_record_line(&trace.header_origin, line_no);                                                    // | || [B.3] TB_R22OR6 ||
        }                                                                                                            // | || [B.3] TB_R22OR7 ||
      }                                                                                                              // | || [B.3] TB_R22END ||
    } else if (vcur.cur_block == (uint8_t)OMNI_REG_BLK_OPEN &&                                                       // | || [B.3] TB_R23A   ||
               vcur.rmaj == (uint8_t)OMNI_REG_BLK_OPEN &&                                                            // | || [B.3] TB_R23B   ||
               vcur.rmin == (uint8_t)OMNI_REG_RMIN_PLANES) {                                                         // | || [B.3] TB_R23IF  ||
      omni_slice_t c[OMNI_REG_COLS_PLANE];                                                                           // | || [B.3] TB_R23C   ||
      if (omni_split_pipes(inner, c, (size_t)OMNI_REG_COLS_PLANE)) {                                                 // | || [B.3] TB_R23SP  ||
        uint8_t pid = 0U;                                                                                            // | || [B.3] TB_PID    ||
        int8_t pol = 0;                                                                                              // | || [B.3] TB_POL    ||
        int8_t imin = 0;                                                                                             // | || [B.3] TB_IMIN   ||
        int8_t imax = 0;                                                                                             // | || [B.3] TB_IMAX   ||
        if (omni_slice_eq(c[0], "PLANE")) { continue; }                                                              // | || [B.3] TB_R23HD  ||
        if (!omni_parse_plane_id(c[0], &pid) || !omni_parse_i8_slice(c[1], &pol) ||                                  // | || [B.3] TB_R23P1  ||
            !omni_parse_i8_range(c[OMNI_REG_COL_RANGE], &imin, &imax) ||                                             // | || [B.3] TB_R23P2  ||
            pid >= OMNI_REG_PLANE_COUNT || planes_seen[pid]) {                                                       // | || [B.3] TB_R23P3  ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.3] TB_R23RE  ||
        }                                                                                                            // | || [B.3] TB_R23EN  ||
        planes_seen[pid] = true;                                                                                     // | || [B.3] TB_PSET0  ||
        out->planes[pid].plane = pid;                                                                                // | || [B.3] TB_PSET1  ||
        out->planes[pid].polarity = pol;                                                                             // | || [B.3] TB_PSET2  ||
        out->planes[pid].index_min = imin;                                                                           // | || [B.3] TB_PSET3  ||
        out->planes[pid].index_max = imax;                                                                           // | || [B.3] TB_PSET4  ||
        trace.plane_origins[pid] = omni_origin_tablet(                                                               // | || [B.3] TB_POR1   ||
            (uint8_t)OMNI_ZONE_TABLET_INNER, vcur.cur_block, vcur.rmaj, vcur.rmin, line_no);                         // | || [B.3] TB_POR2   ||
      }                                                                                                              // | || [B.3] TB_R23END ||
    } else if (vcur.cur_block == (uint8_t)OMNI_REG_BLK_BODY &&                                                       // | || [B.3] TB_R3A    ||
               vcur.rmaj == (uint8_t)OMNI_REG_BLK_BODY &&                                                            // | || [B.3] TB_R3B    ||
               vcur.rmin >= 1U && vcur.rmin <= (uint8_t)OMNI_REG_RMIN_MAX) {                                         // | || [B.3] TB_R3IF   ||
      omni_slice_t c9[OMNI_REG_COLS_ROW];                                                                            // | || [B.3] TB_C9     ||
      if (omni_split_pipes(inner, c9, (size_t)OMNI_REG_COLS_ROW)) {                                                  // | || [B.3] TB_ROWIF  ||
        int8_t ridx = 0;                                                                                             // | || [B.3] TB_RIDX   ||
        int16_t off = 0;                                                                                             // | || [B.3] TB_ROFF   ||
        int slot = -1;                                                                                               // | || [B.3] TB_RSLT   ||
        omni_slice_t gtag;                                                                                           // | || [B.3] TB_GTAG   ||
        omni_slice_t code_sl;                                                                                        // | || [B.3] TB_CSL    ||
        omni_slice_t grp_sl;                                                                                         // | || [B.3] TB_GSL    ||
        omnicode_reg_spec_t rs;                                                                                      // | || [B.3] TB_RS     ||
        if (omni_slice_eq(c9[0], "IDX")) { continue; }                                                               // | || [B.3] TB_RHD    ||
        if (!omni_parse_i8_slice(c9[0], &ridx) || !omni_parse_tribble_slice(c9[1], rs.tribble) ||                    // | || [B.3] TB_RP1    ||
            !omni_parse_i16_slice(c9[OMNI_REG_COL_OFF], &off) ||                                                     // | || [B.3] TB_RP2A   ||
            !omni_extract_gutter_bracket(gutter, &gtag) ||                                                           // | || [B.3] TB_RP2B   ||
            !omni_split_code_group(gtag, &code_sl, &grp_sl)) {                                                       // | || [B.3] TB_RP3    ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.3] TB_RPRE   ||
        }                                                                                                            // | || [B.3] TB_RPEN   ||
        slot = omni_reg_canonical_slot(ridx);                                                                        // | || [B.3] TB_RSLOT  ||
        if (slot < 0 || regs_seen[(size_t)slot]) { return OMNI_SCAN_ERR_PARITY; }                                    // | || [B.3] TB_RSCHK  ||
        regs_seen[(size_t)slot] = true;                                                                              // | || [B.3] TB_RSEEN1 ||
        rs.index = ridx;                                                                                             // | || [B.3] TB_S_IDX  ||
        rs.plane = (uint8_t)(vcur.rmin - 1U);                                                                        // | || [B.3] TB_S_PLN  ||
        rs.storage_offset_bytes = off;                                                                               // | || [B.3] TB_S_OFF  ||
        rs.code_len = omni_copy_slice_fixed(rs.code, code_cap, code_sl);                                             // | || [B.3] TB_S_COD  ||
        rs.name_len = omni_copy_slice_fixed(rs.name, fld_cap, c9[OMNI_REG_COL_NAME]);                                // | || [B.3] TB_S_NAM  ||
        rs.alias_len = omni_copy_slice_fixed(rs.alias, fld_cap, c9[OMNI_REG_COL_ALIAS]);                             // | || [B.3] TB_S_ALS  ||
        rs.group_len = omni_copy_slice_fixed(rs.group, fld_cap, grp_sl);                                             // | || [B.3] TB_S_GRP  ||
        rs.x86_64_len = omni_copy_slice_fixed(rs.x86_64, fld_cap, c9[OMNI_REG_COL_X86]);                             // | || [B.3] TB_S_X86  ||
        rs.arm64_len = omni_copy_slice_fixed(rs.arm64, fld_cap, c9[OMNI_REG_COL_ARM]);                               // | || [B.3] TB_S_ARM  ||
        rs.riscv64_len = omni_copy_slice_fixed(rs.riscv64, fld_cap, c9[OMNI_REG_COL_RV]);                            // | || [B.3] TB_S_RV   ||
        if (rs.code_len == 0U || rs.name_len == 0U || rs.alias_len == 0U || rs.group_len == 0U ||                    // | || [B.3] TB_LCHK1  ||
            rs.x86_64_len == 0U || rs.arm64_len == 0U || rs.riscv64_len == 0U) {                                     // | || [B.3] TB_LCHK2  ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.3] TB_LRET   ||
        }                                                                                                            // | || [B.3] TB_LEND   ||
        out->entries[(size_t)slot] = rs;                                                                             // | || [B.3] TB_RSET   ||
        trace.entry_origins[(size_t)slot] = omni_origin_tablet(                                                      // | || [B.3] TB_ROR1   ||
            (uint8_t)OMNI_ZONE_TABLET_INNER_GUTTER, vcur.cur_block, vcur.rmaj, vcur.rmin, line_no);                  // | || [B.3] TB_ROR2   ||
      }                                                                                                              // | || [B.3] TB_ROWEND ||
    }                                                                                                                // | || [B.3] TB_R3END  ||
  }                                                                                                                  // | || [B.3] TB_ENDLP  ||
  if (omni_tablet_vault_cursor_finish(&vcur) != OMNI_SCAN_OK) { return OMNI_SCAN_ERR_WX_HALT; }                      // | || [B.3] TB_VFIN   ||
  for (i = 0U; i < OMNI_REG_PLANE_COUNT; ++i) {                                                                      // | || [B.3] TB_PCHKLP ||
    if (!planes_seen[i]) { return OMNI_SCAN_ERR_PARITY; }                                                            // | || [B.3] TB_PCHK   ||
  }                                                                                                                  // | || [B.3] TB_PENDLP ||
  for (i = 0U; i < OMNI_REG_SLOTS_TOTAL; ++i) {                                                                      // | || [B.3] TB_RCHKLP ||
    if (!regs_seen[i]) { return OMNI_SCAN_ERR_PARITY; }                                                              // | || [B.3] TB_RCHK   ||
  }                                                                                                                  // | || [B.3] TB_RENDLP ||
  vst = omni_validate_reg_table_c(out);                                                                              // | || [B.3] TB_VAL    ||
  if (vst == OMNI_SCAN_OK && trace_out != OMNI_NULL) { *trace_out = trace; }                                         // | || [B.3] TB_OUT    ||
  return vst;                                                                                                        // | || [B.3] TB_RET    ||
}                                                                                                                    // | || [B.3] END_TABT  ||
/** @brief Parses geometric registers.tablet into omnicode_reg_table_t without trace output. */                      // | || [B.3] DOC_TAB   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_registers_tablet(                                  // | || [B.3] FN_TAB    ||
    const char *buf, size_t len, omnicode_reg_table_t *out) OMNI_NOEXCEPT {                                          // | || [B.3] TB2_P1    ||
  return omni_parse_registers_tablet_with_trace(buf, len, out, OMNI_NULL);                                           // | || [B.3] TB2_CALL  ||
}                                                                                                                    // | || [B.3] END_TAB   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Registers Table Equality Delegation & @body_contract | Z=-1 SANCTUARY ] - - - - - - - - - - + || [B.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Parses both .toml and .tablet schemas into one checked map so neither source drifts.   : || [B.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Shared flush helpers, strict 2-token gutter checks, and table.h         : || [B.4] ENGINE    ||
// ||   :   comparators keep TOML, geometric .tablet, and Rust RegisterTable byte-identical with zero heap allocations. : || [B.4] ENGINE2   ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true          : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Registers Reader 4x4    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Assert | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: Registers Reader 4x4 Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]--------+ || [A.0] QA_INDEX  ||
// || | - [A.1..A.6] 6 calipers, runtime dual-reader self-audit, triad gate, DAR_MAP (0x0505..0x0508) & Proof Sheet.    | || [A.0] MAP       ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Static Calipers & POD Pins) | Z=0 VERIFY ]-------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 27 register slots, 208B RegBank, 0x0F/0x7FF masks, 8B cfg, 20B FC & RegisterTable POD size.   | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero register slot or bitmask drift survives compilation across freestanding C99..C++23 builds.     | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates 5 OMNI_STATIC_ASSERT pins plus A.3 OMNI_TRIPWIRE (6 static asserts total).                | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (6 calipers green) | 0=AWAIT (held) | -1=ROLLBACK (mask drift) | NULL=HALT (ABI breach) | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Register Mask Bounds ]------------------------------------------------------  | || [A.1.1] VERIFY  ||
/** @brief Verifies 27 canonical register slots and 208-byte dual-bank footprint at compile time. */                 // | || [A.1] DOC_SA1   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA1_OPEN  ||
    OMNI_REG_SLOTS_TOTAL == 27U && OMNI_REGBANK_SIZE_BYTES == 208U,                                                  // | || [A.1] SA1_COND  ||
    registers_reader_layout_match,                                                                                   // | || [A.1] SA1_NAME  ||
    "Registers reader expects 27 register slots and 208-byte RegBank"                                                // | || [A.1] SA1_MSG   ||
);                                                                                                                   // | || [A.1] SA1_END   ||
/** @brief Verifies TOML field bitmasks and section discriminators fit dual-reader invariants. */                    // | || [A.1] DOC_SA2   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA2_OPEN  ||
    OMNI_REG_PLANE_FIELD_MASK == 0x0FU && OMNI_REG_ENTRY_FIELD_MASK == 0x7FFU &&                                     // | || [A.1] SA2_C1    ||
        OMNI_REG_TOML_SEC_REGISTERS == 3,                                                                            // | || [A.1] SA2_C2    ||
    registers_reader_masks_match,                                                                                    // | || [A.1] SA2_NAME  ||
    "Registers reader bitmasks and TOML section discriminators must match"                                           // | || [A.1] SA2_MSG   ||
);                                                                                                                   // | || [A.1] SA2_END   ||
/** @brief Verifies RegisterTable storage holds 4 plane specs and 27 register specs. */                              // | || [A.1] DOC_SA3   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA3_OPEN  ||
    sizeof(omnicode_reg_table_t) >= (sizeof(omnicode_reg_spec_t) * 27U),                                             // | || [A.1] SA3_COND  ||
    registers_reader_pod_size,                                                                                       // | || [A.1] SA3_NAME  ||
    "Registers table struct must hold at least 27 register specs"                                                    // | || [A.1] SA3_MSG   ||
);                                                                                                                   // | || [A.1] SA3_END   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_registers_reader_cfg_t) == 8U, reg_rdr_cfg_8b, "8B cfg");                         // | || [A.1] SA4_CFG   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_registers_reader_flight_card_t) == 20U, reg_fc20, "20B");                         // | || [A.1] SA5_FC    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Runtime Dual-Reader Self-Audit) | Z=0 BENCH ]-----------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Exercises canonical parity, OMNI_NULL guards, W^X halt, plane/tribble decoders & 2-token gutter.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms malformed register files, W^X shebangs & 3-token gutters reject cleanly in zero heap.      | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Probes canonical table, empty TOML, W^X tablet, NULL inputs & tribble/gutter decoders on stack.     | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (audit ok) | 0=AWAIT (held) | -1=ROLLBACK (PARITY/BOUNDS) | NULL=HALT (W^X/NULL breach) | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Stack-Only Negative Traps & Registers Self-Audit ]------------------------------------------------  | || [A.2.1] VALID   ||
/** @brief Runs non-destructive self-audit of register readers, decoders & NULL guards. */                           // | || [A.2] DOC_AUDIT ||
OMNI_NODISCARD static inline bool omni_registers_reader_self_audit(void) OMNI_NOEXCEPT {                             // | || [A.2] FN_AUDIT  ||
  omnicode_reg_table_t tbl;                                                                                          // | || [A.2] AUD_TBL   ||
  omnicode_reg_trace_t tr;                                                                                           // | || [A.2] AUD_TR    ||
  uint8_t pid = 0U;                                                                                                  // | || [A.2] AUD_PID   ||
  char tri[4];                                                                                                       // | || [A.2] AUD_TRI   ||
  omni_slice_t s_pid;                                                                                                // | || [A.2] AUD_SPID  ||
  omni_slice_t s_tri;                                                                                                // | || [A.2] AUD_STRI  ||
  omni_slice_t s_ok;                                                                                                 // | || [A.2] AUD_SOK   ||
  omni_slice_t s_bad;                                                                                                // | || [A.2] AUD_SBAD  ||
  omni_slice_t c_sl;                                                                                                 // | || [A.2] AUD_CSL   ||
  omni_slice_t g_sl;                                                                                                 // | || [A.2] AUD_GSL   ||
  const char wx_buf[] = "#!/bin/sh\n";                                                                               // | || [A.2] AUD_WX    ||
  const char empty_buf[] = " \n";                                                                                    // | || [A.2] AUD_EMP   ||
  omni_reg_table_canonical(&tbl);                                                                                    // | || [A.2] AUD_CAN   ||
  if (omni_validate_reg_table_c(&tbl) != OMNI_SCAN_OK) { return false; }                                             // | || [A.2] AUD_VAL   ||
  if (!omni_reg_tables_equal(&tbl, &tbl) ||                                                                          // | || [A.2] AUD_EQ1   ||
      omni_reg_tables_equal(&tbl, OMNI_NULL)) { return false; }                                                      // | || [A.2] AUD_EQ2   ||
  if (omni_validate_reg_table_c(OMNI_NULL) == OMNI_SCAN_OK) { return false; }                                        // | || [A.2] AUD_VNUL  ||
  omni_reg_trace_zero(OMNI_NULL, 0U);                                                                                // | || [A.2] AUD_TZ0   ||
  omni_reg_trace_zero(&tr, 1U);                                                                                      // | || [A.2] AUD_TZ1   ||
  if (tr.format != 1U || tr.lines_scanned != 0U) { return false; }                                                   // | || [A.2] AUD_TZC   ||
  if (omni_parse_registers_toml(empty_buf, sizeof(empty_buf) - 1U, &tbl) == OMNI_SCAN_OK) {                          // | || [A.2] AUD_TMP1  ||
    return false;                                                                                                    // | || [A.2] AUD_TMP2  ||
  }                                                                                                                  // | || [A.2] AUD_TMP3  ||
  if (omni_parse_registers_tablet(wx_buf, sizeof(wx_buf) - 1U, &tbl) == OMNI_SCAN_OK) {                              // | || [A.2] AUD_TBW1  ||
    return false;                                                                                                    // | || [A.2] AUD_TBW2  ||
  }                                                                                                                  // | || [A.2] AUD_TBW3  ||
  if (omni_parse_registers_toml(OMNI_NULL, 0U, &tbl) == OMNI_SCAN_OK) { return false; }                              // | || [A.2] AUD_TNUL  ||
  s_pid.ptr = "exec_positive";                                                                                       // | || [A.2] AUD_SP1   ||
  s_pid.len = 13U;                                                                                                   // | || [A.2] AUD_SP2   ||
  if (!omni_parse_plane_id(s_pid, &pid) ||                                                                           // | || [A.2] AUD_PID1  ||
      pid != (uint8_t)OMNI_PLANE_EXEC_POSITIVE) { return false; }                                                    // | || [A.2] AUD_PID2  ||
  if (omni_parse_plane_id(s_pid, OMNI_NULL)) { return false; }                                                       // | || [A.2] AUD_PIDN  ||
  s_tri.ptr = "0-+";                                                                                                 // | || [A.2] AUD_ST1   ||
  s_tri.len = 3U;                                                                                                    // | || [A.2] AUD_ST2   ||
  if (!omni_parse_tribble_slice(s_tri, tri) || tri[0] != '0' || tri[2] != '+') { return false; }                     // | || [A.2] AUD_TRIC  ||
  s_ok.ptr = "X+4 exec_gp";                                                                                          // | || [A.2] AUD_SO1   ||
  s_ok.len = 11U;                                                                                                    // | || [A.2] AUD_SO2   ||
  s_bad.ptr = "X+4 exec_gp extra";                                                                                   // | || [A.2] AUD_SB1   ||
  s_bad.len = 17U;                                                                                                   // | || [A.2] AUD_SB2   ||
  if (!omni_split_code_group(s_ok, &c_sl, &g_sl) ||                                                                  // | || [A.2] AUD_SC1A  ||
      c_sl.len != 3U || g_sl.len != 7U) { return false; }                                                            // | || [A.2] AUD_SC1B  ||
  if (omni_split_code_group(s_bad, &c_sl, &g_sl) || omni_split_code_group(s_ok, OMNI_NULL, &g_sl)) {                 // | || [A.2] AUD_SC2   ||
    return false;                                                                                                    // | || [A.2] AUD_SC2R  ||
  }                                                                                                                  // | || [A.2] AUD_SC2E  ||
  return true;                                                                                                       // | || [A.2] AUD_OK    ||
}                                                                                                                    // | || [A.2] END_AUDIT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Assertions & T4 Signal Triad Gate | Z=0 TRIAD ]------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Evaluates register scan status via OMNI_TRIPWIRE_GATE, OMNI_THROW_IF & OMNI_CATCH_OR.               | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Promotes W^X halt and self-audit faults to -2 (NULL:HALT) and parity misses to -1 cleanly.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Declares OMNI_TRIPWIRE on 27 slots / 208B RegBank and exports omni_registers_reader_triad_gate().   | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (OMNI_SCAN_OK) | 0=AWAIT (held) | -1=ROLLBACK (PARITY/BOUNDS) | NULL=HALT (W^X/audit)   | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Compile-Time Tripwire & Live Signal Quad Triad Gate ]---------------------------------------------  | || [A.3.1] TRIAD   ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    OMNI_REG_SLOTS_TOTAL == 27U && OMNI_REGBANK_SIZE_BYTES == 208U,                                                  // | || [A.3] WIRE_2    ||
    registers_reader_layout_wire,                                                                                    // | || [A.3] WIRE_3    ||
    "Tripwire: Floor 5 registers reader requires 27 slots and 208B RegBank"                                          // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/** @brief Evaluates register @ref omnicode_scan_status cleanly (+1, -1, -2). */                                     // | || [A.3] DOC_TRD   ||
OMNI_NODISCARD static inline int                                                                                     // | || [A.3] FN_TRD_A  ||
omni_registers_reader_triad_gate(enum omnicode_scan_status st) OMNI_NOEXCEPT {                                       // | || [A.3] FN_TRD_B  ||
  OMNI_TRIPWIRE_GATE(omni_registers_reader_self_audit(), -2);                                                        // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(st == OMNI_SCAN_ERR_WX_HALT, -2);                                                                    // | || [A.3] TG_HALT   ||
  OMNI_CLEAR_IF(st == OMNI_SCAN_OK, 1);                                                                              // | || [A.3] TG_CLEAR  ||
  return OMNI_CATCH_OR(st == OMNI_SCAN_OK, 1, -1);                                                                   // | || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] FN_TRD_E  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Emergence, Signal Quad & DAR Table (0x0505..0x0508) | Z=0 EMERGE ]----------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Binds Floor 5 registers reader emergence into readers.h hub & DAR_MAP 0x0505..0x0508.               | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Localizes mask/W^X/bounds/parity faults deterministically without weakening validation.             | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Records SIGNAL_QUAD and DAR_MAP 1..4 mapping each audit section to exact 0x0505..0x0508 codes.      | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (27/27 match) | 0=AWAIT (held) | -1=ROLLBACK (0x0507..8) | NULL=HALT (0x0505..6)        | || [A.4] T4_COND   ||
// || | ---[ A.4.1: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 0x0505..0x0508) ]----------------------  | || [A.4.1] DAR_MAP ||
// || | SIGNAL_QUAD: +1:CLEAR -> 27/27 match | 0:CATCH -> trace held | -1:THROW -> PARITY/BOUNDS | NULL:TRIP -> W^X     | || [A.4] QUAD_1    ||
// || | DAR_MAP 1: sec=A.1 | tgt=registers.h:O.3..4 | res=R20 | code=T0.F5.REG_RDR.ERR_WX_SHEBANG_HALT | 0xF3           | || [A.4] DAR_A1    ||
// || | DAR_MAP 2: sec=A.2 | tgt=registers.h:B.2..3 | res=R10 | code=T0.F5.REG_RDR.ERR_NULL_BUF_OR_TABLE | 0xF4         | || [A.4] DAR_A2    ||
// || | DAR_MAP 3: sec=A.3 | tgt=registers.h:B.1    | res=R15 | code=T0.F5.REG_RDR.ERR_PLANE_SLOT_CAP | 0xF9            | || [A.4] DAR_A3    ||
// || | DAR_MAP 4: sec=A.4 | tgt=readers/readers.h  | res=R5  | code=T0.F5.REG_RDR.ERR_FLUSH_OR_LAYOUT27 | 0xFB         | || [A.4] DAR_A4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - Proof Sheet Summary | Z=0 PROOF_SHEET ]--------------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Block 4 A.1..A.4 dual registers verification into a VALID+SOUND proof sheet.            | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 5 C.3 PROOF_CARD a verified zero-escalation verdict before Bit 0x00002 seals.           | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Locks SEC1..SEC4 clarity and T4_VERDICT=+1:PROCEED cleanly in A.5.1.                                | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid + Sound Proof Sheet Verdict Summary ]-------------------------------------------------------  | || [A.5.1] PROOF   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_1      ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_2      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms at compile and load time that broken register files fail before harm.         : || [A.6] HUMAN     ||
// ||   : For Systems Programmers & Architects: 6 static asserts & runtime self-audit lock 0x0F/0x7FF masks & 208B ABI. : || [A.6] ENGINE    ||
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
// || | - [class]  c_header : Freestanding Floor 5 dual registers reader closing port (Bit 0x00002 -> readers.h).       | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Readiness Probe        : Exports omni_registers_reader_is_ready() gated by Block 4.    | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & reverse walk.          | || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Seal      : PROOF_CARD, OMNI_REGISTERS_READER_HEADER_ID & SEALED latch.   | || [C.0] ITEM_3    ||
// || | - [C.4..5] [COMMIT/WIT]  Commit Gate & 3rd Key  : @closing_contract, Dual WHY, 3rd key, extern "C" & #endif.    | || [C.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Readiness Probe | Z=0 EXECUTION ]----------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Exposes omni_registers_reader_is_ready() gated by Block 4 triad verification cleanly.               | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Confirms dual register parsers and masks pass before readers.h emits its Bit 0x00002 seal.          | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates omni_registers_reader_triad_gate(OMNI_SCAN_OK) == 1 inside !__ASSEMBLER__.                | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
/** @brief Synthesizes 20B Floor 5 registers reader Flight Card cleanly. */                                          // | || [C.1] DOC_FC    ||
OMNI_NODISCARD static inline int omni_registers_reader_flight_card(                                                  // | || [C.1] FN_FC1    ||
    omnicode_registers_reader_flight_card_t *out_card) OMNI_NOEXCEPT {                                               // | || [C.1] FN_FC2    ||
  const int v = omni_registers_reader_triad_gate(OMNI_SCAN_OK);                                                      // | || [C.1] FC_V      ||
  if (out_card == OMNI_NULL) { return -1; }                                                                          // | || [C.1] FC_NUL    ||
  out_card->interface_rev = (uint32_t)OMNI_REGISTERS_READER_INTERFACE_REV;                                           // | || [C.1] FC_REV    ||
  out_card->regbank_bytes = (uint16_t)OMNI_REGBANK_SIZE_BYTES;                                                       // | || [C.1] FC_RB     ||
  out_card->last_err = (v == 1) ? 0U : (uint16_t)OMNI_READERS_ERR_REGISTERS_VOID_REV;                                // | || [C.1] FC_ER     ||
  out_card->slot_count = (uint8_t)OMNI_REG_SLOTS_TOTAL;                                                              // | || [C.1] FC_SC     ||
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
  out_card->baton_mask = (v == 1) ? (uint8_t)OMNI_U_CONST(0x02) : 0U;                                                // | || [C.1] FC_BT     ||
  return v;                                                                                                        // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] END_FC    ||
/** @brief Returns true when Floor 5 dual registers reader passes Block 4 triad audit cleanly. */                    // | || [C.1] DOC_RDY   ||
OMNI_NODISCARD static inline bool omni_registers_reader_is_ready(void) OMNI_NOEXCEPT {                               // | || [C.1] FN_RDY    ||
  omnicode_registers_reader_flight_card_t card;                                                                      // | || [C.1] RDY_CD    ||
  return (omni_registers_reader_flight_card(&card) == 1) && (card.commit_ok != 0U);                                // ==| || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] END_RDY   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | - proceed_pos1  : +1:PROCEED  ( Dual readers, 0x0F/0x7FF masks & self-audit hold clean under standalone & hub ) | || [C.2] POS_1     ||
// || | - await_0       : 0:AWAIT     ( Holds baton cleanly while Floor 5 hub/consumers bind readers/registers.h )      | || [C.2] POS_2     ||
// || | - rollback_neg1 : -1:ROLLBACK ( Rejects incomplete masks 0x0F/0x7FF, bad tribbles, 3-token gutter, or drift )   | || [C.2] POS_3     ||
// || | - halt_null     : NULL:HALT   ( Traps W^X shebangs, null buffers & broken 5-Block vaults before memory access ) | || [C.2] POS_4     ||
// || | - double_rail   : Macro CPI- (+1:CLEAR..NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via T4 triad gate.     | || [C.2] DBL_RL    ||
// || | - triple_rail   : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler.         | || [C.2] TRP_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Header Identity & Seal Latches | Z=0 RECORD ]-------------------------------------+ || [C.3] RECORD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3] PC_REF    ||
/** @brief Canonical sovereign header identifier for bedrock/readers/registers.h. */                                 // | || [C.3] DOC_ID    ||
#define OMNI_REGISTERS_READER_HEADER_ID "omnicode.track0.bedrock.registers.reader.h"                                 // | || [C.3] HDR_ID    ||
/** @brief Sealing flag affirming Floor 5 dual registers reader readiness cleanly. */                                // | || [C.3] DOC_SEAL  ||
#define OMNI_REGISTERS_READER_SEALED OMNI_U_CONST(1)                                                               // ==| || [PIN] SEAL_MAC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Passes Floor 5 Bit 0x00002 baton strictly on verified 27-slot / 208B RegBank TOML+tablet parity.  : || [C.4] LAW_1     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=atomic_leaf | seal_macro=true                 : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | flight_card=true | commit_mode=pass_on          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ witness_states=4 | third_key=true | zero_heap=true | omni_null=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Leaves four clear exit lights (+1 go, 0 pause, -1 reject, NULL halt) at handoff.       : || [C.5] HUMAN     ||
// ||   : WHY Systems Programmers & Consumers: Releases Bit 0x00002 baton & extern "C"/!__ASSEMBLER__ closure cleanly.  : || [C.5] ENGINE    ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 27 registers & 4 planes verified byte-identical (208 B).     : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR/CATCH:AWAIT; Floor 5 registers leaf staged for hub mount.             : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- THROW:ROLLBACK; missing field bitmask, bad tribble, 3-token gutter or drift.: || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; W^X #! shebang, vault breach or self-audit fault traps -2.       : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key 1 Timothy 3:2 (open:WEB) [C122.97[0-0+0]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "The overseer therefore must be without reproach, the husband of one wife, temperate, sensible, modest,     : || [C.5] 3RD_TXT   ||
// ||   :    hospitable, good at teaching;"                                                                             : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.5] NO_ASM    ||
#ifdef __cplusplus                                                                                                   // | || [C.5] CPP_CHK   ||
}                                                                                                                  // ==| || [C.5] EXTERN_END||
#endif                                                                                                               // | || [C.5] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.5] ASM_END   ||
#endif /* OMNICODE_TRACK0_BEDROCK_READERS_REGISTERS_H */                                                           // ==| || [C.5] SENTINEL  ||
// +======================================================================================================================+===================+
