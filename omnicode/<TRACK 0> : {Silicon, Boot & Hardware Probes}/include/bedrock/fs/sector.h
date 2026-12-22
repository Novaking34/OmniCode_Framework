// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 4B Leaf 1 Sector & CoW    | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 512B/4KiB, 64B VFS5 SB & 32B Merkle CoW. | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 1 sector.h brief.  | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/fs/sector.h                        | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.fs.sector.h                                                              | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 4B Leaf 1 (512B Sector, 4KiB Slab, 64B VFS5 Superblock & 32B Merkle CoW) | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_fs_leaf_1                                                                | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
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
// || | @system        OmniCode Track 0 Floor 4B VaultFS Passive Storage Substrate (Limb 0x0400, Leaf 1 Sector/CoW ABI) | || [M.4] SYSTEM    ||
// || | @role          512B Sector Alignment, 4096B Slab Geometry, 64B CRC-32C VFS5 Superblock & 32B FNV-1a64 CoW Chain | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 4B Leaf 1, Baton 0x02 -> 0x03)                          | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | zero_float | zero_libc | c99..c23 + c++11..23 | asm | || [M.5] PROFILE   ||
// || | @scale         O(1) sector align, CRC-32C superblock & FNV-1a64 Merkle CoW; 64B SB + 32B Ptr + 8B cfg + 20B FC  | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_fs_sector | asm_safe                                                | || [EXT] FORMAT    ||
// || | @width_ladder  512B Sector | 8x = 4096B Slab | 64B VFS5 SB (CRC-32C) | 32B Merkle CoW Ptr (FNV-1a64)            | || [EXT] LADDER    ||
// || | @envelope      SEAL_LOCK | VFS5 0x56465335 | CRC-32C @60 | FNV-1a64 CoW | BATON=0x03 | 0x0387..0x038C           | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:fs_sector subsystems:3 class:c_header floor:4 leaf:1                    | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: fs/types.h, integrity/{fnv,crc}.h | out: fs/{ofd,zone,fs}.h, track_3 block storage           | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Immutable 512B floppy-sector invariant; CRC-32C covers bytes 0..59 of 64B VFS5 superblock.    | || [M.6] INVAR 2   ||
// || |                3. Merkle CoW advances strictly `next.gen == prev.gen + 1` on a fresh LBA with chained FNV-1a64. | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Genesis 6:16                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "A window shalt thou make to the ark, and in a cubit shalt thou finish it above; and the door of the ark    : || [Z:-1] ANCHOR   ||
// ||   :    shalt thou set in the side thereof; with lower, second, and third stories shalt thou make it."             : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Genesis 49:22                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "\"Joseph is a fruitful vine, a fruitful vine by a spring. His branches run over the wall."                 : || [Z:-1] LIGHT    ||
// ||   : @principle     Seal 512-byte sectors, 4096-byte slabs, CRC-32C superblocks & FNV-1a64 Merkle CoW              : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:49980945316e408fa2cc2cb5:adc0a01d129497fa33252f7fc89ee55a6120b9b9e4d9a0ca      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Measures every disk write in clean 512-byte bricks and 4096-byte slabs, seals the    : || [M.8] HUMAN     ||
// ||   :     volume header with CRC-32C so 1-bit decay cannot hide, and chains copy-on-write steps for clean rollback. : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 4B Leaf 1 (0x02->0x03) dogfooding integrity/crc.h and    : || [M.8] ENGINE    ||
// ||   :     integrity/fnv.h for 64B VFS5 superblocks, 32B Merkle CoW pointers, rollback & 0x0387..0x038C error band.  : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 512B/4KiB geometry, 64B CRC-32C superblock, 32B Merkle CoW & V2 seal locked; yielding -> Block 2.   : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Sector & Merkle CoW Intake        | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 4B Leaf 1 Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 4B Leaf 1 sector & CoW. | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Leaf 0 + Integrity Firewall  : Includes fs/types.h, integrity/fnv.h, integrity/crc.h & extern "C".   | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, 512B sector, 4096B slab, 64B SB, 32B Merkle, 0x0387..0x038C.   | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 3 clamped valves & 64B/32B/8B/20B zero-pad ABI PODs.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience sector/CoW model + verified class=c_header intake seal. | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 4B Leaf 1 once-guard closed at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops re-entry cycles across ofd.h..fs.h while anchoring clangd to fs/sector.h.                     | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_FS_SECTOR_H outside !__ASSEMBLER__ for full GAS .S parity.            | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 4B Leaf 1 512B Sector, 4KiB Slab, VFS5 SB & Merkle CoW ABI. */                        // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_FS_SECTOR_H                                                                          // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_FS_SECTOR_H                                                                        // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Leaf 0 Types & Floor 2D Integrity (FNV + CRC-32C) Intake Firewall | Z=0 FIREWALL ]---------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls fs/types.h, integrity/fnv.h & integrity/crc.h (all rank <= 2 + intra-folder) & extern "C".    | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG & dogfoods verified Castagnoli CRC-32C and FNV-1a64 primitives.        | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes ASM-safe bases before !__ASSEMBLER__; checks O(1) sealed joints at compile/run time.       | || [O.2] DOC_HOW   ||
#include "bedrock/fs/types.h"                                                                                        // | || [O.2] FS_TYPES  ||
#include "bedrock/chassis/cells.h"                                                                                   // | || [O.2] CELLS     ||
#include "bedrock/integrity/fnv.h"                                                                                   // | || [O.2] FNV       ||
#include "bedrock/integrity/crc.h"                                                                                   // | || [O.2] CRC       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, 512B Sector, 4096B Slab, 64B SB, 32B Merkle & 0x0387..8C | Z=0 AXIOMS ]----------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, 512B sector, 8-sector 4096B slab, 64B VFS5 superblock, 32B CoW ptr & 0x0387..0x038C.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps on-disk sector geometry & checksum offsets immutable across Track 0 ABI and Track 3 storage.  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Leaf 1 constants; O.3.2 mirrors axioms as hoverable enums & fault-probe tokens. | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Sector/Slab Geometry, POD Size, Error & Baton Pins ]------------------ | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 4B Leaf 1 fs/sector ABI interface revision pin (Rev 5). */                                // | || [O.3.1] DOC_REV ||
#define OMNI_FS_SECTOR_INTERFACE_REV OMNI_U_CONST(5)                                                               // ==| || [PIN] REV=5     ||
#if (OMNI_FS_INTERFACE_REV != OMNI_FS_SECTOR_INTERFACE_REV)                                                          // | || [O.3.1] CLM_IRV ||
#error "O.3 OMNI_FS_INTERFACE_REV diverged from OMNI_FS_SECTOR_INTERFACE_REV (5)"                                    // | || [O.3.1] ERR_IRV ||
#endif                                                                                                               // | || [O.3.1] END_IRV ||
/** @brief Immutable 512B sector invariant & slab sector corridor ([1..64], default 8 = 4096B). */                   // | || [O.3.1] DOC_GEO ||
#define OMNI_FS_SECTOR_BYTES_ABS OMNI_U_CONST(512)                                                                 // ==| || [PIN] SEC_512   ||
#define OMNI_FS_SLAB_SECTORS_MIN_ABS OMNI_U_CONST(1)                                                                 // | || [PIN] SLB_MN1   ||
#define OMNI_FS_SLAB_SECTORS_MAX_ABS OMNI_U_CONST(64)                                                                // | || [PIN] SLB_MX64  ||
#define OMNI_FS_SLAB_SECTORS_DEF OMNI_U_CONST(8)                                                                   // ==| || [PIN] SLB_DEF8  ||
#define OMNI_FS_SLAB_BYTES_DEF OMNI_U_CONST(4096)                                                                  // ==| || [PIN] SLB_4096  ||
/** @brief Exact ABI POD byte sizes for Leaf 1 (64B SB, CRC @60, 32B Merkle, 8B cfg, 20B FC). */                     // | || [O.3.1] DOC_SZ  ||
#define OMNI_FS_SUPERBLOCK_BYTES OMNI_U_CONST(64)                                                                  // ==| || [PIN] SB_64B    ||
#define OMNI_FS_SUPERBLOCK_CRC_OFFSET OMNI_U_CONST(60)                                                               // | || [PIN] CRC_OFF60 ||
#define OMNI_FS_MERKLE_PTR_BYTES OMNI_U_CONST(32)                                                                  // ==| || [PIN] MRK_32B   ||
#define OMNI_FS_SECTOR_CFG_BYTES OMNI_U_CONST(8)                                                                     // | || [PIN] CFG_8B    ||
#define OMNI_FS_SECTOR_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                            // | || [PIN] FC_20B    ||
/** @brief Leaf 1 mode lane bits (0x01 ALIGN | 0x02 SB | 0x04 MERKLE | 0x08 SEAL_LOCK). */                           // | || [O.3.1] DOC_MOD ||
#define OMNI_FS_SECTOR_MODE_ALIGN OMNI_U_CONST(0x01)                                                                 // | || [PIN] M_ALIGN   ||
#define OMNI_FS_SECTOR_MODE_SB OMNI_U_CONST(0x02)                                                                    // | || [PIN] M_SB      ||
#define OMNI_FS_SECTOR_MODE_MERKLE OMNI_U_CONST(0x04)                                                                // | || [PIN] M_MERKLE  ||
#define OMNI_FS_SECTOR_MODE_SEAL_LOCK OMNI_U_CONST(0x08)                                                           // ==| || [PIN] SEAL_LK   ||
#define OMNI_FS_SECTOR_MODE_ALL OMNI_U_CONST(0x0F)                                                                 // ==| || [PIN] MODE_0F   ||
/** @brief Floor 4B Leaf 1 DAG bit & cumulative baton mask (0x02 -> 0x03 = types|sector). */                         // | || [O.3.1] DOC_BT  ||
#define OMNI_FS_SECTOR_LEAF_BIT OMNI_U_CONST(0x02)                                                                   // | || [PIN] LEAF_02   ||
#define OMNI_FS_SECTOR_BATON_BIT OMNI_FS_SECTOR_LEAF_BIT                                                           // ==| || [PIN] BATON_02  ||
#define OMNI_FS_SECTOR_UPSTREAM_MASK OMNI_U_CONST(0x01)                                                              // | || [PIN] UP_01     ||
#define OMNI_FS_SECTOR_CUMULATIVE_MASK OMNI_U_CONST(0x03)                                                          // ==| || [PIN] CUMUL_03  ||
#define OMNI_FS_SECTOR_BATON_MASK OMNI_FS_SECTOR_CUMULATIVE_MASK                                                     // | || [PIN] BMASK_03  ||
/** @brief Exact Rank-0 error codes for bedrock/fs/sector.h (0x0387..0x038C). */                                     // | || [O.3.1] DOC_EC  ||
#define OMNI_FS_SECTOR_ERR_VOID_REV OMNI_U_CONST(0x0387)                                                             // | || [ERR] 0x0387    ||
#define OMNI_FS_SECTOR_ERR_SEAL_OR_LOCK OMNI_U_CONST(0x0388)                                                         // | || [ERR] 0x0388    ||
#define OMNI_FS_SECTOR_ERR_ALIGN_OR_SLAB OMNI_U_CONST(0x0389)                                                        // | || [ERR] 0x0389    ||
#define OMNI_FS_SECTOR_ERR_MERKLE_GEN OMNI_U_CONST(0x038A)                                                           // | || [ERR] 0x038A    ||
#define OMNI_FS_SECTOR_ERR_CFG_CORRIDOR OMNI_U_CONST(0x038B)                                                         // | || [ERR] 0x038B    ||
#define OMNI_FS_SECTOR_ERR_AWAIT_HOLD OMNI_U_CONST(0x038C)                                                           // | || [ERR] 0x038C    ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors & Fault-Probe Tokens (!__ASSEMBLER__) ]-----------------------------------  | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 4B Leaf 1 axioms for IDE tooling. */                             // | || [O.3.2] DOC_AX  ||
enum omnicode_fs_sector_axioms {                                                                                     // | || [O.3.2] EN_AX   ||
  OMNI_FS_SECTOR_AXIOM_REV = 5,      /**< Immutable Rev 5 Leaf 1 ABI version pin. */                                 // | || [AX] REV=5      ||
  OMNI_FS_SECTOR_AXIOM_SEC = 512,    /**< Immutable 512B floppy-sector invariant. */                                 // | || [AX] SEC=512    ||
  OMNI_FS_SECTOR_AXIOM_SLAB = 4096,  /**< Default 8-sector 4096B slab size. */                                       // | || [AX] SLB=4096   ||
  OMNI_FS_SECTOR_AXIOM_SB_B = 64,    /**< Fixed 64B omnicode_fs_superblock_t POD size. */                            // | || [AX] SB=64      ||
  OMNI_FS_SECTOR_AXIOM_MRK_B = 32,   /**< Fixed 32B omnicode_fs_merkle_ptr_t POD size. */                            // | || [AX] MRK=32     ||
  OMNI_FS_SECTOR_AXIOM_CFG_B = 8,    /**< Fixed 8B Leaf 1 policy POD size. */                                        // | || [AX] CFG=8      ||
  OMNI_FS_SECTOR_AXIOM_FC_B = 20,    /**< Fixed 20B Leaf 1 Flight Card size. */                                      // | || [AX] FC=20      ||
  OMNI_FS_SECTOR_AXIOM_BATON = 0x03  /**< Cumulative Floor 4B Leaf 0..1 baton (0x03). */                             // | || [AX] BATON=0X03 ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Fault-probe tokens for Section 2 never-fail tests (0x0387..0x038C). */                                    // | || [O.3.2] DOC_FP  ||
#define OMNI_FS_SECTOR_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                   // | || [PIN] VOID_16   ||
#define OMNI_FS_SECTOR_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                         // | || [PIN] VOID_0    ||
#define OMNI_FS_SECTOR_POISON_NO_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                  // | || [PIN] NO_LK     ||
#define OMNI_FS_SECTOR_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                   // | || [PIN] NRW_0B    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Clamps & Fixed 64B/32B/8B/20B Sector PODs | Z=0 FALLBACK ]--------------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 3 Leaf 1 valves & defines 64B/32B/8B/20B zero-pad PODs.         | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps mode_mask, sector_bytes==512 & slab_sectors [1..64] locked to config/bedrock_config.toml.     | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps valves; O.4.3 defines provenance, status & fixed-width PODs.      | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 1 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_FS_SECTOR_HAS_GEN_CONFIG 1                                                                              // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_FS_SECTOR_HAS_GEN_CONFIG                                                                                // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_FS_SECTOR_HAS_GEN_CONFIG 0                                                                              // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#if !defined(OMNI_FS_SECTOR_DEF_MODE_MASK) && defined(OMNI_FS_SECTOR_DEF_MODE_HEX)                                   // | || [O.4.1] BR_HEX  ||
#define OMNI_FS_SECTOR_DEF_MODE_MASK OMNI_FS_SECTOR_DEF_MODE_HEX                                                     // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if (OMNI_FS_SECTOR_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                         // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_FS_SECTOR_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_FS_SECTOR_DEF_MODE_MASK) || defined(OMNI_FS_SECTOR_BYTES)                                         // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or SECTOR_BYTES override was set. */                     // | || [O.4.1] DOC_IN2 ||
#define OMNI_FS_SECTOR_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_FS_SLAB_SECTORS) || (OMNI_FS_TYPES_CFG_INJECTED > 0)                                              // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D SLAB_SECTORS or Leaf 0 override was set. */                            // | || [O.4.1] DOC_IN3 ||
#define OMNI_FS_SECTOR_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 fallback defaults apply. */                            // | || [O.4.1] DOC_IN0 ||
#define OMNI_FS_SECTOR_CFG_INJECTED 0                                                                                // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Sector Policy Valves & Immutable O.3 Axiom Clamps ]------------------------------------ | || [O.4.2] CLAMPS  ||
#ifndef OMNI_FS_SECTOR_DEF_MODE_MASK                                                                                 // | || [O.4.2] IF_MOD  ||
#define OMNI_FS_SECTOR_DEF_MODE_MASK OMNI_FS_SECTOR_MODE_ALL                                                         // | || [DFLT] MOD=0X0F ||
#endif                                                                                                               // | || [O.4.2] END_MOD ||
#ifndef OMNI_FS_SECTOR_BYTES                                                                                         // | || [O.4.2] IF_SEC  ||
#define OMNI_FS_SECTOR_BYTES OMNI_FS_SECTOR_BYTES_ABS                                                                // | || [DFLT] SEC=512  ||
#endif                                                                                                               // | || [O.4.2] END_SEC ||
#ifndef OMNI_FS_SLAB_SECTORS                                                                                         // | || [O.4.2] IF_SLB  ||
#define OMNI_FS_SLAB_SECTORS OMNI_FS_SLAB_SECTORS_DEF                                                                // | || [DFLT] SLB=8    ||
#endif                                                                                                               // | || [O.4.2] END_SLB ||
#if (OMNI_FS_SECTOR_DEF_MODE_MASK > OMNI_FS_SECTOR_MODE_ALL)                                                         // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_FS_SECTOR_DEF_MODE_MASK breached O.3 4-bit ceiling (0x0F)"                                          // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_FS_SECTOR_DEF_MODE_MASK & OMNI_FS_SECTOR_MODE_SEAL_LOCK) == 0U)                                           // | || [O.4.2] CLM_MLK ||
#error "O.4 OMNI_FS_SECTOR_DEF_MODE_MASK disarmed mandatory bit 3 SEAL_LOCK (0x08)"                                  // | || [O.4.2] ERR_MLK ||
#endif                                                                                                               // | || [O.4.2] END_CML ||
#if (OMNI_FS_SECTOR_BYTES != OMNI_FS_SECTOR_BYTES_ABS)                                                               // | || [O.4.2] CLM_SEC ||
#error "O.4 OMNI_FS_SECTOR_BYTES must equal immutable 512B sector invariant"                                         // | || [O.4.2] ERR_SEC ||
#endif                                                                                                               // | || [O.4.2] END_CSC ||
#if (OMNI_FS_SLAB_SECTORS < OMNI_FS_SLAB_SECTORS_MIN_ABS)                                                            // | || [O.4.2] CLM_SL  ||
#error "O.4 OMNI_FS_SLAB_SECTORS fell below O.3 floor (1)"                                                           // | || [O.4.2] ERR_SL  ||
#endif                                                                                                               // | || [O.4.2] END_CSL ||
#if (OMNI_FS_SLAB_SECTORS > OMNI_FS_SLAB_SECTORS_MAX_ABS)                                                            // | || [O.4.2] CLM_SH  ||
#error "O.4 OMNI_FS_SLAB_SECTORS exceeded O.3 ceiling (64)"                                                          // | || [O.4.2] ERR_SH  ||
#endif                                                                                                               // | || [O.4.2] END_CSH ||
// || | ---[ O.4.3: Twin-Rail Enums & Portable Zero-Pad 64B/32B/8B/20B Sector PODs ]----------------------------------- | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Orthogonal 2-bit provenance bitmask (FALLBACK=0, CONFIG=1, DATA=2, CONFIG_DATA=3). */                     // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_fs_sector_source OMNI_ENUM_U32 {                                                               // | || [O.4.3] EN_SRC  ||
  OMNI_FS_SECTOR_SRC_FALLBACK = 0,    /**< Pure O.4.2 survival fallback (0:AWAIT). */                                // | || [O.4.3] SRC_FLB ||
  OMNI_FS_SECTOR_SRC_CONFIG = 1,      /**< Config bit: header/-D or config/ (0:AWAIT). */                            // | || [O.4.3] SRC_CFG ||
  OMNI_FS_SECTOR_SRC_DATA = 2,        /**< Data bit: caller or data/abi/ payload. */                                 // | || [O.4.3] SRC_DAT ||
  OMNI_FS_SECTOR_SRC_CONFIG_DATA = 3  /**< Combined CONFIG|DATA overlay (0:AWAIT). */                                // | || [O.4.3] SRC_CFD ||
} omnicode_fs_sector_source_t;                                                                                       // | || [O.4.3] END_SRC ||
/** @brief Quad-state -SI control status for Floor 4B Leaf 1 fs/sector (+1/0/-1/-2). */                              // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_fs_sector_status {                                                                             // | || [O.4.3] EN_ST   ||
  OMNI_FS_SECTOR_PROCEED = 1,   /**< +1:PROCEED: 512B align, CRC-32C SB or Merkle CoW ok. */                         // | || [+1] PROCEED    ||
  OMNI_FS_SECTOR_AWAIT = 0,     /**< 0:AWAIT: Fallback, CoW rollback hold or narrow (0x038C). */                     // | || [0] AWAIT       ||
  OMNI_FS_SECTOR_ROLLBACK = -1, /**< -1:ROLLBACK: Align, slab, gen drift or cfg (0389..8B). */                       // | || [-1] ROLLBACK   ||
  OMNI_FS_SECTOR_HALT = -2      /**< NULL:HALT (-2): Void rev, bad CRC or chain breach (87..88). */                  // | || [NULL] HALT     ||
} omnicode_fs_sector_status_t;                                                                                       // | || [O.4.3] END_ST  ||
/** @brief Quad-state CPI- perceptual clarity rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                   // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_fs_sector_cpi_signal {                                                                         // | || [O.4.3] EN_CPI  ||
  OMNI_FS_SECTOR_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed sector & Merkle CoW ground. */                          // | || [+1] CPI_CLEAR  ||
  OMNI_FS_SECTOR_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on CoW rollback or narrow mode. */                     // | || [0] CPI_CATCH   ||
  OMNI_FS_SECTOR_CPI_THROW = -1, /**< -1:THROW: Kinetic throw on align/slab or gen drift. */                         // | || [-1] CPI_THROW  ||
  OMNI_FS_SECTOR_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed breaker on CRC/lock/void. */                       // | || [NULL] CPI_TRIP ||
} omnicode_fs_sector_cpi_signal_t;                                                                                   // | || [O.4.3] END_CPI ||
/** @brief Portable 64B VFS5 superblock POD (8B align, 0 pad, CRC-32C over bytes 0..59). */                          // | || [O.4.3] DOC_SB  ||
typedef struct omnicode_fs_superblock {                                                                              // | || [O.4.3] STR_SB  ||
  uint64_t total_sectors;    /**< Total 512B sectors in passive volume (bytes 0..7). */                              // | || [POD] SB_TOT    ||
  uint64_t root_lba;         /**< Active Merkle root LBA (< total_sectors, bytes 8..15). */                          // | || [POD] SB_LBA    ||
  uint64_t root_merkle_hash; /**< Current FNV-1a64 root Merkle digest (bytes 16..23). */                             // | || [POD] SB_MRK    ||
  uint64_t generation;       /**< Monotonic CoW generation counter (bytes 24..31). */                                // | || [POD] SB_GEN    ||
  uint64_t volume_uuid_lo;   /**< Deterministic volume ID low 64 bits (bytes 32..39). */                             // | || [POD] SB_ULO    ||
  uint64_t volume_uuid_hi;   /**< Deterministic volume ID high 64 bits (bytes 40..47). */                            // | || [POD] SB_UHI    ||
  uint32_t magic;            /**< ASCII magic "VFS5" = 0x56465335 (bytes 48..51). */                                 // | || [POD] SB_MAG    ||
  uint16_t interface_rev;    /**< Interface rev pinned at 5 (bytes 52..53). */                                       // | || [POD] SB_REV    ||
  uint16_t sector_bytes;     /**< Sector width pinned at 512 (bytes 54..55). */                                      // | || [POD] SB_SEC    ||
  uint16_t slab_sectors;     /**< Sectors per slab in [1..64] (default 8, bytes 56..57). */                          // | || [POD] SB_SLB    ||
  uint16_t flags;            /**< Passive superblock flags (must keep high bits 0, bytes 58..59). */                 // | || [POD] SB_FLG    ||
  uint32_t crc32c;           /**< Castagnoli CRC-32C over bytes 0..59 (bytes 60..63). */                             // | || [POD] SB_CRC    ||
} omnicode_fs_superblock_t;                                                                                        // ==| || [POD] END_SB    ||
/** @brief Portable 32B FNV-1a64 Merkle CoW node pointer POD (8B align, 0 pad). */                                   // | || [O.4.3] DOC_MK  ||
typedef struct omnicode_fs_merkle_ptr {                                                                              // | || [O.4.3] STR_MK  ||
  uint64_t lba;         /**< Logical 512B block address of this CoW generation (bytes 0..7). */                      // | || [POD] MK_LBA    ||
  uint64_t generation;  /**< Monotonic generation counter (n -> n+1, bytes 8..15). */                                // | || [POD] MK_GEN    ||
  uint64_t parent_hash; /**< Previous generation self_hash (0 at genesis gen 0, bytes 16..23). */                    // | || [POD] MK_PAR    ||
  uint64_t self_hash;   /**< FNV-1a64(parent_hash || lba || generation || payload, 24..31). */                       // | || [POD] MK_SLF    ||
} omnicode_fs_merkle_ptr_t;                                                                                        // ==| || [POD] END_MK    ||
/** @brief Stack-only 8B POD Leaf 1 fs/sector policy card (2B align, 0 pad). */                                      // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_fs_sector_cfg {                                                                              // | || [O.4.3] STR_CFG ||
  uint16_t interface_rev; /**< Interface rev pinned at 5 (bytes 0..1). */                                            // | || [POD] REV       ||
  uint16_t sector_bytes;  /**< Immutable 512B sector width pin (bytes 2..3). */                                      // | || [POD] SEC_512   ||
  uint8_t mode_mask;      /**< Mode lane mask (0x08..0x0F; bit 3 SEAL_LOCK, byte 4). */                              // | || [POD] MODE_MSK  ||
  uint8_t slab_sectors;   /**< Sectors per slab in [1..64] (default 8, byte 5). */                                   // | || [POD] SLB_SEC   ||
  uint8_t reserved[2];    /**< Zero-initialized ABI pad bytes (must stay 0, bytes 6..7). */                          // | || [POD] PAD_ZERO  ||
} omnicode_fs_sector_cfg_t;                                                                                        // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 1 posture & 0x03 baton. */                                   // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_fs_sector_flight_card {                                                                      // | || [O.4.3] STR_FC  ||
  uint32_t interface_rev; /**< Interface rev pinned to 5 (bytes 0..3). */                                            // | || [FC] REV        ||
  uint16_t sector_bytes;  /**< Resolved sector width (512, bytes 4..5). */                                           // | || [FC] SEC_512    ||
  uint16_t last_err;      /**< Diagnostic error code (0 or 0x0387..0x038C, bytes 6..7). */                           // | || [FC] LAST_ERR   ||
  uint8_t mode_mask;      /**< Resolved 4-lane mode mask (0x08..0x0F, byte 8). */                                    // | || [FC] MODE_MSK   ||
  uint8_t slab_sectors;   /**< Resolved sectors per slab (8, byte 9). */                                             // | || [FC] SLB_SEC    ||
  uint8_t source;         /**< Provenance omnicode_fs_sector_source_t (0..3, byte 10). */                            // | || [FC] SOURCE     ||
  uint8_t commit_ok;      /**< Commit gate latch (1 = committed, 0 = refused, byte 11). */                           // | || [FC] COMMIT     ||
  int8_t sec1_verify;     /**< Section 1 Always-Pass T4 signal (byte 12). */                                         // | || [FC] SEC1       ||
  int8_t sec2_validate;   /**< Section 2 Never-Fail T4 signal (byte 13). */                                          // | || [FC] SEC2       ||
  int8_t sec3_triad;      /**< Section 3 Triad Gate T4 signal (byte 14). */                                          // | || [FC] SEC3       ||
  int8_t sec4_emerge;     /**< Section 4 Emergence T4 signal (byte 15). */                                           // | || [FC] SEC4       ||
  int8_t macro_cpi;       /**< Macro CPI- clarity (+1/0/-1/-2, byte 16). */                                          // | || [FC] MACRO_CPI  ||
  int8_t micro_si;        /**< Micro -SI execution control (+1/0/-1/-2, byte 17). */                                 // | || [FC] MICRO_SI   ||
  int8_t final_t4;        /**< Twin-rail composite verdict (byte 18). */                                             // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;     /**< Cumulative Floor 4B baton (0x03 on commit, else 0, byte 19). */                       // | || [FC] BATON_MSK  ||
} omnicode_fs_sector_flight_card_t;                                                                                // ==| || [FC] END_FC     ||
/** @brief Internal short aliases for single-line default & fallback policy initializers. */                         // | || [O.4.3] DOC_INI ||
#define OMNI_FS_R ((uint16_t)OMNI_FS_SECTOR_AXIOM_REV)                                                               // | || [O.4.3] FS_R    ||
#define OMNI_FS_B ((uint16_t)OMNI_FS_SECTOR_BYTES)                                                                   // | || [O.4.3] FS_B    ||
#define OMNI_FS_M ((uint8_t)OMNI_FS_SECTOR_DEF_MODE_MASK)                                                            // | || [O.4.3] FS_M    ||
#define OMNI_FS_S ((uint8_t)OMNI_FS_SLAB_SECTORS)                                                                    // | || [O.4.3] FS_S    ||
#define OMNI_FS_SECTOR_DEFAULT_CFG {OMNI_FS_R, OMNI_FS_B, OMNI_FS_M, OMNI_FS_S, {0U, 0U}}                            // | || [O.4.3] DFLT_CF ||
#define OMNI_FS_FB ((uint16_t)OMNI_FS_SECTOR_BYTES_ABS)                                                              // | || [O.4.3] FS_FB   ||
#define OMNI_FS_FM ((uint8_t)OMNI_FS_SECTOR_MODE_ALL)                                                                // | || [O.4.3] FS_FM   ||
#define OMNI_FS_FS ((uint8_t)OMNI_FS_SLAB_SECTORS_DEF)                                                               // | || [O.4.3] FS_FS   ||
#define OMNI_FS_SECTOR_FALLBACK_CFG {OMNI_FS_R, OMNI_FS_FB, OMNI_FS_FM, OMNI_FS_FS, {0U, 0U}}                        // | || [O.4.3] FLBK_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & O.6: Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - + || [O.5/O.6] Z=-1  ||
// ||   : For Everyday Builders: Keeps storage aligned on 512-byte blocks, checks the 64-byte volume seal with CRC-32C, : || [O.5] HUMAN     ||
// ||   :   and chains every copy-on-write update so broken writes roll back cleanly to the previous healthy state.     : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure freestanding Leaf 1 (0x02->0x03) over fs/types.h, integrity/fnv.h  : || [O.5] ENGINE    ||
// ||   :   and integrity/crc.h pinning 64B VFS5 superblocks, 32B Merkle CoW pointers & 0x0387..0x038C ahead of ofd.h.  : || [O.5] ENGINE+   ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Sector Align, VFS5 Superblock & Merkle CoW| [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Sector & VFS5 Superblock | [B.2] Merkle CoW Engine | [B.3] T4 Policy | [B.4] WHY    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header            : Pure header-only Floor 4B Leaf 1 sector, CRC-32C superblock & Merkle CoW ABI.  | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Sector & SB : 512B alignment/bounds check + 64B VFS5 superblock CRC-32C seal & verify.       | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Merkle CoW  : FNV-1a64 Merkle node hashing, CoW advance (gen+1), step verify & rollback.     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   T4 Policy   : Default/fallback 8B cfg, meet-lattice, CPI<->SI & Null-Sink resolver.          | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY    : Everyday + Systems summary & @body_contract (subsystems=3, no_leak=true).      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] 512B Sector Alignment & 64B VFS5 CRC-32C Superblock Seal/Verify | Z=0 SECTOR_SB ]-------------+ || [B.1] SECTOR_SB ||
// || | DOC: WHAT - Checks 512B sector/LBA bounds & seals/verifies 64B VFS5 superblocks via Castagnoli CRC-32C.         | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Rejects unaligned offsets (0x0389) & traps 1-bit superblock corruption with NULL:HALT (0x0388).     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 dogfoods omni_add_u64_checked + omni_crc32c over bytes 0..59 of omnicode_fs_superblock_t.     | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: 512B Sector Alignment Check & 64B VFS5 Superblock CRC-32C Engine ]--------------------------------- | || [B.1.1] SB_FN   ||
/** @brief Check 512B alignment, non-zero span & total_sectors LBA bounds (0x0389 on fault). */                      // | || [B.1.1] DOC_AL  ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status omni_fs_sector_align_check(                              // | || [B.1.1] FN_AL1  ||
    uint64_t byte_off, uint64_t byte_len, uint64_t total_sectors,                                                    // | || [B.1.1] FN_AL2  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_AL3  ||
  const uint64_t sec = (uint64_t)OMNI_FS_SECTOR_BYTES_ABS;                                                           // | || [B.1.1] AL_SEC  ||
  uint64_t end_off = 0ULL;                                                                                           // | || [B.1.1] AL_END  ||
  if ((byte_len == 0ULL) || (total_sectors == 0ULL)                                                                  // | || [B.1.1] AL_C1   ||
      || ((byte_off & (sec - 1ULL)) != 0ULL) || ((byte_len & (sec - 1ULL)) != 0ULL)) {                               // | || [B.1.1] AL_C2   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_ALIGN_OR_SLAB; }                             // | || [B.1.1] AL_CE   ||
    return OMNI_FS_SECTOR_ROLLBACK;                                                                                  // | || [B.1.1] AL_CR   ||
  }                                                                                                                  // | || [B.1.1] AL_EC   ||
  if ((omni_add_u64_checked(byte_off, byte_len, &end_off) != OMNI_BITS_PROCEED)                                      // | || [B.1.1] AL_OV1  ||
      || ((end_off / sec) > total_sectors)) {                                                                        // | || [B.1.1] AL_OV2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_ALIGN_OR_SLAB; }                             // | || [B.1.1] AL_OE   ||
    return OMNI_FS_SECTOR_ROLLBACK;                                                                                  // | || [B.1.1] AL_OR   ||
  }                                                                                                                  // | || [B.1.1] AL_EO   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] AL_E0   ||
  return OMNI_FS_SECTOR_PROCEED;                                                                                   // ==| || [B.1.1] AL_OK   ||
}                                                                                                                    // | || [B.1.1] END_AL  ||
/** @brief Convert LBA to checked byte offset (< total_sectors; 0x0389 on OOB/overflow). */                          // | || [B.1.1] DOC_LB  ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status omni_fs_lba_to_bytes_checked(                            // | || [B.1.1] FN_LB1  ||
    uint64_t lba, uint64_t total_sectors, uint64_t *OMNI_RESTRICT out_bytes,                                         // | || [B.1.1] FN_LB2  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_LB3  ||
  uint64_t bytes = 0ULL;                                                                                             // | || [B.1.1] LB_BY   ||
  if (out_bytes == OMNI_NULL) {                                                                                      // | || [B.1.1] LB_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_CFG_CORRIDOR; }                              // | || [B.1.1] LB_NE   ||
    return OMNI_FS_SECTOR_ROLLBACK;                                                                                  // | || [B.1.1] LB_NR   ||
  }                                                                                                                  // | || [B.1.1] LB_ENL  ||
  if ((total_sectors == 0ULL) || (lba >= total_sectors)                                                              // | || [B.1.1] LB_C1   ||
      || (omni_mul_u64_checked(lba, (uint64_t)OMNI_FS_SECTOR_BYTES_ABS, &bytes)                                      // | || [B.1.1] LB_C2A  ||
          != OMNI_BITS_PROCEED)) {                                                                                   // | || [B.1.1] LB_C2B  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_ALIGN_OR_SLAB; }                             // | || [B.1.1] LB_CE   ||
    return OMNI_FS_SECTOR_ROLLBACK;                                                                                  // | || [B.1.1] LB_CR   ||
  }                                                                                                                  // | || [B.1.1] LB_EC   ||
  *out_bytes = bytes;                                                                                                // | || [B.1.1] LB_WR   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] LB_E0   ||
  return OMNI_FS_SECTOR_PROCEED;                                                                                   // ==| || [B.1.1] LB_OK   ||
}                                                                                                                    // | || [B.1.1] END_LB  ||
/** @brief Round byte_len up to 512B sector count via checked u64 addition (0x0389 overflow). */                     // | || [B.1.1] DOC_BC  ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status omni_fs_bytes_to_sectors_ceil(                           // | || [B.1.1] FN_BC1  ||
    uint64_t byte_len, uint64_t *OMNI_RESTRICT out_sectors,                                                          // | || [B.1.1] FN_BC2  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_BC3  ||
  const uint64_t sec = (uint64_t)OMNI_FS_SECTOR_BYTES_ABS;                                                           // | || [B.1.1] BC_SEC  ||
  uint64_t padded = 0ULL;                                                                                            // | || [B.1.1] BC_PAD  ||
  if (out_sectors == OMNI_NULL) {                                                                                    // | || [B.1.1] BC_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_CFG_CORRIDOR; }                              // | || [B.1.1] BC_NE   ||
    return OMNI_FS_SECTOR_ROLLBACK;                                                                                  // | || [B.1.1] BC_NR   ||
  }                                                                                                                  // | || [B.1.1] BC_ENL  ||
  if (byte_len == 0ULL) {                                                                                            // | || [B.1.1] BC_Z0   ||
    *out_sectors = 0ULL;                                                                                             // | || [B.1.1] BC_ZW   ||
    if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                     // | || [B.1.1] BC_ZE   ||
    return OMNI_FS_SECTOR_PROCEED;                                                                                   // | || [B.1.1] BC_ZR   ||
  }                                                                                                                  // | || [B.1.1] BC_EZ0  ||
  if (omni_add_u64_checked(byte_len, sec - 1ULL, &padded) != OMNI_BITS_PROCEED) {                                    // | || [B.1.1] BC_OV   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_ALIGN_OR_SLAB; }                             // | || [B.1.1] BC_OE   ||
    return OMNI_FS_SECTOR_ROLLBACK;                                                                                  // | || [B.1.1] BC_OR   ||
  }                                                                                                                  // | || [B.1.1] BC_EOV  ||
  *out_sectors = padded / sec;                                                                                       // | || [B.1.1] BC_WR   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] BC_E0   ||
  return OMNI_FS_SECTOR_PROCEED;                                                                                   // ==| || [B.1.1] BC_OK   ||
}                                                                                                                    // | || [B.1.1] END_BC  ||
/** @brief Internal structural check for 64B VFS5 superblock header fields before CRC-32C. */                        // | || [B.1.1] DOC_SH  ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status omni_fs_superblock_header_ok_(                           // | || [B.1.1] FN_SH1  ||
    const omnicode_fs_superblock_t *sb, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                             // | || [B.1.1] FN_SH2  ||
  if (sb == OMNI_NULL) {                                                                                             // | || [B.1.1] SH_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_CFG_CORRIDOR; }                              // | || [B.1.1] SH_NE   ||
    return OMNI_FS_SECTOR_ROLLBACK;                                                                                  // | || [B.1.1] SH_NR   ||
  }                                                                                                                  // | || [B.1.1] SH_ENL  ||
  if ((sb->interface_rev == OMNI_FS_SECTOR_VOID_REV0)                                                                // | || [B.1.1] SH_VR1  ||
      || (sb->interface_rev == OMNI_FS_SECTOR_VOID_REV16)) {                                                         // | || [B.1.1] SH_VR2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_VOID_REV; }                                  // | || [B.1.1] SH_VE   ||
    return OMNI_FS_SECTOR_HALT;                                                                                      // | || [B.1.1] SH_VH   ||
  }                                                                                                                  // | || [B.1.1] SH_EVR  ||
  if ((sb->magic != (uint32_t)OMNI_FS_VFS_MAGIC)                                                                     // | || [B.1.1] SH_MG1  ||
      || (sb->interface_rev != (uint16_t)OMNI_FS_SECTOR_INTERFACE_REV)) {                                            // | || [B.1.1] SH_MG2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_SEAL_OR_LOCK; }                              // | || [B.1.1] SH_ME   ||
    return OMNI_FS_SECTOR_HALT;                                                                                      // | || [B.1.1] SH_MH   ||
  }                                                                                                                  // | || [B.1.1] SH_EMG  ||
  if ((sb->sector_bytes != (uint16_t)OMNI_FS_SECTOR_BYTES_ABS)                                                       // | || [B.1.1] SH_S1   ||
      || (sb->slab_sectors < (uint16_t)OMNI_FS_SLAB_SECTORS_MIN_ABS)                                                 // | || [B.1.1] SH_S2   ||
      || (sb->slab_sectors > (uint16_t)OMNI_FS_SLAB_SECTORS_MAX_ABS)                                                 // | || [B.1.1] SH_S3   ||
      || (sb->total_sectors == 0ULL) || (sb->root_lba >= sb->total_sectors)) {                                       // | || [B.1.1] SH_S4   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_ALIGN_OR_SLAB; }                             // | || [B.1.1] SH_SE   ||
    return OMNI_FS_SECTOR_ROLLBACK;                                                                                  // | || [B.1.1] SH_SR   ||
  }                                                                                                                  // | || [B.1.1] SH_ES   ||
  return OMNI_FS_SECTOR_PROCEED;                                                                                   // ==| || [B.1.1] SH_OK   ||
}                                                                                                                    // | || [B.1.1] END_SH  ||
/** @brief Seal 64B VFS5 superblock by computing Castagnoli CRC-32C over bytes 0..59. */                             // | || [B.1.1] DOC_SS  ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status omni_fs_superblock_seal(                                 // | || [B.1.1] FN_SS1  ||
    omnicode_fs_superblock_t *OMNI_RESTRICT sb, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                     // | || [B.1.1] FN_SS2  ||
  const enum omnicode_fs_sector_status hst = omni_fs_superblock_header_ok_(sb, out_err);                             // | || [B.1.1] SS_CHK  ||
  if (hst != OMNI_FS_SECTOR_PROCEED) { return hst; }                                                                 // | || [B.1.1] SS_RET  ||
  sb->crc32c = omni_crc32c((const void *)sb, (size_t)OMNI_FS_SUPERBLOCK_CRC_OFFSET);                                 // | || [B.1.1] SS_CRC  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] SS_E0   ||
  return OMNI_FS_SECTOR_PROCEED;                                                                                   // ==| || [B.1.1] SS_OK   ||
}                                                                                                                    // | || [B.1.1] END_SS  ||
/** @brief Verify 64B VFS5 superblock CRC-32C (1-bit flip -> NULL:HALT 0x0388, zero mutation). */                    // | || [B.1.1] DOC_SV  ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status omni_fs_superblock_verify(                               // | || [B.1.1] FN_SV1  ||
    const omnicode_fs_superblock_t *sb, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                             // | || [B.1.1] FN_SV2  ||
  const enum omnicode_fs_sector_status hst = omni_fs_superblock_header_ok_(sb, out_err);                             // | || [B.1.1] SV_CHK  ||
  uint32_t want = 0U;                                                                                                // | || [B.1.1] SV_WNT  ||
  if (hst != OMNI_FS_SECTOR_PROCEED) { return hst; }                                                                 // | || [B.1.1] SV_RET  ||
  want = omni_crc32c((const void *)sb, (size_t)OMNI_FS_SUPERBLOCK_CRC_OFFSET);                                       // | || [B.1.1] SV_CRC  ||
  if (want != sb->crc32c) {                                                                                          // | || [B.1.1] SV_BAD  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_SEAL_OR_LOCK; }                              // | || [B.1.1] SV_BE   ||
    return OMNI_FS_SECTOR_HALT;                                                                                      // | || [B.1.1] SV_BH   ||
  }                                                                                                                  // | || [B.1.1] SV_EBD  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] SV_E0   ||
  return OMNI_FS_SECTOR_PROCEED;                                                                                   // ==| || [B.1.1] SV_OK   ||
}                                                                                                                    // | || [B.1.1] END_SV  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> 32B FNV-1a64 Merkle CoW Chain Advance, Verify & Rollback | Z=0 MERKLE ]---------------------+ || [B.2] MERKLE    ||
// || | DOC: WHAT - Hashes Merkle nodes with LE FNV-1a64, advances CoW generations, verifies steps & rolls back.        | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents in-place overwrite corruption, skipped generations (0x038A) & hash tampering (0x0388).     | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 chains omni_fnv1a64_u64_le across parent_hash, lba, generation & payload digest cleanly.      | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: FNV-1a64 Merkle Node Hasher, CoW Advance, Step Verify & Rollback ]--------------------------------- | || [B.2.1] MRK_FN  ||
/** @brief Compute deterministic LE FNV-1a64 Merkle node digest over parent/lba/gen/payload. */                      // | || [B.2.1] DOC_MH  ||
OMNI_NODISCARD static inline uint64_t omni_fs_merkle_hash_node(                                                      // | || [B.2.1] FN_MH1  ||
    uint64_t parent_hash, uint64_t lba,                                                                              // | || [B.2.1] FN_MH2  ||
    uint64_t generation, uint64_t payload_digest) OMNI_NOEXCEPT {                                                    // | || [B.2.1] FN_MH3  ||
  uint64_t h = omni_fnv1a64_init();                                                                                  // | || [B.2.1] MH_INI  ||
  h = omni_fnv1a64_u64_le(h, parent_hash);                                                                           // | || [B.2.1] MH_PAR  ||
  h = omni_fnv1a64_u64_le(h, lba);                                                                                   // | || [B.2.1] MH_LBA  ||
  h = omni_fnv1a64_u64_le(h, generation);                                                                            // | || [B.2.1] MH_GEN  ||
  h = omni_fnv1a64_u64_le(h, payload_digest);                                                                        // | || [B.2.1] MH_PLD  ||
  return h;                                                                                                        // ==| || [B.2.1] MH_RET  ||
}                                                                                                                    // | || [B.2.1] END_MH  ||
/** @brief Advance 32B Merkle CoW pointer to fresh LBA & generation + 1 chaining FNV-1a64. */                        // | || [B.2.1] DOC_MA  ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status omni_fs_merkle_cow_advance(                              // | || [B.2.1] FN_MA1  ||
    const omnicode_fs_merkle_ptr_t *prev, uint64_t new_lba, uint64_t payload_digest,                                 // | || [B.2.1] FN_MA2  ||
    omnicode_fs_merkle_ptr_t *OMNI_RESTRICT out_next,                                                                // | || [B.2.1] FN_MA3  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_MA4  ||
  uint64_t next_gen = 0ULL;                                                                                          // | || [B.2.1] MA_NG   ||
  if ((prev == OMNI_NULL) || (out_next == OMNI_NULL)) {                                                              // | || [B.2.1] MA_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_CFG_CORRIDOR; }                              // | || [B.2.1] MA_NE   ||
    return OMNI_FS_SECTOR_ROLLBACK;                                                                                  // | || [B.2.1] MA_NR   ||
  }                                                                                                                  // | || [B.2.1] MA_ENL  ||
  if ((new_lba == prev->lba)                                                                                         // | || [B.2.1] MA_LB1  ||
      || (omni_add_u64_checked(prev->generation, 1ULL, &next_gen) != OMNI_BITS_PROCEED)) {                           // | || [B.2.1] MA_LB2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_MERKLE_GEN; }                                // | || [B.2.1] MA_LE   ||
    return OMNI_FS_SECTOR_ROLLBACK;                                                                                  // | || [B.2.1] MA_LR   ||
  }                                                                                                                  // | || [B.2.1] MA_ELB  ||
  out_next->lba = new_lba;                                                                                           // | || [B.2.1] MA_WL   ||
  out_next->generation = next_gen;                                                                                   // | || [B.2.1] MA_WG   ||
  out_next->parent_hash = prev->self_hash;                                                                           // | || [B.2.1] MA_WP   ||
  out_next->self_hash = omni_fs_merkle_hash_node(                                                                    // | || [B.2.1] MA_WS1  ||
      prev->self_hash, new_lba, next_gen, payload_digest);                                                           // | || [B.2.1] MA_WS2  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] MA_E0   ||
  return OMNI_FS_SECTOR_PROCEED;                                                                                   // ==| || [B.2.1] MA_OK   ||
}                                                                                                                    // | || [B.2.1] END_MA  ||
/** @brief Verify CoW step (gen+1, parent_hash -> 0x038A on drift; self_hash -> 0x0388 HALT). */                     // | || [B.2.1] DOC_MV  ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status omni_fs_merkle_cow_verify_step(                          // | || [B.2.1] FN_MV1  ||
    const omnicode_fs_merkle_ptr_t *prev, const omnicode_fs_merkle_ptr_t *next,                                      // | || [B.2.1] FN_MV2  ||
    uint64_t payload_digest, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                        // | || [B.2.1] FN_MV3  ||
  uint64_t exp_gen = 0ULL;                                                                                           // | || [B.2.1] MV_EG   ||
  uint64_t exp_hash = 0ULL;                                                                                          // | || [B.2.1] MV_EH   ||
  if ((prev == OMNI_NULL) || (next == OMNI_NULL)) {                                                                  // | || [B.2.1] MV_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_CFG_CORRIDOR; }                              // | || [B.2.1] MV_NE   ||
    return OMNI_FS_SECTOR_ROLLBACK;                                                                                  // | || [B.2.1] MV_NR   ||
  }                                                                                                                  // | || [B.2.1] MV_ENL  ||
  if ((omni_add_u64_checked(prev->generation, 1ULL, &exp_gen) != OMNI_BITS_PROCEED)                                  // | || [B.2.1] MV_G1   ||
      || (next->generation != exp_gen) || (next->parent_hash != prev->self_hash)                                     // | || [B.2.1] MV_G2   ||
      || (next->lba == prev->lba)) {                                                                                 // | || [B.2.1] MV_G3   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_MERKLE_GEN; }                                // | || [B.2.1] MV_GE   ||
    return OMNI_FS_SECTOR_ROLLBACK;                                                                                  // | || [B.2.1] MV_GR   ||
  }                                                                                                                  // | || [B.2.1] MV_EG2  ||
  exp_hash = omni_fs_merkle_hash_node(                                                                               // | || [B.2.1] MV_HS1  ||
      next->parent_hash, next->lba, next->generation, payload_digest);                                               // | || [B.2.1] MV_HS2  ||
  if (next->self_hash != exp_hash) {                                                                                 // | || [B.2.1] MV_HBD  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_SEAL_OR_LOCK; }                              // | || [B.2.1] MV_HE   ||
    return OMNI_FS_SECTOR_HALT;                                                                                      // | || [B.2.1] MV_HH   ||
  }                                                                                                                  // | || [B.2.1] MV_EHB  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] MV_E0   ||
  return OMNI_FS_SECTOR_PROCEED;                                                                                   // ==| || [B.2.1] MV_OK   ||
}                                                                                                                    // | || [B.2.1] END_MV  ||
/** @brief Roll back CoW pointer from curr -> prev calmly (0:AWAIT 0x038C on clean revert). */                       // | || [B.2.1] DOC_MR  ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status omni_fs_merkle_cow_rollback(                             // | || [B.2.1] FN_MR1  ||
    const omnicode_fs_merkle_ptr_t *prev, const omnicode_fs_merkle_ptr_t *curr,                                      // | || [B.2.1] FN_MR2  ||
    omnicode_fs_merkle_ptr_t *OMNI_RESTRICT out_restored,                                                            // | || [B.2.1] FN_MR3  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_MR4  ||
  uint64_t exp_gen = 0ULL;                                                                                           // | || [B.2.1] MR_EG   ||
  if ((prev == OMNI_NULL) || (curr == OMNI_NULL) || (out_restored == OMNI_NULL)) {                                   // | || [B.2.1] MR_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_CFG_CORRIDOR; }                              // | || [B.2.1] MR_NE   ||
    return OMNI_FS_SECTOR_ROLLBACK;                                                                                  // | || [B.2.1] MR_NR   ||
  }                                                                                                                  // | || [B.2.1] MR_ENL  ||
  if ((omni_add_u64_checked(prev->generation, 1ULL, &exp_gen) != OMNI_BITS_PROCEED)                                  // | || [B.2.1] MR_G1   ||
      || (curr->generation != exp_gen) || (curr->parent_hash != prev->self_hash)) {                                  // | || [B.2.1] MR_G2   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_MERKLE_GEN; }                                // | || [B.2.1] MR_GE   ||
    return OMNI_FS_SECTOR_ROLLBACK;                                                                                  // | || [B.2.1] MR_GR   ||
  }                                                                                                                  // | || [B.2.1] MR_EG2  ||
  *out_restored = *prev;                                                                                             // | || [B.2.1] MR_WR   ||
  if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_AWAIT_HOLD; }                                  // | || [B.2.1] MR_EAW  ||
  return OMNI_FS_SECTOR_AWAIT;                                                                                     // ==| || [B.2.1] MR_OK   ||
}                                                                                                                    // | || [B.2.1] END_MR  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Policy Resolver, Provenance Helpers & Twin-Rail Bridges | Z=0 POLICY ]------------------------+ || [B.3] POLICY    ||
// || | DOC: WHAT - Exposes default/fallback cfg, Null-Sink-Dominant resolver & CPI-<->-SI bridges for Leaf 1.          | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK > AWAIT > PROCEED lattice cleanly across Leaf 1 config resolution.         | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 supplies defaults + provenance; B.3.2 validates/resolves 8B policy PODs cleanly.              | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Defaults, Provenance Helpers & Twin-Rail Bridges ]------------------------------------------------- | || [B.3.1] HELPERS ||
/** @brief Return compiled active 8B Leaf 1 fs/sector policy card. */                                                // | || [B.3.1] DOC_DC  ||
OMNI_NODISCARD static inline omnicode_fs_sector_cfg_t                                                                // | || [B.3.1] FN_DC0  ||
omni_fs_sector_default_cfg(void) OMNI_NOEXCEPT {                                                                     // | || [B.3.1] FN_DC   ||
  const omnicode_fs_sector_cfg_t c = OMNI_FS_SECTOR_DEFAULT_CFG;                                                     // | || [B.3.1] DC_C    ||
  return c;                                                                                                        // ==| || [B.3.1] DC_RET  ||
}                                                                                                                    // | || [B.3.1] END_DC  ||
/** @brief Return pure un-overridden 8B Leaf 1 survival fallback policy card. */                                     // | || [B.3.1] DOC_FC  ||
OMNI_NODISCARD static inline omnicode_fs_sector_cfg_t                                                                // | || [B.3.1] FN_FC0  ||
omni_fs_sector_fallback_cfg(void) OMNI_NOEXCEPT {                                                                    // | || [B.3.1] FN_FC   ||
  const omnicode_fs_sector_cfg_t c = OMNI_FS_SECTOR_FALLBACK_CFG;                                                    // | || [B.3.1] FC_C    ||
  return c;                                                                                                        // ==| || [B.3.1] FC_RET  ||
}                                                                                                                    // | || [B.3.1] END_FC  ||
/** @brief Combine two Leaf 1 T4 statuses via meet-semilattice (-2 < -1 < 0 < +1). */                                // | || [B.3.1] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status omni_fs_sector_t4_meet(                                  // | || [B.3.1] FN_MT   ||
    enum omnicode_fs_sector_status a, enum omnicode_fs_sector_status b) OMNI_NOEXCEPT {                              // | || [B.3.1] ARG_MT  ||
  return OMNI_CATCH_OR(a < b, a, b);                                                                               // ==| || [B.3.1] MT_RET  ||
}                                                                                                                    // | || [B.3.1] END_MT  ||
/** @brief Project Macro CPI- signal onto Micro -SI control floor. */                                                // | || [B.3.1] DOC_CS  ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status omni_fs_sector_cpi_to_si(                                // | || [B.3.1] FN_CS   ||
    enum omnicode_fs_sector_cpi_signal cpi) OMNI_NOEXCEPT {                                                          // | || [B.3.1] ARG_CS  ||
  if (cpi == OMNI_FS_SECTOR_CPI_TRIP) { return OMNI_FS_SECTOR_HALT; }                                                // | || [B.3.1] CS_TRP  ||
  if (cpi == OMNI_FS_SECTOR_CPI_THROW) { return OMNI_FS_SECTOR_ROLLBACK; }                                           // | || [B.3.1] CS_THW  ||
  if (cpi == OMNI_FS_SECTOR_CPI_CATCH) { return OMNI_FS_SECTOR_AWAIT; }                                              // | || [B.3.1] CS_CAT  ||
  return OMNI_FS_SECTOR_PROCEED;                                                                                   // ==| || [B.3.1] CS_CLR  ||
}                                                                                                                    // | || [B.3.1] END_CS  ||
/** @brief Derive Macro CPI- ground clarity from section ground status + config provenance. */                       // | || [B.3.1] DOC_MG  ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_cpi_signal                                                      // | || [B.3.1] FN_MG0  ||
omni_fs_sector_macro_from_ground(enum omnicode_fs_sector_status ground) OMNI_NOEXCEPT {                              // | || [B.3.1] FN_MG   ||
  if (ground == OMNI_FS_SECTOR_HALT) { return OMNI_FS_SECTOR_CPI_TRIP; }                                             // | || [B.3.1] MG_HLT  ||
  if (ground == OMNI_FS_SECTOR_ROLLBACK) { return OMNI_FS_SECTOR_CPI_THROW; }                                        // | || [B.3.1] MG_RBK  ||
  if ((ground == OMNI_FS_SECTOR_AWAIT) || (OMNI_FS_SECTOR_CFG_INJECTED > 0)) {                                       // | || [B.3.1] MG_CAT  ||
    return OMNI_FS_SECTOR_CPI_CATCH;                                                                                 // | || [B.3.1] MG_CR   ||
  }                                                                                                                  // | || [B.3.1] MG_EC   ||
  return OMNI_FS_SECTOR_CPI_CLEAR;                                                                                 // ==| || [B.3.1] MG_OK   ||
}                                                                                                                    // | || [B.3.1] END_MG  ||
/** @brief Provenance tag classifiers (valid, fallback, config bit, data bit). */                                    // | || [B.3.1] DOC_PR  ||
OMNI_NODISCARD static inline bool omni_fs_sector_source_is_valid(                                                    // | || [B.3.1] FN_SV   ||
    omnicode_fs_sector_source_t s) OMNI_NOEXCEPT {                                                                   // | || [B.3.1] ARG_SV  ||
  return (unsigned int)s <= (unsigned int)OMNI_FS_SECTOR_SRC_CONFIG_DATA;                                          // ==| || [B.3.1] SV_RET  ||
}                                                                                                                    // | || [B.3.1] END_SV  ||
OMNI_NODISCARD static inline bool omni_fs_sector_source_is_fallback(                                                 // | || [B.3.1] FN_SF   ||
    omnicode_fs_sector_source_t s) OMNI_NOEXCEPT { return s == OMNI_FS_SECTOR_SRC_FALLBACK; }                        // | || [B.3.1] SF_RET  ||
