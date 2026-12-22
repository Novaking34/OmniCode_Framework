// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 4B Re-Entrant VaultFS Hub | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 4-leaf DAG, 5/16 coh, Limb 0x0400 & VFS5.| || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Floor 4B fs.h brief.    | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/fs/fs.h                            | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.fs.fs.h                                                                  | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 4B Sub-Hub (4-Leaf VaultFS Linear DAG Router, Limb 0x0400 & 128B VFS5)   | || [M.2] LAYER     ||
// || | @archetype     c_sub_orchestrator | facade_umbrella | floor4_fs_hub                                             | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_sub_orchestrator ] | Option A 143+1 LF = 144 B                  | || [M.2] ONTOLOGY  ||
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
// || | @system        OmniCode Track 0 Floor 4B VaultFS Passive Storage Substrate (Limb 0x0400, 4-Leaf Sub-Hub)        | || [M.4] SYSTEM    ||
// || | @role          Split-Guard 4-Leaf VaultFS Router (types->sector->ofd->zone), Frontier Pruning & 128B VFS5 POD   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 4B Sub-Hub, 5/16 Coherent DAG States, Baton 0x00..0x0F) | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | zero_float | zero_libc | c99..c23 + c++11..23 | asm | || [M.5] PROFILE   ||
// || | @scale         O(1) single-frontier dispatch (frontier<=1); 8B cfg + 20B Flight Card + 128B VFS5 Spec Table     | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_sub_orchestrator | split_guard_reentrant | asm_safe                                            | || [EXT] FORMAT    ||
// || | @width_ladder  4 Leaves [0x01 types -> 0x02 sector -> 0x04 ofd -> 0x08 zone] | 5/16 Coherent DAG States         | || [EXT] LADDER    ||
// || | @envelope      VFS5 0x56465335 | Limb 0x0400 | TIP_MASK in {00,01,02,04,08} | BATON=0x0F | 0x0399..0x039E       | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:fs_hub subsystems:3 class:c_sub_orchestrator floor:4 limb:0x0400        | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude.h, sentinels/codes.h, fs/{types,sector,ofd,zone}.h | out: Track 3/7 & Wave D         | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Split-Guard: FS_CORE_H closes in O.4.3; Blocks 3..5 re-enter cleanly across 0x00..0x0F.       | || [M.6] INVAR 2   ||
// || |                3. Stage-0 OMNI_FS_NEED_NONE compiles cleanly; frontier tip <= 1 prevents duplicate leaf walks.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Genesis 9:9                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "And I, behold, I establish my covenant with you, and with your seed after you;"                            : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Genesis 22:17                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "that I will bless you greatly, and I will multiply your seed greatly like the stars of the heavens, and    : || [Z:-1] LIGHT    ||
// ||   :    like the sand which is on the seashore. Your seed will possess the gate of his enemies."                   : || [Z:-1] LIGHT+   ||
// ||   : @principle     Route 4-leaf Floor 4B VaultFS DAG (types..zone) with single tip & 128B VFS5                    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:e2584e1532b478cebf6957f9:89dfcae5ba2761279ed0585656a2d732ac4c2e64da4d84ae      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Unites VaultFS's 13 file kinds, 512-byte sectors & Merkle CoW, 64-byte room cards,   : || [M.8] HUMAN     ||
// ||   :     and T4 safe zone airlocks under one Floor 4B doorway ready for Track 3 storage with zero live OS I/O.     : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Re-entrant Split-Guard Floor 4B sub-orchestrator (Limb 0x0400, 4-leaf : || [M.8] ENGINE    ||
// ||   :     DAG 0x00..0x0F, 5/16 coherent states, single frontier-tip pruning, 128B VFS5 table & 0x0399..0x039E).     : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_sub_orchestrator | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true: || [M.9] CONTRACT  ||
// ||   : Identity, 4-leaf split-guard DAG, Limb 0x0400, single frontier-tip pruning & V2 seal locked; yielding -> B2.  : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Once-Guarded Core & 8B/20B/128B POD| [Z:+1] OPEN   || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 4B Hub Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_sub_orchestrator           : Re-entrant freestanding C99..C23 + C++11..23 + ASM Floor 4B FS Hub.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Core Guard  : Hoverable @file docstring + FS_CORE_H once-guard (closed before B3).  | || [O.0] ITEM_1    ||
// || | - [O.2]    Floor 0 + Codes Firewall     : Mounts prelude.h & sentinels/codes.h ONLY outside !__ASSEMBLER__.     | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, Limb 0x0400, 4 leaf bits, 0x07 upstream, 5/16 DAG & VFS5 magic.| || [O.0] ITEM_3    ||
// || | - [O.4]    Config, Clamps & Hub PODs    : Config seam, coherent DEF_MASK clamps, 8B/20B/128B PODs & CORE close. | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience split-guard model + verified c_sub_orchestrator gate.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Core Once-Guard (Closed Before Block 3) | Z=0 THRESHOLD ]-------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and OMNICODE_TRACK0_BEDROCK_FS_CORE_H once-guard.                      | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Guards static Floor 4B axioms and Hub PODs once while leaving Blocks 3..5 free to re-enter cleanly. | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Defines CORE_H before prelude.h & codes.h so C99..C++23 and GAS/NASM share all 4-bit DAG axioms.    | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 4B Re-Entrant VaultFS Hub (4-Leaf Linear DAG Router, Limb 0x0400). */                 // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_FS_CORE_H                                                                            // | || [O.1] GUARD_IF  ||
/** @brief Once-guard locking static Floor 4B Hub axioms & PODs; Blocks 3..5 stay re-entrant. */                     // | || [O.1] DOC_GRD   ||
#define OMNICODE_TRACK0_BEDROCK_FS_CORE_H                                                                          // ==| || [PIN] CORE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0 Prelude & Floor 2A Codes Intake Firewall (C/C++ & ASM-Safe) | Z=0 FIREWALL ]-------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Mounts Floor 0 bedrock/prelude.h and Floor 2A sentinels/codes.h before !__ASSEMBLER__ for ASM too.  | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Supplies OMNI_U_CONST, OMNI_STATIC_ASSERT, OMNI_TRIPWIRE & Tryte5 codes even at NEED_NONE (0x00).   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes prelude.h and codes.h inside CORE_H once-guard so re-entrant passes never re-walk bases.   | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, Limb 0x0400, 4-Leaf Bit Masks, 5/16 DAG & VFS5 Magic | Z=0 AXIOMS ]--------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, Limb 0x0400, flag/mask primitives, 4 leaf bits, 0x07 upstream, 5/16 DAG & 8/20/128B.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates magic literals across re-entrant Block 3..5 routing, single frontier tip & fault benches.| || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Hub constants; O.3.2 mirrors axioms as hoverable enums and fault-probe tokens.  | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Limb, Flag, 4-Leaf Bit, Upstream Mask & POD Geometry Pins ]----------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Track 0 Floor 4B Hub interface ABI revision pin (Rev 5). */                                     // | || [O.3.1] DOC_HRV ||
#define OMNI_FS_HUB_INTERFACE_REV OMNI_U_CONST(5)                                                                  // ==| || [PIN] H_REV=5   ||
#ifndef OMNI_FS_INTERFACE_REV                                                                                        // | || [O.3.1] PRV_IF  ||
/** @brief Canonical Track 0 Floor 4B VaultFS interface revision pinned to Rev 5 (5). */                             // | || [O.3.1] DOC_PRV ||
#define OMNI_FS_INTERFACE_REV OMNI_U_CONST(5)                                                                      // ==| || [PIN] REV=5     ||
#endif /* OMNI_FS_INTERFACE_REV */                                                                                   // | || [O.3.1] PRV_END ||
#if (OMNI_FS_INTERFACE_REV != OMNI_FS_HUB_INTERFACE_REV)                                                             // | || [O.3.1] CHK_REV ||
#error "O.3 OMNI_FS_INTERFACE_REV diverged from Rev 5 VaultFS hub pin"                                               // | || [O.3.1] ERR_REV ||
#endif                                                                                                               // | || [O.3.1] END_CHK ||
#ifndef OMNI_FS_BEDROCK_LIMB_BIT                                                                                     // | || [O.3.1] LMB_IF  ||
/** @brief Bedrock Bit 10 limb assignment for Floor 4B fs/ (0x0400 = 1024). */                                       // | || [O.3.1] DOC_LMB ||
#define OMNI_FS_BEDROCK_LIMB_BIT OMNI_U_CONST(0x0400)                                                              // ==| || [PIN] LIMB_400  ||
#endif /* OMNI_FS_BEDROCK_LIMB_BIT */                                                                                // | || [O.3.1] LMB_END ||
/** @brief Floor 4B prerequisite limb mask in bedrock.h 16-bit DAG (0x03CF). */                                      // | || [O.3.1] DOC_RLM ||
#define OMNI_FS_REQ_LIMB_MASK OMNI_U_CONST(0x03CF)                                                                   // | || [PIN] REQ_03CF  ||
/** @brief Symbolic off/false routing flag value (0) eliminating bare literals in Block 3..5. */                     // | || [O.3.1] DOC_OFF ||
#define OMNI_FS_FLAG_OFF OMNI_U_CONST(0)                                                                             // | || [PIN] FLAG_OFF  ||
/** @brief Symbolic on/true routing flag value (1) eliminating bare literals in Block 3..5. */                       // | || [O.3.1] DOC_ON  ||
#define OMNI_FS_FLAG_ON OMNI_U_CONST(1)                                                                              // | || [PIN] FLAG_ON   ||
/** @brief Empty Floor 4B stage mask representing zero active VaultFS leaves (0x00 = Stage 0). */                    // | || [O.3.1] DOC_NON ||
#define OMNI_FS_MASK_NONE OMNI_U_CONST(0)                                                                            // | || [PIN] MASK=0x00 ||
/** @brief Floor 4B Leaf 0 (types.h) bit mask (1 << 0 = 0x01). */                                                    // | || [O.3.1] DOC_B0  ||
#define OMNI_FS_BIT_TYPES (OMNI_U_CONST(1) << 0)                                                                     // | || [PIN] BIT_0     ||
/** @brief Floor 4B Leaf 1 (sector.h) bit mask (1 << 1 = 0x02). */                                                   // | || [O.3.1] DOC_B1  ||
#define OMNI_FS_BIT_SECTOR (OMNI_U_CONST(1) << 1)                                                                    // | || [PIN] BIT_1     ||
/** @brief Floor 4B Leaf 2 (ofd.h) bit mask (1 << 2 = 0x04). */                                                      // | || [O.3.1] DOC_B2  ||
#define OMNI_FS_BIT_OFD (OMNI_U_CONST(1) << 2)                                                                       // | || [PIN] BIT_2     ||
/** @brief Floor 4B Leaf 3 (zone.h) bit mask (1 << 3 = 0x08). */                                                     // | || [O.3.1] DOC_B3  ||
#define OMNI_FS_BIT_ZONE (OMNI_U_CONST(1) << 3)                                                                      // | || [PIN] BIT_3     ||
/** @brief Coherent Stage 1 mask: Leaf 0 types.h active (0x01). */                                                   // | || [O.3.1] DOC_M0  ||
#define OMNI_FS_MASK_TYPES OMNI_U_CONST(0x01)                                                                        // | || [PIN] MASK=0x01 ||
/** @brief Coherent Stage 2 mask: Leaf 0..1 types|sector active (0x03). */                                           // | || [O.3.1] DOC_M1  ||
#define OMNI_FS_MASK_SECTOR OMNI_U_CONST(0x03)                                                                       // | || [PIN] MASK=0x03 ||
/** @brief Coherent Stage 3 mask: Leaf 0..2 types|sector|ofd active (0x07). */                                       // | || [O.3.1] DOC_M2  ||
#define OMNI_FS_MASK_OFD OMNI_U_CONST(0x07)                                                                          // | || [PIN] MASK=0x07 ||
/** @brief Upstream leaves required before zone.h may mount (types|sector|ofd = 0x07). */                            // | || [O.3.1] DOC_UP  ||
#define OMNI_FS_UPSTREAM_LEAVES_MASK OMNI_U_CONST(0x07)                                                              // | || [PIN] UP=0x07   ||
/** @brief Full 4-bit Floor 4B active mask spanning bits 0..3 (0x0F = all 4 VaultFS leaves). */                      // | || [O.3.1] DOC_ALL ||
#define OMNI_FS_MASK_ALL OMNI_U_CONST(0x0F)                                                                        // ==| || [PIN] MASK=0x0F ||
/** @brief Total atomic Floor 4B VaultFS leaf headers governed by fs.h (4 submodules). */                            // | || [O.3.1] DOC_SMC ||
#define OMNI_FS_SUBMODULE_COUNT OMNI_U_CONST(4)                                                                    // ==| || [PIN] SUBMOD=4  ||
#define OMNI_FS_SUBSYSTEM_COUNT OMNI_U_CONST(4)                                                                      // | || [PIN] SUBSYS=4  ||
#define OMNI_FS_LEAF_COUNT OMNI_U_CONST(4)                                                                           // | || [PIN] LEAVES=4  ||
/** @brief Exact coherent Floor 4B DAG subset count (5 of 16: 0x00,0x01,0x03,0x07,0x0F). */                          // | || [O.3.1] DOC_CST ||
#define OMNI_FS_COHERENT_STATES OMNI_U_CONST(5)                                                                    // ==| || [PIN] COH_ST=5  ||
/** @brief Cardinality of the 4-bit Floor 4B mask power set (2^4 = 16). */                                           // | || [O.3.1] DOC_MSP ||
#define OMNI_FS_MASK_SPACE OMNI_U_CONST(16)                                                                          // | || [PIN] SPACE=16  ||
/** @brief Exact ABI byte sizes of Hub cfg (8B), Flight Card (20B) & Spec Table (128B). */                           // | || [O.3.1] DOC_SZ  ||
#define OMNI_FS_POD_CFG_BYTES OMNI_U_CONST(8)                                                                        // | || [PIN] CFG=8B    ||
#define OMNI_FS_POD_FC_BYTES OMNI_U_CONST(20)                                                                        // | || [PIN] FC=20B    ||
#define OMNI_FS_SPEC_TABLE_BYTES OMNI_U_CONST(128)                                                                 // ==| || [PIN] SPEC=128B ||
/** @brief ASCII magic "VFS5" (0x56465335) pinning 128B omnicode_fs_spec_table_t integrity. */                       // | || [O.3.1] DOC_MAG ||
#define OMNI_FS_SPEC_TABLE_MAGIC OMNI_U_CONST(0x56465335)                                                          // ==| || [PIN] VFS5_MAG  ||
/** @brief Disjoint Floor 4B Hub error band (0x0399..0x039E matching data/abi/error_codes/fs). */                    // | || [O.3.1] DOC_ERR ||
#define OMNI_FS_HUB_ERR_VOID_REV OMNI_U_CONST(0x0399)                                                                // | || [ERR] 0x0399    ||
#define OMNI_FS_HUB_ERR_UPSTREAM_FRONTIER OMNI_U_CONST(0x039A)                                                       // | || [ERR] 0x039A    ||
#define OMNI_FS_HUB_ERR_INCOHERENT_MASK OMNI_U_CONST(0x039B)                                                         // | || [ERR] 0x039B    ||
#define OMNI_FS_HUB_ERR_SPEC_PARITY OMNI_U_CONST(0x039C)                                                             // | || [ERR] 0x039C    ||
#define OMNI_FS_HUB_ERR_CFG_CORRIDOR OMNI_U_CONST(0x039D)                                                            // | || [ERR] 0x039D    ||
#define OMNI_FS_HUB_ERR_PARTIAL_AWAIT OMNI_U_CONST(0x039E)                                                           // | || [ERR] 0x039E    ||
// || | ---[ O.3.2: Hoverable Hub Axiom Enumeration & Fault-Probe Constants (!__ASSEMBLER__) ]------------------------- | || [O.3.2] AX_ENUM ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C++] OPN_AX    ||
extern "C" {                                                                                                         // | || [C++] EXT_AX    ||
#endif                                                                                                               // | || [C++] E_OPN_AX  ||
/** @brief Hoverable enum mirroring Floor 4B Hub ABI & fault pins (0 runtime footprint). */                          // | || [O.3.2] DOC_AXE ||
enum omnicode_fs_hub_axioms {                                                                                        // | || [O.3.2] AX_OPN  ||
  OMNI_FS_AXIOM_REV = 5,            /**< Floor 4B Hub Rev 5 ABI pin (INTERFACE_REV). */                              // | || [O.3.2] AX_REV  ||
  OMNI_FS_AXIOM_LEAVES = 4,         /**< Total Floor 4B atomic leaves (types..zone = 4). */                          // | || [O.3.2] AX_LVS  ||
  OMNI_FS_AXIOM_COH_ST = 5,         /**< Coherent DAG subsets out of 16 (0x00..0x0F = 5). */                         // | || [O.3.2] AX_COH  ||
  OMNI_FS_AXIOM_SPACE = 16,         /**< Full 4-bit mask sweep cardinality (2^4 = 16). */                            // | || [O.3.2] AX_SPC  ||
  OMNI_FS_AXIOM_UPSTREAM = 7,       /**< Upstream leaves mask types..ofd (0x07 = 7). */                              // | || [O.3.2] AX_UPS  ||
  OMNI_FS_AXIOM_MASK_ALL = 15,      /**< Full 4-leaf Floor 4B mask (0x0F = 15). */                                   // | || [O.3.2] AX_ALL  ||
  OMNI_FS_AXIOM_CFG_B = 8,          /**< Stack-only FS hub cfg POD size (8B, 0 pad). */                              // | || [O.3.2] AX_CFG8 ||
  OMNI_FS_AXIOM_FC_B = 20,          /**< Stack-only FS hub Flight Card size (20B). */                                // | || [O.3.2] AX_FC20 ||
  OMNI_FS_AXIOM_SPEC_B = 128,       /**< Stack-only Floor 5 VFS5 spec table POD (128B). */                           // | || [O.3.2] AX_SP12 ||
  OMNI_FS_AXIOM_ERR_LO = 0x0381,    /**< Floor 4B error band lower bound (0x0381). */                                // | || [O.3.2] AX_ELO  ||
  OMNI_FS_AXIOM_ERR_HI = 0x039E,    /**< Floor 4B error band upper bound (0x039E). */                                // | || [O.3.2] AX_EHI  ||
  OMNI_FS_VOID_REV = 0,             /**< Void zero revision probe triggering NULL:HALT (-2). */                      // | || [O.3.2] AX_VRV  ||
  OMNI_FS_STALE_REV_LO = 4,         /**< Stale low revision probe (Rev 4 -> -1:ROLLBACK). */                         // | || [O.3.2] AX_SRL  ||
  OMNI_FS_STALE_REV_HI = 6,         /**< Stale high revision probe (Rev 6 -> -1:ROLLBACK). */                        // | || [O.3.2] AX_SRH  ||
  OMNI_FS_BAD_FLAG = 2,             /**< Bad flag probe (2 > 1 -> -1:ROLLBACK). */                                   // | || [O.3.2] AX_BFL  ||
  OMNI_FS_BAD_SEC_ONLY = 2,         /**< Incoherent mask: SECTOR without TYPES (0x02). */                            // | || [O.3.2] AX_B02  ||
  OMNI_FS_BAD_GAP_OFD = 5,          /**< Incoherent mask: TYPES|OFD without SECTOR (0x05). */                        // | || [O.3.2] AX_B05  ||
  OMNI_FS_BAD_ZONE_ONLY = 8,        /**< Incoherent mask: ZONE without 0x07 upstream (0x08). */                      // | || [O.3.2] AX_B08  ||
  OMNI_FS_BAD_NO_TYPES = 14,        /**< Incoherent mask: 0x0E missing Leaf 0 TYPES (0x0E). */                       // | || [O.3.2] AX_B0E  ||
  OMNI_FS_BAD_MASK_OOB = 16         /**< Out-of-ceiling 5-bit probe mask (0x10 > 0x0F). */                           // | || [O.3.2] AX_B10  ||
};                                                                                                                   // | || [O.3.2] AX_END  ||
/** @brief 16-bit & 8-bit void/poison ABI sentinels and 64-bit golden VFS5 spec witnesses. */                        // | || [O.3.2] DOC_PRV ||
#define OMNI_FS_POISON_REV ((uint16_t)OMNI_U_CONST(0xFFFF))                                                          // | || [PIN] POIS16    ||
#define OMNI_FS_POISON_U8 ((uint8_t)OMNI_U_CONST(0xFF))                                                              // | || [PIN] POIS8     ||
#define OMNI_FS_VEC_HEALTH_LE64 ((uint64_t)0x6939DA4D00000000ULL)                                                    // | || [PIN] V_HLTH    ||
#define OMNI_FS_VEC_CAP48_MASK ((uint64_t)0x0000FFFFFFFFFFFFULL)                                                     // | || [PIN] V_CAP48   ||
#define OMNI_FS_VEC_CAP48_HI16 ((uint64_t)0xFFFF000000000000ULL)                                                     // | || [PIN] V_HI16    ||
#define OMNI_FS_VEC_VFS5_U64 ((uint64_t)0x0000000056465335ULL)                                                       // | || [PIN] V_VFS5    ||
#define OMNI_FS_VEC_OFD1_U64 ((uint64_t)0x000000004F464431ULL)                                                       // | || [PIN] V_OFD1    ||
#ifdef __cplusplus                                                                                                   // | || [C++] CLS_AX    ||
}                                                                                                                    // | || [C++] E_EXT_AX  ||
#endif                                                                                                               // | || [C++] E_CLS_AX  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Coherent DEF_MASK Clamps, 8B/20B/128B Hub PODs & CORE_H Closure | Z=0 FALLBACK ]----------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes config, clamps DEF_MASK inside 5 coherent DAG states, defines 8/20/128B PODs & closes CORE.  | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Hub defaults & pure C99 coherence check once while letting Blocks 3..5 re-enter per stage.  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps linear DAG; O.4.3 emits PODs, coherence fn & closes FS_CORE_H.    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & FS Hub Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_FS_HAS_GEN_CONFIG 1                                                                                     // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_FS_HAS_GEN_CONFIG                                                                                       // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_FS_HAS_GEN_CONFIG 0                                                                                     // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 4B Hub O.4.1 intake seam. */                                // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_FS_HAS_GEN_CONFIG                                                           // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if !defined(OMNI_FS_DEF_MASK) && defined(OMNI_FS_DEF_MASK_HEX)                                                      // | || [O.4.1] BR_DMK  ||
/** @brief Bridge generated/CLI OMNI_FS_DEF_MASK_HEX to Hub target leaf mask. */                                     // | || [O.4.1] DOC_BDM ||
#define OMNI_FS_DEF_MASK OMNI_FS_DEF_MASK_HEX                                                                        // | || [O.4.1] SET_BDM ||
#endif                                                                                                               // | || [O.4.1] END_BDM ||
#if !defined(OMNI_FS_STAGE_EXPLICIT_DEFAULT) && defined(OMNI_FS_STAGE_EXPLICIT)                                      // | || [O.4.1] BR_EXP  ||
/** @brief Bridge generated/CLI OMNI_FS_STAGE_EXPLICIT into _DEFAULT switch. */                                      // | || [O.4.1] DOC_BEX ||
#define OMNI_FS_STAGE_EXPLICIT_DEFAULT OMNI_FS_STAGE_EXPLICIT                                                        // | || [O.4.1] SET_BEX ||
#endif                                                                                                               // | || [O.4.1] END_BEX ||
#if !defined(OMNI_FS_REQUIRE_ALL_DEFAULT) && defined(OMNI_FS_REQUIRE_ALL)                                            // | || [O.4.1] BR_REQ  ||
/** @brief Bridge generated/CLI OMNI_FS_REQUIRE_ALL into _DEFAULT closure latch. */                                  // | || [O.4.1] DOC_BRQ ||
#define OMNI_FS_REQUIRE_ALL_DEFAULT OMNI_FS_REQUIRE_ALL                                                              // | || [O.4.1] SET_BRQ ||
#endif                                                                                                               // | || [O.4.1] END_BRQ ||
#if (OMNI_FS_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                                // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_FS_CFG_INJECTED 1                                                                                       // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_FS_DEF_MASK) || defined(OMNI_FS_STAGE_EXPLICIT_DEFAULT)                                           // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MASK or STAGE_EXPLICIT override applied. */                        // | || [O.4.1] DOC_IN2 ||
#define OMNI_FS_CFG_INJECTED 1                                                                                       // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_FS_REQUIRE_ALL_DEFAULT) || defined(OMNI_FS_REQUIRE_ALL)                                           // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D REQUIRE_ALL override applied. */                                       // | || [O.4.1] DOC_IN3 ||
#define OMNI_FS_CFG_INJECTED 1                                                                                       // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 Hub fallback policy applies. */                        // | || [O.4.1] DOC_IN0 ||
#define OMNI_FS_CFG_INJECTED 0                                                                                       // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Hub Stage Corridor Rungs & Compile-Time Linear-Chain Clamps ]-------------------------- | || [O.4.2] RUNGS   ||
#ifndef OMNI_FS_DEF_MASK                                                                                             // | || [O.4.2] IF_DMK  ||
/** @brief Quarantined bare-include target leaf mask (default 0x0F = all 4 leaves; -D tunable). */                   // | || [O.4.2] DOC_DMK ||
#define OMNI_FS_DEF_MASK OMNI_FS_MASK_ALL                                                                            // | || [DFLT] DEF_0X0F ||
#endif /* OMNI_FS_DEF_MASK */                                                                                        // | || [O.4.2] END_DMK ||
#ifndef OMNI_FS_STAGE_EXPLICIT_DEFAULT                                                                               // | || [O.4.2] IF_EXP  ||
/** @brief Quarantined bare-include explicit-stage switch (0 = auto DEF_MASK; 1 = explicit only). */                 // | || [O.4.2] DOC_EXP ||
#define OMNI_FS_STAGE_EXPLICIT_DEFAULT OMNI_FS_FLAG_OFF                                                              // | || [DFLT] EXP=0    ||
#endif /* OMNI_FS_STAGE_EXPLICIT_DEFAULT */                                                                          // | || [O.4.2] END_EXP ||
#ifndef OMNI_FS_REQUIRE_ALL_DEFAULT                                                                                  // | || [O.4.2] IF_REQ  ||
/** @brief Quarantined full-closure policy latch (1 = require 0x0F for +1; 0 = partial rest). */                     // | || [O.4.2] DOC_REQ ||
#define OMNI_FS_REQUIRE_ALL_DEFAULT OMNI_FS_FLAG_ON                                                                  // | || [DFLT] REQ=1    ||
#endif /* OMNI_FS_REQUIRE_ALL_DEFAULT */                                                                             // | || [O.4.2] END_REQ ||
#if (OMNI_FS_DEF_MASK > OMNI_FS_MASK_ALL)                                                                            // | || [O.4.2] CLM_MAX ||
#error "O.4 OMNI_FS_DEF_MASK breached O.3 4-bit ceiling (0x0F)"                                                      // | || [O.4.2] ERR_MAX ||
#endif                                                                                                               // | || [O.4.2] END_CMX ||
#if (OMNI_FS_DEF_MASK < OMNI_FS_MASK_NONE)                                                                           // | || [O.4.2] CLM_MIN ||
#error "O.4 OMNI_FS_DEF_MASK breached O.3 floor (0x00)"                                                              // | || [O.4.2] ERR_MIN ||
#endif                                                                                                               // | || [O.4.2] END_CMN ||
#if (OMNI_FS_STAGE_EXPLICIT_DEFAULT > OMNI_FS_FLAG_ON)                                                               // | || [O.4.2] CLM_EX1 ||
#error "O.4 OMNI_FS_STAGE_EXPLICIT_DEFAULT must be 0 or 1"                                                           // | || [O.4.2] ERR_EX1 ||
#endif                                                                                                               // | || [O.4.2] END_CE1 ||
#if (OMNI_FS_STAGE_EXPLICIT_DEFAULT < OMNI_FS_FLAG_OFF)                                                              // | || [O.4.2] CLM_EX0 ||
#error "O.4 OMNI_FS_STAGE_EXPLICIT_DEFAULT must not be negative"                                                     // | || [O.4.2] ERR_EX0 ||
#endif                                                                                                               // | || [O.4.2] END_CE0 ||
#if (OMNI_FS_REQUIRE_ALL_DEFAULT > OMNI_FS_FLAG_ON)                                                                  // | || [O.4.2] CLM_RQ1 ||
#error "O.4 OMNI_FS_REQUIRE_ALL_DEFAULT must be 0 or 1"                                                              // | || [O.4.2] ERR_RQ1 ||
#endif                                                                                                               // | || [O.4.2] END_CR1 ||
#if (OMNI_FS_REQUIRE_ALL_DEFAULT < OMNI_FS_FLAG_OFF)                                                                 // | || [O.4.2] CLM_RQ0 ||
#error "O.4 OMNI_FS_REQUIRE_ALL_DEFAULT must not be negative"                                                        // | || [O.4.2] ERR_RQ0 ||
#endif                                                                                                               // | || [O.4.2] END_CR0 ||
#if (((OMNI_FS_DEF_MASK) & OMNI_FS_BIT_SECTOR) != OMNI_FS_MASK_NONE)                                                 // | || [O.4.2] DAG_SEC ||
#if (((OMNI_FS_DEF_MASK) & OMNI_FS_MASK_TYPES) != OMNI_FS_MASK_TYPES)                                                // | || [O.4.2] DAG_S1  ||
#error "O.4 incoherent OMNI_FS_DEF_MASK: SECTOR (0x02) requires TYPES (0x01)"                                        // | || [O.4.2] ERR_SEC ||
#endif                                                                                                               // | || [O.4.2] E_DS1   ||
#endif                                                                                                               // | || [O.4.2] E_DSEC  ||
#if (((OMNI_FS_DEF_MASK) & OMNI_FS_BIT_OFD) != OMNI_FS_MASK_NONE)                                                    // | || [O.4.2] DAG_OFD ||
#if (((OMNI_FS_DEF_MASK) & OMNI_FS_MASK_SECTOR) != OMNI_FS_MASK_SECTOR)                                              // | || [O.4.2] DAG_O1  ||
#error "O.4 incoherent OMNI_FS_DEF_MASK: OFD (0x04) requires TYPES|SECTOR (0x03)"                                    // | || [O.4.2] ERR_OFD ||
#endif                                                                                                               // | || [O.4.2] E_DO1   ||
#endif                                                                                                               // | || [O.4.2] E_DOFD  ||
#if (((OMNI_FS_DEF_MASK) & OMNI_FS_BIT_ZONE) != OMNI_FS_MASK_NONE)                                                   // | || [O.4.2] DAG_ZON ||
#if (((OMNI_FS_DEF_MASK) & OMNI_FS_MASK_OFD) != OMNI_FS_MASK_OFD)                                                    // | || [O.4.2] DAG_Z1  ||
#error "O.4 incoherent OMNI_FS_DEF_MASK: ZONE (0x08) requires 0x07 upstream"                                         // | || [O.4.2] ERR_ZON ||
#endif                                                                                                               // | || [O.4.2] E_DZ1   ||
#endif                                                                                                               // | || [O.4.2] E_DZON  ||
// || | ---[ O.4.3: Hub Twin-Rail Enums, 8B/20B/128B POD Ontology, DAG Coherence Helper & CORE_H Closure ]------------- | || [O.4.3] ONTOLOGY||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
/** @brief Orthogonal 2-bit provenance bitmask (FALLBACK=0, CONFIG=1, DATA=2, CONFIG_DATA=3). */                     // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_fs_hub_source OMNI_ENUM_U32 {                                                                  // | || [O.4.3] SRC_ENM ||
  OMNI_FS_SRC_FALLBACK = 0,    /**< Pure O.4.2 survival fallback (0:AWAIT). */                                       // | || [O.4.3] SRC_FLB ||
  OMNI_FS_SRC_CONFIG = 1,      /**< Config bit: header/-D or config/ (0:AWAIT). */                                   // | || [O.4.3] SRC_CFG ||
  OMNI_FS_SRC_DATA = 2,        /**< Data bit: caller or data/abi/ payload. */                                        // | || [O.4.3] SRC_DAT ||
  OMNI_FS_SRC_CONFIG_DATA = 3  /**< Combined CONFIG|DATA overlay (0:AWAIT). */                                       // | || [O.4.3] SRC_CFD ||
} omnicode_fs_hub_source_t;                                                                                          // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI status for Floor 4B Hub resolution & stage gates (+1/0/-1/-2). */                          // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_fs_hub_status {                                                                                // | || [O.4.3] ST_ENUM ||
  OMNI_FS_HUB_PROCEED = 1,   /**< +1:PROCEED: 0x0F ALL loaded, zone tip & Rev 5 ok. */                               // | || [+1] PROCEED    ||
  OMNI_FS_HUB_AWAIT = 0,     /**< 0:AWAIT: fallback or partial DAG 0x00..0x07 (0x039E). */                           // | || [0] AWAIT       ||
  OMNI_FS_HUB_ROLLBACK = -1, /**< Reject -1:ROLLBACK: bad mask, stale rev, flag, sink. */                            // | || [-1] ROLLBACK   ||
  OMNI_FS_HUB_HALT = -2      /**< Fail-closed NULL:HALT (-2): void/poison/seal breach. */                            // | || [NULL] HALT     ||
} omnicode_fs_hub_status_t;                                                                                          // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_fs_hub_cpi_signal {                                                                            // | || [O.4.3] CPI_ENM ||
  OMNI_FS_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed 0x0F Floor 4B VaultFS ground clear. */                         // | || [+1] CPI_CLEAR  ||
  OMNI_FS_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on override or partial linear DAG. */                         // | || [0] CPI_CATCH   ||
  OMNI_FS_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary signal on incoherent stage mask. */                        // | || [-1] CPI_THROW  ||
  OMNI_FS_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed tripwire on void/seal breach. */                          // | || [NULL] CPI_TRIP ||
} omnicode_fs_hub_cpi_signal_t;                                                                                      // | || [O.4.3] CPI_END ||
/** @brief Stack-only 8B POD Floor 4B Hub policy card (2B align, 0 pad, #[repr(C)] ABI ready). */                    // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_fs_cfg {                                                                                     // | || [O.4.3] CFG_STR ||
  uint16_t interface_rev;       /**< Interface rev pinned to HUB_INTERFACE_REV=5 (bytes 0..1). */                    // | || [POD] REV       ||
  uint8_t def_mask;             /**< Coherent 4-bit Floor 4B target mask in 0x00..0x0F (byte 2). */                  // | || [POD] DEF_MASK  ||
  uint8_t stage_explicit;       /**< Stage switch (0=auto DEF_MASK, 1=explicit only, byte 3). */                     // | || [POD] STG_EXP   ||
  uint8_t upstream_leaves_mask; /**< Required upstream leaves types..ofd = 0x07 (byte 4). */                         // | || [POD] UPS_MSK   ||
  uint8_t coherent_states;      /**< Coherent Floor 4B DAG states pinned at 5 (byte 5). */                           // | || [POD] COH_ST    ||
  uint8_t require_all;          /**< 0x0F closure latch (1=full 0x0F, 0=partial rest, byte 6). */                    // | || [POD] REQ_ALL   ||
  uint8_t reserved_pad;         /**< Zero-initialized ABI pad byte (must stay 0, byte 7). */                         // | || [POD] PAD_ZERO  ||
} omnicode_fs_cfg_t;                                                                                               // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying Floor 4B Hub posture & 0x0F FS baton. */                          // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_fs_flight_card {                                                                             // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev;   /**< Interface rev (OMNI_FS_HUB_INTERFACE_REV, bytes 0..3). */                           // | || [FC] INTF_REV   ||
  uint16_t coherent_states; /**< Verified coherent Floor 4B DAG state count (5, bytes 4..5). */                      // | || [FC] COH_ST     ||
  uint8_t active_mask;      /**< Live Floor 4B mounted leaf mask (0x00..0x0F, byte 6). */                            // | || [FC] ACT_MASK   ||
  uint8_t leaf_count;       /**< Floor 4B governed leaf count (4, byte 7). */                                        // | || [FC] LEAF_CNT   ||
  uint8_t tip_mask;         /**< Maximal single frontier audit tip mask (0x08 at 0x0F, byte 8). */                   // | || [FC] TIP_MASK   ||
  uint8_t require_all;      /**< Resolved require_all latch (0/1, byte 9). */                                        // | || [FC] REQ_ALL    ||
  uint8_t source;           /**< Provenance omnicode_fs_hub_source_t (0..3, byte 10). */                             // | || [FC] SOURCE     ||
  uint8_t commit_ok;        /**< Commit latch (1=pass_on/rest, 0=refused/locked, byte 11). */                        // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;       /**< Block 4 A.1 4-leaf seal & Hub verdict {-2,+1} (byte 12). */                         // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;     /**< Block 4 A.2 16-mask sweep & fault-inversion verdict (byte 13). */                   // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;        /**< Block 4 A.3 live 4-Signal Quad hub_triad_gate verdict (byte 14). */                 // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;       /**< Block 4 A.4 5-state DAG & zone tip verdict (byte 15). */                            // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;         /**< Macro CPI- perceptual ground clarity (+1/0/-1/-2, byte 16). */                      // | || [FC] MACRO_CPI  ||
  int8_t micro_si;          /**< Micro -SI execution control state (+1/0/-1/-2, byte 17). */                         // | || [FC] MICRO_SI   ||
  int8_t final_t4;          /**< Twin-rail composite gate meet(macro_cpi, micro_si) (byte 18). */                    // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;       /**< Cumulative Floor 4B baton (0x0F on commit_ok=1, byte 19). */                        // | || [FC] BATON_MSK  ||
} omnicode_fs_flight_card_t;                                                                                       // ==| || [FC] END_FC     ||
/** @brief 128B Floor 5 hydration POD pinning Floor 4B VaultFS ABI ("VFS5", 8B align). */                            // | || [O.4.3] DOC_SPT ||
typedef struct omnicode_fs_spec_table {                                                                              // | || [O.4.3] SPT_STR ||
  uint64_t vec_health_wire_le64;  /**< Golden LE64 Track 3 `.health` witness (bytes 0..7). */                        // | || [POD] SP_HLT    ||
  uint64_t vec_cap48_mask;        /**< Golden @-8 Cap48 low-48-bit mask (bytes 8..15). */                            // | || [POD] SP_C48    ||
  uint64_t vec_cap48_hi16;        /**< Golden @-8 Cap48 forbidden high-16 mask (bytes 16..23). */                    // | || [POD] SP_H16    ||
  uint64_t vec_vfs5_magic_u64;    /**< Golden 64b VFS5 magic witness (bytes 24..31). */                              // | || [POD] SP_VF64   ||
  uint64_t vec_ofd1_magic_u64;    /**< Golden 64b OFD1 magic witness (bytes 32..39). */                              // | || [POD] SP_OF64   ||
  uint64_t vec_sector_bytes_u64;  /**< Golden 512B floppy-sector invariant (bytes 40..47). */                        // | || [POD] SP_SC64   ||
  uint64_t vec_slab_bytes_u64;    /**< Golden 4096B slab size witness (bytes 48..55). */                             // | || [POD] SP_SL64   ||
  uint64_t vec_canon_verses_u64;  /**< Golden 31,102 Scripture ROM verses (bytes 56..63). */                         // | || [POD] SP_VR64   ||
  uint32_t table_magic;           /**< ASCII magic "VFS5" = 0x56465335 (bytes 64..67). */                            // | || [POD] SP_MAG    ||
  uint32_t ofd_magic;             /**< ASCII magic "OFD1" = 0x4F464431 (bytes 68..71). */                            // | || [POD] SP_OFD    ||
  uint32_t health_golden_epoch;   /**< Track 3 `.health` UTC epoch 0x6939DA4D (bytes 72..75). */                     // | || [POD] SP_EP     ||
  uint32_t canon_verses;          /**< Canonical Scripture ROM verses = 31102 (bytes 76..79). */                     // | || [POD] SP_VRS    ||
  uint32_t sector_bytes;          /**< Immutable sector width = 512B (bytes 80..83). */                              // | || [POD] SP_S512   ||
  uint32_t slab_bytes;            /**< Default 8-sector slab width = 4096B (bytes 84..87). */                        // | || [POD] SP_S4096  ||
  uint32_t spec_table_bytes;      /**< Fixed 128B omnicode_fs_spec_table_t size (bytes 88..91). */                   // | || [POD] SP_S128   ||
  uint32_t reserved_u32;          /**< Zero-initialized ABI pad word (bytes 92..95). */                              // | || [POD] SP_RU32   ||
  uint16_t interface_rev;         /**< Interface revision pinned at Rev 5 (bytes 96..97). */                         // | || [POD] SP_REV    ||
  uint16_t bedrock_limb_bit;      /**< Future Bedrock Bit 10 limb = 0x0400 (bytes 98..99). */                        // | || [POD] SP_LMB    ||
  uint16_t max_open_fds;          /**< Immutable max open FD cap = 243 (bytes 100..101). */                          // | || [POD] SP_FD     ||
  uint16_t max_mounts;            /**< Immutable max mount cap = 27 (bytes 102..103). */                             // | || [POD] SP_MNT    ||
  uint16_t error_band_lo;         /**< Floor 4B error band low = 0x0381 (bytes 104..105). */                         // | || [POD] SP_ELO    ||
  uint16_t error_band_hi;         /**< Floor 4B error band high = 0x039E (bytes 106..107). */                        // | || [POD] SP_EHI    ||
  uint16_t superblock_bytes;      /**< Fixed 64B omnicode_fs_superblock_t size (bytes 108..109). */                  // | || [POD] SP_SB64   ||
  uint16_t ofd_desc_bytes;        /**< Fixed 64B omnicode_fs_ofd_desc_t size (bytes 110..111). */                    // | || [POD] SP_OD64   ||
  uint8_t leaf_count;             /**< Floor 4B leaf count = 4 (byte 112). */                                        // | || [POD] SP_LV4    ||
  uint8_t mask_all;               /**< Floor 4B full active mask = 0x0F (byte 113). */                               // | || [POD] SP_MK0F   ||
  uint8_t coherent_states;        /**< Coherent Floor 4B DAG state count = 5 (byte 114). */                          // | || [POD] SP_COH5   ||
  uint8_t mask_space;             /**< 4-bit Floor 4B mask power set = 16 (byte 115). */                             // | || [POD] SP_SP16   ||
  uint8_t upstream_leaves_mask;   /**< Upstream mask before zone = 0x07 (byte 116). */                               // | || [POD] SP_UP07   ||
  uint8_t sovereign_ext_count;    /**< Sovereign file extension count = 13 (byte 117). */                            // | || [POD] SP_EX13   ||
  uint8_t xattr_count;            /**< Flip-the-Stone `user.vaultfs.*` xattrs = 8 (byte 118). */                     // | || [POD] SP_XA8    ||
  uint8_t zone_state_count;       /**< T4 Zone Airlock state count = 4 (byte 119). */                                // | || [POD] SP_ZN4    ||
  uint8_t slab_sectors;           /**< Default sectors per slab = 8 (byte 120). */                                   // | || [POD] SP_SL8    ||
  uint8_t ofd_schema_rev;         /**< OFD1 schema revision = 1 (byte 121). */                                       // | || [POD] SP_OR1    ||
  uint8_t merkle_ptr_bytes;       /**< Fixed 32B omnicode_fs_merkle_ptr_t size (byte 122). */                        // | || [POD] SP_MK32   ||
  uint8_t mount_airlock_bytes;    /**< Fixed 32B omnicode_fs_mount_airlock_t size (byte 123). */                     // | || [POD] SP_MA32   ||
  uint8_t health_wire_bytes;      /**< Fixed 8B Track 3 `.health` LE wire size (byte 124). */                        // | || [POD] SP_HW8    ||
  int8_t cap48_csr_slot;          /**< RegBank @-8 whose/rights CSR slot index (byte 125). */                        // | || [POD] SP_CM8    ||
  uint8_t cfg_pod_bytes;          /**< Fixed 8B Hub policy POD size (byte 126). */                                   // | || [POD] SP_CF8    ||
  uint8_t flight_card_bytes;      /**< Fixed 20B Hub Flight Card size (byte 127). */                                 // | || [POD] SP_FC20   ||
} omnicode_fs_spec_table_t;                                                                                        // ==| || [POD] END_SPT   ||
/** @brief Short internal aliases for OMNI_FS_DEFAULT_CFG (zero backslash continuations). */                         // | || [O.4.3] DOC_DRV ||
#define OMNI_FS_DFLT_REV ((uint16_t)OMNI_FS_AXIOM_REV)                                                               // | || [O.4.3] D_REV   ||
#define OMNI_FS_DFLT_MSK ((uint8_t)OMNI_FS_DEF_MASK)                                                                 // | || [O.4.3] D_MSK   ||
#define OMNI_FS_DFLT_STG ((uint8_t)OMNI_FS_STAGE_EXPLICIT_DEFAULT)                                                   // | || [O.4.3] D_STG   ||
#define OMNI_FS_DFLT_UPS ((uint8_t)OMNI_FS_UPSTREAM_LEAVES_MASK)                                                     // | || [O.4.3] D_UPS   ||
#define OMNI_FS_DFLT_COH ((uint8_t)OMNI_FS_COHERENT_STATES)                                                          // | || [O.4.3] D_COH   ||
#define OMNI_FS_DFLT_REQ ((uint8_t)OMNI_FS_REQUIRE_ALL_DEFAULT)                                                      // | || [O.4.3] D_REQ   ||
#define OMNI_FS_DFLT_PAD ((uint8_t)OMNI_FS_FLAG_OFF)                                                                 // | || [O.4.3] D_PAD   ||
#define OMNI_FS_DFLT_HI OMNI_FS_DFLT_REV, OMNI_FS_DFLT_MSK, OMNI_FS_DFLT_STG, OMNI_FS_DFLT_UPS                       // | || [O.4.3] DFLT_HI ||
#define OMNI_FS_DFLT_LO OMNI_FS_DFLT_COH, OMNI_FS_DFLT_REQ, OMNI_FS_DFLT_PAD                                         // | || [O.4.3] DFLT_LO ||
/** @brief Compiled active Floor 4B Hub POD initializer (Rev 5, DEF_MASK, 0x07, 5, pad=0). */                        // | || [O.4.3] DOC_INI ||
#define OMNI_FS_DEFAULT_CFG {OMNI_FS_DFLT_HI, OMNI_FS_DFLT_LO}                                                       // | || [O.4.3] DFLT_CF ||
/** @brief Pure baseline survival fallback Hub POD initializer pinned directly to O.3 rails. */                      // | || [O.4.3] DOC_FB  ||
#define OMNI_FS_FB_MSK ((uint8_t)OMNI_FS_MASK_ALL)                                                                   // | || [O.4.3] FB_MSK  ||
#define OMNI_FS_FB_STG ((uint8_t)OMNI_FS_FLAG_OFF)                                                                   // | || [O.4.3] FB_STG  ||
#define OMNI_FS_FB_REQ ((uint8_t)OMNI_FS_FLAG_ON)                                                                    // | || [O.4.3] FB_REQ  ||
#define OMNI_FS_FB_HI OMNI_FS_DFLT_REV, OMNI_FS_FB_MSK, OMNI_FS_FB_STG, OMNI_FS_DFLT_UPS                             // | || [O.4.3] FB_HI   ||
#define OMNI_FS_FB_LO OMNI_FS_DFLT_COH, OMNI_FS_FB_REQ, OMNI_FS_DFLT_PAD                                             // | || [O.4.3] FB_LO   ||
#define OMNI_FS_FALLBACK_CFG {OMNI_FS_FB_HI, OMNI_FS_FB_LO}                                                          // | || [O.4.3] FLBK_CF ||
/** @brief Return active compiled 8B Floor 4B Hub policy card (O.4.1/O.4.2). */                                      // | || [O.4.3] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_fs_cfg_t omni_fs_default_cfg(void) OMNI_NOEXCEPT {                             // | || [O.4.3] FN_DCF  ||
  const omnicode_fs_cfg_t c = OMNI_FS_DEFAULT_CFG;                                                                   // | || [O.4.3] DCF_C   ||
  return c;                                                                                                        // ==| || [O.4.3] DCF_RET ||
}                                                                                                                    // | || [O.4.3] END_DCF ||
/** @brief Return pure baseline 8B Floor 4B Hub survival fallback policy card (O.3 rails). */                        // | || [O.4.3] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_fs_cfg_t omni_fs_fallback_cfg(void) OMNI_NOEXCEPT {                            // | || [O.4.3] FN_FCF  ||
  const omnicode_fs_cfg_t c = OMNI_FS_FALLBACK_CFG;                                                                  // | || [O.4.3] FCF_C   ||
  return c;                                                                                                        // ==| || [O.4.3] FCF_RET ||
}                                                                                                                    // | || [O.4.3] END_FCF ||
/** @brief True iff Floor 4B Hub policy enforces full 0x0F leaf closure for +1:PROCEED. */                           // | || [O.4.3] DOC_RQA ||
OMNI_NODISCARD static inline bool omni_fs_require_all(void) OMNI_NOEXCEPT {                                          // | || [O.4.3] FN_RQA  ||
  return OMNI_FS_REQUIRE_ALL_DEFAULT != OMNI_FS_FLAG_OFF;                                                          // ==| || [O.4.3] RQA_RET ||
}                                                                                                                    // | || [O.4.3] END_RQA ||
/** @brief True iff Hub provenance tag lies within the 2-bit bitmask corridor [0..3]. */                             // | || [O.4.3] DOC_SV  ||
OMNI_NODISCARD static inline bool omni_fs_source_is_valid(                                                           // | || [O.4.3] FN_SV   ||
    omnicode_fs_hub_source_t src) OMNI_NOEXCEPT {                                                                    // | || [O.4.3] ARG_SV  ||
  return (unsigned int)src <= (unsigned int)OMNI_FS_SRC_CONFIG_DATA;                                               // ==| || [O.4.3] SV_RET  ||
}                                                                                                                    // | || [O.4.3] END_SV  ||
/** @brief True iff Hub provenance is pure Block 2 O.4.2 survival fallback (0). */                                   // | || [O.4.3] DOC_SF  ||
OMNI_NODISCARD static inline bool omni_fs_source_is_fallback(                                                        // | || [O.4.3] FN_SF   ||
    omnicode_fs_hub_source_t src) OMNI_NOEXCEPT {                                                                    // | || [O.4.3] ARG_SF  ||
  return src == OMNI_FS_SRC_FALLBACK;                                                                              // ==| || [O.4.3] SF_RET  ||
}                                                                                                                    // | || [O.4.3] END_SF  ||
/** @brief True iff valid Hub provenance carries the config bit (CONFIG=1 or CONFIG_DATA=3). */                      // | || [O.4.3] DOC_SC  ||
OMNI_NODISCARD static inline bool omni_fs_source_has_config(                                                         // | || [O.4.3] FN_SC   ||
    omnicode_fs_hub_source_t src) OMNI_NOEXCEPT {                                                                    // | || [O.4.3] ARG_SC  ||
  return omni_fs_source_is_valid(src)                                                                                // | || [O.4.3] SC_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_FS_SRC_CONFIG) != 0U);                                           // ==| || [O.4.3] SC_2    ||
}                                                                                                                    // | || [O.4.3] END_SC  ||
/** @brief True iff valid Hub provenance carries the data bit (DATA=2 or CONFIG_DATA=3). */                          // | || [O.4.3] DOC_SD  ||
OMNI_NODISCARD static inline bool omni_fs_source_has_data(                                                           // | || [O.4.3] FN_SD   ||
    omnicode_fs_hub_source_t src) OMNI_NOEXCEPT {                                                                    // | || [O.4.3] ARG_SD  ||
  return (src == OMNI_FS_SRC_DATA) || (src == OMNI_FS_SRC_CONFIG_DATA);                                            // ==| || [O.4.3] SD_RET  ||
}                                                                                                                    // | || [O.4.3] END_SD  ||
/** @brief True iff 4-bit Floor 4B mask is one of the 5 contiguous linear prefixes (0x00..0x0F). */                  // | || [O.4.3] DOC_COH ||
OMNI_NODISCARD static inline bool omni_fs_mask_is_coherent(unsigned int mask) OMNI_NOEXCEPT {                        // | || [O.4.3] COH_FN  ||
  const unsigned int zero = (unsigned int)OMNI_FS_MASK_NONE;                                                         // | || [O.4.3] COH_ZRO ||
  const unsigned int bad = mask & ~(unsigned int)OMNI_FS_MASK_ALL;                                                   // | || [O.4.3] BAD_BIT ||
  if (bad != zero) { return false; }                                                                                 // | || [O.4.3] CHK_RNG ||
  return (((mask + 1U) & mask) == zero);                                                                           // ==| || [O.4.3] COH_OK  ||
}                                                                                                                    // | || [O.4.3] COH_END ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_CLS ||
}                                                                                                                    // | || [C++] END_EXT   ||
#endif                                                                                                               // | || [C++] END_CPP   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
#endif /* OMNICODE_TRACK0_BEDROCK_FS_CORE_H */                                                                     // ==| || [PIN] CORE_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Loads VaultFS's 13 file types, 512B sectors & Merkle CoW, 64B room cards & T4 safe     : || [O.5] HUMAN     ||
// ||   :   zone airlocks under one doorway while letting staged tests climb step-by-step with zero duplicate work.     : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Closes FS_CORE_H before Block 3 after Rev 5, Limb 0x0400, coherent      : || [O.5] ENGINE    ||
// ||   :   DEF_MASK clamps, 8B/20B/128B VFS5 Hub PODs & 5/16 linear DAG coherence; Blocks 3..5 stay cleanly re-entrant.: || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_sub_orchestrator | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Core once-guard settled (Floor 4B Hub); yielding across OPENING --> BODY to re-entrant 4-leaf facade router.  : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Re-Entrant 4-Leaf DAG & Frontier Router   | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Stage Selector | [B.2] Bottom-Up Includes | [B.3] Mask & Tips | [B.4] Contract  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Routing Cog Map (class=c_sub_orchestrator | B.0 -> B.1..B.3 -> B.4) | Z=0 MAP ]-------+ || [B.0] ORG CHART ||
// || | - [class]  c_sub_orchestrator : Pure preprocessor facade_umbrella (0 inline C fns; 0 bare literals; re-entrant).| || [B.0] HOST_CLS  ||
// || | - [topo]   Linear 4-Bit Chain : [0x01 types]->[0x02 sector]->[0x04 ofd]->[0x08 zone].                           | || [B.0] TOPOLOGY  ||
// || | - [B.1] [Square]   Stage & DAG Closure : Resolves NEED_* / DEF_MASK into transient downward-closed INC_* flags. | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Bottom-Up Inclusion : Includes types..zone in order & wipes transient + NEED_* flags.        | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Mask & Frontier Tips: Computes OMNI_FS_ACTIVE_MASK (0x00..0x0F) & single TIP_* flag.         | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY & Contract : Pure Y-Space facade boundary yielding cleanly to Block 4 Hub QA bench. | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Re-Entrant Stage Selector & Transient Downward DAG Closure | Z=0 ROUTER ]---------------------+ || [B.1] SELECTOR  ||
// || | DOC: WHAT - Resolves explicit NEED_* requests or bare DEF_MASK posture into transient OMNI_FS_INC_* switches.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees every staged include lands on one of 5 coherent chain states without missing lower rungs.| || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 detects explicit vs auto; B.1.2 closes ZONE->OFD->SECTOR->TYPES downward cleanly.             | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Stage Posture Detection (Explicit NEED_* vs Bare AUTO_ALL) ]--------------------------------------- | || [B.1.1] POSTURE ||
#ifdef OMNI_FS_STAGE_EXPLICIT_                                                                                       // | || [B.1.1] IF_EXP  ||
#undef OMNI_FS_STAGE_EXPLICIT_                                                                                       // | || [B.1.1] CLR_EXP ||
#endif                                                                                                               // | || [B.1.1] END_EXP ||
#ifdef OMNI_FS_AUTO_ALL_                                                                                             // | || [B.1.1] IF_AUT  ||
#undef OMNI_FS_AUTO_ALL_                                                                                             // | || [B.1.1] CLR_AUT ||
#endif                                                                                                               // | || [B.1.1] END_AUT ||
#ifdef OMNI_FS_INC_TYP                                                                                               // | || [B.1.1] IF_IT0  ||
#undef OMNI_FS_INC_TYP                                                                                               // | || [B.1.1] CLR_IT0 ||
#endif                                                                                                               // | || [B.1.1] END_IT0 ||
#ifdef OMNI_FS_INC_SEC                                                                                               // | || [B.1.1] IF_IT1  ||
#undef OMNI_FS_INC_SEC                                                                                               // | || [B.1.1] CLR_IT1 ||
#endif                                                                                                               // | || [B.1.1] END_IT1 ||
#ifdef OMNI_FS_INC_OFD                                                                                               // | || [B.1.1] IF_IT2  ||
#undef OMNI_FS_INC_OFD                                                                                               // | || [B.1.1] CLR_IT2 ||
#endif                                                                                                               // | || [B.1.1] END_IT2 ||
#ifdef OMNI_FS_INC_ZON                                                                                               // | || [B.1.1] IF_IT3  ||
#undef OMNI_FS_INC_ZON                                                                                               // | || [B.1.1] CLR_IT3 ||
#endif                                                                                                               // | || [B.1.1] END_IT3 ||
#ifdef OMNI_FS_NEED_NONE                                                                                             // | || [B.1.1] IF_NON  ||
/** @brief Internal transient flag marking explicit caller-controlled staging mode. */                               // | || [B.1.1] DOC_EXN ||
#define OMNI_FS_STAGE_EXPLICIT_ OMNI_FS_FLAG_ON                                                                      // | || [B.1.1] HIT_NON ||
#endif                                                                                                               // | || [B.1.1] END_NON ||
#ifdef OMNI_FS_NEED_ALL                                                                                              // | || [B.1.1] IF_ALL  ||
#ifndef OMNI_FS_STAGE_EXPLICIT_                                                                                      // | || [B.1.1] NDF_EXA ||
/** @brief Internal transient flag marking explicit caller-controlled staging mode. */                               // | || [B.1.1] DOC_EXA ||
#define OMNI_FS_STAGE_EXPLICIT_ OMNI_FS_FLAG_ON                                                                      // | || [B.1.1] HIT_ALL ||
#endif                                                                                                               // | || [B.1.1] ENDF_EA ||
#endif                                                                                                               // | || [B.1.1] END_ALL ||
#ifdef OMNI_FS_NEED_TYPES                                                                                            // | || [B.1.1] IF_TYP  ||
#ifndef OMNI_FS_STAGE_EXPLICIT_                                                                                      // | || [B.1.1] NDF_EX0 ||
/** @brief Internal transient flag marking explicit caller-controlled staging mode. */                               // | || [B.1.1] DOC_EX0 ||
#define OMNI_FS_STAGE_EXPLICIT_ OMNI_FS_FLAG_ON                                                                      // | || [B.1.1] HIT_TYP ||
#endif                                                                                                               // | || [B.1.1] ENDF_E0 ||
#endif                                                                                                               // | || [B.1.1] END_TYP ||
#ifdef OMNI_FS_NEED_SECTOR                                                                                           // | || [B.1.1] IF_SEC  ||
#ifndef OMNI_FS_STAGE_EXPLICIT_                                                                                      // | || [B.1.1] NDF_EX1 ||
/** @brief Internal transient flag marking explicit caller-controlled staging mode. */                               // | || [B.1.1] DOC_EX1 ||
#define OMNI_FS_STAGE_EXPLICIT_ OMNI_FS_FLAG_ON                                                                      // | || [B.1.1] HIT_SEC ||
#endif                                                                                                               // | || [B.1.1] ENDF_E1 ||
#endif                                                                                                               // | || [B.1.1] END_SEC ||
#ifdef OMNI_FS_NEED_OFD                                                                                              // | || [B.1.1] IF_OFD  ||
#ifndef OMNI_FS_STAGE_EXPLICIT_                                                                                      // | || [B.1.1] NDF_EX2 ||
/** @brief Internal transient flag marking explicit caller-controlled staging mode. */                               // | || [B.1.1] DOC_EX2 ||
#define OMNI_FS_STAGE_EXPLICIT_ OMNI_FS_FLAG_ON                                                                      // | || [B.1.1] HIT_OFD ||
#endif                                                                                                               // | || [B.1.1] ENDF_E2 ||
#endif                                                                                                               // | || [B.1.1] END_OFD ||
#ifdef OMNI_FS_NEED_ZONE                                                                                             // | || [B.1.1] IF_ZON  ||
#ifndef OMNI_FS_STAGE_EXPLICIT_                                                                                      // | || [B.1.1] NDF_EX3 ||
/** @brief Internal transient flag marking explicit caller-controlled staging mode. */                               // | || [B.1.1] DOC_EX3 ||
#define OMNI_FS_STAGE_EXPLICIT_ OMNI_FS_FLAG_ON                                                                      // | || [B.1.1] HIT_ZON ||
#endif                                                                                                               // | || [B.1.1] ENDF_E3 ||
#endif                                                                                                               // | || [B.1.1] END_ZON ||
#if (OMNI_FS_STAGE_EXPLICIT_DEFAULT != OMNI_FS_FLAG_OFF)                                                             // | || [B.1.1] IF_DFEX ||
#ifndef OMNI_FS_STAGE_EXPLICIT_                                                                                      // | || [B.1.1] NDF_DFX ||
/** @brief Internal transient flag honoring STAGE_EXPLICIT_DEFAULT=1 posture. */                                     // | || [B.1.1] DOC_DFX ||
#define OMNI_FS_STAGE_EXPLICIT_ OMNI_FS_FLAG_ON                                                                      // | || [B.1.1] HIT_DFX ||
#endif                                                                                                               // | || [B.1.1] ENDF_DX ||
#endif                                                                                                               // | || [B.1.1] END_DFX ||
#ifndef OMNI_FS_STAGE_EXPLICIT_                                                                                      // | || [B.1.1] NDF_AUT ||
/** @brief Internal transient flag selecting bare-include OMNI_FS_DEF_MASK (0x0F). */                                // | || [B.1.1] DOC_AUT ||
#define OMNI_FS_AUTO_ALL_ OMNI_FS_FLAG_ON                                                                            // | || [B.1.1] SET_AUT ||
#endif                                                                                                               // | || [B.1.1] END_NAU ||
// || | ---[ B.1.2: Transient Downward Linear-Chain DAG Closure (OMNI_FS_INC_TYP .. OMNI_FS_INC_ZON) ]----------------- | || [B.1.2] CLOSURE ||
#if defined(OMNI_FS_NEED_ALL)                                                                                        // | || [B.1.2] BR_ALL  ||
#define OMNI_FS_INC_TYP OMNI_FS_FLAG_ON                                                                              // | || [B.1.2] ALL_TYP ||
#define OMNI_FS_INC_SEC OMNI_FS_FLAG_ON                                                                              // | || [B.1.2] ALL_SEC ||
#define OMNI_FS_INC_OFD OMNI_FS_FLAG_ON                                                                              // | || [B.1.2] ALL_OFD ||
#define OMNI_FS_INC_ZON OMNI_FS_FLAG_ON                                                                              // | || [B.1.2] ALL_ZON ||
#elif defined(OMNI_FS_AUTO_ALL_)                                                                                     // | || [B.1.2] BR_AUTO ||
#if ((OMNI_FS_DEF_MASK & OMNI_FS_BIT_TYPES) != OMNI_FS_MASK_NONE)                                                    // | || [B.1.2] DM_TYP  ||
#define OMNI_FS_INC_TYP OMNI_FS_FLAG_ON                                                                              // | || [B.1.2] AD_TYP  ||
#endif                                                                                                               // | || [B.1.2] E_DMTYP ||
#if ((OMNI_FS_DEF_MASK & OMNI_FS_BIT_SECTOR) != OMNI_FS_MASK_NONE)                                                   // | || [B.1.2] DM_SEC  ||
#define OMNI_FS_INC_SEC OMNI_FS_FLAG_ON                                                                              // | || [B.1.2] AD_SEC  ||
#endif                                                                                                               // | || [B.1.2] E_DMSEC ||
#if ((OMNI_FS_DEF_MASK & OMNI_FS_BIT_OFD) != OMNI_FS_MASK_NONE)                                                      // | || [B.1.2] DM_OFD  ||
#define OMNI_FS_INC_OFD OMNI_FS_FLAG_ON                                                                              // | || [B.1.2] AD_OFD  ||
#endif                                                                                                               // | || [B.1.2] E_DMOFD ||
#if ((OMNI_FS_DEF_MASK & OMNI_FS_BIT_ZONE) != OMNI_FS_MASK_NONE)                                                     // | || [B.1.2] DM_ZON  ||
#define OMNI_FS_INC_ZON OMNI_FS_FLAG_ON                                                                              // | || [B.1.2] AD_ZON  ||
#endif                                                                                                               // | || [B.1.2] E_DMZON ||
#else                                                                                                                // | || [B.1.2] BR_EXP  ||
#if defined(OMNI_FS_NEED_ZONE)                                                                                       // | || [B.1.2] CL_ZON  ||
#define OMNI_FS_INC_ZON OMNI_FS_FLAG_ON                                                                              // | || [B.1.2] SET_ZON ||
#endif                                                                                                               // | || [B.1.2] E_CZON  ||
#if defined(OMNI_FS_NEED_OFD) || defined(OMNI_FS_INC_ZON)                                                            // | || [B.1.2] CL_OFD  ||
#define OMNI_FS_INC_OFD OMNI_FS_FLAG_ON                                                                              // | || [B.1.2] SET_OFD ||
#endif                                                                                                               // | || [B.1.2] E_COFD  ||
#if defined(OMNI_FS_NEED_SECTOR) || defined(OMNI_FS_INC_OFD)                                                         // | || [B.1.2] CL_SEC  ||
#define OMNI_FS_INC_SEC OMNI_FS_FLAG_ON                                                                              // | || [B.1.2] SET_SEC ||
#endif                                                                                                               // | || [B.1.2] E_CSEC  ||
#if defined(OMNI_FS_NEED_TYPES) || defined(OMNI_FS_INC_SEC)                                                          // | || [B.1.2] CL_TYP  ||
#define OMNI_FS_INC_TYP OMNI_FS_FLAG_ON                                                                              // | || [B.1.2] SET_TYP ||
#endif                                                                                                               // | || [B.1.2] E_CTYP  ||
#endif                                                                                                               // | || [B.1.2] END_BR  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Topological Leaf Inclusion & Macro Hygiene (types -> sector -> ofd -> zone) | Z=0 ]---------+ || [B.2] INCLUDE   ||
// || | DOC: WHAT - Mounts selected Floor 4B leaves in strict bottom-up chain order & wipes transient + NEED_* macros.  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves linear dependency order (types..zone) so bare re-include cleanly reaches 0x0F.            | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 includes active OMNI_FS_INC_* leaves; B.2.2 clears INC_*, STAGE_EXPLICIT_, AUTO_ALL_, NEED.   | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Bottom-Up Leaf Inclusion Order (types -> sector -> ofd -> zone) ]---------------------------------- | || [B.2.1] LEAVES  ||
#ifdef OMNI_FS_INC_TYP                                                                                               // | || [B.2.1] SW_TYP  ||
#include "bedrock/fs/types.h"                                                                                        // | || [B.2.1] INC_TYP ||
#endif                                                                                                               // | || [B.2.1] END_TYP ||
#ifdef OMNI_FS_INC_SEC                                                                                               // | || [B.2.1] SW_SEC  ||
#include "bedrock/fs/sector.h"                                                                                       // | || [B.2.1] INC_SEC ||
#endif                                                                                                               // | || [B.2.1] END_SEC ||
#ifdef OMNI_FS_INC_OFD                                                                                               // | || [B.2.1] SW_OFD  ||
#include "bedrock/fs/ofd.h"                                                                                          // | || [B.2.1] INC_OFD ||
#endif                                                                                                               // | || [B.2.1] END_OFD ||
#ifdef OMNI_FS_INC_ZON                                                                                               // | || [B.2.1] SW_ZON  ||
#include "bedrock/fs/zone.h"                                                                                         // | || [B.2.1] INC_ZON ||
#endif                                                                                                               // | || [B.2.1] END_ZON ||
// || | ---[ B.2.2: Transient & One-Shot Request Macro Cleanup (Zero Namespace Leakage) ]------------------------------ | || [B.2.2] CLEANUP ||
#ifdef OMNI_FS_INC_TYP                                                                                               // | || [B.2.2] CL_TYP  ||
#undef OMNI_FS_INC_TYP                                                                                               // | || [B.2.2] UN_TYP  ||
#endif                                                                                                               // | || [B.2.2] E_CTYP  ||
#ifdef OMNI_FS_INC_SEC                                                                                               // | || [B.2.2] CL_SEC  ||
#undef OMNI_FS_INC_SEC                                                                                               // | || [B.2.2] UN_SEC  ||
#endif                                                                                                               // | || [B.2.2] E_CSEC  ||
#ifdef OMNI_FS_INC_OFD                                                                                               // | || [B.2.2] CL_OFD  ||
#undef OMNI_FS_INC_OFD                                                                                               // | || [B.2.2] UN_OFD  ||
#endif                                                                                                               // | || [B.2.2] E_COFD  ||
#ifdef OMNI_FS_INC_ZON                                                                                               // | || [B.2.2] CL_ZON  ||
#undef OMNI_FS_INC_ZON                                                                                               // | || [B.2.2] UN_ZON  ||
#endif                                                                                                               // | || [B.2.2] E_CZON  ||
#ifdef OMNI_FS_STAGE_EXPLICIT_                                                                                       // | || [B.2.2] CL_EXP  ||
#undef OMNI_FS_STAGE_EXPLICIT_                                                                                       // | || [B.2.2] UN_EXP  ||
#endif                                                                                                               // | || [B.2.2] E_CEXP  ||
#ifdef OMNI_FS_AUTO_ALL_                                                                                             // | || [B.2.2] CL_AUT  ||
#undef OMNI_FS_AUTO_ALL_                                                                                             // | || [B.2.2] UN_AUT  ||
#endif                                                                                                               // | || [B.2.2] E_CAUT  ||
#ifdef OMNI_FS_NEED_NONE                                                                                             // | || [B.2.2] CL_NON  ||
#undef OMNI_FS_NEED_NONE                                                                                             // | || [B.2.2] UN_NON  ||
#endif                                                                                                               // | || [B.2.2] E_CNON  ||
#ifdef OMNI_FS_NEED_ALL                                                                                              // | || [B.2.2] CL_ALL  ||
#undef OMNI_FS_NEED_ALL                                                                                              // | || [B.2.2] UN_ALL  ||
#endif                                                                                                               // | || [B.2.2] E_CALL  ||
#ifdef OMNI_FS_NEED_TYPES                                                                                            // | || [B.2.2] CL_NTY  ||
#undef OMNI_FS_NEED_TYPES                                                                                            // | || [B.2.2] UN_NTY  ||
#endif                                                                                                               // | || [B.2.2] E_CNTY  ||
#ifdef OMNI_FS_NEED_SECTOR                                                                                           // | || [B.2.2] CL_NSC  ||
#undef OMNI_FS_NEED_SECTOR                                                                                           // | || [B.2.2] UN_NSC  ||
#endif                                                                                                               // | || [B.2.2] E_CNSC  ||
#ifdef OMNI_FS_NEED_OFD                                                                                              // | || [B.2.2] CL_NOF  ||
#undef OMNI_FS_NEED_OFD                                                                                              // | || [B.2.2] UN_NOF  ||
#endif                                                                                                               // | || [B.2.2] E_CNOF  ||
#ifdef OMNI_FS_NEED_ZONE                                                                                             // | || [B.2.2] CL_NZO  ||
#undef OMNI_FS_NEED_ZONE                                                                                             // | || [B.2.2] UN_NZO  ||
#endif                                                                                                               // | || [B.2.2] E_CNZO  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Re-Entrant 4-Bit Active Mask & Single Frontier-Tip Audit Telemetry | Z=0 TELEMETRY ]----------+ || [B.3] MASK_COMP ||
// || | DOC: WHAT - Synthesizes live OMNI_FS_ACTIVE_MASK (0x00..0x0F) and single frontier tips OMNI_FS_TIP_*.           | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets Block 4 audit only the unique maximal loaded leaf (frontier<=1 everywhere -> 0 duplicate walks)| || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 folds loaded leaf guards into ACTIVE_MASK; B.3.2 computes mutually exclusive TIP_* & TIP_MASK.| || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Re-Entrant 4-Bit Active Leaf Mask Computation (OMNI_FS_ACTIVE_MASK) ]------------------------------ | || [B.3.1] MASK    ||
#ifdef OMNI_FS_HAS_TYPES                                                                                             // | || [B.3.1] IF_HT0  ||
#undef OMNI_FS_HAS_TYPES                                                                                             // | || [B.3.1] CLR_HT0 ||
#endif                                                                                                               // | || [B.3.1] END_HT0 ||
#ifdef OMNICODE_TRACK0_BEDROCK_FS_TYPES_H                                                                            // | || [B.3.1] CHK_T0  ||
#define OMNI_FS_HAS_TYPES OMNI_FS_BIT_TYPES                                                                          // | || [B.3.1] ON_HT0  ||
#else                                                                                                                // | || [B.3.1] ELS_T0  ||
#define OMNI_FS_HAS_TYPES OMNI_FS_MASK_NONE                                                                          // | || [B.3.1] OFF_HT0 ||
#endif                                                                                                               // | || [B.3.1] E_T0    ||
#ifdef OMNI_FS_HAS_SECTOR                                                                                            // | || [B.3.1] IF_HT1  ||
#undef OMNI_FS_HAS_SECTOR                                                                                            // | || [B.3.1] CLR_HT1 ||
#endif                                                                                                               // | || [B.3.1] END_HT1 ||
#ifdef OMNICODE_TRACK0_BEDROCK_FS_SECTOR_H                                                                           // | || [B.3.1] CHK_T1  ||
#define OMNI_FS_HAS_SECTOR OMNI_FS_BIT_SECTOR                                                                        // | || [B.3.1] ON_HT1  ||
#else                                                                                                                // | || [B.3.1] ELS_T1  ||
#define OMNI_FS_HAS_SECTOR OMNI_FS_MASK_NONE                                                                         // | || [B.3.1] OFF_HT1 ||
#endif                                                                                                               // | || [B.3.1] E_T1    ||
#ifdef OMNI_FS_HAS_OFD                                                                                               // | || [B.3.1] IF_HT2  ||
#undef OMNI_FS_HAS_OFD                                                                                               // | || [B.3.1] CLR_HT2 ||
#endif                                                                                                               // | || [B.3.1] END_HT2 ||
#ifdef OMNICODE_TRACK0_BEDROCK_FS_OFD_H                                                                              // | || [B.3.1] CHK_T2  ||
#define OMNI_FS_HAS_OFD OMNI_FS_BIT_OFD                                                                              // | || [B.3.1] ON_HT2  ||
#else                                                                                                                // | || [B.3.1] ELS_T2  ||
#define OMNI_FS_HAS_OFD OMNI_FS_MASK_NONE                                                                            // | || [B.3.1] OFF_HT2 ||
#endif                                                                                                               // | || [B.3.1] E_T2    ||
#ifdef OMNI_FS_HAS_ZONE                                                                                              // | || [B.3.1] IF_HT3  ||
#undef OMNI_FS_HAS_ZONE                                                                                              // | || [B.3.1] CLR_HT3 ||
#endif                                                                                                               // | || [B.3.1] END_HT3 ||
#ifdef OMNICODE_TRACK0_BEDROCK_FS_ZONE_H                                                                             // | || [B.3.1] CHK_T3  ||
#define OMNI_FS_HAS_ZONE OMNI_FS_BIT_ZONE                                                                            // | || [B.3.1] ON_HT3  ||
#else                                                                                                                // | || [B.3.1] ELS_T3  ||
#define OMNI_FS_HAS_ZONE OMNI_FS_MASK_NONE                                                                           // | || [B.3.1] OFF_HT3 ||
#endif                                                                                                               // | || [B.3.1] E_T3    ||
#ifdef OMNI_FS_ACTIVE_LO                                                                                             // | || [B.3.1] IF_LO   ||
#undef OMNI_FS_ACTIVE_LO                                                                                             // | || [B.3.1] CLR_LO  ||
#endif                                                                                                               // | || [B.3.1] END_LO  ||
#define OMNI_FS_ACTIVE_LO (OMNI_FS_HAS_TYPES | OMNI_FS_HAS_SECTOR)                                                   // | || [B.3.1] DEF_LO  ||
#ifdef OMNI_FS_ACTIVE_HI                                                                                             // | || [B.3.1] IF_HI   ||
#undef OMNI_FS_ACTIVE_HI                                                                                             // | || [B.3.1] CLR_HI  ||
#endif                                                                                                               // | || [B.3.1] END_HI  ||
#define OMNI_FS_ACTIVE_HI (OMNI_FS_HAS_OFD | OMNI_FS_HAS_ZONE)                                                       // | || [B.3.1] DEF_HI  ||
#ifdef OMNI_FS_ACTIVE_MASK                                                                                           // | || [B.3.1] IF_ACT  ||
#undef OMNI_FS_ACTIVE_MASK                                                                                           // | || [B.3.1] CLR_ACT ||
#endif                                                                                                               // | || [B.3.1] END_ACT ||
/** @brief Active 4-bit mask (0x00..0x0F) of loaded Floor 4B VaultFS leaves. */                                      // | || [B.3.1] DOC_MSK ||
#define OMNI_FS_ACTIVE_MASK (OMNI_FS_ACTIVE_LO | OMNI_FS_ACTIVE_HI)                                                // ==| || [B.3.1] DEF_MSK ||
// || | ---[ B.3.2: Single-Tip Frontier Audit Switches (Zero Redundant Lower-Rung Re-Audits Across 0x00..0x0F) ]------- | || [B.3.2] TIPS    ||
#ifdef OMNI_FS_TIP_TYPES                                                                                             // | || [B.3.2] IF_TT0  ||
#undef OMNI_FS_TIP_TYPES                                                                                             // | || [B.3.2] CL_TT0  ||
#endif                                                                                                               // | || [B.3.2] EN_TT0  ||
#if (OMNI_FS_ACTIVE_MASK == OMNI_FS_MASK_TYPES)                                                                      // | || [B.3.2] SW_TT0  ||
#define OMNI_FS_TIP_TYPES OMNI_FS_FLAG_ON                                                                            // | || [B.3.2] ON_TT0  ||
#else                                                                                                                // | || [B.3.2] EL_TT0  ||
#define OMNI_FS_TIP_TYPES OMNI_FS_FLAG_OFF                                                                           // | || [B.3.2] OFF_TT0 ||
#endif                                                                                                               // | || [B.3.2] E_TT0   ||
#ifdef OMNI_FS_TIP_SECTOR                                                                                            // | || [B.3.2] IF_TT1  ||
#undef OMNI_FS_TIP_SECTOR                                                                                            // | || [B.3.2] CL_TT1  ||
#endif                                                                                                               // | || [B.3.2] EN_TT1  ||
#if (OMNI_FS_ACTIVE_MASK == OMNI_FS_MASK_SECTOR)                                                                     // | || [B.3.2] SW_TT1  ||
#define OMNI_FS_TIP_SECTOR OMNI_FS_FLAG_ON                                                                           // | || [B.3.2] ON_TT1  ||
#else                                                                                                                // | || [B.3.2] EL_TT1  ||
#define OMNI_FS_TIP_SECTOR OMNI_FS_FLAG_OFF                                                                          // | || [B.3.2] OFF_TT1 ||
#endif                                                                                                               // | || [B.3.2] E_TT1   ||
#ifdef OMNI_FS_TIP_OFD                                                                                               // | || [B.3.2] IF_TT2  ||
#undef OMNI_FS_TIP_OFD                                                                                               // | || [B.3.2] CL_TT2  ||
#endif                                                                                                               // | || [B.3.2] EN_TT2  ||
#if (OMNI_FS_ACTIVE_MASK == OMNI_FS_MASK_OFD)                                                                        // | || [B.3.2] SW_TT2  ||
#define OMNI_FS_TIP_OFD OMNI_FS_FLAG_ON                                                                              // | || [B.3.2] ON_TT2  ||
#else                                                                                                                // | || [B.3.2] EL_TT2  ||
#define OMNI_FS_TIP_OFD OMNI_FS_FLAG_OFF                                                                             // | || [B.3.2] OFF_TT2 ||
#endif                                                                                                               // | || [B.3.2] E_TT2   ||
#ifdef OMNI_FS_TIP_ZONE                                                                                              // | || [B.3.2] IF_TT3  ||
#undef OMNI_FS_TIP_ZONE                                                                                              // | || [B.3.2] CL_TT3  ||
#endif                                                                                                               // | || [B.3.2] EN_TT3  ||
#if (OMNI_FS_ACTIVE_MASK == OMNI_FS_MASK_ALL)                                                                        // | || [B.3.2] SW_TT3  ||
#define OMNI_FS_TIP_ZONE OMNI_FS_FLAG_ON                                                                             // | || [B.3.2] ON_TT3  ||
#else                                                                                                                // | || [B.3.2] EL_TT3  ||
#define OMNI_FS_TIP_ZONE OMNI_FS_FLAG_OFF                                                                            // | || [B.3.2] OFF_TT3 ||
#endif                                                                                                               // | || [B.3.2] E_TT3   ||
#ifdef OMNI_FS_TIP_MASK                                                                                              // | || [B.3.2] IF_TMK  ||
#undef OMNI_FS_TIP_MASK                                                                                              // | || [B.3.2] CL_TMK  ||
#endif                                                                                                               // | || [B.3.2] EN_TMK  ||
#ifdef OMNICODE_TRACK0_BEDROCK_FS_ZONE_H                                                                             // | || [B.3.2] TM_ZON  ||
/** @brief Maximal frontier tip mask at 0x0F: single capstone zone.h tip (0x08). */                                  // | || [B.3.2] DOC_TM3 ||
#define OMNI_FS_TIP_MASK OMNI_FS_BIT_ZONE                                                                          // ==| || [B.3.2] TIP_08  ||
#elif defined(OMNICODE_TRACK0_BEDROCK_FS_OFD_H)                                                                      // | || [B.3.2] TM_OFD  ||
/** @brief Maximal frontier tip mask at 0x07: single ofd.h tip (0x04). */                                            // | || [B.3.2] DOC_TM2 ||
#define OMNI_FS_TIP_MASK OMNI_FS_BIT_OFD                                                                             // | || [B.3.2] TIP_04  ||
#elif defined(OMNICODE_TRACK0_BEDROCK_FS_SECTOR_H)                                                                   // | || [B.3.2] TM_SEC  ||
/** @brief Maximal frontier tip mask at 0x03: single sector.h tip (0x02). */                                         // | || [B.3.2] DOC_TM1 ||
#define OMNI_FS_TIP_MASK OMNI_FS_BIT_SECTOR                                                                          // | || [B.3.2] TIP_02  ||
#elif defined(OMNICODE_TRACK0_BEDROCK_FS_TYPES_H)                                                                    // | || [B.3.2] TM_TYP  ||
/** @brief Maximal frontier tip mask at 0x01: single types.h tip (0x01). */                                          // | || [B.3.2] DOC_TM0 ||
#define OMNI_FS_TIP_MASK OMNI_FS_BIT_TYPES                                                                           // | || [B.3.2] TIP_01  ||
#else                                                                                                                // | || [B.3.2] TM_NON  ||
/** @brief Maximal frontier tip mask at 0x00: no Floor 4B leaves mounted (0x00). */                                  // | || [B.3.2] DOC_TMN ||
#define OMNI_FS_TIP_MASK OMNI_FS_MASK_NONE                                                                           // | || [B.3.2] TIP_00  ||
#endif                                                                                                               // | || [B.3.2] E_TMK   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Routes all four Floor 4B VaultFS leaves cleanly on a normal include while letting      : || [B.4] HUMAN     ||
// ||   :   staged probes turn on types, sector, OFD & zone airlocks step by step without redundant lower-rung walks.   : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure Y-Space preprocessor facade_umbrella enforcing downward linear-DAG : || [B.4] ENGINE    ||
// ||   :   closure, wiping transient + NEED_* macros & computing ACTIVE_MASK (0x00..0x0F) + single frontier TIP_MASK.  : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_sub_orchestrator | archetype=facade_umbrella | subsystems=3 | pure_y_space=true        : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_heap=true | omni_null=true | no_leak=true                                                : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Floor 4B Hub 4x4 Bench  | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Floor 4B Hub 4x4 Bench (class=c_sub_orchestrator | A.0 -> A.1..A.6) | Z=0 BENCH ]-----------+ || [A.0] QA_INDEX  ||
// || | - [class]  c_sub_orchestrator : Re-entrant Floor 4B Hub T4 bench (domain=bedrock | subsystems=3 | frontier=1).  | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   Always Pass   : 9 static pins & O(1) 4-leaf seal check omni_fs_hub_sec1_always_pass.      | || [A.0] ITEM_1    ||
// || | - [A.2]    [VALIDATE] Never Fail    : Single-tip leaf audits, compat self_audit, 16-mask sweep & 128B VFS5 tbl. | || [A.0] ITEM_2    ||
// || | - [A.3]    [TRIAD]    Live Relations: OMNI_TRIPWIRE, compat orch_triad_gate & 4-Signal Quad hub_triad_gate().   | || [A.0] ITEM_3    ||
// || | - [A.4]    [EMERGE]   1-Layer Up    : 5-state DAG & zone tip emergence hub_edge_probe() + DAR 0x0399..0x039E.   | || [A.0] ITEM_4    ||
// || | - [A.5]    [PROOF]    Proof Sheet   : Twin-rail transducers, macro_clarity(), hub_audit_verdict() & Proof Sheet.| || [A.0] ITEM_5    ||
// || | - [A.6]    [WHY]      WHY/Contract  : Z=-1 dual WHY & honest 22-key @audit_contract (`AUDIT --> CLOSING`).      | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static ABI, 4-Leaf Seals & Floor 0/2A Lock) | Z=0 ALWAYS_PASS ]------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 9 OMNI_STATIC_ASSERT pins once & runs O(1) 4-leaf seal check hub_sec1_always_pass().          | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Any broken Rev 5, 0x07|0x08=0x0F geometry, 8/20/128B POD or missing leaf seal halts closed at t0.   | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 pins 9 static calipers once; A.1.2 mounts once zone.h (0x08) closes all 4 leaves.             | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (9 static pins + all 4 leaf seals + Floor 0/2A + coherent DEF_MASK) | 0=AWAIT (hold)    | || [A.1] T4_COND1  ||
// || | T4_COND A.1+ -1=ROLLBACK (reserved for corridor skew) | NULL=HALT (any leaf seal=0, Rev 5 or POD breach)        | || [A.1] T4_COND2  ||
// || | ---[ A.1.1: Nine Once-Guarded Compile-Time Rev 5, Limb, 4-Leaf DAG, POD & Twin-Rail Lattice Calipers ]--------- | || [A.1.1] PINS    ||
#ifndef OMNICODE_TRACK0_BEDROCK_FS_ORCH_PINS_DONE                                                                    // | || [A.1.1] ONCE_PN ||
/** @brief Once-latch proving Floor 4B Hub A.1.1 compile-time ABI calipers were mounted cleanly. */                  // | || [A.1.1] DOC_PND ||
#define OMNICODE_TRACK0_BEDROCK_FS_ORCH_PINS_DONE 1                                                                  // | || [A.1.1] SET_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] REV_OPN ||
    (OMNI_FS_HUB_INTERFACE_REV == OMNI_U_CONST(5))                                                                   // | || [A.1.1] REV_A   ||
        && (OMNI_FS_INTERFACE_REV == OMNI_U_CONST(5))                                                                // | || [A.1.1] REV_B   ||
        && (OMNI_FS_BEDROCK_LIMB_BIT == OMNI_U_CONST(0x0400)),                                                       // | || [A.1.1] REV_C   ||
    fs_hub_rev_pin, "Floor 4B VaultFS hub must preserve Rev 5 ABI & Limb 0x0400"                                     // | || [A.1.1] REV_MSG ||
);                                                                                                                 // ==| || [A.1.1] REV_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SPC_OPN ||
    (OMNI_FS_LEAF_COUNT == OMNI_U_CONST(4)) && (OMNI_FS_SUBMODULE_COUNT == OMNI_U_CONST(4))                          // | || [A.1.1] SPC_A   ||
        && (OMNI_FS_SUBSYSTEM_COUNT == OMNI_U_CONST(4))                                                              // | || [A.1.1] SPC_A2  ||
        && (OMNI_FS_MASK_SPACE == OMNI_U_CONST(16))                                                                  // | || [A.1.1] SPC_B   ||
        && (OMNI_FS_COHERENT_STATES == OMNI_U_CONST(5)),                                                             // | || [A.1.1] SPC_B2  ||
    fs_hub_space_pin, "Floor 4B DAG pins 4 leaves, 16 masks & 5 coherent states"                                     // | || [A.1.1] SPC_MSG ||
);                                                                                                                 // ==| || [A.1.1] SPC_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] BIT_OPN ||
    ((OMNI_FS_BIT_TYPES | OMNI_FS_BIT_SECTOR | OMNI_FS_BIT_OFD | OMNI_FS_BIT_ZONE)                                   // | || [A.1.1] BIT_A   ||
      == OMNI_FS_MASK_ALL)                                                                                           // | || [A.1.1] BIT_B   ||
        && (OMNI_FS_MASK_ALL == OMNI_U_CONST(0x0F)),                                                                 // | || [A.1.1] BIT_C   ||
    fs_hub_mask_all_pin, "Floor 4B union of all 4 leaf bits must equal 0x0F"                                         // | || [A.1.1] BIT_MSG ||
);                                                                                                                 // ==| || [A.1.1] BIT_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] UPS_OPN ||
    ((OMNI_FS_MASK_OFD == OMNI_FS_UPSTREAM_LEAVES_MASK)                                                              // | || [A.1.1] UPS_A1  ||
     && ((OMNI_FS_UPSTREAM_LEAVES_MASK | OMNI_FS_BIT_ZONE) == OMNI_FS_MASK_ALL)),                                    // | || [A.1.1] UPS_B1  ||
    fs_hub_upstream_pin, "Upstream 0x07 | zone 0x08 must partition 0x0F cleanly"                                     // | || [A.1.1] UPS_MSG ||
);                                                                                                                 // ==| || [A.1.1] UPS_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] COR_OPN ||
    (OMNI_FS_DEF_MASK <= OMNI_FS_MASK_ALL)                                                                           // | || [A.1.1] COR_A   ||
        && (OMNI_FS_STAGE_EXPLICIT_DEFAULT <= OMNI_FS_FLAG_ON),                                                      // | || [A.1.1] COR_B   ||
    fs_hub_corridor_pin, "Hub DEF_MASK <= 0x0F and explicit stage default in {0,1}"                                  // | || [A.1.1] COR_MSG ||
);                                                                                                                 // ==| || [A.1.1] COR_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] CFG_OPN ||
    (sizeof(omnicode_fs_cfg_t) == OMNI_FS_POD_CFG_BYTES)                                                             // | || [A.1.1] CFG_A   ||
        && (OMNI_ALIGNOF(omnicode_fs_cfg_t) == OMNI_U_CONST(2)),                                                     // | || [A.1.1] CFG_B   ||
    fs_hub_cfg_pod_pin, "omnicode_fs_cfg_t must stay 8B with 2B align"                                               // | || [A.1.1] CFG_MSG ||
);                                                                                                                 // ==| || [A.1.1] CFG_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] FC_OPN  ||
    (sizeof(omnicode_fs_flight_card_t) == OMNI_FS_POD_FC_BYTES)                                                      // | || [A.1.1] FC_A    ||
        && (OMNI_ALIGNOF(omnicode_fs_flight_card_t) == OMNI_U_CONST(4))                                              // | || [A.1.1] FC_B    ||
        && (sizeof(omnicode_fs_spec_table_t) == OMNI_FS_SPEC_TABLE_BYTES)                                            // | || [A.1.1] FC_C    ||
        && (OMNI_ALIGNOF(omnicode_fs_spec_table_t) == OMNI_U_CONST(8)),                                              // | || [A.1.1] FC_D    ||
    fs_hub_fc_pod_pin, "FlightCard 20B/4B and SpecTable 128B/8B ABI must hold"                                       // | || [A.1.1] FC_MSG  ||
);                                                                                                                 // ==| || [A.1.1] FC_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SI_OPN  ||
    (OMNI_FS_HUB_HALT == -2) && (OMNI_FS_HUB_ROLLBACK == -1)                                                         // | || [A.1.1] SI_NEG  ||
        && (OMNI_FS_HUB_AWAIT == 0) && (OMNI_FS_HUB_PROCEED == 1),                                                   // | || [A.1.1] SI_POS  ||
    fs_hub_si_pin, "-SI T4 lattice order (-2 < -1 < 0 < +1) must stay pinned"                                        // | || [A.1.1] SI_MSG  ||
);                                                                                                                 // ==| || [A.1.1] SI_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] CPI_OPN ||
    (OMNI_FS_CPI_TRIP == -2) && (OMNI_FS_CPI_THROW == -1)                                                            // | || [A.1.1] CPI_NEG ||
        && (OMNI_FS_CPI_CATCH == 0) && (OMNI_FS_CPI_CLEAR == 1)                                                      // | || [A.1.1] CPI_POS ||
        && (OMNI_PRELUDE_SEALED == OMNI_U_CONST(1))                                                                  // | || [A.1.1] PRE_SL  ||
        && (OMNI_SENTINELS_CODES_SEALED == OMNI_U_CONST(1))                                                          // | || [A.1.1] PRE_SL2 ||
        && ((int)OMNI_FS_SRC_FALLBACK == 0) && ((int)OMNI_FS_SRC_CONFIG == 1)                                        // | || [A.1.1] SRC_01  ||
        && ((int)OMNI_FS_SRC_DATA == 2) && ((int)OMNI_FS_SRC_CONFIG_DATA == 3),                                      // | || [A.1.1] SRC_23  ||
    fs_hub_cpi_pin, "CPI- lattice, Floor 0/2A seals & 2-bit provenance 0..3 hold"                                    // | || [A.1.1] CPI_MSG ||
);                                                                                                                 // ==| || [A.1.1] CPI_PIN ||
#endif /* OMNICODE_TRACK0_BEDROCK_FS_ORCH_PINS_DONE */                                                               // | || [A.1.1] END_PN  ||
// || | ---[ A.1.2: Once-Guarded O(1) Four-Leaf Seal & Hub Invariant Probe (sec1_always_pass) ]------------------------ | || [A.1.2] SEC1    ||
#ifdef OMNICODE_TRACK0_BEDROCK_FS_ZONE_H                                                                             // | || [A.1.2] IF_ZON  ||
#ifndef OMNICODE_TRACK0_BEDROCK_FS_HUB_S1_DONE                                                                       // | || [A.1.2] ONCE_S1 ||
/** @brief Once-latch proving Floor 4B Hub A.1.2 sec1_always_pass() was mounted cleanly. */                          // | || [A.1.2] DOC_S1D ||
#define OMNICODE_TRACK0_BEDROCK_FS_HUB_S1_DONE 1                                                                     // | || [A.1.2] SET_S1  ||
#ifdef __cplusplus                                                                                                   // | || [C++] OPN_S1    ||
extern "C" {                                                                                                         // | || [C++] EXT_S1    ||
#endif                                                                                                               // | || [C++] E_OPN_S1  ||
/** @brief Verify all 4 Floor 4B leaf seals, Floor 0/2A seals, Rev 5 & POD ABI in O(1). */                           // | || [A.1.2] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_fs_hub_status                                                             // | || [A.1.2] RET_S1  ||
omni_fs_hub_sec1_always_pass(bool allow_injected_proceed) OMNI_NOEXCEPT {                                            // | || [A.1.2] FN_S1   ||
  const bool seals_ok = ((unsigned int)OMNI_PRELUDE_SEALED != 0U)                                                    // | || [A.1.2] SL_PRE  ||
      && ((unsigned int)OMNI_SENTINELS_CODES_SEALED != 0U)                                                           // | || [A.1.2] SL_CDS  ||
      && ((unsigned int)OMNI_FS_TYPES_SEALED != 0U)                                                                  // | || [A.1.2] SL_TYP  ||
      && ((unsigned int)OMNI_FS_SECTOR_SEALED != 0U)                                                                 // | || [A.1.2] SL_SEC  ||
      && ((unsigned int)OMNI_FS_OFD_SEALED != 0U)                                                                    // | || [A.1.2] SL_OFD  ||
      && ((unsigned int)OMNI_FS_ZONE_SEALED != 0U);                                                                  // | || [A.1.2] SL_ZON  ||
  const bool abi_ok = (OMNI_FS_HUB_INTERFACE_REV == (unsigned int)OMNI_FS_AXIOM_REV)                                 // | || [A.1.2] ABI_RV1 ||
      && (OMNI_FS_INTERFACE_REV == (unsigned int)OMNI_FS_AXIOM_REV)                                                  // | || [A.1.2] ABI_RV2 ||
      && (sizeof(omnicode_fs_cfg_t) == (size_t)OMNI_FS_AXIOM_CFG_B)                                                  // | || [A.1.2] ABI_CF8 ||
      && (sizeof(omnicode_fs_flight_card_t) == (size_t)OMNI_FS_AXIOM_FC_B);                                          // | || [A.1.2] ABI_FC2 ||
  const bool dag_ok = omni_fs_mask_is_coherent((unsigned int)OMNI_FS_MASK_ALL)                                       // | || [A.1.2] DAG_CK1 ||
      && omni_fs_mask_is_coherent((unsigned int)OMNI_FS_DEF_MASK)                                                    // | || [A.1.2] DAG_CK2 ||
      && ((unsigned int)OMNI_FS_STAGE_EXPLICIT_DEFAULT <= (unsigned int)OMNI_FS_FLAG_ON);                            // | || [A.1.2] DAG_CK3 ||
  OMNI_TRIPWIRE_GATE(seals_ok && abi_ok && dag_ok, OMNI_FS_HUB_HALT);                                                // | || [A.1.2] S1_HLT  ||
  if (((OMNI_FS_CFG_INJECTED > 0) && !allow_injected_proceed)                                                        // | || [A.1.2] S1_INJ  ||
      || (OMNI_FS_DEF_MASK != OMNI_FS_MASK_ALL)                                                                      // | || [A.1.2] S1_PAR  ||
      || (OMNI_FS_STAGE_EXPLICIT_DEFAULT != OMNI_FS_FLAG_OFF)                                                        // | || [A.1.2] S1_EXP  ||
      || (OMNI_FS_REQUIRE_ALL_DEFAULT != OMNI_FS_FLAG_ON)) {                                                         // | || [A.1.2] S1_REQ  ||
    return OMNI_FS_HUB_AWAIT;                                                                                        // | || [A.1.2] S1_AWT  ||
  }                                                                                                                  // | || [A.1.2] S1_ENDI ||
  return OMNI_FS_HUB_PROCEED;                                                                                      // ==| || [A.1.2] S1_OK   ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
#ifdef __cplusplus                                                                                                   // | || [C++] CLS_S1    ||
}                                                                                                                    // | || [C++] E_EXT_S1  ||
#endif                                                                                                               // | || [C++] E_CLS_S1  ||
#endif /* OMNICODE_TRACK0_BEDROCK_FS_HUB_S1_DONE */                                                                  // | || [A.1.2] END_S1D ||
#endif /* OMNICODE_TRACK0_BEDROCK_FS_ZONE_H */                                                                       // | || [A.1.2] END_ZON ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Single-Tip Dispatch, 16-Mask Sweep & 128B VFS5) | Z=0 BENCH ]-------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Dispatches active audits strictly at the single maximal DAG tip & validates 16-mask + 128B VFS5.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates duplicate leaf audits at 0x03..0x0F (zone.h covers 0x07..0x01) & proves 0-mutation.      | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 re-enters per stage on OMNI_FS_TIP_* + compat self_audit; A.2.2 mounts t4_meet & VFS5 tbl.    | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (5/16 coherent + 128B VFS5 + all HALT/ROLLBACK traps) | 0=AWAIT (partial/NULL)          | || [A.2] T4_COND1  ||
// || | T4_COND A.2+ -1=ROLLBACK (incoherent mask, stale rev, flag>1 or null sink) | NULL=HALT (void/0xFFFF/mutation)   | || [A.2] T4_COND2  ||
// || | ---[ A.2.1: Re-Entrant Single-Tip Frontier Leaf Audit Dispatchers & Compat omni_fs_self_audit() ]-------------- | || [A.2.1] FRONT   ||
#ifdef OMNI_FS_MASK_U                                                                                                // | || [A.2.1] CLR_MU  ||
#undef OMNI_FS_MASK_U                                                                                                // | || [A.2.1] UN_MU   ||
#endif                                                                                                               // | || [A.2.1] E_MU    ||
#define OMNI_FS_MASK_U ((unsigned int)OMNI_FS_ACTIVE_MASK)                                                           // | || [A.2.1] DEF_MU  ||
#ifdef OMNI_FS_MASK_OK                                                                                               // | || [A.2.1] CLR_MOK ||
#undef OMNI_FS_MASK_OK                                                                                               // | || [A.2.1] UN_MOK  ||
#endif                                                                                                               // | || [A.2.1] E_MOK   ||
#define OMNI_FS_MASK_OK() omni_fs_mask_is_coherent(OMNI_FS_MASK_U)                                                   // | || [A.2.1] DEF_MOK ||
#ifdef OMNI_FS_HAS_MASK                                                                                              // | || [A.2.1] CLR_HM  ||
#undef OMNI_FS_HAS_MASK                                                                                              // | || [A.2.1] UN_HM   ||
#endif                                                                                                               // | || [A.2.1] E_HM    ||
#define OMNI_FS_HAS_MASK(m) ((OMNI_FS_MASK_U & (unsigned)(m)) == (unsigned)(m))                                      // | || [A.2.1] DEF_HM  ||
#ifdef OMNI_FS_F0_OK_                                                                                                // | || [A.2.1] CLR_F0  ||
#undef OMNI_FS_F0_OK_                                                                                                // | || [A.2.1] UN_F0   ||
#endif                                                                                                               // | || [A.2.1] E_F0    ||
#define OMNI_FS_F0_OK_ ((unsigned)OMNI_SENTINELS_CODES_SEALED != 0U)                                                 // | || [A.2.1] DEF_F0  ||
#ifdef OMNI_FS_AUDIT_FLOOR0                                                                                          // | || [A.2.1] CLR_AF0 ||
#undef OMNI_FS_AUDIT_FLOOR0                                                                                          // | || [A.2.1] UN_AF0  ||
#endif                                                                                                               // | || [A.2.1] E_AF0   ||
#if (OMNI_FS_ACTIVE_MASK == OMNI_FS_MASK_NONE)                                                                       // | || [A.2.1] TIP_AF0 ||
#define OMNI_FS_AUDIT_FLOOR0() (((unsigned)OMNI_PRELUDE_SEALED != 0U) && OMNI_FS_F0_OK_)                             // | || [A.2.1] AF0_ON  ||
#else                                                                                                                // | || [A.2.1] EL_AF0  ||
#define OMNI_FS_AUDIT_FLOOR0() (OMNI_FS_FLAG_ON != OMNI_FS_FLAG_OFF)                                                 // | || [A.2.1] AF0_OFF ||
#endif                                                                                                               // | || [A.2.1] END_AF0 ||
#ifdef OMNI_FS_AUDIT_TYPES                                                                                           // | || [A.2.1] CLR_AT  ||
#undef OMNI_FS_AUDIT_TYPES                                                                                           // | || [A.2.1] UN_AT   ||
#endif                                                                                                               // | || [A.2.1] E_AT    ||
#if (OMNI_FS_TIP_TYPES != OMNI_FS_FLAG_OFF)                                                                          // | || [A.2.1] TIP_AT  ||
#define OMNI_FS_AUDIT_TYPES() omni_fs_types_is_ready()                                                               // | || [A.2.1] AT_ON   ||
#else                                                                                                                // | || [A.2.1] EL_AT   ||
#define OMNI_FS_AUDIT_TYPES() (OMNI_FS_FLAG_ON != OMNI_FS_FLAG_OFF)                                                  // | || [A.2.1] AT_OFF  ||
#endif                                                                                                               // | || [A.2.1] END_AT  ||
#ifdef OMNI_FS_AUDIT_SECTOR                                                                                          // | || [A.2.1] CLR_AS  ||
#undef OMNI_FS_AUDIT_SECTOR                                                                                          // | || [A.2.1] UN_AS   ||
#endif                                                                                                               // | || [A.2.1] E_AS    ||
#if (OMNI_FS_TIP_SECTOR != OMNI_FS_FLAG_OFF)                                                                         // | || [A.2.1] TIP_AS  ||
#define OMNI_FS_AUDIT_SECTOR() omni_fs_sector_is_ready()                                                             // | || [A.2.1] AS_ON   ||
#else                                                                                                                // | || [A.2.1] EL_AS   ||
#define OMNI_FS_AUDIT_SECTOR() (OMNI_FS_FLAG_ON != OMNI_FS_FLAG_OFF)                                                 // | || [A.2.1] AS_OFF  ||
#endif                                                                                                               // | || [A.2.1] END_AS  ||
#ifdef OMNI_FS_AUDIT_OFD                                                                                             // | || [A.2.1] CLR_AO  ||
#undef OMNI_FS_AUDIT_OFD                                                                                             // | || [A.2.1] UN_AO   ||
#endif                                                                                                               // | || [A.2.1] E_AO    ||
#if (OMNI_FS_TIP_OFD != OMNI_FS_FLAG_OFF)                                                                            // | || [A.2.1] TIP_AO  ||
#define OMNI_FS_AUDIT_OFD() omni_fs_ofd_is_ready()                                                                   // | || [A.2.1] AO_ON   ||
#else                                                                                                                // | || [A.2.1] EL_AO   ||
#define OMNI_FS_AUDIT_OFD() (OMNI_FS_FLAG_ON != OMNI_FS_FLAG_OFF)                                                    // | || [A.2.1] AO_OFF  ||
#endif                                                                                                               // | || [A.2.1] END_AO  ||
#ifdef OMNI_FS_AUDIT_ZONE                                                                                            // | || [A.2.1] CLR_AZ  ||
#undef OMNI_FS_AUDIT_ZONE                                                                                            // | || [A.2.1] UN_AZ   ||
#endif                                                                                                               // | || [A.2.1] E_AZ    ||
#if (OMNI_FS_TIP_ZONE != OMNI_FS_FLAG_OFF)                                                                           // | || [A.2.1] TIP_AZ  ||
#define OMNI_FS_AUDIT_ZONE() omni_fs_zone_is_ready()                                                                 // | || [A.2.1] AZ_ON   ||
#else                                                                                                                // | || [A.2.1] EL_AZ   ||
#define OMNI_FS_AUDIT_ZONE() (OMNI_FS_FLAG_ON != OMNI_FS_FLAG_OFF)                                                   // | || [A.2.1] AZ_OFF  ||
#endif                                                                                                               // | || [A.2.1] END_AZ  ||
#ifdef OMNI_FS_AUDIT_LO                                                                                              // | || [A.2.1] CLR_AL  ||
#undef OMNI_FS_AUDIT_LO                                                                                              // | || [A.2.1] UN_AL   ||
#endif                                                                                                               // | || [A.2.1] E_AL    ||
#define OMNI_FS_AUDIT_LO() (OMNI_FS_AUDIT_TYPES() && OMNI_FS_AUDIT_SECTOR())                                         // | || [A.2.1] AL_OK   ||
#ifdef OMNI_FS_AUDIT_HI                                                                                              // | || [A.2.1] CLR_AH  ||
#undef OMNI_FS_AUDIT_HI                                                                                              // | || [A.2.1] UN_AH   ||
#endif                                                                                                               // | || [A.2.1] E_AH    ||
#define OMNI_FS_AUDIT_HI() (OMNI_FS_AUDIT_OFD() && OMNI_FS_AUDIT_ZONE())                                             // | || [A.2.1] AH_OK   ||
#ifdef OMNI_FS_AUDIT_LEAVES                                                                                          // | || [A.2.1] CLR_ALV ||
#undef OMNI_FS_AUDIT_LEAVES                                                                                          // | || [A.2.1] UN_ALV  ||
#endif                                                                                                               // | || [A.2.1] E_ALV   ||
#define OMNI_FS_AUDIT_LEAVES() (OMNI_FS_AUDIT_LO() && OMNI_FS_AUDIT_HI())                                            // | || [A.2.1] ALV_OK  ||
#ifdef OMNI_FS_AUDIT_BASE                                                                                            // | || [A.2.1] CLR_ABS ||
#undef OMNI_FS_AUDIT_BASE                                                                                            // | || [A.2.1] UN_ABS  ||
#endif                                                                                                               // | || [A.2.1] E_ABS   ||
#define OMNI_FS_AUDIT_BASE() (OMNI_FS_MASK_OK() && OMNI_FS_AUDIT_FLOOR0())                                           // | || [A.2.1] ABS_OK  ||
#ifdef OMNI_FS_AUDIT_ACTIVE                                                                                          // | || [A.2.1] CLR_ACT ||
#undef OMNI_FS_AUDIT_ACTIVE                                                                                          // | || [A.2.1] UN_ACT  ||
#endif                                                                                                               // | || [A.2.1] E_ACT   ||
/** @brief Frontier-pruned active Floor 4B self-audit (0x0F executes zone.h tip once). */                            // | || [A.2.1] DOC_ACT ||
#define OMNI_FS_AUDIT_ACTIVE() (OMNI_FS_AUDIT_BASE() && OMNI_FS_AUDIT_LEAVES())                                      // | || [A.2.1] ACT_OK  ||
#ifdef OMNICODE_TRACK0_BEDROCK_FS_ZONE_H                                                                             // | || [A.2.1] IF_LSA  ||
#ifndef OMNICODE_TRACK0_BEDROCK_FS_SELF_AUDIT_DONE                                                                   // | || [A.2.1] ONCE_LS ||
/** @brief Once-latch proving compat bool omni_fs_self_audit() mounted cleanly. */                                   // | || [A.2.1] DOC_LSD ||
#define OMNICODE_TRACK0_BEDROCK_FS_SELF_AUDIT_DONE 1                                                                 // | || [A.2.1] SET_LS  ||
#ifdef __cplusplus                                                                                                   // | || [C++] OPN_LS    ||
extern "C" {                                                                                                         // | || [C++] EXT_LS    ||
#endif                                                                                                               // | || [C++] E_OPN_LS  ||
/** @brief Compat bool probe verifying 0x0F leaf mount via single zone.h tip walk. */                                // | || [A.2.1] DOC_LSA ||
OMNI_NODISCARD static inline bool omni_fs_self_audit(void) OMNI_NOEXCEPT {                                           // | || [A.2.1] FN_LSA  ||
  return OMNI_FS_MASK_OK()                                                                                           // | || [A.2.1] LSA_1   ||
      && ((unsigned int)OMNI_FS_ACTIVE_MASK == (unsigned int)OMNI_FS_MASK_ALL)                                       // | || [A.2.1] LSA_2   ||
      && omni_fs_zone_is_ready();                                                                                  // ==| || [A.2.1] LSA_3   ||
}                                                                                                                    // | || [A.2.1] END_LSA ||
#ifdef __cplusplus                                                                                                   // | || [C++] CLS_LS    ||
}                                                                                                                    // | || [C++] E_EXT_LS  ||
#endif                                                                                                               // | || [C++] E_CLS_LS  ||
#endif /* OMNICODE_TRACK0_BEDROCK_FS_SELF_AUDIT_DONE */                                                              // | || [A.2.1] END_LSD ||
#endif /* OMNICODE_TRACK0_BEDROCK_FS_ZONE_H */                                                                       // | || [A.2.1] END_LSL ||
// || | ---[ A.2.2: Once-Guarded T4 Meet, Hub Policy Resolver, 128B VFS5 Spec Table & Fault-Inversion Bench ]---------- | || [A.2.2] SEC2    ||
#ifdef OMNICODE_TRACK0_BEDROCK_FS_ZONE_H                                                                             // | || [A.2.2] IF_ZON  ||
#ifndef OMNICODE_TRACK0_BEDROCK_FS_HUB_S2_DONE                                                                       // | || [A.2.2] ONCE_S2 ||
/** @brief Once-latch proving Floor 4B Hub A.2.2 T4 meet, resolver & fault bench were mounted. */                    // | || [A.2.2] DOC_S2D ||
#define OMNICODE_TRACK0_BEDROCK_FS_HUB_S2_DONE 1                                                                     // | || [A.2.2] SET_S2  ||
#ifdef __cplusplus                                                                                                   // | || [C++] OPN_S2    ||
extern "C" {                                                                                                         // | || [C++] EXT_S2    ||
#endif                                                                                                               // | || [C++] E_OPN_S2  ||
/** @brief Monotone T4 meet-semilattice: HALT (-2) < ROLLBACK (-1) < AWAIT (0) < PROCEED (+1). */                    // | || [A.2.2] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_fs_hub_status omni_fs_hub_t4_meet(                                        // | || [A.2.2] FN_MT1  ||
    enum omnicode_fs_hub_status a, enum omnicode_fs_hub_status b) OMNI_NOEXCEPT {                                    // | || [A.2.2] FN_MT2  ||
  if ((a == OMNI_FS_HUB_HALT) || (b == OMNI_FS_HUB_HALT)                                                             // | || [A.2.2] MT_H1   ||
      || ((int)a < (int)OMNI_FS_HUB_ROLLBACK) || ((int)b < (int)OMNI_FS_HUB_ROLLBACK)) {                             // | || [A.2.2] MT_H2   ||
    return OMNI_FS_HUB_HALT;                                                                                         // | || [A.2.2] MT_HR   ||
  }                                                                                                                  // | || [A.2.2] MT_HE   ||
  if ((a == OMNI_FS_HUB_ROLLBACK) || (b == OMNI_FS_HUB_ROLLBACK)) {                                                  // | || [A.2.2] MT_RB1  ||
    return OMNI_FS_HUB_ROLLBACK;                                                                                     // | || [A.2.2] MT_RB2  ||
  }                                                                                                                  // | || [A.2.2] MT_RBE  ||
  if ((a == OMNI_FS_HUB_AWAIT) || (b == OMNI_FS_HUB_AWAIT)) { return OMNI_FS_HUB_AWAIT; }                            // | || [A.2.2] MT_AW   ||
  return OMNI_FS_HUB_PROCEED;                                                                                      // ==| || [A.2.2] MT_MIN  ||
}                                                                                                                    // | || [A.2.2] END_MT  ||
/** @brief Validate 8B Hub card (NULL->-1, void/0xFFFF->-2, bad rev/mask/flag->-1, ok->+1/0). */                     // | || [A.2.2] DOC_VL  ||
OMNI_NODISCARD static inline enum omnicode_fs_hub_status omni_fs_validate_cfg(                                       // | || [A.2.2] FN_VL   ||
    const omnicode_fs_cfg_t *cfg) OMNI_NOEXCEPT {                                                                    // | || [A.2.2] ARG_VL  ||
  bool poison;                                                                                                       // | || [A.2.2] VL_PS   ||
  bool bad_rev;                                                                                                      // | || [A.2.2] VL_RV   ||
  bool bad_flg;                                                                                                      // | || [A.2.2] VL_FL   ||
  bool bad_dag;                                                                                                      // | || [A.2.2] VL_DG   ||
  bool full_auto;                                                                                                    // | || [A.2.2] VL_FA   ||
  OMNI_THROW_IF(cfg == OMNI_NULL, OMNI_FS_HUB_ROLLBACK);                                                             // | || [A.2.2] VL_NUL  ||
  poison = (cfg->interface_rev == (uint16_t)OMNI_FS_VOID_REV)                                                        // | || [A.2.2] VL_P0   ||
      || (cfg->interface_rev == OMNI_FS_POISON_REV)                                                                  // | || [A.2.2] VL_P0B  ||
      || (cfg->def_mask == OMNI_FS_POISON_U8) || (cfg->stage_explicit == OMNI_FS_POISON_U8)                          // | || [A.2.2] VL_P1   ||
      || (cfg->require_all == OMNI_FS_POISON_U8) || (cfg->reserved_pad == OMNI_FS_POISON_U8);                        // | || [A.2.2] VL_P2   ||
  OMNI_TRIPWIRE_GATE(!poison, OMNI_FS_HUB_HALT);                                                                     // | || [A.2.2] VL_HLT  ||
  bad_rev = (cfg->interface_rev != (uint16_t)OMNI_FS_AXIOM_REV);                                                     // | || [A.2.2] VL_BRV  ||
  bad_flg = (cfg->stage_explicit > (uint8_t)OMNI_FS_FLAG_ON)                                                         // | || [A.2.2] VL_BF1  ||
      || (cfg->require_all > (uint8_t)OMNI_FS_FLAG_ON)                                                               // | || [A.2.2] VL_BF1B ||
      || (cfg->reserved_pad != (uint8_t)OMNI_FS_FLAG_OFF);                                                           // | || [A.2.2] VL_BF2  ||
  bad_dag = !omni_fs_mask_is_coherent((unsigned int)cfg->def_mask)                                                   // | || [A.2.2] VL_BD1  ||
      || (cfg->upstream_leaves_mask != (uint8_t)OMNI_FS_UPSTREAM_LEAVES_MASK)                                        // | || [A.2.2] VL_BD2  ||
      || (cfg->coherent_states != (uint8_t)OMNI_FS_COHERENT_STATES);                                                 // | || [A.2.2] VL_BD3  ||
  OMNI_THROW_IF(bad_rev || bad_flg || bad_dag, OMNI_FS_HUB_ROLLBACK);                                                // | || [A.2.2] VL_RBK  ||
  full_auto = (cfg->def_mask == (uint8_t)OMNI_FS_MASK_ALL)                                                           // | || [A.2.2] VL_FA1  ||
      && (cfg->stage_explicit == (uint8_t)OMNI_FS_FLAG_OFF)                                                          // | || [A.2.2] VL_FA2  ||
      && (cfg->require_all == (uint8_t)OMNI_FS_FLAG_ON);                                                             // | || [A.2.2] VL_FA2B ||
  OMNI_CLEAR_IF(full_auto, OMNI_FS_HUB_PROCEED);                                                                     // | || [A.2.2] VL_CLR  ||
  return OMNI_FS_HUB_AWAIT;                                                                                        // ==| || [A.2.2] VL_RET  ||
}                                                                                                                    // | || [A.2.2] END_VL  ||
/** @brief Resolve Hub policy card with explicit 2-bit provenance & config AWAIT hold. */                            // | || [A.2.2] DOC_RSF ||
OMNI_NODISCARD static inline enum omnicode_fs_hub_status omni_fs_resolve_cfg_from(                                   // | || [A.2.2] FN_RSF1 ||
    const omnicode_fs_cfg_t *cfg, omnicode_fs_hub_source_t caller_src,                                               // | || [A.2.2] FN_RSF2 ||
    omnicode_fs_cfg_t *OMNI_RESTRICT out_cfg,                                                                        // | || [A.2.2] FN_RSF3 ||
    omnicode_fs_hub_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                                 // | || [A.2.2] FN_RSF4 ||
  const omnicode_fs_cfg_t def_cfg = OMNI_FS_DEFAULT_CFG;                                                             // | || [A.2.2] RS_DEF  ||
  const omnicode_fs_cfg_t *const chosen = (cfg != OMNI_NULL) ? cfg : &def_cfg;                                       // | || [A.2.2] RS_CHS  ||
  const omnicode_fs_hub_source_t flb_src = OMNI_CATCH_OR(                                                            // | || [A.2.2] RS_FS1  ||
      OMNI_FS_CFG_INJECTED > 0, OMNI_FS_SRC_CONFIG, OMNI_FS_SRC_FALLBACK);                                           // | || [A.2.2] RS_FS2  ||
  omnicode_fs_hub_source_t eff_src = flb_src;                                                                        // | || [A.2.2] RS_ES1  ||
  enum omnicode_fs_hub_status st = omni_fs_validate_cfg(chosen);                                                     // | || [A.2.2] RS_VAL  ||
  OMNI_TRIPWIRE_GATE(st != OMNI_FS_HUB_HALT, OMNI_FS_HUB_HALT);                                                      // | || [A.2.2] RS_HLT  ||
  OMNI_THROW_IF(st == OMNI_FS_HUB_ROLLBACK, OMNI_FS_HUB_ROLLBACK);                                                   // | || [A.2.2] RS_RBK  ||
  OMNI_THROW_IF((out_cfg == OMNI_NULL) || !omni_fs_source_is_valid(caller_src),                                      // | || [A.2.2] RS_NUL  ||
                OMNI_FS_HUB_ROLLBACK);                                                                               // | || [A.2.2] RS_NULB ||
  if (cfg != OMNI_NULL) {                                                                                            // | || [A.2.2] RS_ES2  ||
    eff_src = (caller_src == OMNI_FS_SRC_FALLBACK) ? OMNI_FS_SRC_DATA : caller_src;                                  // | || [A.2.2] RS_ES3  ||
  }                                                                                                                  // | || [A.2.2] RS_ES4  ||
  if ((cfg == OMNI_NULL) || omni_fs_source_has_config(eff_src)) {                                                    // | || [A.2.2] RS_CFG  ||
    st = omni_fs_hub_t4_meet(st, OMNI_FS_HUB_AWAIT);                                                                 // | || [A.2.2] RS_CAW  ||
  }                                                                                                                  // | || [A.2.2] RS_ECF  ||
  *out_cfg = *chosen;                                                                                                // | || [A.2.2] RS_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = eff_src; }                                                                  // | || [A.2.2] RS_WS2  ||
  return st;                                                                                                       // ==| || [A.2.2] RS_RET  ||
}                                                                                                                    // | || [A.2.2] END_RSF ||
/** @brief Atomically resolve Hub policy card (defaulting caller provenance to SRC_DATA). */                         // | || [A.2.2] DOC_RS  ||
OMNI_NODISCARD static inline enum omnicode_fs_hub_status omni_fs_resolve_cfg(                                        // | || [A.2.2] FN_RS1  ||
    const omnicode_fs_cfg_t *cfg, omnicode_fs_cfg_t *OMNI_RESTRICT out_cfg,                                          // | || [A.2.2] FN_RS2  ||
    omnicode_fs_hub_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                                 // | || [A.2.2] FN_RS3  ||
  return omni_fs_resolve_cfg_from(cfg, OMNI_FS_SRC_DATA, out_cfg, out_src);                                        // ==| || [A.2.2] RS_DL   ||
}                                                                                                                    // | || [A.2.2] END_RS  ||
/** @brief Evaluate pure Floor 4B Hub protocol status (+1/0/-1/-2) over optional policy card. */                     // | || [A.2.2] DOC_PRO ||
OMNI_NODISCARD static inline enum omnicode_fs_hub_status omni_fs_protocol_status(                                    // | || [A.2.2] FN_PRO  ||
    const omnicode_fs_cfg_t *cfg) OMNI_NOEXCEPT {                                                                    // | || [A.2.2] ARG_PRO ||
  omnicode_fs_cfg_t res;                                                                                             // | || [A.2.2] PRO_CF  ||
  omnicode_fs_hub_source_t src = OMNI_FS_SRC_FALLBACK;                                                               // | || [A.2.2] PRO_SR  ||
  return omni_fs_resolve_cfg(cfg, &res, &src);                                                                     // ==| || [A.2.2] PRO_RET ||
}                                                                                                                    // | || [A.2.2] END_PRO ||
/** @brief Populate 128B Floor 5 hydration POD with canonical Floor 4B VFS5 fallback values. */                      // | || [A.2.2] DOC_TFB ||
OMNI_NODISCARD static inline enum omnicode_fs_hub_status omni_fs_table_fallback(                                     // | || [A.2.2] FN_TFB  ||
    omnicode_fs_spec_table_t *out_tbl) OMNI_NOEXCEPT {                                                               // | || [A.2.2] ARG_TFB ||
  if (out_tbl == OMNI_NULL) { return OMNI_FS_HUB_ROLLBACK; }                                                         // | || [A.2.2] TFB_NUL ||
  omni_memzero_fixed((void *)out_tbl, sizeof(*out_tbl));                                                             // | || [A.2.2] TFB_ZRO ||
  out_tbl->vec_health_wire_le64 = OMNI_FS_VEC_HEALTH_LE64;                                                           // | || [A.2.2] TFB_HLT ||
  out_tbl->vec_cap48_mask = OMNI_FS_VEC_CAP48_MASK;                                                                  // | || [A.2.2] TFB_C48 ||
  out_tbl->vec_cap48_hi16 = OMNI_FS_VEC_CAP48_HI16;                                                                  // | || [A.2.2] TFB_H16 ||
  out_tbl->vec_vfs5_magic_u64 = OMNI_FS_VEC_VFS5_U64;                                                                // | || [A.2.2] TFB_VF6 ||
  out_tbl->vec_ofd1_magic_u64 = OMNI_FS_VEC_OFD1_U64;                                                                // | || [A.2.2] TFB_OF6 ||
  out_tbl->vec_sector_bytes_u64 = (uint64_t)OMNI_FS_SECTOR_BYTES_ABS;                                                // | || [A.2.2] TFB_SC6 ||
  out_tbl->vec_slab_bytes_u64 = (uint64_t)OMNI_FS_SLAB_BYTES_DEF;                                                    // | || [A.2.2] TFB_SL6 ||
  out_tbl->vec_canon_verses_u64 = (uint64_t)OMNI_FS_OFD_CANON_VERSES_ABS;                                            // | || [A.2.2] TFB_VR6 ||
  out_tbl->table_magic = (uint32_t)OMNI_FS_SPEC_TABLE_MAGIC;                                                         // | || [A.2.2] TFB_MAG ||
  out_tbl->ofd_magic = (uint32_t)OMNI_FS_OFD_MAGIC;                                                                  // | || [A.2.2] TFB_OFD ||
  out_tbl->health_golden_epoch = (uint32_t)OMNI_FS_HEALTH_GOLDEN_EPOCH;                                              // | || [A.2.2] TFB_EP  ||
  out_tbl->canon_verses = (uint32_t)OMNI_FS_OFD_CANON_VERSES_ABS;                                                    // | || [A.2.2] TFB_VRS ||
  out_tbl->sector_bytes = (uint32_t)OMNI_FS_SECTOR_BYTES_ABS;                                                        // | || [A.2.2] TFB_512 ||
  out_tbl->slab_bytes = (uint32_t)OMNI_FS_SLAB_BYTES_DEF;                                                            // | || [A.2.2] TFB_4K  ||
  out_tbl->spec_table_bytes = (uint32_t)OMNI_FS_SPEC_TABLE_BYTES;                                                    // | || [A.2.2] TFB_128 ||
  out_tbl->reserved_u32 = 0U;                                                                                        // | || [A.2.2] TFB_R32 ||
  out_tbl->interface_rev = (uint16_t)OMNI_FS_AXIOM_REV;                                                              // | || [A.2.2] TFB_REV ||
  out_tbl->bedrock_limb_bit = (uint16_t)OMNI_FS_BEDROCK_LIMB_BIT;                                                    // | || [A.2.2] TFB_LMB ||
  out_tbl->max_open_fds = (uint16_t)OMNI_FS_MAX_OPEN_FDS_ABS;                                                        // | || [A.2.2] TFB_FDS ||
  out_tbl->max_mounts = (uint16_t)OMNI_FS_MAX_MOUNTS_ABS;                                                            // | || [A.2.2] TFB_MNT ||
  out_tbl->error_band_lo = (uint16_t)OMNI_FS_AXIOM_ERR_LO;                                                           // | || [A.2.2] TFB_ELO ||
  out_tbl->error_band_hi = (uint16_t)OMNI_FS_AXIOM_ERR_HI;                                                           // | || [A.2.2] TFB_EHI ||
  out_tbl->superblock_bytes = (uint16_t)OMNI_FS_SUPERBLOCK_BYTES;                                                    // | || [A.2.2] TFB_SB  ||
  out_tbl->ofd_desc_bytes = (uint16_t)OMNI_FS_OFD_DESC_BYTES;                                                        // | || [A.2.2] TFB_OD  ||
  out_tbl->leaf_count = (uint8_t)OMNI_FS_LEAF_COUNT;                                                                 // | || [A.2.2] TFB_LV4 ||
  out_tbl->mask_all = (uint8_t)OMNI_FS_MASK_ALL;                                                                     // | || [A.2.2] TFB_M0F ||
  out_tbl->coherent_states = (uint8_t)OMNI_FS_COHERENT_STATES;                                                       // | || [A.2.2] TFB_CH5 ||
  out_tbl->mask_space = (uint8_t)OMNI_FS_MASK_SPACE;                                                                 // | || [A.2.2] TFB_S16 ||
  out_tbl->upstream_leaves_mask = (uint8_t)OMNI_FS_UPSTREAM_LEAVES_MASK;                                             // | || [A.2.2] TFB_U07 ||
  out_tbl->sovereign_ext_count = (uint8_t)OMNI_FS_SOVEREIGN_EXT_COUNT;                                               // | || [A.2.2] TFB_E13 ||
  out_tbl->xattr_count = (uint8_t)OMNI_FS_XATTR_COUNT_ABS;                                                           // | || [A.2.2] TFB_XA8 ||
  out_tbl->zone_state_count = (uint8_t)OMNI_FS_ZONE_STATE_COUNT;                                                     // | || [A.2.2] TFB_ZN4 ||
  out_tbl->slab_sectors = (uint8_t)OMNI_FS_SLAB_SECTORS_DEF;                                                         // | || [A.2.2] TFB_SL8 ||
  out_tbl->ofd_schema_rev = (uint8_t)OMNI_FS_OFD_SCHEMA_REV_ABS;                                                     // | || [A.2.2] TFB_OR1 ||
  out_tbl->merkle_ptr_bytes = (uint8_t)OMNI_FS_MERKLE_PTR_BYTES;                                                     // | || [A.2.2] TFB_MK  ||
  out_tbl->mount_airlock_bytes = (uint8_t)OMNI_FS_MOUNT_AIRLOCK_BYTES;                                               // | || [A.2.2] TFB_MA  ||
  out_tbl->health_wire_bytes = (uint8_t)OMNI_FS_HEALTH_WIRE_BYTES;                                                   // | || [A.2.2] TFB_HW8 ||
  out_tbl->cap48_csr_slot = (int8_t)OMNI_FS_CAP48_CSR_SLOT;                                                          // | || [A.2.2] TFB_CM8 ||
  out_tbl->cfg_pod_bytes = (uint8_t)OMNI_FS_POD_CFG_BYTES;                                                           // | || [A.2.2] TFB_CF8 ||
  out_tbl->flight_card_bytes = (uint8_t)OMNI_FS_POD_FC_BYTES;                                                        // | || [A.2.2] TFB_F20 ||
  return OMNI_FS_HUB_PROCEED;                                                                                      // ==| || [A.2.2] TFB_OK  ||
}                                                                                                                    // | || [A.2.2] END_TFB ||
/** @brief Validate a 128B hydrated Floor 4B VFS5 spec table against immutable O.3 ABI pins. */                      // | || [A.2.2] DOC_TVL ||
OMNI_NODISCARD static inline enum omnicode_fs_hub_status omni_fs_table_validate(                                     // | || [A.2.2] FN_TVL  ||
    const omnicode_fs_spec_table_t *tbl) OMNI_NOEXCEPT {                                                             // | || [A.2.2] ARG_TVL ||
  omnicode_fs_spec_table_t ref;                                                                                      // | || [A.2.2] TVL_REF ||
  OMNI_THROW_IF(tbl == OMNI_NULL, OMNI_FS_HUB_ROLLBACK);                                                             // | || [A.2.2] TVL_NL  ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [A.2.2] TVL_H1  ||
      (tbl->interface_rev != (uint16_t)OMNI_FS_VOID_REV)                                                             // | || [A.2.2] TVL_H2  ||
          && (tbl->interface_rev != OMNI_FS_POISON_REV) && (tbl->table_magic != 0U),                                 // | || [A.2.2] TVL_H3  ||
      OMNI_FS_HUB_HALT);                                                                                             // | || [A.2.2] TVL_H4  ||
  if (omni_fs_table_fallback(&ref) != OMNI_FS_HUB_PROCEED) { return OMNI_FS_HUB_HALT; }                              // | || [A.2.2] TVL_FB  ||
  OMNI_THROW_IF(                                                                                                     // | || [A.2.2] TVL_CT1 ||
      !omni_ct_bytes_eq((const uint8_t *)(const void *)tbl,                                                          // | || [A.2.2] TVL_CT2 ||
                        (const uint8_t *)(const void *)&ref, sizeof(ref)),                                           // | || [A.2.2] TVL_CT3 ||
      OMNI_FS_HUB_ROLLBACK);                                                                                         // | || [A.2.2] TVL_RBK ||
  return OMNI_FS_HUB_PROCEED;                                                                                      // ==| || [A.2.2] TVL_OK  ||
}                                                                                                                    // | || [A.2.2] END_TVL ||
/** @brief Evaluate hydrated 128B VFS5 table + 8B Hub cfg merging 2-bit provenance (tbl|cfg). */                     // | || [A.2.2] DOC_TEV ||
OMNI_NODISCARD static inline enum omnicode_fs_hub_status omni_fs_table_eval_from(                                    // | || [A.2.2] FN_TEV1 ||
    const omnicode_fs_spec_table_t *tbl, omnicode_fs_hub_source_t tbl_src,                                           // | || [A.2.2] FN_TEV2 ||
    const omnicode_fs_cfg_t *cfg, omnicode_fs_hub_source_t cfg_src,                                                  // | || [A.2.2] FN_TEV3 ||
    omnicode_fs_cfg_t *OMNI_RESTRICT out_cfg,                                                                        // | || [A.2.2] FN_TEV4 ||
    omnicode_fs_hub_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                                 // | || [A.2.2] FN_TEV5 ||
  omnicode_fs_spec_table_t flb_tbl;                                                                                  // | || [A.2.2] TEV_FTB ||
  omnicode_fs_cfg_t res_cfg = OMNI_FS_DEFAULT_CFG;                                                                   // | || [A.2.2] TEV_RCF ||
  omnicode_fs_hub_source_t res_csrc = OMNI_FS_SRC_FALLBACK;                                                          // | || [A.2.2] TEV_CSR ||
  omnicode_fs_hub_source_t eff_tsrc = OMNI_FS_SRC_FALLBACK;                                                          // | || [A.2.2] TEV_TSR ||
  omnicode_fs_hub_source_t comb_src = OMNI_FS_SRC_FALLBACK;                                                          // | || [A.2.2] TEV_CMB ||
  enum omnicode_fs_hub_status t_st = OMNI_FS_HUB_ROLLBACK;                                                           // | || [A.2.2] TEV_TST ||
  enum omnicode_fs_hub_status c_st = OMNI_FS_HUB_ROLLBACK;                                                           // | || [A.2.2] TEV_CST ||
  enum omnicode_fs_hub_status st = OMNI_FS_HUB_ROLLBACK;                                                             // | || [A.2.2] TEV_ST  ||
  OMNI_THROW_IF(!omni_fs_source_is_valid(tbl_src) || !omni_fs_source_is_valid(cfg_src),                              // | || [A.2.2] TEV_BS  ||
                OMNI_FS_HUB_ROLLBACK);                                                                               // | || [A.2.2] TEV_BSB ||
  if (tbl != OMNI_NULL) {                                                                                            // | || [A.2.2] TEV_TIF ||
    t_st = omni_fs_table_validate(tbl);                                                                              // | || [A.2.2] TEV_TVL ||
    eff_tsrc = omni_fs_source_is_fallback(tbl_src) ? OMNI_FS_SRC_DATA : tbl_src;                                     // | || [A.2.2] TEV_TES ||
  } else {                                                                                                           // | || [A.2.2] TEV_TEL ||
    t_st = omni_fs_table_fallback(&flb_tbl);                                                                         // | || [A.2.2] TEV_TFB ||
    if (t_st == OMNI_FS_HUB_PROCEED) { t_st = OMNI_FS_HUB_AWAIT; }                                                   // | || [A.2.2] TEV_TAW ||
    eff_tsrc = OMNI_FS_SRC_FALLBACK;                                                                                 // | || [A.2.2] TEV_TF0 ||
  }                                                                                                                  // | || [A.2.2] TEV_ETF ||
  c_st = omni_fs_resolve_cfg_from(cfg, cfg_src, &res_cfg, &res_csrc);                                                // | || [A.2.2] TEV_CFG ||
  st = omni_fs_hub_t4_meet(t_st, c_st);                                                                              // | || [A.2.2] TEV_MT  ||
  OMNI_TRIPWIRE_GATE(st != OMNI_FS_HUB_HALT, OMNI_FS_HUB_HALT);                                                      // | || [A.2.2] TEV_HLT ||
  OMNI_THROW_IF((st == OMNI_FS_HUB_ROLLBACK) || (out_cfg == OMNI_NULL), OMNI_FS_HUB_ROLLBACK);                       // | || [A.2.2] TEV_RB1 ||
  comb_src = (omnicode_fs_hub_source_t)((unsigned int)eff_tsrc | (unsigned int)res_csrc);                            // | || [A.2.2] TEV_OR  ||
  if ((st == OMNI_FS_HUB_PROCEED) && (comb_src != OMNI_FS_SRC_DATA)) { st = OMNI_FS_HUB_AWAIT; }                     // | || [A.2.2] TEV_AW  ||
  *out_cfg = res_cfg;                                                                                                // | || [A.2.2] TEV_WCF ||
  if (out_src != OMNI_NULL) { *out_src = comb_src; }                                                                 // | || [A.2.2] TEV_WSR ||
  return st;                                                                                                       // ==| || [A.2.2] TEV_RET ||
}                                                                                                                    // | || [A.2.2] END_TEV ||
/** @brief Sweep all 16 Floor 4B masks, verify 5 coherent states, 128B VFS5 & canary safety. */                      // | || [A.2.2] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_fs_hub_status                                                             // | || [A.2.2] FN_S2   ||
omni_fs_hub_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                    // | || [A.2.2] FN_S2B  ||
  const omnicode_fs_cfg_t nom_cfg = OMNI_FS_DEFAULT_CFG;                                                             // | || [A.2.2] S2_NOM  ||
  const uint16_t can_rev = (uint16_t)OMNI_FS_STALE_REV_HI;                                                           // | || [A.2.2] CAN_RV  ||
  omnicode_fs_cfg_t void_cfg = OMNI_FS_DEFAULT_CFG;                                                                  // | || [A.2.2] S2_VD   ||
  omnicode_fs_cfg_t pois_cfg = OMNI_FS_DEFAULT_CFG;                                                                  // | || [A.2.2] S2_PS   ||
  omnicode_fs_cfg_t stale_cfg = OMNI_FS_DEFAULT_CFG;                                                                 // | || [A.2.2] S2_ST   ||
  omnicode_fs_cfg_t bad_msk = OMNI_FS_DEFAULT_CFG;                                                                   // | || [A.2.2] S2_BM   ||
  omnicode_fs_cfg_t bad_flg = OMNI_FS_DEFAULT_CFG;                                                                   // | || [A.2.2] S2_BF   ||
  omnicode_fs_cfg_t sink = OMNI_FS_DEFAULT_CFG;                                                                      // | || [A.2.2] S2_SNK  ||
  omnicode_fs_hub_source_t src = OMNI_FS_SRC_DATA;                                                                   // | || [A.2.2] S2_SRC  ||
  unsigned int mask = 0U;                                                                                            // | || [A.2.2] S2_M    ||
  unsigned int coh_cnt = 0U;                                                                                         // | || [A.2.2] S2_CNT  ||
  bool halt_ok;                                                                                                      // | || [A.2.2] S2_HOK  ||
  bool rbk_ok;                                                                                                       // | || [A.2.2] S2_ROK  ||
  bool nom_ok;                                                                                                       // | || [A.2.2] S2_NOK  ||
  void_cfg.interface_rev = (uint16_t)OMNI_FS_VOID_REV;                                                               // | || [A.2.2] SET_VD  ||
  pois_cfg.interface_rev = OMNI_FS_POISON_REV;                                                                       // | || [A.2.2] SET_PS  ||
  stale_cfg.interface_rev = (uint16_t)OMNI_FS_STALE_REV_LO;                                                          // | || [A.2.2] SET_ST  ||
  bad_msk.def_mask = (uint8_t)OMNI_FS_BAD_SEC_ONLY;                                                                  // | || [A.2.2] SET_BM  ||
  bad_flg.stage_explicit = (uint8_t)OMNI_FS_BAD_FLAG;                                                                // | || [A.2.2] SET_BF  ||
  sink.interface_rev = can_rev;                                                                                      // | || [A.2.2] SET_CN  ||
  for (mask = 0U; mask < (unsigned int)OMNI_FS_MASK_SPACE; ++mask) {                                                 // | || [A.2.2] SWP_LP  ||
    if (omni_fs_mask_is_coherent(mask)) { ++coh_cnt; }                                                               // | || [A.2.2] SWP_UP  ||
  }                                                                                                                  // | || [A.2.2] SWP_EN  ||
  halt_ok = (omni_fs_resolve_cfg(&void_cfg, &sink, &src) == OMNI_FS_HUB_HALT)                                        // | || [A.2.2] HLT_1   ||
      && (omni_fs_resolve_cfg(&pois_cfg, &sink, &src) == OMNI_FS_HUB_HALT)                                           // | || [A.2.2] HLT_2   ||
      && (omni_fs_resolve_cfg(&pois_cfg, (omnicode_fs_cfg_t *)OMNI_NULL, &src)                                       // | || [A.2.2] HLT_2B  ||
          == OMNI_FS_HUB_HALT)                                                                                       // | || [A.2.2] HLT_2C  ||
      && (sink.interface_rev == can_rev) && (src == OMNI_FS_SRC_DATA);                                               // | || [A.2.2] HLT_3   ||
  rbk_ok = (omni_fs_validate_cfg((const omnicode_fs_cfg_t *)OMNI_NULL)                                               // | || [A.2.2] RBK_0   ||
            == OMNI_FS_HUB_ROLLBACK)                                                                                 // | || [A.2.2] RBK_0B  ||
      && (omni_fs_resolve_cfg(&stale_cfg, &sink, &src) == OMNI_FS_HUB_ROLLBACK)                                      // | || [A.2.2] RBK_1   ||
      && (omni_fs_resolve_cfg(&bad_msk, &sink, &src) == OMNI_FS_HUB_ROLLBACK)                                        // | || [A.2.2] RBK_2   ||
      && (omni_fs_resolve_cfg(&bad_flg, &sink, &src) == OMNI_FS_HUB_ROLLBACK)                                        // | || [A.2.2] RBK_3   ||
      && (omni_fs_resolve_cfg(&nom_cfg, (omnicode_fs_cfg_t *)OMNI_NULL, &src)                                        // | || [A.2.2] RBK_4   ||
          == OMNI_FS_HUB_ROLLBACK)                                                                                   // | || [A.2.2] RBK_4B  ||
      && !omni_fs_mask_is_coherent((unsigned int)OMNI_FS_BAD_MASK_OOB)                                               // | || [A.2.2] RBK_5   ||
      && (sink.interface_rev == can_rev) && (src == OMNI_FS_SRC_DATA);                                               // | || [A.2.2] RBK_6   ||
  nom_ok = (omni_fs_resolve_cfg((const omnicode_fs_cfg_t *)OMNI_NULL, &sink, &src)                                   // | || [A.2.2] NOM_1   ||
            == OMNI_FS_HUB_AWAIT)                                                                                    // | || [A.2.2] NOM_1B  ||
      && (omni_fs_resolve_cfg(&nom_cfg, &sink, &src) >= OMNI_FS_HUB_AWAIT);                                          // | || [A.2.2] NOM_2   ||
  {                                                                                                                  // | || [A.2.2] TBL_OPN ||
    omnicode_fs_spec_table_t stbl;                                                                                   // | || [A.2.2] TBL_VAR ||
    omnicode_fs_cfg_t t_cfg = OMNI_FS_FALLBACK_CFG;                                                                  // | || [A.2.2] TBL_CF  ||
    omnicode_fs_hub_source_t t_src = OMNI_FS_SRC_FALLBACK;                                                           // | || [A.2.2] TBL_SR  ||
    nom_ok = nom_ok && (omni_fs_table_fallback(&stbl) == OMNI_FS_HUB_PROCEED)                                        // | || [A.2.2] TBL_FB  ||
        && (omni_fs_table_validate(&stbl) == OMNI_FS_HUB_PROCEED)                                                    // | || [A.2.2] TBL_VL  ||
        && (omni_fs_table_eval_from(                                                                                 // | || [A.2.2] TBL_EV1 ||
                &stbl, OMNI_FS_SRC_DATA, &nom_cfg, OMNI_FS_SRC_CONFIG, &t_cfg, &t_src)                               // | || [A.2.2] TBL_EV2 ||
            == OMNI_FS_HUB_AWAIT)                                                                                    // | || [A.2.2] TBL_E2B ||
        && (t_src == OMNI_FS_SRC_CONFIG_DATA);                                                                       // | || [A.2.2] TBL_EV3 ||
    stbl.interface_rev = (uint16_t)OMNI_FS_VOID_REV;                                                                 // | || [A.2.2] TBL_VD  ||
    halt_ok = halt_ok && (omni_fs_table_validate(&stbl) == OMNI_FS_HUB_HALT);                                        // | || [A.2.2] TBL_VH  ||
  }                                                                                                                  // | || [A.2.2] TBL_CLS ||
  OMNI_TRIPWIRE_GATE(halt_ok, OMNI_FS_HUB_HALT);                                                                     // | || [A.2.2] S2_HLT  ||
  OMNI_THROW_IF((coh_cnt != (unsigned int)OMNI_FS_AXIOM_COH_ST) || !rbk_ok || !nom_ok,                               // | || [A.2.2] S2_RBK  ||
                OMNI_FS_HUB_ROLLBACK);                                                                               // | || [A.2.2] S2_RBKB ||
  return OMNI_FS_HUB_PROCEED;                                                                                      // ==| || [A.2.2] S2_OK   ||
}                                                                                                                    // | || [A.2.2] END_S2  ||
/** @brief Run quad-state T4 Hub self-audit joining Section 1 & Section 2 via T4 meet-lattice. */                    // | || [A.2.2] DOC_HSA ||
OMNI_NODISCARD static inline enum omnicode_fs_hub_status                                                             // | || [A.2.2] FN_HSA  ||
omni_fs_hub_self_audit(void) OMNI_NOEXCEPT {                                                                         // | || [A.2.2] FN_HSAB ||
  return omni_fs_hub_t4_meet(omni_fs_hub_sec1_always_pass(true),                                                     // | || [A.2.2] HSA_MT  ||
                             omni_fs_hub_sec2_never_fail());                                                       // ==| || [A.2.2] HSA_M2  ||
}                                                                                                                    // | || [A.2.2] END_HSA ||
#ifdef __cplusplus                                                                                                   // | || [C++] CLS_S2    ||
}                                                                                                                    // | || [C++] E_EXT_S2  ||
#endif                                                                                                               // | || [C++] E_CLS_S2  ||
#endif /* OMNICODE_TRACK0_BEDROCK_FS_HUB_S2_DONE */                                                                  // | || [A.2.2] END_S2D ||
#endif /* OMNICODE_TRACK0_BEDROCK_FS_ZONE_H */                                                                       // | || [A.2.2] END_ZON ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Relational Assertions & 4-Signal Quad Hub Gate | AUDIT --> CLOSING ]----------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks OMNI_TRIPWIRE, compat orch_triad_gate & 4-Signal Quad omni_fs_hub_triad_gate().               | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Active Clear/Catch/Throw/Tripwire gating traps provenance drift, incoherent masks or broken seals.  | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 mounts compat stage gate + re-entrant all_stages_ready; A.3.2 mounts 1x Hub policy gate.      | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (0x0F auto card + SRC_DATA parity) | 0=AWAIT (OMNI_NULL fallback, partial/explicit)     | || [A.3] T4_COND1  ||
// || | T4_COND A.3+ -1=ROLLBACK (provenance drift, bad mask, stale rev, flag>1) | NULL=HALT (hub audit!=+1 or void)    | || [A.3] T4_COND2  ||
// || | ---[ A.3.1: Once-Guarded 4-Bit Tripwire, Compat Stage Gate & Re-Entrant All-Stages Probe ]--------------------- | || [A.3.1] WIRE    ||
#ifndef OMNICODE_TRACK0_BEDROCK_FS_ORCH_TRIAD_DONE                                                                   // | || [A.3.1] ONCE_WR ||
/** @brief Once-latch proving Floor 4B Hub A.3.1 4-bit tripwire & compat mask gate mounted. */                       // | || [A.3.1] DOC_WRD ||
#define OMNICODE_TRACK0_BEDROCK_FS_ORCH_TRIAD_DONE 1                                                                 // | || [A.3.1] SET_WR  ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (OMNI_FS_MASK_ALL == OMNI_U_CONST(0x0F)) && (OMNI_FS_COHERENT_STATES == OMNI_U_CONST(5)),                        // | || [A.3.1] WIRE_2  ||
    fs_orchestrator_mask_wire,                                                                                       // | || [A.3.1] WIRE_4  ||
    "Tripwire: Floor 4B orchestrator mask 0x0F & 5 coherent states must stay locked"                                 // | || [A.3.1] WIRE_5  ||
);                                                                                                                 // ==| || [A.3.1] WIRE_6  ||
#ifdef __cplusplus                                                                                                   // | || [C++] OPN_TG    ||
extern "C" {                                                                                                         // | || [C++] EXT_TG    ||
#endif                                                                                                               // | || [C++] E_OPN_TG  ||
/** @brief Evaluate staged Floor 4B mask via Catch / Throw / Tripwire triad (+1, 0, -1, -2). */                      // | || [A.3.1] DOC_TG1 ||
OMNI_NODISCARD static inline int omni_fs_orch_triad_gate(unsigned int mask) OMNI_NOEXCEPT {                          // | || [A.3.1] FN_TG   ||
  OMNI_TRIPWIRE_GATE(OMNI_FS_INTERFACE_REV == OMNI_FS_HUB_INTERFACE_REV, -2);                                        // | || [A.3.1] TG_WIRE ||
  OMNI_THROW_IF(!omni_fs_mask_is_coherent(mask), -1);                                                                // | || [A.3.1] TG_THW  ||
  return OMNI_CATCH_OR(mask == (unsigned int)OMNI_FS_MASK_ALL, 1, 0);                                              // ==| || [A.3.1] TG_CAT  ||
}                                                                                                                    // | || [A.3.1] TG_END  ||
#ifdef __cplusplus                                                                                                   // | || [C++] CLS_TG    ||
}                                                                                                                    // | || [C++] E_EXT_TG  ||
#endif                                                                                                               // | || [C++] E_CLS_TG  ||
#endif /* OMNICODE_TRACK0_BEDROCK_FS_ORCH_TRIAD_DONE */                                                              // | || [A.3.1] END_WR  ||
#ifdef OMNI_FS_ALL_MOUNTED                                                                                           // | || [A.3.1] CLR_ALL ||
#undef OMNI_FS_ALL_MOUNTED                                                                                           // | || [A.3.1] UN_ALL  ||
#endif                                                                                                               // | || [A.3.1] E_ALL   ||
#define OMNI_FS_ALL_MOUNTED() OMNI_FS_HAS_MASK(OMNI_FS_MASK_ALL)                                                     // | || [A.3.1] ALL_MNT ||
#ifdef OMNI_FS_AUDIT_                                                                                                // | || [A.3.1] CLR_SA  ||
#undef OMNI_FS_AUDIT_                                                                                                // | || [A.3.1] UN_SA   ||
#endif                                                                                                               // | || [A.3.1] E_SA    ||
#define OMNI_FS_AUDIT_() OMNI_FS_AUDIT_ACTIVE()                                                                      // | || [A.3.1] DEF_SA  ||
#ifdef omni_fs_all_stages_ready                                                                                      // | || [A.3.1] CLR_ASR ||
#undef omni_fs_all_stages_ready                                                                                      // | || [A.3.1] UN_ASR  ||
#endif                                                                                                               // | || [A.3.1] E_ASR   ||
/** @brief Compat predicate: all 4 Floor 4B leaves mounted & frontier audit passes cleanly. */                       // | || [A.3.1] DOC_ASR ||
#define omni_fs_all_stages_ready() (OMNI_FS_ALL_MOUNTED() && OMNI_FS_AUDIT_())                                       // | || [A.3.1] ASR_API ||
// || | ---[ A.3.2: Once-Guarded Single-Pass 4-Signal Quad Hub Policy Gate & Provenance Assertions ]------------------- | || [A.3.2] GATE    ||
#ifdef OMNICODE_TRACK0_BEDROCK_FS_ZONE_H                                                                             // | || [A.3.2] IF_ZON  ||
#ifndef OMNICODE_TRACK0_BEDROCK_FS_HUB_S3_DONE                                                                       // | || [A.3.2] ONCE_S3 ||
/** @brief Once-latch proving Floor 4B Hub A.3.2 4-Signal Quad policy gate mounted cleanly. */                       // | || [A.3.2] DOC_S3D ||
#define OMNICODE_TRACK0_BEDROCK_FS_HUB_S3_DONE 1                                                                     // | || [A.3.2] SET_S3  ||
#ifdef __cplusplus                                                                                                   // | || [C++] OPN_S3    ||
extern "C" {                                                                                                         // | || [C++] EXT_S3    ||
#endif                                                                                                               // | || [C++] E_OPN_S3  ||
/** @brief Single-pass Hub triad-gate core reusing caller sec2 status & returning cfg/src. */                        // | || [A.3.2] DOC_HTC ||
OMNI_NODISCARD static inline enum omnicode_fs_hub_status omni_fs_hub_triad_gate_core_(                               // | || [A.3.2] FN_HTC1 ||
    const omnicode_fs_cfg_t *probe_cfg, omnicode_fs_hub_source_t caller_src, bool sec2_ok,                           // | || [A.3.2] FN_HTC2 ||
    omnicode_fs_cfg_t *OMNI_RESTRICT out_res,                                                                        // | || [A.3.2] FN_HTC3 ||
    omnicode_fs_hub_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                                 // | || [A.3.2] FN_HTC4 ||
  const omnicode_fs_cfg_t def_cfg = OMNI_FS_DEFAULT_CFG;                                                             // | || [A.3.2] DEF_CF  ||
  const bool injected = (OMNI_FS_CFG_INJECTED > 0);                                                                  // | || [A.3.2] INJ_FLG ||
  const omnicode_fs_hub_source_t exp_flb = OMNI_CATCH_OR(                                                            // | || [A.3.2] EXP_F1  ||
      injected, OMNI_FS_SRC_CONFIG, OMNI_FS_SRC_FALLBACK);                                                           // | || [A.3.2] EXP_F2  ||
  omnicode_fs_cfg_t resolved;                                                                                        // | || [A.3.2] RES_CF  ||
  omnicode_fs_hub_source_t src = OMNI_FS_SRC_FALLBACK;                                                               // | || [A.3.2] RES_SR  ||
  enum omnicode_fs_hub_status st;                                                                                    // | || [A.3.2] ST_VAR  ||
  bool prov_ok;                                                                                                      // | || [A.3.2] PRV_OK  ||
  OMNI_TRIPWIRE_GATE(sec2_ok, OMNI_FS_HUB_HALT);                                                                     // | || [A.3.2] S3_HL1  ||
  st = omni_fs_resolve_cfg_from(probe_cfg, caller_src, &resolved, &src);                                             // | || [A.3.2] RES_RUN ||
  OMNI_TRIPWIRE_GATE(st != OMNI_FS_HUB_HALT, OMNI_FS_HUB_HALT);                                                      // | || [A.3.2] PSN_HLT ||
  OMNI_THROW_IF(st == OMNI_FS_HUB_ROLLBACK, OMNI_FS_HUB_ROLLBACK);                                                   // | || [A.3.2] RBK_THW ||
  if (probe_cfg != OMNI_NULL) {                                                                                      // | || [A.3.2] EXP_IF  ||
    const omnicode_fs_hub_source_t exp_dat =                                                                         // | || [A.3.2] EXP_D1  ||
        (caller_src == OMNI_FS_SRC_FALLBACK) ? OMNI_FS_SRC_DATA : caller_src;                                        // | || [A.3.2] EXP_D2  ||
    prov_ok = (src == exp_dat) && (resolved.interface_rev == probe_cfg->interface_rev)                               // | || [A.3.2] PRV_D1  ||
        && (resolved.def_mask == probe_cfg->def_mask)                                                                // | || [A.3.2] PRV_D2  ||
        && (resolved.stage_explicit == probe_cfg->stage_explicit)                                                    // | || [A.3.2] PRV_D2B ||
        && (resolved.require_all == probe_cfg->require_all);                                                         // | || [A.3.2] PRV_D3  ||
  } else {                                                                                                           // | || [A.3.2] FLB_EL  ||
    prov_ok = (src == exp_flb) && (resolved.interface_rev == def_cfg.interface_rev)                                  // | || [A.3.2] PRV_F1  ||
        && (resolved.def_mask == def_cfg.def_mask)                                                                   // | || [A.3.2] PRV_F2  ||
        && (resolved.stage_explicit == def_cfg.stage_explicit)                                                       // | || [A.3.2] PRV_F2B ||
        && (resolved.require_all == def_cfg.require_all);                                                            // | || [A.3.2] PRV_F3  ||
  }                                                                                                                  // | || [A.3.2] PRV_EN  ||
  OMNI_THROW_IF(!prov_ok, OMNI_FS_HUB_ROLLBACK);                                                                     // | || [A.3.2] PRV_THW ||
  if (out_res != OMNI_NULL) { *out_res = resolved; }                                                                 // | || [A.3.2] W_RES   ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [A.3.2] W_SRC   ||
  OMNI_CLEAR_IF(st == OMNI_FS_HUB_PROCEED, OMNI_FS_HUB_PROCEED);                                                     // | || [A.3.2] CLR_RET ||
  return OMNI_FS_HUB_AWAIT;                                                                                        // ==| || [A.3.2] CAT_R2  ||
}                                                                                                                    // | || [A.3.2] END_HTC ||
/** @brief Run live Floor 4B Hub provenance assertions through the 4-Signal Quad gate. */                            // | || [A.3.2] DOC_HTG ||
OMNI_NODISCARD static inline enum omnicode_fs_hub_status omni_fs_hub_triad_gate(                                     // | || [A.3.2] FN_HTG  ||
    const omnicode_fs_cfg_t *probe_cfg) OMNI_NOEXCEPT {                                                              // | || [A.3.2] ARG_HTG ||
  return omni_fs_hub_triad_gate_core_(                                                                               // | || [A.3.2] HTG_G1  ||
      probe_cfg, OMNI_FS_SRC_DATA, omni_fs_hub_self_audit() >= OMNI_FS_HUB_AWAIT,                                    // | || [A.3.2] HTG_G2  ||
      (omnicode_fs_cfg_t *)OMNI_NULL, (omnicode_fs_hub_source_t *)OMNI_NULL);                                      // ==| || [A.3.2] HTG_G3  ||
}                                                                                                                    // | || [A.3.2] END_HTG ||
/** @brief Section 3 alias delegating live Hub assertions to omni_fs_hub_triad_gate(). */                            // | || [A.3.2] DOC_S3A ||
OMNI_NODISCARD static inline enum omnicode_fs_hub_status omni_fs_hub_sec3_assertions(                                // | || [A.3.2] FN_S3A  ||
    const omnicode_fs_cfg_t *probe_cfg) OMNI_NOEXCEPT {                                                              // | || [A.3.2] ARG_S3A ||
  return omni_fs_hub_triad_gate(probe_cfg);                                                                        // ==| || [A.3.2] S3A_GO  ||
}                                                                                                                    // | || [A.3.2] END_S3A ||
#ifdef __cplusplus                                                                                                   // | || [C++] CLS_S3    ||
}                                                                                                                    // | || [C++] E_EXT_S3  ||
#endif                                                                                                               // | || [C++] E_CLS_S3  ||
#endif /* OMNICODE_TRACK0_BEDROCK_FS_HUB_S3_DONE */                                                                  // | || [A.3.2] END_S3D ||
#endif /* OMNICODE_TRACK0_BEDROCK_FS_ZONE_H */                                                                       // | || [A.3.2] END_ZON ||
// || | Clear (+1) / Catch (0): OMNI_CLEAR_IF + OMNI_CATCH_OR | Throw (-1): OMNI_THROW_IF | Tripwire (-2): GATE/WIRE.   | || [A.3] SIG_SUM   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, 5-State DAG & DAR_MAP | Z=0 EMERGENCE ]---------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Probes all 5 coherent & adversarial masks, t4_meet laws, zone tip & publishes Hub DAR_MAP.          | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Any broken Floor 4B DAG boundary or zone tip fractures Track 3 VFS & Wave D bedrock mount.          | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 mounts 1x hub_edge_probe_core_ & hub_edge_probe(); A.4.2 maps DAR codes 0x0399..0x039E.       | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (5/16 DAG states + meet laws + 4-exit gate + zone tip) | 0=AWAIT (staged partial)       | || [A.4] T4_COND1  ||
// || | T4_COND A.4+ -1=ROLLBACK (incoherent mask or zone edge failure) | NULL=HALT (void card passed 1-up gate)        | || [A.4] T4_COND2  ||
// || | ---[ A.4.1: Once-Guarded 5-State DAG, T4 Meet Laws & Zone-Tip Emergence (hub_edge_probe) ]--------------------- | || [A.4.1] EDGE    ||
#ifdef OMNICODE_TRACK0_BEDROCK_FS_ZONE_H                                                                             // | || [A.4.1] IF_ZON  ||
#ifndef OMNICODE_TRACK0_BEDROCK_FS_HUB_S4_DONE                                                                       // | || [A.4.1] ONCE_S4 ||
/** @brief Once-latch proving Floor 4B Hub A.4.1 emergence probe was mounted cleanly. */                             // | || [A.4.1] DOC_S4D ||
#define OMNICODE_TRACK0_BEDROCK_FS_HUB_S4_DONE 1                                                                     // | || [A.4.1] SET_S4  ||
#ifdef __cplusplus                                                                                                   // | || [C++] OPN_S4    ||
extern "C" {                                                                                                         // | || [C++] EXT_S4    ||
#endif                                                                                                               // | || [C++] E_OPN_S4  ||
/** @brief Edge-probe core reusing caller-verified sec2 status to avoid duplicate sweeps. */                         // | || [A.4.1] DOC_EPC ||
OMNI_NODISCARD static inline enum omnicode_fs_hub_status omni_fs_hub_edge_probe_core_(                               // | || [A.4.1] FN_EPC  ||
    bool sa_ok) OMNI_NOEXCEPT {                                                                                      // | || [A.4.1] ARG_EPC ||
  omnicode_fs_cfg_t void_cfg = OMNI_FS_DEFAULT_CFG;                                                                  // | || [A.4.1] VD_CFG  ||
  omnicode_fs_cfg_t full_cfg = OMNI_FS_DEFAULT_CFG;                                                                  // | || [A.4.1] FL_CFG  ||
  omnicode_fs_cfg_t part_cfg = OMNI_FS_DEFAULT_CFG;                                                                  // | || [A.4.1] PT_CFG  ||
  omnicode_fs_cfg_t bad_cfg = OMNI_FS_DEFAULT_CFG;                                                                   // | || [A.4.1] BD_CFG  ||
  enum omnicode_fs_hub_status vd_st;                                                                                 // | || [A.4.1] VD_ST   ||
  bool dag_ok;                                                                                                       // | || [A.4.1] DAG_OK  ||
  bool meet_ok;                                                                                                      // | || [A.4.1] MET_OK  ||
  bool gate_ok;                                                                                                      // | || [A.4.1] GAT_OK  ||
  bool leaf_ok;                                                                                                      // | || [A.4.1] LEF_OK  ||
  void_cfg.interface_rev = (uint16_t)OMNI_FS_VOID_REV;                                                               // | || [A.4.1] VD_SET  ||
  full_cfg.def_mask = (uint8_t)OMNI_FS_MASK_ALL;                                                                     // | || [A.4.1] FL_MSK  ||
  full_cfg.stage_explicit = (uint8_t)OMNI_FS_FLAG_OFF;                                                               // | || [A.4.1] FL_STG  ||
  full_cfg.require_all = (uint8_t)OMNI_FS_FLAG_ON;                                                                   // | || [A.4.1] FL_REQ  ||
  part_cfg.def_mask = (uint8_t)OMNI_FS_UPSTREAM_LEAVES_MASK;                                                         // | || [A.4.1] PT_MSK  ||
  part_cfg.require_all = (uint8_t)OMNI_FS_FLAG_OFF;                                                                  // | || [A.4.1] PT_REQ  ||
  bad_cfg.def_mask = (uint8_t)OMNI_FS_BAD_GAP_OFD;                                                                   // | || [A.4.1] BD_MSK  ||
  dag_ok = (omni_fs_orch_triad_gate(OMNI_FS_MASK_NONE) == 0)                                                         // | || [A.4.1] DG_00   ||
      && (omni_fs_orch_triad_gate(OMNI_FS_MASK_TYPES) == 0)                                                          // | || [A.4.1] DG_01   ||
      && (omni_fs_orch_triad_gate(OMNI_FS_MASK_SECTOR) == 0)                                                         // | || [A.4.1] DG_03   ||
      && (omni_fs_orch_triad_gate(OMNI_FS_MASK_OFD) == 0)                                                            // | || [A.4.1] DG_07   ||
      && (omni_fs_orch_triad_gate(OMNI_FS_MASK_ALL) == 1)                                                            // | || [A.4.1] DG_0F   ||
      && (omni_fs_orch_triad_gate((unsigned int)OMNI_FS_BAD_SEC_ONLY) == -1)                                         // | || [A.4.1] DG_B02  ||
      && (omni_fs_orch_triad_gate((unsigned int)OMNI_FS_BAD_GAP_OFD) == -1)                                          // | || [A.4.1] DG_B05  ||
      && (omni_fs_orch_triad_gate((unsigned int)OMNI_FS_BAD_ZONE_ONLY) == -1)                                        // | || [A.4.1] DG_B08  ||
      && (omni_fs_orch_triad_gate((unsigned int)OMNI_FS_BAD_NO_TYPES) == -1)                                         // | || [A.4.1] DG_B0E  ||
      && (omni_fs_orch_triad_gate((unsigned int)OMNI_FS_BAD_MASK_OOB) == -1);                                        // | || [A.4.1] DG_B10  ||
  meet_ok = (omni_fs_hub_t4_meet(OMNI_FS_HUB_PROCEED, OMNI_FS_HUB_HALT) == OMNI_FS_HUB_HALT)                         // | || [A.4.1] M_HL1   ||
      && (omni_fs_hub_t4_meet(OMNI_FS_HUB_AWAIT, OMNI_FS_HUB_ROLLBACK) == OMNI_FS_HUB_ROLLBACK)                      // | || [A.4.1] M_RB1   ||
      && (omni_fs_hub_t4_meet(OMNI_FS_HUB_PROCEED, OMNI_FS_HUB_AWAIT) == OMNI_FS_HUB_AWAIT)                          // | || [A.4.1] M_AW1   ||
      && (omni_fs_hub_t4_meet(OMNI_FS_HUB_PROCEED, OMNI_FS_HUB_PROCEED) == OMNI_FS_HUB_PROCEED);                     // | || [A.4.1] M_PR1   ||
  vd_st = omni_fs_hub_triad_gate_core_(                                                                              // | || [A.4.1] RUN_VD1 ||
      &void_cfg, OMNI_FS_SRC_DATA, sa_ok, (omnicode_fs_cfg_t *)OMNI_NULL,                                            // | || [A.4.1] RUN_VD2 ||
      (omnicode_fs_hub_source_t *)OMNI_NULL);                                                                        // | || [A.4.1] RUN_VD3 ||
  OMNI_TRIPWIRE_GATE(vd_st == OMNI_FS_HUB_HALT, OMNI_FS_HUB_HALT);                                                   // | || [A.4.1] VD_HLT  ||
  gate_ok = (omni_fs_hub_triad_gate_core_(                                                                           // | || [A.4.1] GT_PR1  ||
                 &full_cfg, OMNI_FS_SRC_DATA, sa_ok, (omnicode_fs_cfg_t *)OMNI_NULL,                                 // | || [A.4.1] GT_PR2  ||
                 (omnicode_fs_hub_source_t *)OMNI_NULL) == OMNI_FS_HUB_PROCEED)                                      // | || [A.4.1] GT_PR3  ||
      && (omni_fs_hub_triad_gate_core_(                                                                              // | || [A.4.1] GT_NL1  ||
              (const omnicode_fs_cfg_t *)OMNI_NULL, OMNI_FS_SRC_DATA, sa_ok,                                         // | || [A.4.1] GT_NL2  ||
              (omnicode_fs_cfg_t *)OMNI_NULL, (omnicode_fs_hub_source_t *)OMNI_NULL)                                 // | || [A.4.1] GT_NL3  ||
          == OMNI_FS_HUB_AWAIT)                                                                                      // | || [A.4.1] GT_NL3B ||
      && (omni_fs_hub_triad_gate_core_(                                                                              // | || [A.4.1] GT_PT1  ||
              &part_cfg, OMNI_FS_SRC_DATA, sa_ok, (omnicode_fs_cfg_t *)OMNI_NULL,                                    // | || [A.4.1] GT_PT2  ||
              (omnicode_fs_hub_source_t *)OMNI_NULL) == OMNI_FS_HUB_AWAIT)                                           // | || [A.4.1] GT_PT3  ||
      && (omni_fs_hub_triad_gate_core_(                                                                              // | || [A.4.1] GT_BD1  ||
              &bad_cfg, OMNI_FS_SRC_DATA, sa_ok, (omnicode_fs_cfg_t *)OMNI_NULL,                                     // | || [A.4.1] GT_BD2  ||
              (omnicode_fs_hub_source_t *)OMNI_NULL) == OMNI_FS_HUB_ROLLBACK);                                       // | || [A.4.1] GT_BD3  ||
  leaf_ok = ((unsigned int)OMNI_FS_OFD_SEALED != 0U)                                                                 // | || [A.4.1] LF_OK   ||
      && ((unsigned int)OMNI_FS_ZONE_SEALED != 0U);                                                                  // | || [A.4.1] LF_OK2  ||
  OMNI_CLEAR_IF(dag_ok && meet_ok && gate_ok && leaf_ok, OMNI_FS_HUB_PROCEED);                                       // | || [A.4.1] EPC_OK  ||
  return OMNI_FS_HUB_ROLLBACK;                                                                                     // ==| || [A.4.1] EPC_RET ||
}                                                                                                                    // | || [A.4.1] END_EPC ||
/** @brief Probe 5/16 linear DAG masks, t4_meet laws, 4-state gate & zone.h tip emergence. */                        // | || [A.4.1] DOC_HEP ||
OMNI_NODISCARD static inline enum omnicode_fs_hub_status                                                             // | || [A.4.1] FN_HEP  ||
omni_fs_hub_edge_probe(void) OMNI_NOEXCEPT {                                                                         // | || [A.4.1] FN_HEPB ||
  return omni_fs_hub_edge_probe_core_(omni_fs_hub_self_audit() >= OMNI_FS_HUB_AWAIT);                              // ==| || [A.4.1] HEP_GO  ||
}                                                                                                                    // | || [A.4.1] END_HEP ||
#ifdef __cplusplus                                                                                                   // | || [C++] CLS_S4    ||
}                                                                                                                    // | || [C++] E_EXT_S4  ||
#endif                                                                                                               // | || [C++] E_CLS_S4  ||
#endif /* OMNICODE_TRACK0_BEDROCK_FS_HUB_S4_DONE */                                                                  // | || [A.4.1] END_S4D ||
#endif /* OMNICODE_TRACK0_BEDROCK_FS_ZONE_H */                                                                       // | || [A.4.1] END_ZON ||
// || | ---[ A.4.2: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | Floor 4B Hub Seam) ]-------------------- | || [A.4.2] DAR_MAP ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF4/F9/FB RBK) | NULL:TRIPWIRE (0xF3/FF)   | || [A.4.2] SIG_QUD ||
// || | DAR_MAP 1: sec=A.1 | target=fs.h:O.3..O.4    | res=R20 | code=T0.F4B.FS.UPSTREAM_OR_FRONTIER | 0xF3             | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=fs.h:B.1..B.3    | res=R10 | code=T0.F4B.FS.VOID_REV | 0xFF                         | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=fs.h:dag_gate    | res=R15 | code=T0.F4B.FS.INCOHERENT_STAGE_MASK | 0xF9            | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=Track 3/7+WaveD  | res=R5  | code=T0.F4B.FS.SPEC_TABLE_PARITY | 0xFB                | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Twin-Rail Clarity & Composite Hub Arbiter | Z=0 PROOF ]-----------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Hub sections via t4_meet(), Macro CPI- clarity & live VALID/SOUND Proof Sheet.          | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Macro CPI- ground clarity (CLEAR/CATCH/THROW/TRIP) distinct from Micro -SI request control.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 mounts si<->cpi transducers, macro_clarity() & 1x hub_audit_verdict() once 0x0F loads.        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Once-Guarded Twin-Rail Transducers, Macro CPI- Clarity & Composite Hub Arbiter ]------------------- | || [A.5.1] ARBITER ||
#ifdef OMNICODE_TRACK0_BEDROCK_FS_ZONE_H                                                                             // | || [A.5.1] IF_ZON  ||
#ifndef OMNICODE_TRACK0_BEDROCK_FS_HUB_S5_DONE                                                                       // | || [A.5.1] ONCE_S5 ||
/** @brief Once-latch proving Floor 4B Hub A.5.1 twin-rail arbiter mounted cleanly. */                               // | || [A.5.1] DOC_S5D ||
#define OMNICODE_TRACK0_BEDROCK_FS_HUB_S5_DONE 1                                                                     // | || [A.5.1] SET_S5  ||
#ifdef __cplusplus                                                                                                   // | || [C++] OPN_S5    ||
extern "C" {                                                                                                         // | || [C++] EXT_S5    ||
#endif                                                                                                               // | || [C++] E_OPN_S5  ||
/** @brief Translate a -SI Floor 4B Hub control state into its corresponding CPI- clarity signal. */                 // | || [A.5.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_fs_hub_cpi_signal omni_fs_si_to_cpi(                                      // | || [A.5.1] FN_S2C  ||
    enum omnicode_fs_hub_status st) OMNI_NOEXCEPT {                                                                  // | || [A.5.1] ARG_S2C ||
  OMNI_CLEAR_IF(st == OMNI_FS_HUB_PROCEED, OMNI_FS_CPI_CLEAR);                                                       // | || [A.5.1] S2C_CLR ||
  if (st == OMNI_FS_HUB_AWAIT) { return OMNI_FS_CPI_CATCH; }                                                         // | || [A.5.1] S2C_CAT ||
  OMNI_THROW_IF(st == OMNI_FS_HUB_ROLLBACK, OMNI_FS_CPI_THROW);                                                      // | || [A.5.1] S2C_THW ||
  return OMNI_FS_CPI_TRIP;                                                                                         // ==| || [A.5.1] S2C_TRP ||
}                                                                                                                    // | || [A.5.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI Floor 4B Hub control rail value. */                 // | || [A.5.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_fs_hub_status omni_fs_cpi_to_si(                                          // | || [A.5.1] FN_C2S  ||
    enum omnicode_fs_hub_cpi_signal sig) OMNI_NOEXCEPT {                                                             // | || [A.5.1] ARG_C2S ||
  OMNI_CLEAR_IF(sig == OMNI_FS_CPI_CLEAR, OMNI_FS_HUB_PROCEED);                                                      // | || [A.5.1] C2S_PRD ||
  if (sig == OMNI_FS_CPI_CATCH) { return OMNI_FS_HUB_AWAIT; }                                                        // | || [A.5.1] C2S_AWT ||
  OMNI_THROW_IF(sig == OMNI_FS_CPI_THROW, OMNI_FS_HUB_ROLLBACK);                                                     // | || [A.5.1] C2S_RBK ||
  return OMNI_FS_HUB_HALT;                                                                                         // ==| || [A.5.1] C2S_HLT ||
}                                                                                                                    // | || [A.5.1] END_C2S ||
/** @brief Project already-computed sec1/sec2/edge ground meet onto Macro CPI- clarity rail. */                      // | || [A.5.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_fs_hub_cpi_signal omni_fs_macro_from_ground(                              // | || [A.5.1] FN_MFG  ||
    enum omnicode_fs_hub_status s_ground) OMNI_NOEXCEPT {                                                            // | || [A.5.1] ARG_MFG ||
  const bool injected = (OMNI_FS_CFG_INJECTED > 0);                                                                  // | || [A.5.1] MFG_INJ ||
  if ((s_ground == OMNI_FS_HUB_PROCEED) && injected) { return OMNI_FS_CPI_CATCH; }                                   // | || [A.5.1] MFG_CAT ||
  return omni_fs_si_to_cpi(s_ground);                                                                              // ==| || [A.5.1] MFG_RET ||
}                                                                                                                    // | || [A.5.1] END_MFG ||
/** @brief Evaluate Macro ground clarity over zone.h tip & sec1/sec2/edge on CPI- rail. */                           // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_fs_hub_cpi_signal                                                         // | || [A.5.1] FN_MAC  ||
omni_fs_macro_clarity(void) OMNI_NOEXCEPT {                                                                          // | || [A.5.1] FN_MACB ||
  const bool zon_ok = ((unsigned int)OMNI_FS_ZONE_SEALED != 0U) && omni_fs_zone_is_ready();                          // | || [A.5.1] MAC_ZON ||
  const enum omnicode_fs_hub_status s1 = omni_fs_hub_sec1_always_pass(true);                                         // | || [A.5.1] MAC_S1  ||
  const enum omnicode_fs_hub_status s2 = omni_fs_hub_sec2_never_fail();                                              // | || [A.5.1] MAC_S2  ||
  const enum omnicode_fs_hub_status s4 = omni_fs_hub_edge_probe_core_(                                               // | || [A.5.1] MAC_S4A ||
      omni_fs_hub_t4_meet(s1, s2) >= OMNI_FS_HUB_AWAIT);                                                             // | || [A.5.1] MAC_S4B ||
  const enum omnicode_fs_hub_status s_ground =                                                                       // | || [A.5.1] MAC_GND ||
      omni_fs_hub_t4_meet(s1, omni_fs_hub_t4_meet(s2, s4));                                                          // | || [A.5.1] MAC_GN2 ||
  OMNI_TRIPWIRE_GATE(zon_ok, OMNI_FS_CPI_TRIP);                                                                      // | || [A.5.1] MAC_TRP ||
  return omni_fs_macro_from_ground(s_ground);                                                                      // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 Hub proof sections & Twin-Rail ground via T4 meet-lattice in 1 pass. */                     // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_fs_hub_status omni_fs_hub_audit_verdict(                                  // | || [A.5.1] FN_VRD  ||
    const omnicode_fs_cfg_t *cfg) OMNI_NOEXCEPT {                                                                    // | || [A.5.1] ARG_VRD ||
  const bool zon_ok = ((unsigned int)OMNI_FS_ZONE_SEALED != 0U) && omni_fs_zone_is_ready();                          // | || [A.5.1] VRD_ZON ||
  const enum omnicode_fs_hub_status s1 = OMNI_CATCH_OR(                                                              // | || [A.5.1] RUN_S1A ||
      zon_ok, omni_fs_hub_sec1_always_pass(true), OMNI_FS_HUB_HALT);                                                 // | || [A.5.1] RUN_S1B ||
  const enum omnicode_fs_hub_status s2 = omni_fs_hub_sec2_never_fail();                                              // | || [A.5.1] RUN_S2  ||
  const enum omnicode_fs_hub_status s12 = omni_fs_hub_t4_meet(s1, s2);                                               // | || [A.5.1] MEET_12 ||
  const bool sa_ok = (s12 >= OMNI_FS_HUB_AWAIT);                                                                     // | || [A.5.1] SA_OK   ||
  const enum omnicode_fs_hub_status s3 = omni_fs_hub_triad_gate_core_(                                               // | || [A.5.1] CALL_3A ||
      cfg, OMNI_FS_SRC_DATA, sa_ok, (omnicode_fs_cfg_t *)OMNI_NULL,                                                  // | || [A.5.1] CALL_3B ||
      (omnicode_fs_hub_source_t *)OMNI_NULL);                                                                        // | || [A.5.1] CALL_3C ||
  const enum omnicode_fs_hub_status s4 = omni_fs_hub_edge_probe_core_(sa_ok);                                        // | || [A.5.1] CALL_4  ||
  const enum omnicode_fs_hub_status gnd =                                                                            // | || [A.5.1] VRD_GN  ||
      omni_fs_hub_t4_meet(s1, omni_fs_hub_t4_meet(s2, s4));                                                          // | || [A.5.1] VRD_GN2 ||
  const enum omnicode_fs_hub_cpi_signal macro_cpi =                                                                  // | || [A.5.1] VRD_M1  ||
      OMNI_CATCH_OR(zon_ok, omni_fs_macro_from_ground(gnd), OMNI_FS_CPI_TRIP);                                       // | || [A.5.1] VRD_M2  ||
  return omni_fs_hub_t4_meet(                                                                                        // | || [A.5.1] MEET_1  ||
      omni_fs_hub_t4_meet(omni_fs_cpi_to_si(macro_cpi), s3), gnd);                                                 // ==| || [A.5.1] MEET_OK ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#ifdef __cplusplus                                                                                                   // | || [C++] CLS_S5    ||
}                                                                                                                    // | || [C++] E_EXT_S5  ||
#endif                                                                                                               // | || [C++] E_CLS_S5  ||
#endif /* OMNICODE_TRACK0_BEDROCK_FS_HUB_S5_DONE */                                                                  // | || [A.5.1] END_S5D ||
#endif /* OMNICODE_TRACK0_BEDROCK_FS_ZONE_H */                                                                       // | || [A.5.1] END_ZON ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Checks only the single highest mounted Floor 4B piece instead of repeating lower leaf  : || [A.6] HUMAN     ||
// ||   :   audits, proving every combination 0x00..0x0F is safe while staying fast across staged and bare includes.    : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Re-entrant c_sub_orchestrator 4x4 bench pinning 9 static calipers,      : || [A.6] ENGINE    ||
// ||   :   1 compile-time OMNI_TRIPWIRE, single-tip 0x08 dispatch, 16-mask sweep, 128B VFS5 spec table, twin-rail+DAR. : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_sub_orchestrator | domain=bedrock | subsystems=3 | archetype=operational              : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=10 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY+EXEC | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=c_sub_orchestrator | role=facade_umbrella | AUDIT --> CLOSING) | Z=0 T4 PORT ]----+ || [C.0] INDEX     ||
// || | - [class]   c_sub_orchestrator : Re-entrant Floor 4B Hub closing (PLAY->PROJECT->RECORD->COMMIT->WITNESS).      | || [C.0] CLASS     ||
// || | - [C.1]     [PLAY] [EXEC]      : 20B Hub Flight Card, Sandwich-Effect omni_fs_execute() & is_ready().           | || [C.0] ITEM_1    ||
// || | - [C.2]     [PROJECT]          : 4 Safe-Stop T4 exits (Macro CPI- : Micro -SI) & Double/Triple-Rail walk.       | || [C.0] ITEM_2    ||
// || | - [C.3]     [RECORD]           : PROOF_CARD, HEADER_ID, re-entrant SEALED 0->1 latch & outer-hull note.         | || [C.0] ITEM_3    ||
// || | - [C.4]     [COMMIT]           : Commit Gate Law (pass_on/rest; zero-mutation fault) & @closing_contract.       | || [C.0] ITEM_4    ||
// || | - [C.5]     [WITNESS]          : Dual-Audience WHY, 4 twin-rail witnesses & Triadic 3rd Key (WEB).              | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] 20B Hub Flight Card, Sandwich-Effect Execution & Readiness Probe | Z=0 PLAY ]------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Builds 20B Floor 4B Hub Flight Card, enforces Sandwich-Effect execute() & exports is_ready().       | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Verifies zone.h frontier tip (0x08 -> 0x0F) + Block 4 proof in 1 pass before committing.            | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 mounts once at 0x0F under !ASM; C.1.2 notes pure header-only posture & downstream batons.     | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Once-Guarded 1-Pass 20B Hub Flight Card, Sandwich-Effect execute() & is_ready() ]------------------ | || [C.1.1] EXEC    ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
#ifdef OMNICODE_TRACK0_BEDROCK_FS_ZONE_H                                                                             // | || [C.1.1] IF_ZON  ||
#ifndef OMNICODE_TRACK0_BEDROCK_FS_ORCH_C1_DONE                                                                      // | || [C.1.1] ONCE_C1 ||
/** @brief Once-latch proving Floor 4B Hub C.1.1 Flight Card & Sandwich-Effect gate mounted. */                      // | || [C.1.1] DOC_C1D ||
#define OMNICODE_TRACK0_BEDROCK_FS_ORCH_C1_DONE 1                                                                    // | || [C.1.1] SET_C1  ||
#ifdef __cplusplus                                                                                                   // | || [C++] OPN_C1    ||
extern "C" {                                                                                                         // | || [C++] EXT_C1    ||
#endif                                                                                                               // | || [C++] E_OPN_C1  ||
/** @brief Internal single-pass Hub Flight Card builder exporting resolved cfg & provenance. */                      // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_fs_hub_status omni_fs_flight_card_resolved_(                              // | || [C.1.1] FN_FCR1 ||
    const omnicode_fs_cfg_t *cfg, omnicode_fs_hub_source_t caller_src,                                               // | || [C.1.1] FN_FCR2 ||
    omnicode_fs_cfg_t *OMNI_RESTRICT out_res,                                                                        // | || [C.1.1] FN_FCR3 ||
    omnicode_fs_hub_source_t *OMNI_RESTRICT out_src,                                                                 // | || [C.1.1] FN_FCR4 ||
    omnicode_fs_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                               // | || [C.1.1] FN_FCR5 ||
  omnicode_fs_cfg_t res_cfg = OMNI_FS_DEFAULT_CFG;                                                                   // | || [C.1.1] RES_CF  ||
  omnicode_fs_hub_source_t res_src = OMNI_FS_SRC_FALLBACK;                                                           // | || [C.1.1] RES_SR  ||
  const bool zon_ok = ((unsigned int)OMNI_FS_ZONE_SEALED != 0U) && omni_fs_zone_is_ready();                          // | || [C.1.1] ZON_OK  ||
  enum omnicode_fs_hub_status s1 = OMNI_CATCH_OR(                                                                    // | || [C.1.1] RUN_S1A ||
      zon_ok, omni_fs_hub_sec1_always_pass(true), OMNI_FS_HUB_HALT);                                                 // | || [C.1.1] RUN_S1B ||
  const enum omnicode_fs_hub_status s2 = omni_fs_hub_sec2_never_fail();                                              // | || [C.1.1] RUN_S2  ||
  const bool sa_ok = (omni_fs_hub_t4_meet(s1, s2) >= OMNI_FS_HUB_AWAIT);                                             // | || [C.1.1] SA_OK   ||
  const enum omnicode_fs_hub_status s3 =                                                                             // | || [C.1.1] RUN_S3A ||
      omni_fs_hub_triad_gate_core_(cfg, caller_src, sa_ok, &res_cfg, &res_src);                                      // | || [C.1.1] RUN_S3B ||
  const enum omnicode_fs_hub_status s4 = omni_fs_hub_edge_probe_core_(sa_ok);                                        // | || [C.1.1] RUN_S4  ||
  enum omnicode_fs_hub_cpi_signal macro_cpi = omni_fs_macro_from_ground(                                             // | || [C.1.1] RUN_MC1 ||
      omni_fs_hub_t4_meet(s1, omni_fs_hub_t4_meet(s2, s4)));                                                         // | || [C.1.1] RUN_MC2 ||
  enum omnicode_fs_hub_status final_st;                                                                              // | || [C.1.1] FIN_ST  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] CMT_OK  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] BTN_MK  ||
  if (!zon_ok) {                                                                                                     // | || [C.1.1] ZON_CK  ||
    s1 = OMNI_FS_HUB_HALT;                                                                                           // | || [C.1.1] ZON_HL  ||
    macro_cpi = OMNI_FS_CPI_TRIP;                                                                                    // | || [C.1.1] ZON_TR  ||
  }                                                                                                                  // | || [C.1.1] ZON_EN  ||
  final_st = omni_fs_hub_t4_meet(                                                                                    // | || [C.1.1] MT_A1   ||
      omni_fs_hub_t4_meet(omni_fs_cpi_to_si(macro_cpi), s3),                                                         // | || [C.1.1] MT_A2   ||
      omni_fs_hub_t4_meet(s1, omni_fs_hub_t4_meet(s2, s4)));                                                         // | || [C.1.1] MT_A3   ||
  if (final_st >= OMNI_FS_HUB_AWAIT) {                                                                               // | || [C.1.1] CM_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_FS_MASK_ALL;                                                                          // | || [C.1.1] SET_BT  ||
  }                                                                                                                  // | || [C.1.1] CM_EN   ||
  if (out_card == OMNI_NULL) { return omni_fs_hub_t4_meet(final_st, OMNI_FS_HUB_ROLLBACK); }                         // | || [C.1.1] NUL_IF  ||
  if (commit_ok != 0U) {                                                                                             // | || [C.1.1] WRT_IF  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_CF   ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SR   ||
  }                                                                                                                  // | || [C.1.1] WRT_EN  ||
  out_card->interface_rev = (uint32_t)OMNI_FS_HUB_INTERFACE_REV;                                                     // | || [C.1.1] ST_REV  ||
  out_card->coherent_states = (uint16_t)OMNI_FS_COHERENT_STATES;                                                     // | || [C.1.1] ST_COH  ||
  out_card->active_mask = (uint8_t)OMNI_FS_MASK_ALL;                                                                 // | || [C.1.1] ST_MSK  ||
  out_card->leaf_count = (uint8_t)OMNI_FS_LEAF_COUNT;                                                                // | || [C.1.1] ST_LVS  ||
  out_card->tip_mask = (uint8_t)OMNI_FS_BIT_ZONE;                                                                    // | || [C.1.1] ST_TIP  ||
  out_card->require_all = res_cfg.require_all;                                                                       // | || [C.1.1] ST_REQ  ||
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
  return final_st;                                                                                                 // ==| || [C.1.1] FCR_RET ||
}                                                                                                                    // | || [C.1.1] END_FCR ||
/** @brief Build 20B Floor 4B Hub Flight Card with explicit 2-bit caller provenance. */                              // | || [C.1.1] DOC_FCF ||
OMNI_NODISCARD static inline enum omnicode_fs_hub_status omni_fs_flight_card_from(                                   // | || [C.1.1] FN_FCF1 ||
    const omnicode_fs_cfg_t *cfg, omnicode_fs_hub_source_t caller_src,                                               // | || [C.1.1] FN_FCF2 ||
    omnicode_fs_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                               // | || [C.1.1] FN_FCF3 ||
  return omni_fs_flight_card_resolved_(                                                                              // | || [C.1.1] FCF_G1  ||
      cfg, caller_src, (omnicode_fs_cfg_t *)OMNI_NULL,                                                               // | || [C.1.1] FCF_G2  ||
      (omnicode_fs_hub_source_t *)OMNI_NULL, out_card);                                                            // ==| || [C.1.1] FCF_G3  ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Build 20B Floor 4B Hub Flight Card over zone.h tip (0x08->0x0F) & Block 4. */                             // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_fs_hub_status omni_fs_flight_card(                                        // | || [C.1.1] FN_FC1  ||
    const omnicode_fs_cfg_t *cfg,                                                                                    // | || [C.1.1] FN_FC2  ||
    omnicode_fs_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                               // | || [C.1.1] FN_FC3  ||
  return omni_fs_flight_card_from(cfg, OMNI_FS_SRC_DATA, out_card);                                                // ==| || [C.1.1] FC_GO1  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect Hub closing gate with explicit 2-bit caller provenance. */                                // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_fs_hub_status omni_fs_execute_from(                                       // | || [C.1.1] FN_EF1  ||
    const omnicode_fs_cfg_t *cfg, omnicode_fs_hub_source_t caller_src,                                               // | || [C.1.1] FN_EF2  ||
    omnicode_fs_cfg_t *OMNI_RESTRICT out_cfg,                                                                        // | || [C.1.1] FN_EF3  ||
    omnicode_fs_hub_source_t *OMNI_RESTRICT out_src,                                                                 // | || [C.1.1] FN_EF4  ||
    omnicode_fs_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                               // | || [C.1.1] FN_EF5  ||
  omnicode_fs_cfg_t res_cfg = OMNI_FS_DEFAULT_CFG;                                                                   // | || [C.1.1] EX_RCF  ||
  omnicode_fs_hub_source_t res_src = OMNI_FS_SRC_FALLBACK;                                                           // | || [C.1.1] EX_RSR  ||
  omnicode_fs_flight_card_t card;                                                                                    // | || [C.1.1] EX_CRD  ||
  const enum omnicode_fs_hub_status card_st =                                                                        // | || [C.1.1] EX_BLD1 ||
      omni_fs_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                                     // | || [C.1.1] EX_BLD2 ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_FS_HUB_HALT);                                               // | || [C.1.1] EX_WHL  ||
    const enum omnicode_fs_hub_status final_st =                                                                     // | || [C.1.1] EX_NRB  ||
        omni_fs_hub_t4_meet(card_st, OMNI_FS_HUB_ROLLBACK);                                                          // | || [C.1.1] EX_NRB2 ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_FS_HUB_HALT, OMNI_FS_HUB_ROLLBACK);                         // | || [C.1.1] EX_NM1  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    card.commit_ok = 0U;                                                                                             // | || [C.1.1] EX_NCM  ||
    card.baton_mask = 0U;                                                                                            // | || [C.1.1] EX_NBT  ||
    if (out_card != OMNI_NULL) { *out_card = card; }                                                                 // | || [C.1.1] EX_NC   ||
    return final_st;                                                                                                 // | || [C.1.1] EX_NRT  ||
  }                                                                                                                  // | || [C.1.1] EX_NEN  ||
  if (card.commit_ok == 0U) {                                                                                        // | || [C.1.1] EX_RF1  ||
    if (out_card != OMNI_NULL) { *out_card = card; }                                                                 // | || [C.1.1] EX_RF2  ||
    return card_st;                                                                                                  // | || [C.1.1] EX_RFR  ||
  }                                                                                                                  // | || [C.1.1] EX_RFE  ||
  *out_cfg = res_cfg;                                                                                                // | || [C.1.1] EX_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                  // | || [C.1.1] EX_WSR  ||
  if (out_card != OMNI_NULL) { *out_card = card; }                                                                   // | || [C.1.1] EX_OC   ||
  return card_st;                                                                                                  // ==| || [C.1.1] EX_RET  ||
}                                                                                                                    // | || [C.1.1] END_EXF ||
/** @brief Sandwich-Effect Hub closing gate: routes through Block 4 Flight Card before commit. */                    // | || [C.1.1] DOC_EX  ||
OMNI_NODISCARD static inline enum omnicode_fs_hub_status omni_fs_execute(                                            // | || [C.1.1] FN_EX1  ||
    const omnicode_fs_cfg_t *cfg, omnicode_fs_cfg_t *OMNI_RESTRICT out_cfg,                                          // | || [C.1.1] FN_EX2  ||
    omnicode_fs_hub_source_t *OMNI_RESTRICT out_src,                                                                 // | || [C.1.1] FN_EX3  ||
    omnicode_fs_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                               // | || [C.1.1] FN_EX4  ||
  return omni_fs_execute_from(cfg, OMNI_FS_SRC_DATA, out_cfg, out_src, out_card);                                  // ==| || [C.1.1] EX_DL1  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Count mounted Floor 4B leaves in a stage mask via bits.h omni_popcount32 [0..4]. */                       // | || [C.1.1] DOC_MLC ||
OMNI_NODISCARD static inline uint8_t omni_fs_mask_leaf_count(uint32_t mask) OMNI_NOEXCEPT {                          // | || [C.1.1] FN_MLC  ||
  return omni_popcount32(mask & (uint32_t)OMNI_FS_MASK_ALL);                                                       // ==| || [C.1.1] MLC_RET ||
}                                                                                                                    // | || [C.1.1] END_MLC ||
/** @brief Count active Floor 4B leaves via bits.h omni_popcount32 (returns 4 once sealed). */                       // | || [C.1.1] DOC_CNT ||
OMNI_NODISCARD static inline uint8_t omni_fs_active_leaf_count(void) OMNI_NOEXCEPT {                                 // | || [C.1.1] FN_CNT  ||
  return omni_popcount32((uint32_t)OMNI_FS_ACTIVE_MASK);                                                           // ==| || [C.1.1] CNT_RET ||
}                                                                                                                    // | || [C.1.1] END_CNT ||
/** @brief Live Block 5 probe proving Floor 4B Hub Flight Card commits baton 0x0F cleanly. */                        // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_fs_is_ready(void) OMNI_NOEXCEPT {                                             // | || [C.1.1] FN_RDY  ||
  const omnicode_fs_cfg_t act_cfg = OMNI_FS_DEFAULT_CFG;                                                             // | || [C.1.1] RDY_CF  ||
  omnicode_fs_flight_card_t card;                                                                                    // | || [C.1.1] RDY_CD  ||
  const enum omnicode_fs_hub_status st = omni_fs_flight_card(&act_cfg, &card);                                       // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_FS_HUB_AWAIT)                                                                                   // | || [C.1.1] RDY_OK1 ||
      && (card.active_mask == (uint8_t)OMNI_FS_MASK_ALL)                                                             // | || [C.1.1] RDY_OK2 ||
      && (card.tip_mask == (uint8_t)OMNI_FS_BIT_ZONE)                                                                // | || [C.1.1] RDY_OK3 ||
      && (card.commit_ok != 0U) && (card.baton_mask == (uint8_t)OMNI_FS_MASK_ALL);                                 // ==| || [C.1.1] RDY_OK4 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
#ifdef __cplusplus                                                                                                   // | || [C++] CLS_C1    ||
}                                                                                                                    // | || [C++] E_EXT_C1  ||
#endif                                                                                                               // | || [C++] E_CLS_C1  ||
#endif /* OMNICODE_TRACK0_BEDROCK_FS_ORCH_C1_DONE */                                                                 // | || [C.1.1] END_C1D ||
#endif /* OMNICODE_TRACK0_BEDROCK_FS_ZONE_H */                                                                       // | || [C.1.1] END_ZON ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes & Downstream Baton Consumers ]-----------------------| || [C.1.2] OMITTED ||
// || | [OMITTED] Pure header-only Floor 4B facade exports zero .c TUs; batons -> Track 3, Track 7 & Wave D bedrock.h.  | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 0x0F ALL mounted & zone tip ok; pass baton 0x0F )      | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback, partial 0x00..0x07 or explicit rest ) | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> bad mask, stale rev, VFS5 drift or null )  | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> void rev, 0xFFFF poison or Floor 4B/3/2/0 seal breach )    | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Re-Entrant SEALED Latch, and Outer-Hull Policy | Z=0 RECORD ]----------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports HEADER_ID & re-entrant SEALED 0->1 latch.    | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets callers verify Floor 4B identity and distinguish partial 0x00..0x07 stages from full 0x0F seal.| || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 documents re-entrant hull policy.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Re-Entrant 0 -> 1 Completion Latch ]--------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[Track 3, Track 7, Wave D]                           | || [C.3.1] PC_BAT  ||
#ifndef OMNI_FS_HEADER_ID                                                                                            // | || [C.3.1] IF_ID   ||
/** @brief Canonical Track 0 Floor 4B sub-orchestrator identity seal matching Block 1 @id. */                        // | || [C.3.1] DOC_ID  ||
#define OMNI_FS_HEADER_ID "omnicode.track0.bedrock.fs.fs.h"                                                          // | || [C.3.1] SEAL_ID ||
#endif /* OMNI_FS_HEADER_ID */                                                                                       // | || [C.3.1] END_ID  ||
#ifdef OMNI_FS_SEALED                                                                                                // | || [C.3.1] CLR_SL  ||
#undef OMNI_FS_SEALED                                                                                                // | || [C.3.1] UN_SL   ||
#endif                                                                                                               // | || [C.3.1] E_SL    ||
#if (OMNI_FS_ACTIVE_MASK == OMNI_FS_MASK_ALL)                                                                        // | || [C.3.1] IF_ALL  ||
#ifndef OMNICODE_TRACK0_BEDROCK_FS_H                                                                                 // | || [C.3.1] IF_GRD  ||
/** @brief Full-seal umbrella guard asserted strictly when all 4 Floor 4B leaves (0x0F) mount. */                    // | || [C.3.1] DOC_GRD ||
#define OMNICODE_TRACK0_BEDROCK_FS_H 1                                                                               // | || [C.3.1] SET_GRD ||
#endif /* OMNICODE_TRACK0_BEDROCK_FS_H */                                                                            // | || [C.3.1] END_GRD ||
/** @brief Re-entrant Floor 4B Hub latch: 1 when full 0x0F VaultFS frontier is mounted (ASM). */                     // | || [C.3.1] DOC_SL1 ||
#define OMNI_FS_SEALED OMNI_U_CONST(1)                                                                             // ==| || [C.3.1] SEALED1 ||
#else                                                                                                                // | || [C.3.1] EL_ALL  ||
/** @brief Re-entrant Floor 4B Hub latch: 0 while partial 0x00..0x07 DAG stage remains open. */                      // | || [C.3.1] DOC_SL0 ||
#define OMNI_FS_SEALED OMNI_U_CONST(0)                                                                               // | || [C.3.1] SEALED0 ||
#endif                                                                                                               // | || [C.3.1] END_ALL ||
// || | ---[ C.3.2: Re-Entrant Sub-Orchestrator Guard & Local Extern-C Closure Policy ]-------------------------------- | || [C.3.2] CPP_ASM ||
// || | NOTE: CORE_H closed once in O.4.3 and each extern "C" block closes per chamber; outer hull stays re-entrant.    | || [C.3.2] REENTRY ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x0F strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_sub_orchestrator | archetype=operational | role=facade_umbrella | seal_macro=true   : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=false | extern_c_close=false           : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving all four VaultFS pieces stand verified through the : || [C.5] HUMAN     ||
// ||   :   single zone.h capstone before passing Floor 4B baton 0x0F upward to Track 3 storage.                        : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating over single frontier-tip 0x08 ->    : || [C.5] ENGINE    ||
// ||   :   0x0F, exporting OMNI_FS_HEADER_ID, re-entrant OMNI_FS_SEALED 0->1 & 128B VFS5 hydration table cleanly.      : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F ALL mounted & zone tip ok, baton 0x0F out.              : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback, partial 0x00..0x07 or explicit rest.  : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; bad mask, stale rev, VFS5 drift or null sink.         : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; void rev, 0xFFFF poison or Floor 4B/3/2/0 seal breach.           : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Jeremiah 30:15 (open:WEB) [C81.3[---0-]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "Why cry you for your hurt? your pain is incurable: for the greatness of your iniquity, because your sins   : || [C.5] THIRD_TXT ||
// ||   :    were increased, I have done these things to you."                                                          : || [C.5] THIRD_TX+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