OMNI_NODISCARD static inline bool omni_fs_sector_source_has_config(                                                  // | || [B.3.1] FN_SC   ||
    omnicode_fs_sector_source_t s) OMNI_NOEXCEPT {                                                                   // | || [B.3.1] ARG_SC  ||
  return omni_fs_sector_source_is_valid(s) && (((unsigned int)s & 1U) != 0U);                                      // ==| || [B.3.1] SC_RET  ||
}                                                                                                                    // | || [B.3.1] END_SC  ||
OMNI_NODISCARD static inline bool omni_fs_sector_source_has_data(                                                    // | || [B.3.1] FN_SD   ||
    omnicode_fs_sector_source_t s) OMNI_NOEXCEPT {                                                                   // | || [B.3.1] ARG_SD  ||
  return (s == OMNI_FS_SECTOR_SRC_DATA) || (s == OMNI_FS_SECTOR_SRC_CONFIG_DATA);                                  // ==| || [B.3.1] SD_RET  ||
}                                                                                                                    // | || [B.3.1] END_SD  ||
// || | ---[ B.3.2: 8B Policy Validator & Null-Sink-Dominant Atomic Resolver ]----------------------------------------- | || [B.3.2] RESOLVE ||
/** @brief Validate 8B Leaf 1 fs/sector policy card (+1 PROCEED, 0 AWAIT, -1 ROLLBACK, -2 HALT). */                  // | || [B.3.2] DOC_VC  ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status omni_fs_sector_validate_cfg(                             // | || [B.3.2] FN_VC1  ||
    const omnicode_fs_sector_cfg_t *cfg, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                            // | || [B.3.2] FN_VC2  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.3.2] VC_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_CFG_CORRIDOR; }                              // | || [B.3.2] VC_NE   ||
    return OMNI_FS_SECTOR_ROLLBACK;                                                                                  // | || [B.3.2] VC_NR   ||
  }                                                                                                                  // | || [B.3.2] VC_EN   ||
  if ((cfg->interface_rev == OMNI_FS_SECTOR_VOID_REV0)                                                               // | || [B.3.2] VC_VR1  ||
      || (cfg->interface_rev == OMNI_FS_SECTOR_VOID_REV16)) {                                                        // | || [B.3.2] VC_VR2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_VOID_REV; }                                  // | || [B.3.2] VC_VE   ||
    return OMNI_FS_SECTOR_HALT;                                                                                      // | || [B.3.2] VC_VH   ||
  }                                                                                                                  // | || [B.3.2] VC_EV   ||
  if ((cfg->mode_mask & (uint8_t)OMNI_FS_SECTOR_MODE_SEAL_LOCK) == 0U) {                                             // | || [B.3.2] VC_LK1  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_SEAL_OR_LOCK; }                              // | || [B.3.2] VC_LE   ||
    return OMNI_FS_SECTOR_HALT;                                                                                      // | || [B.3.2] VC_LH   ||
  }                                                                                                                  // | || [B.3.2] VC_EL   ||
  if ((cfg->sector_bytes != (uint16_t)OMNI_FS_SECTOR_BYTES_ABS)                                                      // | || [B.3.2] VC_S1   ||
      || (cfg->slab_sectors < (uint8_t)OMNI_FS_SLAB_SECTORS_MIN_ABS)                                                 // | || [B.3.2] VC_S2   ||
      || (cfg->slab_sectors > (uint8_t)OMNI_FS_SLAB_SECTORS_MAX_ABS)) {                                              // | || [B.3.2] VC_S3   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_ALIGN_OR_SLAB; }                             // | || [B.3.2] VC_SE   ||
    return OMNI_FS_SECTOR_ROLLBACK;                                                                                  // | || [B.3.2] VC_SR   ||
  }                                                                                                                  // | || [B.3.2] VC_ES   ||
  if ((cfg->interface_rev != (uint16_t)OMNI_FS_SECTOR_INTERFACE_REV)                                                 // | || [B.3.2] VC_B1   ||
      || (cfg->mode_mask > (uint8_t)OMNI_FS_SECTOR_MODE_ALL)                                                         // | || [B.3.2] VC_B2   ||
      || (cfg->reserved[0] != 0U) || (cfg->reserved[1] != 0U)) {                                                     // | || [B.3.2] VC_B3   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_CFG_CORRIDOR; }                              // | || [B.3.2] VC_BE   ||
    return OMNI_FS_SECTOR_ROLLBACK;                                                                                  // | || [B.3.2] VC_BR   ||
  }                                                                                                                  // | || [B.3.2] VC_EB   ||
  if (cfg->mode_mask != (uint8_t)OMNI_FS_SECTOR_MODE_ALL) {                                                          // | || [B.3.2] VC_AW   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_AWAIT_HOLD; }                                // | || [B.3.2] VC_AE   ||
    return OMNI_FS_SECTOR_AWAIT;                                                                                     // | || [B.3.2] VC_AR   ||
  }                                                                                                                  // | || [B.3.2] VC_EA   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.3.2] VC_E0   ||
  return OMNI_FS_SECTOR_PROCEED;                                                                                   // ==| || [B.3.2] VC_OK   ||
}                                                                                                                    // | || [B.3.2] END_VC  ||
/** @brief Internal resolver exporting cfg, src & exact Rank-0 error (Null-Sink Dominance). */                       // | || [B.3.2] DOC_RE  ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status omni_fs_sector_resolve_cfg_err_(                         // | || [B.3.2] FN_RE1  ||
    const omnicode_fs_sector_cfg_t *raw_cfg, omnicode_fs_sector_source_t caller_src,                                 // | || [B.3.2] FN_RE2  ||
    omnicode_fs_sector_cfg_t *OMNI_RESTRICT out_cfg,                                                                 // | || [B.3.2] FN_RE3  ||
    omnicode_fs_sector_source_t *OMNI_RESTRICT out_src,                                                              // | || [B.3.2] FN_RE4  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.3.2] FN_RE5  ||
  const omnicode_fs_sector_cfg_t def_cfg = omni_fs_sector_default_cfg();                                             // | || [B.3.2] RE_DEF  ||
  const bool injected = (OMNI_FS_SECTOR_CFG_INJECTED > 0);                                                           // | || [B.3.2] RE_INJ  ||
  uint16_t verr = 0U;                                                                                                // | || [B.3.2] RE_VE   ||
  enum omnicode_fs_sector_status vst;                                                                                // | || [B.3.2] RE_VS   ||
  if ((out_cfg == OMNI_NULL) || !omni_fs_sector_source_is_valid(caller_src)) {                                       // | || [B.3.2] RE_SNK  ||
    if ((raw_cfg != OMNI_NULL)                                                                                       // | || [B.3.2] RE_SH1  ||
        && (omni_fs_sector_validate_cfg(raw_cfg, &verr) == OMNI_FS_SECTOR_HALT)) {                                   // | || [B.3.2] RE_SH2  ||
      if (out_err != OMNI_NULL) { *out_err = verr; }                                                                 // | || [B.3.2] RE_SHE  ||
      return OMNI_FS_SECTOR_HALT;                                                                                    // | || [B.3.2] RE_SHR  ||
    }                                                                                                                // | || [B.3.2] RE_ESH  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_CFG_CORRIDOR; }                              // | || [B.3.2] RE_SE   ||
    return OMNI_FS_SECTOR_ROLLBACK;                                                                                  // | || [B.3.2] RE_SR   ||
  }                                                                                                                  // | || [B.3.2] RE_ESK  ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.3.2] RE_FB   ||
    *out_cfg = def_cfg;                                                                                              // | || [B.3.2] RE_FW   ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [B.3.2] RE_FS1  ||
      *out_src = OMNI_CATCH_OR(injected, OMNI_FS_SECTOR_SRC_CONFIG, OMNI_FS_SECTOR_SRC_FALLBACK);                    // | || [B.3.2] RE_FS2  ||
    }                                                                                                                // | || [B.3.2] RE_FS3  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_AWAIT_HOLD; }                                // | || [B.3.2] RE_FE   ||
    return OMNI_FS_SECTOR_AWAIT;                                                                                     // | || [B.3.2] RE_FR   ||
  }                                                                                                                  // | || [B.3.2] RE_EFB  ||
  vst = omni_fs_sector_validate_cfg(raw_cfg, &verr);                                                                 // | || [B.3.2] RE_VL   ||
  if (out_err != OMNI_NULL) { *out_err = verr; }                                                                     // | || [B.3.2] RE_VWE  ||
  OMNI_TRIPWIRE_GATE(vst != OMNI_FS_SECTOR_HALT, OMNI_FS_SECTOR_HALT);                                               // | || [B.3.2] RE_VHL  ||
  OMNI_THROW_IF(vst < OMNI_FS_SECTOR_AWAIT, vst);                                                                    // | || [B.3.2] RE_VTW  ||
  {                                                                                                                  // | || [B.3.2] RE_OK   ||
    const omnicode_fs_sector_source_t eff_src = OMNI_CATCH_OR(                                                       // | || [B.3.2] RE_ES1  ||
        caller_src == OMNI_FS_SECTOR_SRC_FALLBACK, OMNI_FS_SECTOR_SRC_DATA, caller_src);                             // | || [B.3.2] RE_ES2  ||
    *out_cfg = *raw_cfg;                                                                                             // | || [B.3.2] RE_WC   ||
    if (out_src != OMNI_NULL) { *out_src = eff_src; }                                                                // | || [B.3.2] RE_WS   ||
    if (omni_fs_sector_source_has_config(eff_src)) {                                                                 // | || [B.3.2] RE_CF   ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_AWAIT_HOLD; }                              // | || [B.3.2] RE_CE   ||
      return OMNI_FS_SECTOR_AWAIT;                                                                                   // | || [B.3.2] RE_CR   ||
    }                                                                                                                // | || [B.3.2] RE_ECF  ||
  }                                                                                                                  // | || [B.3.2] RE_EOK  ||
  return vst;                                                                                                      // ==| || [B.3.2] RE_RT   ||
}                                                                                                                    // | || [B.3.2] END_RE  ||
/** @brief Resolve Leaf 1 policy card with explicit 2-bit caller provenance. */                                      // | || [B.3.2] DOC_RF  ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status omni_fs_sector_resolve_cfg_from(                         // | || [B.3.2] FN_RF1  ||
    const omnicode_fs_sector_cfg_t *raw_cfg, omnicode_fs_sector_source_t caller_src,                                 // | || [B.3.2] FN_RF2  ||
    omnicode_fs_sector_cfg_t *OMNI_RESTRICT out_cfg,                                                                 // | || [B.3.2] FN_RF3  ||
    omnicode_fs_sector_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                              // | || [B.3.2] FN_RF4  ||
  return omni_fs_sector_resolve_cfg_err_(                                                                            // | || [B.3.2] RF_R1   ||
      raw_cfg, caller_src, out_cfg, out_src, (uint16_t *)OMNI_NULL);                                               // ==| || [B.3.2] RF_RET  ||
}                                                                                                                    // | || [B.3.2] END_RF  ||
/** @brief Resolve Leaf 1 policy card using default SRC_DATA provenance. */                                          // | || [B.3.2] DOC_RS  ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status omni_fs_sector_resolve_cfg(                              // | || [B.3.2] FN_RS1  ||
    const omnicode_fs_sector_cfg_t *raw_cfg, omnicode_fs_sector_cfg_t *OMNI_RESTRICT out_cfg,                        // | || [B.3.2] FN_RS2  ||
    omnicode_fs_sector_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                              // | || [B.3.2] FN_RS3  ||
  return omni_fs_sector_resolve_cfg_from(raw_cfg, OMNI_FS_SECTOR_SRC_DATA, out_cfg, out_src);                      // ==| || [B.3.2] RS_RET  ||
}                                                                                                                    // | || [B.3.2] END_RS  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Keeps storage in clean 512-byte blocks, guards the 64-byte volume seal against even    : || [B.4] HUMAN     ||
// ||   :   a single flipped bit, and steps copy-on-write generations forward so failed writes roll back cleanly.       : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Zero-heap Leaf 1 (0x02->0x03) combining Castagnoli CRC-32C VFS5         : || [B.4] ENGINE    ||
// ||   :   superblocks and FNV-1a64 Merkle CoW chains with monotonic gen+1 & rollback; yielding to Block 4.            : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true          : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 1 4x4 Bench       | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: FS Sector 4x4 Proof Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ]---------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 10 static calipers (64B/32B/8B/20B PODs, 512B/4096B, 0x03) + sec1.            | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : 1-bit CRC flip -> 0x0388 HALT, align -> 0x0389, skipped gen -> 0x038A, cfg.   | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Live 4-Signal Quad resolver gate enforcing HALT > ROLLBACK dominance.         | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward 0x03 baton & CoW advance -> verify -> rollback + DAR 0x0387..0x038C.  | || [A.0] ITEM_4    ||
// || | - [A.5..A.6] [PROOF] O(1) upstream sealed joints, Proof Sheet (VALID+SOUND) & @audit_contract sanctuary.        | || [A.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers & Live Gate) | Z=0 VERIFY ]--------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 10 compile-time POD/sector/slab calipers and runtime sec1_always_pass() across Leaf 1.        | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero ABI padding drift or CRC-32C offset shift survives compilation on 32b or 64b hosts.            | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Static asserts pin 64B/32B/8B/20B PODs & O.3 constants; sec1 gate mirrors T4_COND at runtime.       | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all 10 calipers & seals ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT upstream breach.  | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Section 1 Runtime Verification Gate ]---------------------------------------- | || [A.1.1] VERIFY  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_superblock_t) == 64U, fs_sector_sb_64b, "64B");                                // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_merkle_ptr_t) == 32U, fs_sector_mrk_32b, "32B");                               // | || [A.1.1] SA_02   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_sector_cfg_t) == 8U, fs_sector_cfg_8b, "8B");                                  // | || [A.1.1] SA_03   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_sector_flight_card_t) == 20U, fs_sector_fc_20b, "20B");                        // | || [A.1.1] SA_04   ||
OMNI_STATIC_ASSERT(OMNI_FS_SECTOR_INTERFACE_REV == 5U, fs_sector_rev5, "rev5");                                      // | || [A.1.1] SA_05   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA_06A  ||
    (OMNI_FS_SECTOR_BYTES_ABS == 512U) && (OMNI_FS_SECTOR_BYTES_ABS == OMNI_SECTOR_SIZE_BYTES),                      // | || [A.1.1] SA_06B  ||
    fs_sector_512b, "512B");                                                                                         // | || [A.1.1] SA_06C  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA_07A  ||
    (OMNI_FS_SLAB_BYTES_DEF == 4096U) && (OMNI_FS_SLAB_SECTORS_DEF == OMNI_CELL_SECTORS_PER_4K)                      // | || [A.1.1] SA_07B  ||
        && (OMNI_FS_SLAB_BYTES_DEF == OMNI_PAGE_SIZE_BYTES),                                                         // | || [A.1.1] SA_07C  ||
    fs_sector_4096b, "4096B");                                                                                       // | || [A.1.1] SA_07D  ||
OMNI_STATIC_ASSERT(OMNI_FS_SUPERBLOCK_CRC_OFFSET == 60U, fs_sector_crc60, "crc60");                                  // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_FS_SECTOR_CUMULATIVE_MASK == 0x03U, fs_sector_b03, "0x03");                                  // | || [A.1.1] SA_09   ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.1.1] SA_10A  ||
    (OMNI_FS_TYPES_SEALED == 1U) && (OMNI_CRC_SEALED == 1U)                                                          // | || [A.1.1] SA_10B  ||
        && (OMNI_CHASSIS_CELLS_SEALED == 1U),                                                                        // | || [A.1.1] SA_10B2 ||
    fs_sector_up, "types_crc_cells");                                                                                // | || [A.1.1] SA_10C  ||
/** @brief Section 1 always-pass verifier checking Leaf 1 ABI bounds & upstream seals. */                            // | || [A.1.1] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status                                                          // | || [A.1.1] FN_S1   ||
omni_fs_sector_sec1_always_pass(bool require_proceed) OMNI_NOEXCEPT {                                                // | || [A.1.1] ARG_S1  ||
  const bool ok = (OMNI_FS_SECTOR_INTERFACE_REV == OMNI_U_CONST(5))                                                  // | || [A.1.1] S1_OK1  ||
      && (OMNI_FS_SECTOR_BYTES_ABS == OMNI_U_CONST(512))                                                             // | || [A.1.1] S1_OK2  ||
      && ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                                       // | || [A.1.1] S1_OK3  ||
      && ((uint32_t)OMNI_CHASSIS_CELLS_SEALED != 0U)                                                                 // | || [A.1.1] S1_OK3B ||
      && ((uint32_t)OMNI_FS_TYPES_SEALED != 0U)                                                                      // | || [A.1.1] S1_OK4  ||
      && ((uint32_t)OMNI_FNV_SEALED != 0U) && ((uint32_t)OMNI_CRC_SEALED != 0U);                                     // | || [A.1.1] S1_OK5  ||
  OMNI_TRIPWIRE_GATE(ok, OMNI_FS_SECTOR_HALT);                                                                       // | || [A.1.1] S1_TRP  ||
  return require_proceed ? OMNI_FS_SECTOR_PROCEED : OMNI_FS_SECTOR_AWAIT;                                          // ==| || [A.1.1] S1_RET  ||
}                                                                                                                    // | || [A.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (CRC Bit-Flip, Align, CoW & Cfg Traps) | Z=0 VALIDATE ]--------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies 1-bit CRC flip -> 0x0388 HALT, align -> 0x0389, skipped gen -> 0x038A & cfg traps.         | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves superblock corruption and skipped CoW generations can never pass silently.                   | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Exercises align_check, superblock_seal/verify, merkle_cow_advance/verify_step & validate_cfg.       | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED CRC/align/CoW traps ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT seal breach.          | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Live Superblock Bit-Flip, Alignment & CoW Fault Inversion Bench ]---------------------------------- | || [A.2.1] VALID   ||
/** @brief Section 2 never-fail bench verifying CRC-32C superblock, align, CoW & cfg traps. */                       // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status                                                          // | || [A.2.1] FN_S20  ||
omni_fs_sector_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                 // | || [A.2.1] FN_S2   ||
  omnicode_fs_superblock_t sb = {1024ULL, 1ULL, 0x11223344ULL, 1ULL, 1ULL, 2ULL,                                     // | || [A.2.1] SB_1    ||
      (uint32_t)OMNI_FS_VFS_MAGIC, 5U, 512U, 8U, 0U, 0U};                                                            // | || [A.2.1] SB_2    ||
  omnicode_fs_merkle_ptr_t g0 = {10ULL, 0ULL, 0ULL, 0ULL};                                                           // | || [A.2.1] G0_VAR  ||
  omnicode_fs_merkle_ptr_t g1 = {0ULL, 0ULL, 0ULL, 0ULL};                                                            // | || [A.2.1] G1_VAR  ||
  omnicode_fs_sector_cfg_t bad = omni_fs_sector_fallback_cfg();                                                      // | || [A.2.1] VAR_BD  ||
  uint16_t err = 0U;                                                                                                 // | || [A.2.1] VAR_ER  ||
  bool ok = (omni_fs_sector_align_check(512ULL, 4096ULL, 1024ULL, &err) == OMNI_FS_SECTOR_PROCEED)                   // | || [A.2.1] T_AL1   ||
      && (omni_fs_sector_align_check(100ULL, 512ULL, 1024ULL, &err) == OMNI_FS_SECTOR_ROLLBACK)                      // | || [A.2.1] T_AL2   ||
      && (err == (uint16_t)OMNI_FS_SECTOR_ERR_ALIGN_OR_SLAB);                                                        // | || [A.2.1] T_AL3   ||
  ok = ok && (omni_fs_superblock_seal(&sb, &err) == OMNI_FS_SECTOR_PROCEED)                                          // | || [A.2.1] T_SB1   ||
      && (omni_fs_superblock_verify(&sb, &err) == OMNI_FS_SECTOR_PROCEED);                                           // | || [A.2.1] T_SB2   ||
  sb.generation ^= 1ULL;                                                                                             // | || [A.2.1] T_FLP   ||
  ok = ok && (omni_fs_superblock_verify(&sb, &err) == OMNI_FS_SECTOR_HALT)                                           // | || [A.2.1] T_SB3   ||
      && (err == (uint16_t)OMNI_FS_SECTOR_ERR_SEAL_OR_LOCK);                                                         // | || [A.2.1] T_SB4   ||
  g0.self_hash = omni_fs_merkle_hash_node(0ULL, g0.lba, g0.generation, 0xA5A5ULL);                                   // | || [A.2.1] T_G0    ||
  ok = ok && (omni_fs_merkle_cow_advance(&g0, 11ULL, 0x5A5AULL, &g1, &err)                                           // | || [A.2.1] T_MK1A  ||
              == OMNI_FS_SECTOR_PROCEED)                                                                             // | || [A.2.1] T_MK1B  ||
      && (omni_fs_merkle_cow_verify_step(&g0, &g1, 0x5A5AULL, &err) == OMNI_FS_SECTOR_PROCEED);                      // | || [A.2.1] T_MK2   ||
  g1.generation = 5ULL;                                                                                              // | || [A.2.1] T_SKP   ||
  ok = ok && (omni_fs_merkle_cow_verify_step(&g0, &g1, 0x5A5AULL, &err) == OMNI_FS_SECTOR_ROLLBACK)                  // | || [A.2.1] T_MK3   ||
      && (err == (uint16_t)OMNI_FS_SECTOR_ERR_MERKLE_GEN);                                                           // | || [A.2.1] T_MK4   ||
  bad.interface_rev = OMNI_FS_SECTOR_VOID_REV0;                                                                      // | || [A.2.1] C_V0    ||
  ok = ok && (omni_fs_sector_validate_cfg(&bad, &err) == OMNI_FS_SECTOR_HALT)                                        // | || [A.2.1] C_V0A   ||
      && (err == (uint16_t)OMNI_FS_SECTOR_ERR_VOID_REV);                                                             // | || [A.2.1] C_V0B   ||
  bad = omni_fs_sector_fallback_cfg();                                                                               // | || [A.2.1] C_LK0   ||
  bad.mode_mask = OMNI_FS_SECTOR_POISON_NO_LOCK;                                                                     // | || [A.2.1] C_LK1   ||
  ok = ok && (omni_fs_sector_validate_cfg(&bad, &err) == OMNI_FS_SECTOR_HALT)                                        // | || [A.2.1] C_LK2   ||
      && (err == (uint16_t)OMNI_FS_SECTOR_ERR_SEAL_OR_LOCK);                                                         // | || [A.2.1] C_LK3   ||
  bad = omni_fs_sector_fallback_cfg();                                                                               // | || [A.2.1] C_AW0   ||
  bad.mode_mask = OMNI_FS_SECTOR_NARROWED_MODE;                                                                      // | || [A.2.1] C_AW1   ||
  ok = ok && (omni_fs_sector_validate_cfg(&bad, &err) == OMNI_FS_SECTOR_AWAIT)                                       // | || [A.2.1] C_AW2   ||
      && (err == (uint16_t)OMNI_FS_SECTOR_ERR_AWAIT_HOLD);                                                           // | || [A.2.1] C_AW3   ||
  return ok ? OMNI_FS_SECTOR_PROCEED : OMNI_FS_SECTOR_HALT;                                                        // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Triad Gate & Zero-Mutation Resolver | Z=0 TRIAD ]----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs live 4-Signal Quad resolver gate over caller policy card without mutating faulted sinks.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK dominance cleanly before Block 5 builds the 20B Flight Card.               | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Section 2 soundness + 1x resolve_cfg_err_() before committing caller out_res/out_src.     | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED valid cfg | 0:AWAIT fallback/narrow | -1:ROLLBACK OOB | NULL:HALT void or lock breach.      | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Internal Single-Pass Triad Gate Core & Public Triad Gate ]----------------------------------------- | || [A.3.1] TRIAD   ||
/** @brief Internal Section 3 triad gate core returning resolved cfg, provenance & exact error. */                   // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status omni_fs_sector_triad_gate_core_(                         // | || [A.3.1] FN_TGC1 ||
    const omnicode_fs_sector_cfg_t *cfg, omnicode_fs_sector_source_t caller_src, bool sec2_ok,                       // | || [A.3.1] FN_TGC2 ||
    omnicode_fs_sector_cfg_t *OMNI_RESTRICT out_res,                                                                 // | || [A.3.1] FN_TGC3 ||
    omnicode_fs_sector_source_t *OMNI_RESTRICT out_src,                                                              // | || [A.3.1] FN_TGC4 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [A.3.1] FN_TGC5 ||
  omnicode_fs_sector_cfg_t tmp_cfg = omni_fs_sector_default_cfg();                                                   // | || [A.3.1] TG_CF   ||
  omnicode_fs_sector_source_t tmp_src = OMNI_FS_SECTOR_SRC_FALLBACK;                                                 // | || [A.3.1] TG_SR   ||
  uint16_t rerr = 0U;                                                                                                // | || [A.3.1] TG_ER   ||
  enum omnicode_fs_sector_status rst;                                                                                // | || [A.3.1] TG_ST   ||
  if (!sec2_ok) {                                                                                                    // | || [A.3.1] TG_TRP  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_SECTOR_ERR_SEAL_OR_LOCK; }                              // | || [A.3.1] TG_TRE  ||
    return OMNI_FS_SECTOR_HALT;                                                                                      // | || [A.3.1] TG_TRH  ||
  }                                                                                                                  // | || [A.3.1] TG_ETR  ||
  rst = omni_fs_sector_resolve_cfg_err_(cfg, caller_src, &tmp_cfg, &tmp_src, &rerr);                                 // | || [A.3.1] TG_RES  ||
  if (out_err != OMNI_NULL) { *out_err = rerr; }                                                                     // | || [A.3.1] TG_WER  ||
  OMNI_TRIPWIRE_GATE(rst != OMNI_FS_SECTOR_HALT, OMNI_FS_SECTOR_HALT);                                               // | || [A.3.1] TG_HLT  ||
  OMNI_THROW_IF(rst == OMNI_FS_SECTOR_ROLLBACK, OMNI_FS_SECTOR_ROLLBACK);                                            // | || [A.3.1] TG_RBK  ||
  if (out_res != OMNI_NULL) { *out_res = tmp_cfg; }                                                                  // | || [A.3.1] TG_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = tmp_src; }                                                                  // | || [A.3.1] TG_WSR  ||
  OMNI_CLEAR_IF(rst == OMNI_FS_SECTOR_PROCEED, OMNI_FS_SECTOR_PROCEED);                                              // | || [A.3.1] TG_CLR  ||
  return OMNI_CATCH_OR(rst == OMNI_FS_SECTOR_AWAIT, OMNI_FS_SECTOR_AWAIT, OMNI_FS_SECTOR_HALT);                    // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Public Section 3 live triad gate validating caller fs/sector policy card. */                              // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status omni_fs_sector_triad_gate(                               // | || [A.3.1] FN_TG   ||
    const omnicode_fs_sector_cfg_t *cfg) OMNI_NOEXCEPT {                                                             // | || [A.3.1] ARG_TG  ||
  return omni_fs_sector_triad_gate_core_(                                                                            // | || [A.3.1] TG_DL1  ||
      cfg, OMNI_FS_SECTOR_SRC_DATA, omni_fs_sector_sec2_never_fail() == OMNI_FS_SECTOR_PROCEED,                      // | || [A.3.1] TG_DL2  ||
      (omnicode_fs_sector_cfg_t *)OMNI_NULL, (omnicode_fs_sector_source_t *)OMNI_NULL,                               // | || [A.3.1] TG_DL3  ||
      (uint16_t *)OMNI_NULL);                                                                                      // ==| || [A.3.1] TG_DL4  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
/** @brief Alias Section 3 assertions entrypoint delegating cleanly to triad_gate(). */                              // | || [A.3.1] DOC_S3A ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status omni_fs_sector_sec3_assertions(                          // | || [A.3.1] FN_S3A  ||
    const omnicode_fs_sector_cfg_t *cfg) OMNI_NOEXCEPT {                                                             // | || [A.3.1] ARG_S3A ||
  return omni_fs_sector_triad_gate(cfg);                                                                           // ==| || [A.3.1] S3A_RET ||
}                                                                                                                    // | || [A.3.1] END_S3A ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR Map | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies forward 0x03 baton & CoW advance -> rollback round-trip for ofd.h + DAR_MAP.               | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 1 hands crash-safe Merkle CoW rollback cleanly up to OFD room descriptors.            | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 probes 0x03 baton + CoW rollback loop; A.4.2 maps Signal Quad & DAR_MAP 0x0387..0x038C.       | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED baton 0x03 & CoW rollback ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT emergence err.  | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Forward Baton & Merkle CoW Rollback Probe ]------------------------------------------- | || [A.4.1] EDGE    ||
/** @brief Section 4 emergence probe checking 0x03 baton & Merkle CoW advance/rollback loop. */                      // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status                                                          // | || [A.4.1] FN_EDG0 ||
omni_fs_sector_edge_probe(void) OMNI_NOEXCEPT {                                                                      // | || [A.4.1] FN_EDG  ||
  omnicode_fs_merkle_ptr_t g0 = {64ULL, 0ULL, 0ULL, 0ULL};                                                           // | || [A.4.1] EDG_G0  ||
  omnicode_fs_merkle_ptr_t g1 = {0ULL, 0ULL, 0ULL, 0ULL};                                                            // | || [A.4.1] EDG_G1  ||
  omnicode_fs_merkle_ptr_t rev = {0ULL, 0ULL, 0ULL, 0ULL};                                                           // | || [A.4.1] EDG_RV  ||
  uint64_t by_off = 0ULL;                                                                                            // | || [A.4.1] EDG_BO  ||
  uint64_t sec_cnt = 0ULL;                                                                                           // | || [A.4.1] EDG_SC  ||
  uint16_t err = 0U;                                                                                                 // | || [A.4.1] EDG_ER  ||
  bool ok = ((uint32_t)OMNI_FS_SECTOR_BATON_BIT == 0x02U)                                                            // | || [A.4.1] E_OK1   ||
      && ((uint32_t)OMNI_FS_SECTOR_CUMULATIVE_MASK == 0x03U);                                                        // | || [A.4.1] E_OK2   ||
  ok = ok && (omni_fs_lba_to_bytes_checked(8ULL, 64ULL, &by_off, &err) == OMNI_FS_SECTOR_PROCEED)                    // | || [A.4.1] E_LB1   ||
      && (by_off == (uint64_t)OMNI_FS_SLAB_BYTES_DEF) && (err == 0U)                                                 // | || [A.4.1] E_LB2   ||
      && (omni_fs_lba_to_bytes_checked(64ULL, 64ULL, &by_off, &err) == OMNI_FS_SECTOR_ROLLBACK)                      // | || [A.4.1] E_LB3   ||
      && (err == (uint16_t)OMNI_FS_SECTOR_ERR_ALIGN_OR_SLAB)                                                         // | || [A.4.1] E_LB4   ||
      && (omni_fs_bytes_to_sectors_ceil(0ULL, &sec_cnt, &err) == OMNI_FS_SECTOR_PROCEED)                             // | || [A.4.1] E_BC0   ||
      && (sec_cnt == 0ULL)                                                                                           // | || [A.4.1] E_BC0V  ||
      && (omni_fs_bytes_to_sectors_ceil(513ULL, &sec_cnt, &err) == OMNI_FS_SECTOR_PROCEED)                           // | || [A.4.1] E_BC1   ||
      && (sec_cnt == 2ULL)                                                                                           // | || [A.4.1] E_BC1V  ||
      && (omni_fs_bytes_to_sectors_ceil(~((uint64_t)0U), &sec_cnt, &err) == OMNI_FS_SECTOR_ROLLBACK)                 // | || [A.4.1] E_BC2   ||
      && (err == (uint16_t)OMNI_FS_SECTOR_ERR_ALIGN_OR_SLAB);                                                        // | || [A.4.1] E_BC2E  ||
  g0.self_hash = omni_fs_merkle_hash_node(0ULL, g0.lba, g0.generation, 0xC0DEC0DEULL);                               // | || [A.4.1] E_G0    ||
  ok = ok && (omni_fs_merkle_cow_advance(&g0, 72ULL, 0xFEEDFACEULL, &g1, &err)                                       // | || [A.4.1] E_OK3A  ||
              == OMNI_FS_SECTOR_PROCEED)                                                                             // | || [A.4.1] E_OK3B  ||
      && (omni_fs_merkle_cow_rollback(&g0, &g1, &rev, &err) == OMNI_FS_SECTOR_AWAIT)                                 // | || [A.4.1] E_OK4   ||
      && (err == (uint16_t)OMNI_FS_SECTOR_ERR_AWAIT_HOLD)                                                            // | || [A.4.1] E_OK5   ||
      && (rev.lba == g0.lba) && (rev.generation == g0.generation)                                                    // | || [A.4.1] E_OK6A  ||
      && (rev.self_hash == g0.self_hash);                                                                            // | || [A.4.1] E_OK6B  ||
  return ok ? OMNI_FS_SECTOR_PROCEED : OMNI_FS_SECTOR_HALT;                                                        // ==| || [A.4.1] E_RET   ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 0x0387..0x038C) ]----------------------- | || [A.4.2] DAR_MAP ||
// || | SIGNAL_QUAD: +1:CLEAR -> 512B/4KiB, VFS5 SB & CoW clean | 0:CATCH -> CoW rollback / narrow mode (0x038C)        | || [A.4.2] QUAD_1  ||
// || | SIGNAL_QUAD: -1:THROW -> align/slab/gen/cfg (0x0389..8B) | NULL:TRIP -> CRC flip / void / lock (0x0387..88)     | || [A.4.2] QUAD_2  ||
// || | DAR_MAP 1: sec=A.1 | target=fs/sector.h:O.3..O.4 | res=R20 | code=T0.F4B.SECTOR.SEAL_OR_LOCK_BREACH | 0xF3      | || [A.4.2] DAR_A1  ||
// || | DAR_MAP 2: sec=A.2 | target=fs/sector.h:B.1      | res=R10 | code=T0.F4B.SECTOR.ALIGN_OR_SLAB_FAULT | 0xF8      | || [A.4.2] DAR_A2  ||
// || | DAR_MAP 3: sec=A.3 | target=fs/sector.h:B.3..cfg | res=R15 | code=T0.F4B.SECTOR.CFG_CORRIDOR | 0xF4             | || [A.4.2] DAR_A3  ||
// || | DAR_MAP 4: sec=A.4 | target=fs/ofd+track_3       | res=R5  | code=T0.F4B.SECTOR.MERKLE_GEN_DRIFT | 0xFB         | || [A.4.2] DAR_A4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - O(1) Sealed Joints, Macro Clarity & Proof Sheet | Z=0 PROOF_SHEET ]----------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes O(1) upstream sealed joints, Macro CPI- clarity & VALID+SOUND proof sheet summary.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Zero cross-ladder runtime re-climbs: checks Floor 0/2D + Leaf 0 SEALED macros & types_is_ready 1x.  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Meets A.1..A.4 verdicts cleanly ahead of Block 5 Flight Card synthesis.                             | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: O(1) Upstream Sealed-Joint Helper, Macro Clarity & Self-Audit ]------------------------------------ | || [A.5.1] PROOF   ||
/** @brief Internal O(1) upstream sealed-joint probe (Floor 0/2D & Leaf 0 fs/types). */                              // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_fs_sector_upstreams_ready_(void) OMNI_NOEXCEPT {                              // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                                       // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_CHASSIS_CELLS_SEALED != 0U)                                                                 // | || [A.5.1] UPR_1C  ||
      && ((uint32_t)OMNI_FNV_SEALED != 0U)                                                                           // | || [A.5.1] UPR_2   ||
      && ((uint32_t)OMNI_CRC_SEALED != 0U)                                                                           // | || [A.5.1] UPR_3   ||
      && ((uint32_t)OMNI_FS_TYPES_SEALED != 0U)                                                                      // | || [A.5.1] UPR_4   ||
      && omni_fs_types_is_ready();                                                                                 // ==| || [A.5.1] UPR_5   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/edge & O(1) upstream sealed joints. */                       // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_cpi_signal                                                      // | || [A.5.1] RET_MAC ||
omni_fs_sector_macro_clarity(void) OMNI_NOEXCEPT {                                                                   // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_fs_sector_upstreams_ready_();                                                              // | || [A.5.1] MAC_UP  ||
  enum omnicode_fs_sector_status s24;                                                                                // | || [A.5.1] MAC_24  ||
  enum omnicode_fs_sector_status s_ground;                                                                           // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_FS_SECTOR_CPI_TRIP);                                                                // | || [A.5.1] MAC_TRP ||
  s24 = omni_fs_sector_t4_meet(omni_fs_sector_sec2_never_fail(), omni_fs_sector_edge_probe());                       // | || [A.5.1] MAC_C1  ||
  s_ground = omni_fs_sector_t4_meet(omni_fs_sector_sec1_always_pass(true), s24);                                     // | || [A.5.1] MAC_CGN ||
  return omni_fs_sector_macro_from_ground(s_ground);                                                               // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 fs/sector proof sections & Twin-Rail ground via T4 meet-lattice. */                         // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status omni_fs_sector_audit_verdict(                            // | || [A.5.1] FN_VRD  ||
    const omnicode_fs_sector_cfg_t *cfg) OMNI_NOEXCEPT {                                                             // | || [A.5.1] ARG_VRD ||
  const bool up_ok = omni_fs_sector_upstreams_ready_();                                                              // | || [A.5.1] VRD_UP  ||
  const enum omnicode_fs_sector_status s1 = OMNI_CATCH_OR(                                                           // | || [A.5.1] RUN_S1A ||
      up_ok, omni_fs_sector_sec1_always_pass(true), OMNI_FS_SECTOR_HALT);                                            // | || [A.5.1] RUN_S1B ||
  const enum omnicode_fs_sector_status s2 = omni_fs_sector_sec2_never_fail();                                        // | || [A.5.1] RUN_S2  ||
  const enum omnicode_fs_sector_status s3 = omni_fs_sector_triad_gate_core_(                                         // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_FS_SECTOR_SRC_DATA, s2 == OMNI_FS_SECTOR_PROCEED,                                                    // | || [A.5.1] RUN_S3B ||
      (omnicode_fs_sector_cfg_t *)OMNI_NULL, (omnicode_fs_sector_source_t *)OMNI_NULL,                               // | || [A.5.1] RUN_S3C ||
      (uint16_t *)OMNI_NULL);                                                                                        // | || [A.5.1] RUN_S3D ||
  const enum omnicode_fs_sector_status s4 = omni_fs_sector_edge_probe();                                             // | || [A.5.1] RUN_S4  ||
  const enum omnicode_fs_sector_status gnd =                                                                         // | || [A.5.1] VRD_G1  ||
      omni_fs_sector_t4_meet(s1, omni_fs_sector_t4_meet(s2, s4));                                                    // | || [A.5.1] VRD_G2  ||
  const enum omnicode_fs_sector_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                // | || [A.5.1] VRD_M1  ||
      up_ok, omni_fs_sector_macro_from_ground(gnd), OMNI_FS_SECTOR_CPI_TRIP);                                        // | || [A.5.1] VRD_M2  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] VRD_R1  ||
      up_ok, omni_fs_sector_t4_meet(omni_fs_sector_cpi_to_si(macro_cpi), s3), OMNI_FS_SECTOR_HALT);                // ==| || [A.5.1] VRD_RET ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
/** @brief Compat bool self-audit verifying Floor 4B Leaf 1 sector & Merkle CoW ground. */                           // | || [A.5.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_fs_sector_self_audit(void) OMNI_NOEXCEPT {                                    // | || [A.5.1] FN_SA   ||
  return omni_fs_sector_upstreams_ready_()                                                                           // | || [A.5.1] SA_1    ||
      && (omni_fs_sector_sec1_always_pass(true) >= OMNI_FS_SECTOR_AWAIT)                                             // | || [A.5.1] SA_2    ||
      && (omni_fs_sector_sec2_never_fail() == OMNI_FS_SECTOR_PROCEED)                                                // | || [A.5.1] SA_3    ||
      && (omni_fs_sector_edge_probe() == OMNI_FS_SECTOR_PROCEED);                                                  // ==| || [A.5.1] SA_4    ||
}                                                                                                                    // | || [A.5.1] END_SA  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves 512-byte blocks stay aligned, superblock CRC-32C catches any flipped bit, and   : || [A.6] HUMAN     ||
// ||   :   Merkle CoW steps advance and roll back cleanly before room descriptors stack on top.                        : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 1 4x4 bench pinning 9 static calipers, 1 OMNI_TRIPWIRE,       : || [A.6] ENGINE    ||
// ||   :   64B CRC-32C bit-flip trap (0x0388), 32B FNV-1a64 CoW advance/rollback & O(1) Leaf 0 + Floor 2D joints.      : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=bedrock | subsystems=3 | archetype=operational                        : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=10 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & TWIN-RAIL GATE | AUDIT --> CLOSING | Leaf 1 Baton    | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Sandwich & Flight Card | [C.2] Safe-Stop | [C.3] Record | [C.4] Commit | [C.5]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 1 closing port (0x03 baton -> ofd.h).        | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Execution & 20B Flight Card | Z=0 EXECUTION ]----------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Flight Card, runs Block 4 proofs once & exports omni_fs_sector_is_ready().          | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x03 passes forward only after 512B align, CRC-32C SB & Merkle CoW clear.             | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, checks null/HALT dominance & emits 20B Flight Card.                     | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis & Readiness Probe ]------------------------------------------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 1 Flight Card builder returning cfg, src & exact last_err. */                            // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status omni_fs_sector_flight_card_resolved_(                    // | || [C.1.1] FN_FCR1 ||
    const omnicode_fs_sector_cfg_t *cfg, omnicode_fs_sector_source_t caller_src,                                     // | || [C.1.1] FN_FCR2 ||
    omnicode_fs_sector_cfg_t *OMNI_RESTRICT out_res,                                                                 // | || [C.1.1] FN_FCR3 ||
    omnicode_fs_sector_source_t *OMNI_RESTRICT out_src,                                                              // | || [C.1.1] FN_FCR4 ||
    omnicode_fs_sector_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                        // | || [C.1.1] FN_FCR5 ||
  omnicode_fs_sector_cfg_t res_cfg = omni_fs_sector_default_cfg();                                                   // | || [C.1.1] RES_CF  ||
  omnicode_fs_sector_source_t res_src = OMNI_FS_SECTOR_SRC_FALLBACK;                                                 // | || [C.1.1] RES_SR  ||
  uint16_t triad_err = 0U;                                                                                           // | || [C.1.1] TRD_ER  ||
  const bool up_ok = omni_fs_sector_upstreams_ready_();                                                              // | || [C.1.1] UP_OK   ||
  const enum omnicode_fs_sector_status s1 = OMNI_CATCH_OR(                                                           // | || [C.1.1] RUN_S1A ||
      up_ok, omni_fs_sector_sec1_always_pass(true), OMNI_FS_SECTOR_HALT);                                            // | || [C.1.1] RUN_S1B ||
  const enum omnicode_fs_sector_status s2 = omni_fs_sector_sec2_never_fail();                                        // | || [C.1.1] RUN_S2  ||
  const enum omnicode_fs_sector_status s3 = omni_fs_sector_triad_gate_core_(                                         // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_FS_SECTOR_PROCEED, &res_cfg, &res_src, &triad_err);                                // | || [C.1.1] RUN_S3B ||
  const enum omnicode_fs_sector_status s4 = omni_fs_sector_edge_probe();                                             // | || [C.1.1] RUN_S4  ||
  const enum omnicode_fs_sector_status s_g =                                                                         // | || [C.1.1] RUN_MG1 ||
      omni_fs_sector_t4_meet(s1, omni_fs_sector_t4_meet(s2, s4));                                                    // | || [C.1.1] RUN_MG2 ||
  const enum omnicode_fs_sector_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_fs_sector_macro_from_ground(s_g), OMNI_FS_SECTOR_CPI_TRIP);                                        // | || [C.1.1] RUN_MC2 ||
  const enum omnicode_fs_sector_status final_st = OMNI_CATCH_OR(                                                     // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_fs_sector_t4_meet(omni_fs_sector_cpi_to_si(macro_cpi), s3), OMNI_FS_SECTOR_HALT);                  // | || [C.1.1] TWIN_M2 ||
  uint16_t card_err = 0U;                                                                                            // | || [C.1.1] VAR_ER  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  if (out_card == OMNI_NULL) { return omni_fs_sector_t4_meet(final_st, OMNI_FS_SECTOR_ROLLBACK); }                   // | || [C.1.1] NUL_IF  ||
  if (up_ok && (final_st >= OMNI_FS_SECTOR_AWAIT)) {                                                                 // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_FS_SECTOR_CUMULATIVE_MASK;                                                            // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  if (!up_ok) { card_err = (uint16_t)OMNI_FS_SECTOR_ERR_SEAL_OR_LOCK; }                                              // | || [C.1.1] ER_UP   ||
  else if (final_st == OMNI_FS_SECTOR_PROCEED) { card_err = 0U; }                                                    // | || [C.1.1] ER_OK   ||
  else if (triad_err != 0U) { card_err = triad_err; }                                                                // | || [C.1.1] ER_TD   ||
  else if (final_st == OMNI_FS_SECTOR_AWAIT) { card_err = (uint16_t)OMNI_FS_SECTOR_ERR_AWAIT_HOLD; }                 // | || [C.1.1] ER_AW   ||
  else { card_err = (uint16_t)OMNI_FS_SECTOR_ERR_SEAL_OR_LOCK; }                                                     // | || [C.1.1] ER_EL   ||
  out_card->interface_rev = (uint32_t)OMNI_FS_SECTOR_INTERFACE_REV;                                                  // | || [C.1.1] ST_REV  ||
  out_card->sector_bytes = res_cfg.sector_bytes;                                                                     // | || [C.1.1] ST_SEC  ||
  out_card->last_err = card_err;                                                                                     // | || [C.1.1] ST_ERR  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->slab_sectors = res_cfg.slab_sectors;                                                                     // | || [C.1.1] ST_SLB  ||
  out_card->source = (uint8_t)res_src;                                                                               // | || [C.1.1] ST_SRC  ||
  out_card->commit_ok = commit_ok;                                                                                   // | || [C.1.1] ST_CMT  ||
  out_card->sec1_verify = (int8_t)s1;                                                                                // | || [C.1.1] ST_S1   ||
  out_card->sec2_validate = (int8_t)s2;                                                                              // | || [C.1.1] ST_S2   ||
  out_card->sec3_triad = (int8_t)s3;                                                                                 // | || [C.1.1] ST_S3   ||
  out_card->sec4_emerge = (int8_t)s4;                                                                                // | || [C.1.1] ST_S4   ||
  out_card->macro_cpi = (int8_t)macro_cpi;                                                                           // | || [C.1.1] ST_MAC  ||
  out_card->micro_si = (int8_t)s3;                                                                                   // | || [C.1.1] ST_MIC  ||
  out_card->final_t4 = (int8_t)final_st;                                                                             // | || [C.1.1] ST_FIN  ||
  out_card->baton_mask = baton_mask;                                                                                 // | || [C.1.1] ST_BTN  ||
  return final_st;                                                                                                 // ==| || [C.1.1] FC_RET  ||
}                                                                                                                    // | || [C.1.1] END_FCR ||
/** @brief Populate Leaf 1 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0x03 baton. */                    // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status omni_fs_sector_flight_card_from(                         // | || [C.1.1] FN_FC1  ||
    const omnicode_fs_sector_cfg_t *cfg, omnicode_fs_sector_source_t caller_src,                                     // | || [C.1.1] FN_FC2  ||
    omnicode_fs_sector_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                        // | || [C.1.1] FN_FC3  ||
  return omni_fs_sector_flight_card_resolved_(                                                                       // | || [C.1.1] FCF_D0  ||
      cfg, caller_src, (omnicode_fs_sector_cfg_t *)OMNI_NULL,                                                        // | || [C.1.1] FCF_D1  ||
      (omnicode_fs_sector_source_t *)OMNI_NULL, out_card);                                                         // ==| || [C.1.1] FCF_D2  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Populate Leaf 1 20B Flight Card using default SRC_DATA provenance. */                                     // | || [C.1.1] DOC_FC2 ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status omni_fs_sector_flight_card(                              // | || [C.1.1] FN_FCW1 ||
    const omnicode_fs_sector_cfg_t *cfg,                                                                             // | || [C.1.1] FN_FCW2 ||
    omnicode_fs_sector_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                        // | || [C.1.1] FN_FCW3 ||
  return omni_fs_sector_flight_card_from(cfg, OMNI_FS_SECTOR_SRC_DATA, out_card);                                  // ==| || [C.1.1] FCW_RET ||
}                                                                                                                    // | || [C.1.1] END_FCW ||
/** @brief Sandwich-Effect closing gate with explicit 2-bit provenance & Null-Sink Dominance. */                     // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status omni_fs_sector_execute_from(                             // | || [C.1.1] FN_EXF1 ||
    const omnicode_fs_sector_cfg_t *cfg, omnicode_fs_sector_source_t caller_src,                                     // | || [C.1.1] FN_EXF2 ||
    omnicode_fs_sector_cfg_t *OMNI_RESTRICT out_cfg,                                                                 // | || [C.1.1] FN_EXF3 ||
    omnicode_fs_sector_source_t *OMNI_RESTRICT out_src,                                                              // | || [C.1.1] FN_EXF4 ||
    omnicode_fs_sector_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                        // | || [C.1.1] FN_EXF5 ||
  omnicode_fs_sector_flight_card_t card = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0, 0, 0, 0, 0, 0, 0, 0U};                     // | || [C.1.1] EX_CRD  ||
  omnicode_fs_sector_cfg_t res_cfg = omni_fs_sector_default_cfg();                                                   // | || [C.1.1] EX_RCF  ||
  omnicode_fs_sector_source_t res_src = OMNI_FS_SECTOR_SRC_FALLBACK;                                                 // | || [C.1.1] EX_RSR  ||
  const enum omnicode_fs_sector_status card_st =                                                                     // | || [C.1.1] EX_BL1  ||
      omni_fs_sector_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                              // | || [C.1.1] EX_BL2  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.final_t4 == (int8_t)OMNI_FS_SECTOR_HALT);                                            // | || [C.1.1] EX_WHL  ||
    const enum omnicode_fs_sector_status final_st =                                                                  // | || [C.1.1] EX_NR1  ||
        omni_fs_sector_t4_meet(card_st, OMNI_FS_SECTOR_ROLLBACK);                                                    // | || [C.1.1] EX_NR2  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_FS_SECTOR_HALT, OMNI_FS_SECTOR_ROLLBACK);                   // | || [C.1.1] EX_NM1  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    if (!was_halt) { card.last_err = (uint16_t)OMNI_FS_SECTOR_ERR_CFG_CORRIDOR; }                                    // | || [C.1.1] EX_NER  ||
    card.commit_ok = 0U;                                                                                             // | || [C.1.1] EX_NCM  ||
    card.baton_mask = 0U;                                                                                            // | || [C.1.1] EX_NBT  ||
    if (out_card != OMNI_NULL) { *out_card = card; }                                                                 // | || [C.1.1] EX_NCW  ||
    return final_st;                                                                                                 // | || [C.1.1] EX_NRT  ||
  }                                                                                                                  // | || [C.1.1] EX_NEN  ||
  if (card.commit_ok == 0U) {                                                                                        // | || [C.1.1] EX_RF1  ||
    if (out_card != OMNI_NULL) { *out_card = card; }                                                                 // | || [C.1.1] EX_RFW  ||
    return card_st;                                                                                                  // | || [C.1.1] EX_RFR  ||
  }                                                                                                                  // | || [C.1.1] EX_RFE  ||
  *out_cfg = res_cfg;                                                                                                // | || [C.1.1] EX_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                  // | || [C.1.1] EX_WSR  ||
  if (out_card != OMNI_NULL) { *out_card = card; }                                                                   // | || [C.1.1] EX_WCD  ||
  return card_st;                                                                                                  // ==| || [C.1.1] EX_RET  ||
}                                                                                                                    // | || [C.1.1] END_EXF ||
/** @brief Sandwich-Effect closing gate routing through Block 4 Flight Card before commit. */                        // | || [C.1.1] DOC_EX  ||
OMNI_NODISCARD static inline enum omnicode_fs_sector_status omni_fs_sector_execute(                                  // | || [C.1.1] FN_EX1  ||
    const omnicode_fs_sector_cfg_t *cfg, omnicode_fs_sector_cfg_t *OMNI_RESTRICT out_cfg,                            // | || [C.1.1] FN_EX2  ||
    omnicode_fs_sector_source_t *OMNI_RESTRICT out_src,                                                              // | || [C.1.1] FN_EX3  ||
    omnicode_fs_sector_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                        // | || [C.1.1] FN_EX4  ||
  return omni_fs_sector_execute_from(cfg, OMNI_FS_SECTOR_SRC_DATA, out_cfg, out_src, out_card);                    // ==| || [C.1.1] EX_DL   ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 1 Flight Card commits baton 0x03 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_fs_sector_is_ready(void) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_RDY  ||
  const omnicode_fs_sector_cfg_t act_cfg = omni_fs_sector_default_cfg();                                             // | || [C.1.1] RDY_CF  ||
  omnicode_fs_sector_flight_card_t card = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0, 0, 0, 0, 0, 0, 0, 0U};                     // | || [C.1.1] RDY_CD  ||
  const enum omnicode_fs_sector_status st = omni_fs_sector_flight_card(&act_cfg, &card);                             // | || [C.1.1] RDY_G1  ||
  return (st >= OMNI_FS_SECTOR_AWAIT) && (card.commit_ok != 0U)                                                      // | || [C.1.1] RDY_OK1 ||
      && (card.baton_mask == (uint8_t)OMNI_FS_SECTOR_CUMULATIVE_MASK);                                             // ==| || [C.1.1] RDY_OK2 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 1 ABI) ]--------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 512B align, CRC-32C SB & CoW ok; baton 0x03 )          | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback, CoW rollback or narrow mode 038C )    | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> align/slab, gen drift or cfg 0389..8B )    | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> CRC-32C flip, void rev or lock disarm 0387..88 )           | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 1 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives ofd.h..fs.h & ASM TUs verifiable Floor 4B Leaf 1 identity & clean C++ extern closure.         | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[ofd.h, zone.h, fs.h, track_3]                       | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 4B Leaf 1 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_FS_SECTOR_HEADER_ID "omnicode.track0.bedrock.fs.sector.h"                                               // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 4B Leaf 1 Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_FS_SECTOR_SEALED OMNI_U_CONST(1)                                                                      // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x03 strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving 512-byte sectors, CRC-32C superblocks & CoW        : || [C.5] HUMAN     ||
// ||   :   rollbacks stand sound before passing baton 0x03 upward to ofd.h.                                            : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating over O(1) Floor 0/2D + Leaf 0       : || [C.5] ENGINE    ||
// ||   :   sealed joints, exporting OMNI_FS_SECTOR_HEADER_ID/SEALED and closing extern "C" cleanly ahead of fs/ofd.h.  : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 512B align, CRC-32C SB & CoW ok, baton 0x03 out.             : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback, CoW rollback or narrow mode (038C).   : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; align/slab, gen drift or cfg fault (0389..8B).        : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; CRC-32C flip, void rev or lock disarm (0387..88).                : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key John 15:3 (open:WEB) [C109.223[++-+0]]                                                   : || [C.5] 3RD_KEY   ||
// ||   :   "You are already pruned clean because of the word which I have spoken to you."                              : || [C.5] THIRD_TXT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_FS_SECTOR_H */
