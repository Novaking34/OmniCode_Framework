// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 4B Leaf 0 VaultFS Types   | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 13 ext, 243 FDs, 27 mounts & dual paths. | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 0 types.h brief.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/fs/types.h                         | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.fs.types.h                                                               | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 4B Leaf 0 (13 Extensions, W^X Perm, 243 FDs, 27 Mounts & Dual-Path ABI)  | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_fs_leaf_0                                                                | || [M.2] KIND      ||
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
// || | @system        OmniCode Track 0 Floor 4B VaultFS Passive Storage Substrate (Limb 0x0400, Leaf 0 Types ABI)      | || [M.4] SYSTEM    ||
// || | @role          13 Sovereign Extensions, W^X Perm Guard, 243 FD / 27 Mount Caps & Dual-Projection Path Parser    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 4B Leaf 0, Baton 0x01)                                  | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | zero_float | zero_libc | c99..c23 + c++11..23 | asm | || [M.5] PROFILE   ||
// || | @scale         O(n) bounded path/ext scan; 16B Dual-Path POD + 8B cfg + 20B Flight Card; 0 OS syscalls          | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_fs_types | asm_safe                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  13 Ext | W^X 0x01/0x02/0x04 (0x06 HALT) | 243 FDs | 27 Mounts | 16B Dual-Path | VFS5 / OFD1      | || [EXT] LADDER    ||
// || | @envelope      WX_LOCK | Limb 0x0400 | VFS5 0x56465335 | OFD1 0x4F464431 | BATON=0x01 | 0x0381..0x0386          | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:fs_types subsystems:3 class:c_header floor:4 leaf:0                     | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude.h, sentinels/codes.h, scan/path.h | out: fs/{sector,ofd,zone,fs}.h, track_3 VFS      | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. W^X law: WRITE|EXEC (0x06/0x07) ALWAYS trips NULL:HALT (0x0382); zero OS syscalls in Track 0. | || [M.6] INVAR 2   ||
// || |                3. Dual-projection `<TRACK N> : {...}/tail` <-> `/vaultfs/by-id/trackN/tail` dogfoods scan/path. | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Genesis 2:12                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "And the gold of that land is good: there is bdellium and the onyx stone."                                  : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Genesis 7:1                                                                                    : || [Z:-1] WEB (+1) ||
// ||   :   "Yahweh said to Noah, \"Come with all of your household into the ship, for I have seen your righteousness   : || [Z:-1] LIGHT    ||
// ||   :    before me in this generation."                                                                             : || [Z:-1] LIGHT+   ||
// ||   : @principle     Pin VaultFS extensions, W^X permissions, 243 FDs, 27 mounts & dual-projection paths            : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:7912c42a67712a07404a6a36:3cd6d266cd1f2f68cb3f0b7e6aeff8b86947e12951ca1996      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Names all 13 OmniCode file kinds, stops writable files from becoming runnable,       : || [M.8] HUMAN     ||
// ||   :     and translates human Track folder names into clean machine paths and back without touching any live disk. : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 4B Leaf 0 (0x01, Limb 0x0400) locking 13 sovereign ext,  : || [M.8] ENGINE    ||
// ||   :     W^X permission firewall, 243 FD / 27 mount bounds, 16B dual-projection POD & 0x0381..0x0386 error band.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 13 sovereign extensions, W^X law, 243/27 caps & V2 seal locked; yielding Static X -> Block 2.       : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | VaultFS Types Intake & 16B POD    | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 4B Leaf 0 Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 4B Leaf 0 VaultFS types.| || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Floor 0/2A/2B Firewall       : Includes prelude.h, sentinels/codes.h, scan/path.h & opens extern "C".| || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, Limb 0x0400, VFS5/OFD1, 13 ext, 243 FDs, 27 mounts, 0381..86.  | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 3 clamped valves & 16B/8B/20B zero-pad ABI PODs.         | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience VaultFS model + verified class=c_header intake seal.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 4B Leaf 0 once-guard closed at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops re-entry cycles across sector.h..fs.h while anchoring clangd to fs/types.h.                   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_FS_TYPES_H outside !__ASSEMBLER__ for full GAS .S parity.             | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 4B Leaf 0 VaultFS Types, 13 Extensions, W^X & Dual-Path ABI. */                       // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_FS_TYPES_H                                                                           // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_FS_TYPES_H                                                                         // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0 Prelude, Floor 2A Codes & Floor 2B Scan Path Intake Firewall | Z=0 FIREWALL ]------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls prelude.h, sentinels/codes.h, scan/path.h (all rank <= 2) & opens extern "C".                 | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Dogfoods scan/path.h `<TRACK N> : {...}` and segment traversal guards with strictly downward edges. | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes ASM-safe bases before !__ASSEMBLER__; checks O(1) sealed joints at compile/run time.       | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#include "bedrock/scan/path.h"                                                                                       // | || [O.2] SCAN_PTH  ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, Limb 0x0400, 13 Ext, W^X, 243/27 Caps & 0x0381..0x0386 | Z=0 AXIOMS ]------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, Limb 0x0400, VFS5/OFD1 magics, 13 ext, W^X bits, 243 FDs, 27 mounts & 0x0381..0x0386.  | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Zero magic extension counts, W^X masks, or FD ceilings drift between Track 0 ABI and Track 3 VFS.   | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Leaf 0 constants; O.3.2 mirrors axioms as hoverable enums & fault-probe tokens. | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Limb 0x0400, Magic, W^X, Capacity, Error & Baton Pins ]--------------- | || [O.3.1] AXIOMS  ||
#ifndef OMNI_FS_INTERFACE_REV                                                                                        // | || [O.3.1] IF_RV   ||
/** @brief Canonical Track 0 Floor 4B VaultFS ABI interface revision pin (Rev 5). */                                 // | || [O.3.1] DOC_RV  ||
#define OMNI_FS_INTERFACE_REV OMNI_U_CONST(5)                                                                      // ==| || [PIN] REV=5     ||
#endif /* OMNI_FS_INTERFACE_REV */                                                                                   // | || [O.3.1] END_RV  ||
/** @brief Immutable Floor 4B Leaf 0 fs/types ABI interface revision pin (Rev 5). */                                 // | || [O.3.1] DOC_LRV ||
#define OMNI_FS_TYPES_INTERFACE_REV OMNI_U_CONST(5)                                                                // ==| || [PIN] LREV=5    ||
#if (OMNI_FS_INTERFACE_REV != OMNI_FS_TYPES_INTERFACE_REV)                                                           // | || [O.3.1] CLM_IRV ||
#error "O.3 OMNI_FS_INTERFACE_REV diverged from OMNI_FS_TYPES_INTERFACE_REV (5)"                                     // | || [O.3.1] ERR_IRV ||
#endif                                                                                                               // | || [O.3.1] END_IRV ||
#ifndef OMNI_FS_BEDROCK_LIMB_BIT                                                                                     // | || [O.3.1] IF_LMB  ||
/** @brief Future Bedrock Bit 10 limb assignment for Floor 4B VaultFS (0x0400 = 1024, Wave D). */                    // | || [O.3.1] DOC_LMB ||
#define OMNI_FS_BEDROCK_LIMB_BIT OMNI_U_CONST(0x0400)                                                              // ==| || [PIN] LIMB_400  ||
#endif /* OMNI_FS_BEDROCK_LIMB_BIT */                                                                                // | || [O.3.1] END_LMB ||
/** @brief ASCII magics pinning 64B VFS5 superblock (0x56465335) & 64B OFD1 room (0x4F464431). */                    // | || [O.3.1] DOC_MAG ||
#define OMNI_FS_VFS_MAGIC OMNI_U_CONST(0x56465335)                                                                 // ==| || [PIN] VFS5_MAG  ||
#define OMNI_FS_OFD_MAGIC OMNI_U_CONST(0x4F464431)                                                                 // ==| || [PIN] OFD1_MAG  ||
/** @brief Immutable sovereign extension count (13) & FD/mount corridors ([16..243], [1..27]). */                    // | || [O.3.1] DOC_CAP ||
#define OMNI_FS_SOVEREIGN_EXT_COUNT OMNI_U_CONST(13)                                                               // ==| || [PIN] EXT=13    ||
#define OMNI_FS_MAX_OPEN_FDS_MIN_ABS OMNI_U_CONST(16)                                                                // | || [PIN] FD_MN16   ||
#define OMNI_FS_MAX_OPEN_FDS_ABS OMNI_U_CONST(243)                                                                 // ==| || [PIN] FD_MX243  ||
#define OMNI_FS_MAX_MOUNTS_MIN_ABS OMNI_U_CONST(1)                                                                   // | || [PIN] MNT_MN1   ||
#define OMNI_FS_MAX_MOUNTS_ABS OMNI_U_CONST(27)                                                                    // ==| || [PIN] MNT_MX27  ||
/** @brief W^X permission bits (READ=0x01, WRITE=0x02, EXEC=0x04, PROMOTE=0x08; W+X -> HALT). */                     // | || [O.3.1] DOC_PRM ||
#define OMNI_FS_PERM_READ OMNI_U_CONST(0x01)                                                                         // | || [PIN] P_READ    ||
#define OMNI_FS_PERM_WRITE OMNI_U_CONST(0x02)                                                                        // | || [PIN] P_WRITE   ||
#define OMNI_FS_PERM_EXEC OMNI_U_CONST(0x04)                                                                         // | || [PIN] P_EXEC    ||
#define OMNI_FS_PERM_PROMOTE OMNI_U_CONST(0x08)                                                                      // | || [PIN] P_PROMO   ||
#define OMNI_FS_PERM_WX_MASK OMNI_U_CONST(0x06)                                                                    // ==| || [PIN] P_WX_06   ||
#define OMNI_FS_PERM_MASK OMNI_U_CONST(0x0F)                                                                         // | || [PIN] P_MSK_0F  ||
/** @brief Leaf 0 mode lane bits (0x01 EXT | 0x02 BOUNDS | 0x04 PROJ | 0x08 WX_LOCK). */                             // | || [O.3.1] DOC_MOD ||
#define OMNI_FS_TYPES_MODE_EXT OMNI_U_CONST(0x01)                                                                    // | || [PIN] M_EXT     ||
#define OMNI_FS_TYPES_MODE_BOUNDS OMNI_U_CONST(0x02)                                                                 // | || [PIN] M_BNDS    ||
#define OMNI_FS_TYPES_MODE_PROJ OMNI_U_CONST(0x04)                                                                   // | || [PIN] M_PROJ    ||
#define OMNI_FS_TYPES_MODE_WX_LOCK OMNI_U_CONST(0x08)                                                              // ==| || [PIN] WX_LOCK   ||
#define OMNI_FS_TYPES_MODE_ALL OMNI_U_CONST(0x0F)                                                                  // ==| || [PIN] MODE_0F   ||
/** @brief Floor 4B Leaf 0 DAG bit & cumulative baton mask (0x01 = fs/types.h). */                                   // | || [O.3.1] DOC_BT  ||
#define OMNI_FS_TYPES_LEAF_BIT OMNI_U_CONST(0x01)                                                                    // | || [PIN] LEAF_01   ||
#define OMNI_FS_TYPES_BATON_BIT OMNI_FS_TYPES_LEAF_BIT                                                             // ==| || [PIN] BATON_01  ||
#define OMNI_FS_TYPES_UPSTREAM_MASK OMNI_U_CONST(0x00)                                                               // | || [PIN] UP_00     ||
#define OMNI_FS_TYPES_CUMULATIVE_MASK OMNI_U_CONST(0x01)                                                           // ==| || [PIN] CUMUL_01  ||
#define OMNI_FS_TYPES_BATON_MASK OMNI_FS_TYPES_CUMULATIVE_MASK                                                       // | || [PIN] BMASK_01  ||
/** @brief Exact ABI POD byte sizes for Leaf 0 (16B dual-path, 8B cfg, 20B Flight Card). */                          // | || [O.3.1] DOC_SZ  ||
#define OMNI_FS_DUAL_PATH_BYTES OMNI_U_CONST(16)                                                                   // ==| || [PIN] PATH_16B  ||
#define OMNI_FS_TYPES_CFG_BYTES OMNI_U_CONST(8)                                                                      // | || [PIN] CFG_8B    ||
#define OMNI_FS_TYPES_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                             // | || [PIN] FC_20B    ||
/** @brief Canonical machine prefix & track-bounds pins for `/vaultfs/by-id/trackN/` & T4 zones. */                  // | || [O.3.1] DOC_PFX ||
#define OMNI_FS_BY_ID_TRACK_PFX_LEN OMNI_U_CONST(20)                                                                 // | || [PIN] BYID_20   ||
#define OMNI_FS_BY_ID_TRACK_PFX_ZLEN OMNI_U_CONST(21)                                                                // | || [PIN] BYID_21   ||
#define OMNI_FS_BY_ID_TRACK_SEG_LEN OMNI_U_CONST(6)                                                                  // | || [PIN] TSEG_6    ||
#define OMNI_FS_BY_ID_TRACK_DIGIT_IDX OMNI_U_CONST(5)                                                                // | || [PIN] TDIG_5    ||
#define OMNI_FS_BY_ID_TRACK_TAIL_HDR OMNI_U_CONST(2)                                                                 // | || [PIN] THDR_2    ||
/** @brief Semantic `<TRACK N> : {<role>}/<tail>` formatting segment length pins. */                                 // | || [O.3.1] DOC_SEM ||
#define OMNI_FS_SEM_PFX_LEN OMNI_U_CONST(7)                                                                          // | || [PIN] SPFX_7    ||
#define OMNI_FS_SEM_PFX_ZLEN OMNI_U_CONST(8)                                                                         // | || [PIN] SPFX_8    ||
#define OMNI_FS_SEM_MID_LEN OMNI_U_CONST(5)                                                                          // | || [PIN] SMID_5    ||
#define OMNI_FS_SEM_MID_ZLEN OMNI_U_CONST(6)                                                                         // | || [PIN] SMID_6    ||
#define OMNI_FS_SEM_END_LEN OMNI_U_CONST(2)                                                                          // | || [PIN] SEND_2    ||
#define OMNI_FS_SEM_END_ZLEN OMNI_U_CONST(3)                                                                         // | || [PIN] SEND_3    ||
#define OMNI_FS_SEM_WRAP_BYTES OMNI_U_CONST(15)                                                                      // | || [PIN] SWRP_15   ||
#define OMNI_FS_TRACK_MAX_ABS OMNI_U_CONST(7)                                                                        // | || [PIN] TRK_MX7   ||
#define OMNI_FS_T4_ZONE_MIN_ABS (-2)                                                                                 // | || [PIN] ZON_MIN   ||
#define OMNI_FS_T4_ZONE_MAX_ABS (1)                                                                                  // | || [PIN] ZON_MAX   ||
/** @brief Exact Rank-0 error codes for bedrock/fs/types.h (0x0381..0x0386). */                                      // | || [O.3.1] DOC_EC  ||
#define OMNI_FS_TYPES_ERR_VOID_REV OMNI_U_CONST(0x0381)                                                              // | || [ERR] 0x0381    ||
#define OMNI_FS_TYPES_ERR_WX_OR_LOCK OMNI_U_CONST(0x0382)                                                            // | || [ERR] 0x0382    ||
#define OMNI_FS_TYPES_ERR_EXT_OR_FD OMNI_U_CONST(0x0383)                                                             // | || [ERR] 0x0383    ||
#define OMNI_FS_TYPES_ERR_DUAL_PROJ OMNI_U_CONST(0x0384)                                                             // | || [ERR] 0x0384    ||
#define OMNI_FS_TYPES_ERR_CFG_CORRIDOR OMNI_U_CONST(0x0385)                                                          // | || [ERR] 0x0385    ||
#define OMNI_FS_TYPES_ERR_AWAIT_HOLD OMNI_U_CONST(0x0386)                                                            // | || [ERR] 0x0386    ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors, 13 Sovereign Ext & W^X Class Enums (!__ASSEMBLER__) ]--------------------  | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 4B Leaf 0 axioms for IDE tooling. */                             // | || [O.3.2] DOC_AX  ||
enum omnicode_fs_types_axioms {                                                                                      // | || [O.3.2] EN_AX   ||
  OMNI_FS_TYPES_AXIOM_REV = 5,      /**< Immutable Rev 5 Leaf 0 ABI version pin. */                                  // | || [AX] REV=5      ||
  OMNI_FS_TYPES_AXIOM_LIMB = 0x400, /**< Future Bedrock Bit 10 limb bit (0x0400). */                                 // | || [AX] LIMB=400   ||
  OMNI_FS_TYPES_AXIOM_EXT = 13,     /**< Exact sovereign extension roster count (13). */                             // | || [AX] EXT=13     ||
  OMNI_FS_TYPES_AXIOM_FDS = 243,    /**< Immutable max open FD ceiling (3^5 = 243). */                               // | || [AX] FDS=243    ||
  OMNI_FS_TYPES_AXIOM_MNTS = 27,    /**< Immutable max mount ceiling (3^3 = 27). */                                  // | || [AX] MNTS=27    ||
  OMNI_FS_TYPES_AXIOM_PTH_B = 16,   /**< Fixed 16B omnicode_fs_dual_path_t POD size. */                              // | || [AX] PTH=16     ||
  OMNI_FS_TYPES_AXIOM_CFG_B = 8,    /**< Fixed 8B Leaf 0 policy POD size. */                                         // | || [AX] CFG=8      ||
  OMNI_FS_TYPES_AXIOM_FC_B = 20,    /**< Fixed 20B Leaf 0 Flight Card size. */                                       // | || [AX] FC=20      ||
  OMNI_FS_TYPES_AXIOM_BATON = 0x01  /**< Cumulative Floor 4B Leaf 0 baton (0x01). */                                 // | || [AX] BATON=0X01 ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Canonical 13 sovereign VaultFS file extension IDs (0=UNKNOWN, 1..13 sovereign). */                        // | || [O.3.2] DOC_EX  ||
typedef enum omnicode_fs_ext_id {                                                                                    // | || [O.3.2] EN_EX   ||
  OMNI_FS_EXT_UNKNOWN = 0,     /**< 0: Unrecognized or unsupported file suffix. */                                   // | || [EX] 00=UNK     ||
  OMNI_FS_EXT_OMNI = 1,        /**< 1: `.omni` OmniCode source program (RO source). */                               // | || [EX] 01=OMNI    ||
  OMNI_FS_EXT_TAPE = 2,        /**< 2: `.tape` OmniCode declarative tape (RO source). */                             // | || [EX] 02=TAPE    ||
  OMNI_FS_EXT_TABLET = 3,      /**< 3: `.tablet` passive stone twin (PASSIVE_STONE_RO). */                           // | || [EX] 03=TABLET  ||
  OMNI_FS_EXT_TOML = 4,        /**< 4: `.toml` structured ABI/config twin (PASSIVE_DATA_RW). */                      // | || [EX] 04=TOML    ||
  OMNI_FS_EXT_FRAME = 5,       /**< 5: `.frame` track stone boundary (PASSIVE_STONE_RO). */                          // | || [EX] 05=FRAME   ||
  OMNI_FS_EXT_SLATE = 6,       /**< 6: `.slate` build/manifest twin (PASSIVE_DATA_RW). */                            // | || [EX] 06=SLATE   ||
  OMNI_FS_EXT_OFD = 7,         /**< 7: `.ofd` VaultFS room descriptor (ROOM_INDEX_RO). */                            // | || [EX] 07=OFD     ||
  OMNI_FS_EXT_HEALTH = 8,      /**< 8: `.health` 8-byte Track 3 wire record (HEALTH_WIRE_8B). */                     // | || [EX] 08=HEALTH  ||
  OMNI_FS_EXT_OMNI_ORDER = 9,  /**< 9: `.omni-order` acyclic causal manifest (CAUSAL_ORDER_RO). */                   // | || [EX] 09=ORDER   ||
  OMNI_FS_EXT_ADOC = 10,       /**< 10: `.adoc` Open-Border AsciiDoc volume (PASSIVE_DOC_RW). */                     // | || [EX] 10=ADOC    ||
  OMNI_FS_EXT_C_H = 11,        /**< 11: `.c`/`.h` freestanding C source/header (SOURCE_TEXT_RW). */                  // | || [EX] 11=C_H     ||
  OMNI_FS_EXT_RS_GO = 12,      /**< 12: `.rs`/`.go` Rust/Go tooling source (SOURCE_TEXT_RW). */                      // | || [EX] 12=RS_GO   ||
  OMNI_FS_EXT_ELF_BIN = 13     /**< 13: `.elf`/`.bin` sealed executable image (SEALED_EXEC_RX). */                   // | || [EX] 13=ELF_BIN ||
} omnicode_fs_ext_id_t;                                                                                              // | || [O.3.2] END_EX  ||
/** @brief W^X file permission class mapped cleanly from each sovereign extension. */                                // | || [O.3.2] DOC_WX  ||
typedef enum omnicode_fs_wx_class {                                                                                  // | || [O.3.2] EN_WX   ||
  OMNI_FS_WX_DENY = 0,             /**< 0: Denied / unclassified file class. */                                      // | || [WX] 0=DENY     ||
  OMNI_FS_WX_READ_ONLY_SOURCE = 1, /**< 1: READ_ONLY_SOURCE (R). */                                                  // | || [WX] 1=RO_SRC   ||
  OMNI_FS_WX_PASSIVE_STONE_RO = 2, /**< 2: PASSIVE_STONE_RO (R). */                                                  // | || [WX] 2=STN_RO   ||
  OMNI_FS_WX_PASSIVE_DATA_RW = 3,  /**< 3: PASSIVE_DATA_RW (R|W, never X). */                                        // | || [WX] 3=DAT_RW   ||
  OMNI_FS_WX_ROOM_INDEX_RO = 4,    /**< 4: ROOM_INDEX_RO (R). */                                                     // | || [WX] 4=OFD_RO   ||
  OMNI_FS_WX_HEALTH_WIRE_8B = 5,   /**< 5: HEALTH_WIRE_8B (R). */                                                    // | || [WX] 5=HLT_8B   ||
  OMNI_FS_WX_CAUSAL_ORDER_RO = 6,  /**< 6: CAUSAL_ORDER_RO (R). */                                                   // | || [WX] 6=ORD_RO   ||
  OMNI_FS_WX_PASSIVE_DOC_RW = 7,   /**< 7: PASSIVE_DOC_RW (R|W, never X). */                                         // | || [WX] 7=DOC_RW   ||
  OMNI_FS_WX_SOURCE_TEXT_RW = 8,   /**< 8: SOURCE_TEXT_RW (R|W, never X). */                                         // | || [WX] 8=SRC_RW   ||
  OMNI_FS_WX_SEALED_EXEC_RX = 9    /**< 9: SEALED_EXEC_RX (R|X, never W). */                                         // | || [WX] 9=EXE_RX   ||
} omnicode_fs_wx_class_t;                                                                                            // | || [O.3.2] END_WX  ||
/** @brief Fault-probe tokens for Section 2 never-fail tests (0x0381..0x0386). */                                    // | || [O.3.2] DOC_FP  ||
#define OMNI_FS_TYPES_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                    // | || [PIN] VOID_16   ||
#define OMNI_FS_TYPES_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                          // | || [PIN] VOID_0    ||
#define OMNI_FS_TYPES_POISON_NO_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                   // | || [PIN] NO_LK     ||
#define OMNI_FS_TYPES_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                    // | || [PIN] NRW_0B    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Clamps & Fixed 16B/8B/20B VaultFS Types PODs | Z=0 FALLBACK ]-----------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 3 Leaf 0 valves & defines 16B/8B/20B zero-pad PODs.             | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps mode_mask, max_open_fds [16..243] & max_mounts [1..27] bound to config/bedrock_config.toml.   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps valves; O.4.3 defines provenance, status & fixed-width PODs.      | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 0 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_FS_TYPES_HAS_GEN_CONFIG 1                                                                               // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_FS_TYPES_HAS_GEN_CONFIG                                                                                 // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_FS_TYPES_HAS_GEN_CONFIG 0                                                                               // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#if !defined(OMNI_FS_TYPES_DEF_MODE_MASK) && defined(OMNI_FS_TYPES_DEF_MODE_HEX)                                     // | || [O.4.1] BR_HEX  ||
#define OMNI_FS_TYPES_DEF_MODE_MASK OMNI_FS_TYPES_DEF_MODE_HEX                                                       // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if (OMNI_FS_TYPES_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                          // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_FS_TYPES_CFG_INJECTED 1                                                                                 // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_FS_TYPES_DEF_MODE_MASK) || defined(OMNI_FS_TYPES_MAX_OPEN_FDS)                                    // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or MAX_OPEN_FDS override was set. */                     // | || [O.4.1] DOC_IN2 ||
#define OMNI_FS_TYPES_CFG_INJECTED 1                                                                                 // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_FS_TYPES_MAX_MOUNTS)                                                                              // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D MAX_MOUNTS override was set. */                                        // | || [O.4.1] DOC_IN3 ||
#define OMNI_FS_TYPES_CFG_INJECTED 1                                                                                 // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 fallback defaults apply. */                            // | || [O.4.1] DOC_IN0 ||
#define OMNI_FS_TYPES_CFG_INJECTED 0                                                                                 // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined VaultFS Types Policy Valves & Immutable O.3 Axiom Clamps ]----------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_FS_TYPES_DEF_MODE_MASK                                                                                  // | || [O.4.2] IF_MOD  ||
#define OMNI_FS_TYPES_DEF_MODE_MASK OMNI_FS_TYPES_MODE_ALL                                                           // | || [DFLT] MOD=0X0F ||
#endif                                                                                                               // | || [O.4.2] END_MOD ||
#ifndef OMNI_FS_TYPES_MAX_OPEN_FDS                                                                                   // | || [O.4.2] IF_FDS  ||
#define OMNI_FS_TYPES_MAX_OPEN_FDS OMNI_FS_MAX_OPEN_FDS_ABS                                                          // | || [DFLT] FDS=243  ||
#endif                                                                                                               // | || [O.4.2] END_FDS ||
#ifndef OMNI_FS_TYPES_MAX_MOUNTS                                                                                     // | || [O.4.2] IF_MNT  ||
#define OMNI_FS_TYPES_MAX_MOUNTS OMNI_FS_MAX_MOUNTS_ABS                                                              // | || [DFLT] MNT=27   ||
#endif                                                                                                               // | || [O.4.2] END_MNT ||
#if (OMNI_FS_TYPES_DEF_MODE_MASK > OMNI_FS_TYPES_MODE_ALL)                                                           // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_FS_TYPES_DEF_MODE_MASK breached O.3 4-bit ceiling (0x0F)"                                           // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_FS_TYPES_DEF_MODE_MASK & OMNI_FS_TYPES_MODE_WX_LOCK) == 0U)                                               // | || [O.4.2] CLM_MLK ||
#error "O.4 OMNI_FS_TYPES_DEF_MODE_MASK disarmed mandatory bit 3 WX_LOCK (0x08)"                                     // | || [O.4.2] ERR_MLK ||
#endif                                                                                                               // | || [O.4.2] END_CML ||
#if (OMNI_FS_TYPES_MAX_OPEN_FDS < OMNI_FS_MAX_OPEN_FDS_MIN_ABS)                                                      // | || [O.4.2] CLM_FL  ||
#error "O.4 OMNI_FS_TYPES_MAX_OPEN_FDS fell below O.3 floor (16)"                                                    // | || [O.4.2] ERR_FL  ||
#endif                                                                                                               // | || [O.4.2] END_CFL ||
#if (OMNI_FS_TYPES_MAX_OPEN_FDS > OMNI_FS_MAX_OPEN_FDS_ABS)                                                          // | || [O.4.2] CLM_FH  ||
#error "O.4 OMNI_FS_TYPES_MAX_OPEN_FDS exceeded O.3 ceiling (243)"                                                   // | || [O.4.2] ERR_FH  ||
#endif                                                                                                               // | || [O.4.2] END_CFH ||
#if (OMNI_FS_TYPES_MAX_MOUNTS < OMNI_FS_MAX_MOUNTS_MIN_ABS)                                                          // | || [O.4.2] CLM_ML  ||
#error "O.4 OMNI_FS_TYPES_MAX_MOUNTS fell below O.3 floor (1)"                                                       // | || [O.4.2] ERR_ML  ||
#endif                                                                                                               // | || [O.4.2] END_CML2||
#if (OMNI_FS_TYPES_MAX_MOUNTS > OMNI_FS_MAX_MOUNTS_ABS)                                                              // | || [O.4.2] CLM_MH  ||
#error "O.4 OMNI_FS_TYPES_MAX_MOUNTS exceeded O.3 ceiling (27)"                                                      // | || [O.4.2] ERR_MH  ||
#endif                                                                                                               // | || [O.4.2] END_CMH2||
// || | ---[ O.4.3: Twin-Rail Enums & Portable Zero-Pad 16B/8B/20B VaultFS Types PODs ]-------------------------------- | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Orthogonal 2-bit provenance bitmask (FALLBACK=0, CONFIG=1, DATA=2, CONFIG_DATA=3). */                     // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_fs_types_source OMNI_ENUM_U32 {                                                                // | || [O.4.3] EN_SRC  ||
  OMNI_FS_TYPES_SRC_FALLBACK = 0,    /**< Pure O.4.2 survival fallback (0:AWAIT). */                                 // | || [O.4.3] SRC_FLB ||
  OMNI_FS_TYPES_SRC_CONFIG = 1,      /**< Config bit: header/-D or config/ (0:AWAIT). */                             // | || [O.4.3] SRC_CFG ||
  OMNI_FS_TYPES_SRC_DATA = 2,        /**< Data bit: caller or data/abi/ payload. */                                  // | || [O.4.3] SRC_DAT ||
  OMNI_FS_TYPES_SRC_CONFIG_DATA = 3  /**< Combined CONFIG|DATA overlay (0:AWAIT). */                                 // | || [O.4.3] SRC_CFD ||
} omnicode_fs_types_source_t;                                                                                        // | || [O.4.3] END_SRC ||
/** @brief Quad-state -SI control status for Floor 4B Leaf 0 fs/types (+1/0/-1/-2). */                               // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_fs_types_status {                                                                              // | || [O.4.3] EN_ST   ||
  OMNI_FS_TYPES_PROCEED = 1,   /**< +1:PROCEED: Extension, W^X, bounds or dual-path valid. */                        // | || [+1] PROCEED    ||
  OMNI_FS_TYPES_AWAIT = 0,     /**< 0:AWAIT: Fallback/config hold or narrowed mode (0x0386). */                      // | || [0] AWAIT       ||
  OMNI_FS_TYPES_ROLLBACK = -1, /**< -1:ROLLBACK: Unknown ext, FD/mount OOB, path or cfg (83..85). */                 // | || [-1] ROLLBACK   ||
  OMNI_FS_TYPES_HALT = -2      /**< NULL:HALT (-2): Void rev, W^X breach or poison (81..82). */                      // | || [NULL] HALT     ||
} omnicode_fs_types_status_t;                                                                                        // | || [O.4.3] END_ST  ||
/** @brief Quad-state CPI- perceptual clarity rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                   // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_fs_types_cpi_signal {                                                                          // | || [O.4.3] EN_CPI  ||
  OMNI_FS_TYPES_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed VaultFS types & W^X ground. */                           // | || [+1] CPI_CLEAR  ||
  OMNI_FS_TYPES_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on config or narrow mode. */                            // | || [0] CPI_CATCH   ||
  OMNI_FS_TYPES_CPI_THROW = -1, /**< -1:THROW: Kinetic throw on ext, FD/mount or path drift. */                      // | || [-1] CPI_THROW  ||
  OMNI_FS_TYPES_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed breaker on W^X/void/lock. */                        // | || [NULL] CPI_TRIP ||
} omnicode_fs_types_cpi_signal_t;                                                                                    // | || [O.4.3] END_CPI ||
/** @brief Portable 16B dual-projection path descriptor POD (2B align, 0 pad on 32b & 64b). */                       // | || [O.4.3] DOC_DP  ||
typedef struct omnicode_fs_dual_path {                                                                               // | || [O.4.3] STR_DP  ||
  uint16_t role_offset;  /**< Byte offset of Track role slice (0 for by-id, bytes 0..1). */                          // | || [POD] DP_ROF    ||
  uint16_t role_len;     /**< Byte length of Track role slice (0 for by-id, bytes 2..3). */                          // | || [POD] DP_RLN    ||
  uint16_t tail_offset;  /**< Byte offset of canonical relative tail path (bytes 4..5). */                           // | || [POD] DP_TOF    ||
  uint16_t tail_len;     /**< Byte length of canonical relative tail path (bytes 6..7). */                           // | || [POD] DP_TLN    ||
  uint16_t path_len;     /**< Total source path length in bytes (bytes 8..9). */                                     // | || [POD] DP_PLN    ||
  uint8_t segment_count; /**< Total validated '/' segments inside tail path (byte 10). */                            // | || [POD] DP_SEG    ||
  uint8_t track_num;     /**< Sovereign Track number in [0..7] (byte 11). */                                         // | || [POD] DP_TRK    ||
  uint8_t is_by_id;      /**< 0 = semantic `<TRACK N> : {...}`, 1 = `/vaultfs/by-id/trackN` (12). */                 // | || [POD] DP_BID    ||
  uint8_t ext_id;        /**< Classified omnicode_fs_ext_id_t (0..13, byte 13). */                                   // | || [POD] DP_EXT    ||
  uint8_t perm_mask;     /**< Resolved W^X permission bits (0x01..0x0F, never 0x06, byte 14). */                     // | || [POD] DP_PRM    ||
  uint8_t reserved;      /**< Zero-initialized ABI pad byte (must stay 0, byte 15). */                               // | || [POD] DP_PAD    ||
} omnicode_fs_dual_path_t;                                                                                         // ==| || [POD] END_DP    ||
/** @brief Stack-only 8B POD Leaf 0 fs/types policy card (2B align, 0 pad). */                                       // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_fs_types_cfg {                                                                               // | || [O.4.3] STR_CFG ||
  uint16_t interface_rev; /**< Interface rev pinned at 5 (bytes 0..1). */                                            // | || [POD] REV       ||
  uint8_t mode_mask;      /**< Mode lane mask (0x08..0x0F; bit 3 WX_LOCK, byte 2). */                                // | || [POD] MODE_MSK  ||
  uint8_t max_open_fds;   /**< Open FD cap in [16..243] (default 243, byte 3). */                                    // | || [POD] MAX_FDS   ||
  uint8_t max_mounts;     /**< Mount cap in [1..27] (default 27, byte 4). */                                         // | || [POD] MAX_MNTS  ||
  uint8_t wx_strict;      /**< Immutable strict W^X lock flag (must equal 1, byte 5). */                             // | || [POD] WX_STR    ||
  uint8_t reserved[2];    /**< Zero-initialized ABI pad bytes (must stay 0, bytes 6..7). */                          // | || [POD] PAD_ZERO  ||
} omnicode_fs_types_cfg_t;                                                                                         // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 0 posture & 0x01 baton. */                                   // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_fs_types_flight_card {                                                                       // | || [O.4.3] STR_FC  ||
  uint32_t interface_rev; /**< Interface rev pinned to 5 (bytes 0..3). */                                            // | || [FC] REV        ||
  uint16_t max_open_fds;  /**< Resolved open FD ceiling (243, bytes 4..5). */                                        // | || [FC] MAX_FDS    ||
  uint16_t last_err;      /**< Diagnostic error code (0 or 0x0381..0x0386, bytes 6..7). */                           // | || [FC] LAST_ERR   ||
  uint8_t mode_mask;      /**< Resolved 4-lane mode mask (0x08..0x0F, byte 8). */                                    // | || [FC] MODE_MSK   ||
  uint8_t max_mounts;     /**< Resolved mount ceiling (27, byte 9). */                                               // | || [FC] MAX_MNTS   ||
  uint8_t source;         /**< Provenance omnicode_fs_types_source_t (0..3, byte 10). */                             // | || [FC] SOURCE     ||
  uint8_t commit_ok;      /**< Commit gate latch (1 = committed, 0 = refused, byte 11). */                           // | || [FC] COMMIT     ||
  int8_t sec1_verify;     /**< Section 1 Always-Pass T4 signal (byte 12). */                                         // | || [FC] SEC1       ||
  int8_t sec2_validate;   /**< Section 2 Never-Fail T4 signal (byte 13). */                                          // | || [FC] SEC2       ||
  int8_t sec3_triad;      /**< Section 3 Triad Gate T4 signal (byte 14). */                                          // | || [FC] SEC3       ||
  int8_t sec4_emerge;     /**< Section 4 Emergence T4 signal (byte 15). */                                           // | || [FC] SEC4       ||
  int8_t macro_cpi;       /**< Macro CPI- clarity (+1/0/-1/-2, byte 16). */                                          // | || [FC] MACRO_CPI  ||
  int8_t micro_si;        /**< Micro -SI execution control (+1/0/-1/-2, byte 17). */                                 // | || [FC] MICRO_SI   ||
  int8_t final_t4;        /**< Twin-rail composite verdict (byte 18). */                                             // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;     /**< Cumulative Floor 4B baton (0x01 on commit, else 0, byte 19). */                       // | || [FC] BATON_MSK  ||
} omnicode_fs_types_flight_card_t;                                                                                 // ==| || [FC] END_FC     ||
/** @brief Internal short aliases for single-line default & fallback policy initializers. */                         // | || [O.4.3] DOC_INI ||
#define OMNI_FT_R ((uint16_t)OMNI_FS_TYPES_AXIOM_REV)                                                                // | || [O.4.3] FT_R    ||
#define OMNI_FT_M ((uint8_t)OMNI_FS_TYPES_DEF_MODE_MASK)                                                             // | || [O.4.3] FT_M    ||
#define OMNI_FT_F ((uint8_t)OMNI_FS_TYPES_MAX_OPEN_FDS)                                                              // | || [O.4.3] FT_F    ||
#define OMNI_FT_N ((uint8_t)OMNI_FS_TYPES_MAX_MOUNTS)                                                                // | || [O.4.3] FT_N    ||
#define OMNI_FS_TYPES_DEFAULT_CFG {OMNI_FT_R, OMNI_FT_M, OMNI_FT_F, OMNI_FT_N, 1U, {0U, 0U}}                         // | || [O.4.3] DFLT_CF ||
#define OMNI_FT_FM ((uint8_t)OMNI_FS_TYPES_MODE_ALL)                                                                 // | || [O.4.3] FT_FM   ||
#define OMNI_FT_FF ((uint8_t)OMNI_FS_MAX_OPEN_FDS_ABS)                                                               // | || [O.4.3] FT_FF   ||
#define OMNI_FT_FN ((uint8_t)OMNI_FS_MAX_MOUNTS_ABS)                                                                 // | || [O.4.3] FT_FN   ||
#define OMNI_FS_TYPES_FALLBACK_CFG {OMNI_FT_R, OMNI_FT_FM, OMNI_FT_FF, OMNI_FT_FN, 1U, {0U, 0U}}                     // | || [O.4.3] FLBK_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & O.6: Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - + || [O.5/O.6] Z=-1  ||
// ||   : For Everyday Builders: Sorts every OmniCode file into its 13 safe types, forbids writable+executable combos,  : || [O.5] HUMAN     ||
// ||   :   and maps human `<TRACK N> : {...}` paths to clean `/vaultfs/by-id/trackN/...` IDs with zero OS calls.       : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure freestanding Leaf 0 (0x01, Limb 0x0400) dogfooding scan/path.h     : || [O.5] ENGINE    ||
// ||   :   with 16B dual-projection PODs, W^X NULL:HALT traps (0x0382) & 243/27 capacity corridors ahead of sector.h.  : || [O.5] ENGINE+   ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Extensions, W^X, Dual-Projection & Policy | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Ext & W^X Firewall | [B.2] Dual-Projection Parser | [B.3] T4 Policy | [B.4] WHY     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header            : Pure header-only Floor 4B Leaf 0 VaultFS types & path projection ABI.          | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Ext & W^X   : Classifies 13 sovereign extensions, enforces W^X lock & 243/27 bounds.         | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Dual-Proj   : Parses `<TRACK N> : {...}` & `/vaultfs/by-id/trackN` & projects to by-id.      | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   T4 Policy   : Default/fallback 8B cfg, meet-lattice, CPI<->SI & Null-Sink resolver.          | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY    : Everyday + Systems summary & @body_contract (subsystems=3, no_leak=true).      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] 13 Sovereign Extensions, W^X Permission Firewall & FD/Mount Bounds | Z=0 EXT_WX ]-------------+ || [B.1] EXT_WX    ||
// || | DOC: WHAT - Classifies all 13 sovereign suffixes, traps W+X (0x06 -> 0x0382) & bounds FDs (<243) / mounts (<27).| || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees writable data/source files never acquire EXEC & sealed binaries never acquire WRITE.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 implements suffix matcher, omni_fs_ext_classify, omni_fs_wx_perm_check & fd_mount_in_bounds.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Sovereign Suffix Classifier, W^X Permission Gate & Capacity Corridor Check ]----------------------- | || [B.1.1] EXT_FN  ||
/** @brief Enforce W^X permission firewall (WRITE|EXEC -> NULL:HALT 0x0382; high bits -> 0x0383). */                 // | || [B.1.1] DOC_WX  ||
OMNI_NODISCARD static inline enum omnicode_fs_types_status omni_fs_wx_perm_check(                                    // | || [B.1.1] FN_WX1  ||
    uint8_t perm_mask, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                              // | || [B.1.1] FN_WX2  ||
  if ((perm_mask & (uint8_t)OMNI_FS_PERM_WX_MASK) == (uint8_t)OMNI_FS_PERM_WX_MASK) {                                // | || [B.1.1] WX_HL1  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_WX_OR_LOCK; }                                 // | || [B.1.1] WX_HLE  ||
    return OMNI_FS_TYPES_HALT;                                                                                       // | || [B.1.1] WX_HLR  ||
  }                                                                                                                  // | || [B.1.1] WX_EHL  ||
  if ((perm_mask & (uint8_t)(~(uint8_t)OMNI_FS_PERM_MASK)) != 0U) {                                                  // | || [B.1.1] WX_HI   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_EXT_OR_FD; }                                  // | || [B.1.1] WX_HIE  ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.1.1] WX_HIR  ||
  }                                                                                                                  // | || [B.1.1] WX_EHI  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] WX_E0   ||
  return OMNI_FS_TYPES_PROCEED;                                                                                    // ==| || [B.1.1] WX_OK   ||
}                                                                                                                    // | || [B.1.1] END_WX  ||
/** @brief Classify filename into 13 sovereign VaultFS extensions & W^X permissions (0x0383 unk). */                 // | || [B.1.1] DOC_EC  ||
OMNI_NODISCARD static inline enum omnicode_fs_types_status omni_fs_ext_classify(                                     // | || [B.1.1] FN_EC1  ||
    omni_slice_t name, omnicode_fs_ext_id_t *OMNI_RESTRICT out_ext,                                                  // | || [B.1.1] FN_EC2  ||
    omnicode_fs_wx_class_t *OMNI_RESTRICT out_wx, uint8_t *OMNI_RESTRICT out_perm,                                   // | || [B.1.1] FN_EC3  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_EC4  ||
  omnicode_fs_ext_id_t ext = OMNI_FS_EXT_UNKNOWN;                                                                    // | || [B.1.1] EC_EX   ||
  omnicode_fs_wx_class_t wx = OMNI_FS_WX_DENY;                                                                       // | || [B.1.1] EC_WX   ||
  uint8_t perm = 0U;                                                                                                 // | || [B.1.1] EC_PR   ||
  if ((name.ptr == OMNI_NULL) || (name.len == 0U)) {                                                                 // | || [B.1.1] EC_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_CFG_CORRIDOR; }                               // | || [B.1.1] EC_NE   ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.1.1] EC_NR   ||
  }                                                                                                                  // | || [B.1.1] EC_ENL  ||
  if (omni_scan_path_has_poison_bytes_(name.ptr, name.len)) {                                                        // | || [B.1.1] EC_PSN  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_WX_OR_LOCK; }                                 // | || [B.1.1] EC_PE   ||
    return OMNI_FS_TYPES_HALT;                                                                                       // | || [B.1.1] EC_PR2  ||
  }                                                                                                                  // | || [B.1.1] EC_EP   ||
  if (OMNI_SLICE_ENDS_WITH_LIT(name, ".omni-order")) {                                                               // | || [B.1.1] E09_IF  ||
    ext = OMNI_FS_EXT_OMNI_ORDER; wx = OMNI_FS_WX_CAUSAL_ORDER_RO;                                                   // | || [B.1.1] E09_S1  ||
    perm = (uint8_t)OMNI_FS_PERM_READ;                                                                               // | || [B.1.1] E09_S2  ||
  } else if (OMNI_SLICE_ENDS_WITH_LIT(name, ".tablet")) {                                                            // | || [B.1.1] E03_IF  ||
    ext = OMNI_FS_EXT_TABLET; wx = OMNI_FS_WX_PASSIVE_STONE_RO; perm = (uint8_t)OMNI_FS_PERM_READ;                   // | || [B.1.1] E03_ST  ||
  } else if (OMNI_SLICE_ENDS_WITH_LIT(name, ".health")) {                                                            // | || [B.1.1] E08_IF  ||
    ext = OMNI_FS_EXT_HEALTH; wx = OMNI_FS_WX_HEALTH_WIRE_8B; perm = (uint8_t)OMNI_FS_PERM_READ;                     // | || [B.1.1] E08_ST  ||
  } else if (OMNI_SLICE_ENDS_WITH_LIT(name, ".frame")) {                                                             // | || [B.1.1] E05_IF  ||
    ext = OMNI_FS_EXT_FRAME; wx = OMNI_FS_WX_PASSIVE_STONE_RO; perm = (uint8_t)OMNI_FS_PERM_READ;                    // | || [B.1.1] E05_ST  ||
  } else if (OMNI_SLICE_ENDS_WITH_LIT(name, ".slate")) {                                                             // | || [B.1.1] E06_IF  ||
    ext = OMNI_FS_EXT_SLATE; wx = OMNI_FS_WX_PASSIVE_DATA_RW;                                                        // | || [B.1.1] E06_S1  ||
    perm = (uint8_t)(OMNI_FS_PERM_READ | OMNI_FS_PERM_WRITE);                                                        // | || [B.1.1] E06_S2  ||
  } else if (OMNI_SLICE_ENDS_WITH_LIT(name, ".omni")) {                                                              // | || [B.1.1] E01_IF  ||
    ext = OMNI_FS_EXT_OMNI; wx = OMNI_FS_WX_READ_ONLY_SOURCE; perm = (uint8_t)OMNI_FS_PERM_READ;                     // | || [B.1.1] E01_ST  ||
  } else if (OMNI_SLICE_ENDS_WITH_LIT(name, ".tape")) {                                                              // | || [B.1.1] E02_IF  ||
    ext = OMNI_FS_EXT_TAPE; wx = OMNI_FS_WX_READ_ONLY_SOURCE; perm = (uint8_t)OMNI_FS_PERM_READ;                     // | || [B.1.1] E02_ST  ||
  } else if (OMNI_SLICE_ENDS_WITH_LIT(name, ".toml")) {                                                              // | || [B.1.1] E04_IF  ||
    ext = OMNI_FS_EXT_TOML; wx = OMNI_FS_WX_PASSIVE_DATA_RW;                                                         // | || [B.1.1] E04_S1  ||
    perm = (uint8_t)(OMNI_FS_PERM_READ | OMNI_FS_PERM_WRITE);                                                        // | || [B.1.1] E04_S2  ||
  } else if (OMNI_SLICE_ENDS_WITH_LIT(name, ".adoc")) {                                                              // | || [B.1.1] E10_IF  ||
    ext = OMNI_FS_EXT_ADOC; wx = OMNI_FS_WX_PASSIVE_DOC_RW;                                                          // | || [B.1.1] E10_S1  ||
    perm = (uint8_t)(OMNI_FS_PERM_READ | OMNI_FS_PERM_WRITE);                                                        // | || [B.1.1] E10_S2  ||
  } else if (OMNI_SLICE_ENDS_WITH_LIT(name, ".ofd")) {                                                               // | || [B.1.1] E07_IF  ||
    ext = OMNI_FS_EXT_OFD; wx = OMNI_FS_WX_ROOM_INDEX_RO; perm = (uint8_t)OMNI_FS_PERM_READ;                         // | || [B.1.1] E07_ST  ||
  } else if (OMNI_SLICE_ENDS_WITH_LIT(name, ".elf")                                                                  // | || [B.1.1] E13_I1  ||
             || OMNI_SLICE_ENDS_WITH_LIT(name, ".bin")) {                                                            // | || [B.1.1] E13_I2  ||
    ext = OMNI_FS_EXT_ELF_BIN; wx = OMNI_FS_WX_SEALED_EXEC_RX;                                                       // | || [B.1.1] E13_S1  ||
    perm = (uint8_t)(OMNI_FS_PERM_READ | OMNI_FS_PERM_EXEC);                                                         // | || [B.1.1] E13_S2  ||
  } else if (OMNI_SLICE_ENDS_WITH_LIT(name, ".rs")                                                                   // | || [B.1.1] E12_I1  ||
             || OMNI_SLICE_ENDS_WITH_LIT(name, ".go")) {                                                             // | || [B.1.1] E12_I2  ||
    ext = OMNI_FS_EXT_RS_GO; wx = OMNI_FS_WX_SOURCE_TEXT_RW;                                                         // | || [B.1.1] E12_S1  ||
    perm = (uint8_t)(OMNI_FS_PERM_READ | OMNI_FS_PERM_WRITE);                                                        // | || [B.1.1] E12_S2  ||
  } else if (OMNI_SLICE_ENDS_WITH_LIT(name, ".c")                                                                    // | || [B.1.1] E11_I1  ||
             || OMNI_SLICE_ENDS_WITH_LIT(name, ".h")) {                                                              // | || [B.1.1] E11_I2  ||
    ext = OMNI_FS_EXT_C_H; wx = OMNI_FS_WX_SOURCE_TEXT_RW;                                                           // | || [B.1.1] E11_S1  ||
    perm = (uint8_t)(OMNI_FS_PERM_READ | OMNI_FS_PERM_WRITE);                                                        // | || [B.1.1] E11_S2  ||
  } else {                                                                                                           // | || [B.1.1] EC_UNK  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_EXT_OR_FD; }                                  // | || [B.1.1] EC_UE   ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.1.1] EC_UR   ||
  }                                                                                                                  // | || [B.1.1] EC_END  ||
  if (out_ext != OMNI_NULL) { *out_ext = ext; }                                                                      // | || [B.1.1] EC_WEX  ||
  if (out_wx != OMNI_NULL) { *out_wx = wx; }                                                                         // | || [B.1.1] EC_WWX  ||
  if (out_perm != OMNI_NULL) { *out_perm = perm; }                                                                   // | || [B.1.1] EC_WPR  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] EC_E0   ||
  return OMNI_FS_TYPES_PROCEED;                                                                                    // ==| || [B.1.1] EC_OK   ||
}                                                                                                                    // | || [B.1.1] END_EC  ||
/** @brief Check FD & mount indices against active policy corridor (<243 FDs, <27 mounts). */                        // | || [B.1.1] DOC_FM  ||
OMNI_NODISCARD static inline enum omnicode_fs_types_status omni_fs_fd_mount_in_bounds(                               // | || [B.1.1] FN_FM1  ||
    uint32_t fd_id, uint32_t mount_id, const omnicode_fs_types_cfg_t *cfg,                                           // | || [B.1.1] FN_FM2  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_FM3  ||
  const uint32_t max_fds = (cfg != OMNI_NULL)                                                                        // | || [B.1.1] FM_MF1  ||
      ? (uint32_t)cfg->max_open_fds : (uint32_t)OMNI_FS_TYPES_MAX_OPEN_FDS;                                          // | || [B.1.1] FM_MF2  ||
  const uint32_t max_mnts = (cfg != OMNI_NULL)                                                                       // | || [B.1.1] FM_MM1  ||
      ? (uint32_t)cfg->max_mounts : (uint32_t)OMNI_FS_TYPES_MAX_MOUNTS;                                              // | || [B.1.1] FM_MM2  ||
  if ((max_fds < (uint32_t)OMNI_FS_MAX_OPEN_FDS_MIN_ABS)                                                             // | || [B.1.1] FM_C1   ||
      || (max_fds > (uint32_t)OMNI_FS_MAX_OPEN_FDS_ABS)                                                              // | || [B.1.1] FM_C2   ||
      || (max_mnts < (uint32_t)OMNI_FS_MAX_MOUNTS_MIN_ABS)                                                           // | || [B.1.1] FM_C3   ||
      || (max_mnts > (uint32_t)OMNI_FS_MAX_MOUNTS_ABS)) {                                                            // | || [B.1.1] FM_C4   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_CFG_CORRIDOR; }                               // | || [B.1.1] FM_CE   ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.1.1] FM_CR   ||
  }                                                                                                                  // | || [B.1.1] FM_EC   ||
  if ((fd_id >= max_fds) || (mount_id >= max_mnts)) {                                                                // | || [B.1.1] FM_OB   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_EXT_OR_FD; }                                  // | || [B.1.1] FM_OE   ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.1.1] FM_OR   ||
  }                                                                                                                  // | || [B.1.1] FM_EOB  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] FM_E0   ||
  return OMNI_FS_TYPES_PROCEED;                                                                                    // ==| || [B.1.1] FM_OK   ||
}                                                                                                                    // | || [B.1.1] END_FM  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Dual-Projection Path Parser & Machine /vaultfs/by-id Projector | Z=0 DUAL_PROJ ]------------+ || [B.2] DUAL_PROJ ||
// || | DOC: WHAT - Parses `<TRACK N> : {...}/tail` & `/vaultfs/by-id/trackN/tail` via scan/path.h & projects to by-id. | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps human semantic Track names and machine by-id paths mathematically equivalent & traversal-safe.| || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 dogfoods omni_scan_path_next_segment + parse_track_dir; formats stack-only by-id buffers.     | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Dual-Projection Path Parser & Stack-Only By-ID Projector ]----------------------------------------- | || [B.2.1] PROJ_FN ||
/** @brief Parse human/by-id path or vaultfs:// / rom:// URI via scan/path.h cleanly. */                             // | || [B.2.1] DOC_DP  ||
OMNI_NODISCARD static inline enum omnicode_fs_types_status omni_fs_dual_project_parse(                               // | || [B.2.1] FN_DP1  ||
    omni_slice_t path, omnicode_fs_dual_path_t *OMNI_RESTRICT out_proj,                                              // | || [B.2.1] FN_DP2  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_DP3  ||
  omnicode_uri_scheme_t uri_scheme = OMNI_URI_NONE;                                                                  // | || [B.2.1] DP_USC  ||
  omni_slice_t work = omni_slice_empty();                                                                            // | || [B.2.1] DP_WRK  ||
  size_t base_off = 0U;                                                                                              // | || [B.2.1] DP_BOF  ||
  size_t cur = 0U;                                                                                                   // | || [B.2.1] DP_CUR  ||
  size_t steps = 0U;                                                                                                 // | || [B.2.1] DP_STP  ||
  omni_slice_t seg = omni_slice_empty();                                                                             // | || [B.2.1] DP_SEG  ||
  omni_slice_t role = omni_slice_empty();                                                                            // | || [B.2.1] DP_ROL  ||
  omni_slice_t last_seg = omni_slice_empty();                                                                        // | || [B.2.1] DP_LST  ||
  enum omnicode_scan_path_status sst;                                                                                // | || [B.2.1] DP_SST  ||
  uint8_t track_num = 0U;                                                                                            // | || [B.2.1] DP_TRK  ||
  uint8_t is_by_id = 0U;                                                                                             // | || [B.2.1] DP_BID  ||
  uint8_t seg_cnt = 0U;                                                                                              // | || [B.2.1] DP_CNT  ||
  size_t tail_off = 0U;                                                                                              // | || [B.2.1] DP_TOF  ||
  omnicode_fs_dual_path_t tmp = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U};                                        // | || [B.2.1] DP_TMP  ||
  if ((path.ptr == OMNI_NULL) || (path.len == 0U)                                                                    // | || [B.2.1] DP_N1   ||
      || (path.len > (size_t)OMNI_SCAN_PATH_MAX_BYTES_ABS) || (out_proj == OMNI_NULL)) {                             // | || [B.2.1] DP_N2   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_CFG_CORRIDOR; }                               // | || [B.2.1] DP_NE   ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.2.1] DP_NR   ||
  }                                                                                                                  // | || [B.2.1] DP_ENL  ||
  sst = omni_scan_path_classify_uri(path, &uri_scheme, &work);                                                       // | || [B.2.1] DP_URI  ||
  if (sst == OMNI_SCAN_PATH_HALT) {                                                                                  // | || [B.2.1] DP_UH   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_WX_OR_LOCK; }                                 // | || [B.2.1] DP_UHE  ||
    return OMNI_FS_TYPES_HALT;                                                                                       // | || [B.2.1] DP_UHR  ||
  }                                                                                                                  // | || [B.2.1] DP_EUH  ||
  if ((sst != OMNI_SCAN_PATH_PROCEED) || (uri_scheme == OMNI_URI_FAITHNET)                                           // | || [B.2.1] DP_UR1  ||
      || (work.ptr == OMNI_NULL) || (work.len == 0U)) {                                                              // | || [B.2.1] DP_UR2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_DUAL_PROJ; }                                  // | || [B.2.1] DP_URE  ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.2.1] DP_URR  ||
  }                                                                                                                  // | || [B.2.1] DP_EUR  ||
  base_off = (size_t)(work.ptr - path.ptr);                                                                          // | || [B.2.1] DP_BSO  ||
  sst = omni_scan_path_next_segment(work, &cur, &seg);                                                               // | || [B.2.1] DP_S0   ||
  if (sst == OMNI_SCAN_PATH_HALT) {                                                                                  // | || [B.2.1] DP_SH   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_WX_OR_LOCK; }                                 // | || [B.2.1] DP_SHE  ||
    return OMNI_FS_TYPES_HALT;                                                                                       // | || [B.2.1] DP_SHR  ||
  }                                                                                                                  // | || [B.2.1] DP_ESH  ||
  if (sst != OMNI_SCAN_PATH_PROCEED) {                                                                               // | || [B.2.1] DP_SR   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_DUAL_PROJ; }                                  // | || [B.2.1] DP_SRE  ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.2.1] DP_SRR  ||
  }                                                                                                                  // | || [B.2.1] DP_ESR  ||
  if (omni_scan_path_parse_track_dir(seg, &track_num, &role)) {                                                      // | || [B.2.1] DP_TR1  ||
    is_by_id = 0U;                                                                                                   // | || [B.2.1] DP_TR2  ||
    tmp.role_offset = (uint16_t)(size_t)(role.ptr - path.ptr);                                                       // | || [B.2.1] DP_ROF  ||
    tmp.role_len = (uint16_t)role.len;                                                                               // | || [B.2.1] DP_RLN  ||
  } else if (OMNI_SLICE_EQ_LIT(seg, "vaultfs")) {                                                                    // | || [B.2.1] DP_VF1  ||
    omni_slice_t s_bid = omni_slice_empty();                                                                         // | || [B.2.1] DP_SBD  ||
    omni_slice_t s_trk = omni_slice_empty();                                                                         // | || [B.2.1] DP_STK  ||
    if ((omni_scan_path_next_segment(work, &cur, &s_bid) != OMNI_SCAN_PATH_PROCEED)                                  // | || [B.2.1] DP_VF2  ||
        || !OMNI_SLICE_EQ_LIT(s_bid, "by-id")                                                                        // | || [B.2.1] DP_VF3  ||
        || (omni_scan_path_next_segment(work, &cur, &s_trk) != OMNI_SCAN_PATH_PROCEED)                               // | || [B.2.1] DP_VF4  ||
        || (s_trk.len != (size_t)OMNI_FS_BY_ID_TRACK_SEG_LEN)                                                        // | || [B.2.1] DP_VF5A ||
        || !OMNI_SLICE_STARTS_WITH_LIT(s_trk, "track")                                                               // | || [B.2.1] DP_VF5B ||
        || (s_trk.ptr[OMNI_FS_BY_ID_TRACK_DIGIT_IDX] < '0')                                                          // | || [B.2.1] DP_VF6A ||
        || (s_trk.ptr[OMNI_FS_BY_ID_TRACK_DIGIT_IDX] > '7')) {                                                       // | || [B.2.1] DP_VF6B ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_DUAL_PROJ; }                                // | || [B.2.1] DP_VFE  ||
      return OMNI_FS_TYPES_ROLLBACK;                                                                                 // | || [B.2.1] DP_VFR  ||
    }                                                                                                                // | || [B.2.1] DP_EVF  ||
    track_num = (uint8_t)(s_trk.ptr[OMNI_FS_BY_ID_TRACK_DIGIT_IDX] - '0');                                           // | || [B.2.1] DP_VTK  ||
    is_by_id = 1U;                                                                                                   // | || [B.2.1] DP_VBI  ||
  } else {                                                                                                           // | || [B.2.1] DP_EL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_DUAL_PROJ; }                                  // | || [B.2.1] DP_ELE  ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.2.1] DP_ELR  ||
  }                                                                                                                  // | || [B.2.1] DP_END  ||
  tail_off = cur;                                                                                                    // | || [B.2.1] DP_SET  ||
  while (cur < work.len) {                                                                                           // | || [B.2.1] DP_LP   ||
    ++steps;                                                                                                         // | || [B.2.1] DP_STPI ||
    if (steps > ((size_t)OMNI_SCAN_PATH_MAX_DEPTH_ABS + 1U)) {                                                       // | || [B.2.1] DP_STPB ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_DUAL_PROJ; }                                // | || [B.2.1] DP_STPE ||
      return OMNI_FS_TYPES_ROLLBACK;                                                                                 // | || [B.2.1] DP_STPR ||
    }                                                                                                                // | || [B.2.1] DP_ESTP ||
    sst = omni_scan_path_next_segment(work, &cur, &seg);                                                             // | || [B.2.1] DP_NX   ||
    if (sst == OMNI_SCAN_PATH_HALT) {                                                                                // | || [B.2.1] DP_LH   ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_WX_OR_LOCK; }                               // | || [B.2.1] DP_LHE  ||
      return OMNI_FS_TYPES_HALT;                                                                                     // | || [B.2.1] DP_LHR  ||
    }                                                                                                                // | || [B.2.1] DP_ELH  ||
    if (sst == OMNI_SCAN_PATH_AWAIT) { break; }                                                                      // | || [B.2.1] DP_LAW  ||
    if ((sst != OMNI_SCAN_PATH_PROCEED) || (seg_cnt >= (uint8_t)OMNI_SCAN_PATH_MAX_DEPTH_ABS)) {                     // | || [B.2.1] DP_LR   ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_DUAL_PROJ; }                                // | || [B.2.1] DP_LRE  ||
      return OMNI_FS_TYPES_ROLLBACK;                                                                                 // | || [B.2.1] DP_LRR  ||
    }                                                                                                                // | || [B.2.1] DP_ELR2 ||
    last_seg = seg;                                                                                                  // | || [B.2.1] DP_WLS  ||
    ++seg_cnt;                                                                                                       // | || [B.2.1] DP_INC  ||
  }                                                                                                                  // | || [B.2.1] DP_ELP  ||
  if (seg_cnt == 0U) {                                                                                               // | || [B.2.1] DP_ZSG  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_DUAL_PROJ; }                                  // | || [B.2.1] DP_ZSE  ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.2.1] DP_ZSR  ||
  }                                                                                                                  // | || [B.2.1] DP_EZS  ||
  tmp.tail_offset = (uint16_t)(base_off + tail_off);                                                                 // | || [B.2.1] DP_WOF  ||
  tmp.tail_len = (uint16_t)(work.len - tail_off);                                                                    // | || [B.2.1] DP_WLN  ||
  tmp.path_len = (uint16_t)path.len;                                                                                 // | || [B.2.1] DP_WPL  ||
  tmp.segment_count = seg_cnt;                                                                                       // | || [B.2.1] DP_WSC  ||
  tmp.track_num = track_num;                                                                                         // | || [B.2.1] DP_WTK  ||
  tmp.is_by_id = is_by_id;                                                                                           // | || [B.2.1] DP_WBI  ||
  {                                                                                                                  // | || [B.2.1] DP_EXTB ||
    omnicode_fs_ext_id_t eid = OMNI_FS_EXT_UNKNOWN;                                                                  // | || [B.2.1] DP_EID  ||
    omnicode_fs_wx_class_t wx = OMNI_FS_WX_DENY;                                                                     // | || [B.2.1] DP_EWX  ||
    uint8_t prm = (uint8_t)OMNI_FS_PERM_READ;                                                                        // | || [B.2.1] DP_EPR  ||
    if (omni_fs_ext_classify(last_seg, &eid, &wx, &prm, (uint16_t *)OMNI_NULL)                                       // | || [B.2.1] DP_EC1  ||
        == OMNI_FS_TYPES_PROCEED) {                                                                                  // | || [B.2.1] DP_EC2  ||
      tmp.ext_id = (uint8_t)eid;                                                                                     // | || [B.2.1] DP_WEX  ||
      tmp.perm_mask = prm;                                                                                           // | || [B.2.1] DP_WPR  ||
    } else {                                                                                                         // | || [B.2.1] DP_EE   ||
      tmp.ext_id = (uint8_t)OMNI_FS_EXT_UNKNOWN;                                                                     // | || [B.2.1] DP_WU   ||
      tmp.perm_mask = (uint8_t)OMNI_FS_PERM_READ;                                                                    // | || [B.2.1] DP_WR   ||
    }                                                                                                                // | || [B.2.1] DP_EEE  ||
  }                                                                                                                  // | || [B.2.1] DP_EEXB ||
  if (uri_scheme == OMNI_URI_ROM) {                                                                                  // | || [B.2.1] DP_ROM1 ||
    tmp.perm_mask = (uint8_t)(tmp.perm_mask & (uint8_t)(~(uint8_t)OMNI_FS_PERM_WRITE));                              // | || [B.2.1] DP_ROM2 ||
  }                                                                                                                  // | || [B.2.1] DP_EROM ||
  *out_proj = tmp;                                                                                                   // | || [B.2.1] DP_OUT  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] DP_E0   ||
  return OMNI_FS_TYPES_PROCEED;                                                                                    // ==| || [B.2.1] DP_OK   ||
}                                                                                                                    // | || [B.2.1] END_DP  ||
/** @brief Project parsed dual-path into canonical `/vaultfs/by-id/trackN/<tail>` stack buffer. */                   // | || [B.2.1] DOC_PB  ||
OMNI_NODISCARD static inline enum omnicode_fs_types_status omni_fs_dual_project_to_by_id(                            // | || [B.2.1] FN_PB1  ||
    omni_slice_t src_path, const omnicode_fs_dual_path_t *proj, char *OMNI_RESTRICT out_buf,                         // | || [B.2.1] FN_PB2  ||
    size_t cap, size_t *OMNI_RESTRICT out_len, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                      // | || [B.2.1] FN_PB3  ||
  static const char k_pfx[OMNI_FS_BY_ID_TRACK_PFX_ZLEN] = "/vaultfs/by-id/track";                                    // | || [B.2.1] PB_PFX  ||
  size_t need = 0U;                                                                                                  // | || [B.2.1] PB_ND   ||
  if ((src_path.ptr == OMNI_NULL) || (proj == OMNI_NULL) || (out_buf == OMNI_NULL)                                   // | || [B.2.1] PB_N1   ||
      || (out_len == OMNI_NULL)) {                                                                                   // | || [B.2.1] PB_N2   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_CFG_CORRIDOR; }                               // | || [B.2.1] PB_NE   ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.2.1] PB_NR   ||
  }                                                                                                                  // | || [B.2.1] PB_ENL  ||
  if ((proj->track_num > (uint8_t)OMNI_FS_TRACK_MAX_ABS) || (proj->tail_len == 0U)                                   // | || [B.2.1] PB_B1   ||
      || ((size_t)proj->tail_offset + (size_t)proj->tail_len > src_path.len)) {                                      // | || [B.2.1] PB_B2   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_DUAL_PROJ; }                                  // | || [B.2.1] PB_BE   ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.2.1] PB_BR   ||
  }                                                                                                                  // | || [B.2.1] PB_EB   ||
  need = (size_t)OMNI_FS_BY_ID_TRACK_PFX_LEN + (size_t)OMNI_FS_BY_ID_TRACK_TAIL_HDR                                  // | || [B.2.1] PB_CAL1 ||
      + (size_t)proj->tail_len;                                                                                      // | || [B.2.1] PB_CAL2 ||
  if (cap <= need) {                                                                                                 // | || [B.2.1] PB_CAP  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_CFG_CORRIDOR; }                               // | || [B.2.1] PB_CE   ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.2.1] PB_CR   ||
  }                                                                                                                  // | || [B.2.1] PB_ECP  ||
  if (omni_memcpy_bytes(out_buf, k_pfx, (size_t)OMNI_FS_BY_ID_TRACK_PFX_LEN)                                         // | || [B.2.1] PB_CP1  ||
      != OMNI_BYTES_PROCEED) {                                                                                       // | || [B.2.1] PB_CP1E ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_CFG_CORRIDOR; }                               // | || [B.2.1] PB_C1E  ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.2.1] PB_C1R  ||
  }                                                                                                                  // | || [B.2.1] PB_EC1  ||
  out_buf[OMNI_FS_BY_ID_TRACK_PFX_LEN] = (char)('0' + (char)proj->track_num);                                        // | || [B.2.1] PB_TRK  ||
  out_buf[OMNI_FS_BY_ID_TRACK_PFX_LEN + 1U] = '/';                                                                   // | || [B.2.1] PB_SL   ||
  if (omni_memcpy_bytes(                                                                                             // | || [B.2.1] PB_CP2  ||
          out_buf + (size_t)OMNI_FS_BY_ID_TRACK_PFX_LEN + (size_t)OMNI_FS_BY_ID_TRACK_TAIL_HDR,                      // | || [B.2.1] PB_CB1  ||
          src_path.ptr + (size_t)proj->tail_offset, (size_t)proj->tail_len) != OMNI_BYTES_PROCEED) {                 // | || [B.2.1] PB_CB2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_CFG_CORRIDOR; }                               // | || [B.2.1] PB_C2E  ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.2.1] PB_C2R  ||
  }                                                                                                                  // | || [B.2.1] PB_EC2  ||
  out_buf[need] = '\0';                                                                                              // | || [B.2.1] PB_ZRO  ||
  *out_len = need;                                                                                                   // | || [B.2.1] PB_WLN  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] PB_E0   ||
  return OMNI_FS_TYPES_PROCEED;                                                                                    // ==| || [B.2.1] PB_OK   ||
}                                                                                                                    // | || [B.2.1] END_PB  ||
/** @brief Project parsed dual-path into human `<TRACK N> : {<role>}/<tail>` stack buffer. */                        // | || [B.2.1] DOC_PS  ||
OMNI_NODISCARD static inline enum omnicode_fs_types_status omni_fs_dual_project_to_semantic(                         // | || [B.2.1] FN_PS1  ||
    omni_slice_t src_path, const omnicode_fs_dual_path_t *proj, omni_slice_t role_label,                             // | || [B.2.1] FN_PS2  ||
    char *OMNI_RESTRICT out_buf, size_t cap, size_t *OMNI_RESTRICT out_len,                                          // | || [B.2.1] FN_PS3  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_PS4  ||
  static const char k_pfx[OMNI_FS_SEM_PFX_ZLEN] = "<TRACK ";                                                         // | || [B.2.1] PS_PFX  ||
  static const char k_mid[OMNI_FS_SEM_MID_ZLEN] = "> : {";                                                           // | || [B.2.1] PS_MID  ||
  static const char k_end[OMNI_FS_SEM_END_ZLEN] = "}/";                                                              // | || [B.2.1] PS_END  ||
  omni_slice_t role = omni_slice_empty();                                                                            // | || [B.2.1] PS_ROL  ||
  size_t pos = 0U;                                                                                                   // | || [B.2.1] PS_POS  ||
  size_t need = 0U;                                                                                                  // | || [B.2.1] PS_ND   ||
  size_t i = 0U;                                                                                                     // | || [B.2.1] PS_I    ||
  if ((src_path.ptr == OMNI_NULL) || (proj == OMNI_NULL) || (out_buf == OMNI_NULL)                                   // | || [B.2.1] PS_N1   ||
      || (out_len == OMNI_NULL)) {                                                                                   // | || [B.2.1] PS_N2   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_CFG_CORRIDOR; }                               // | || [B.2.1] PS_NE   ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.2.1] PS_NR   ||
  }                                                                                                                  // | || [B.2.1] PS_ENL  ||
  if ((proj->track_num > (uint8_t)OMNI_FS_TRACK_MAX_ABS) || (proj->tail_len == 0U)                                   // | || [B.2.1] PS_B1   ||
      || ((size_t)proj->tail_offset + (size_t)proj->tail_len > src_path.len)) {                                      // | || [B.2.1] PS_B2   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_DUAL_PROJ; }                                  // | || [B.2.1] PS_BE   ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.2.1] PS_BR   ||
  }                                                                                                                  // | || [B.2.1] PS_EB   ||
  if (role_label.len > 0U) {                                                                                         // | || [B.2.1] PS_RL1  ||
    if (role_label.ptr == OMNI_NULL) {                                                                               // | || [B.2.1] PS_RNL  ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_DUAL_PROJ; }                                // | || [B.2.1] PS_RNE  ||
      return OMNI_FS_TYPES_ROLLBACK;                                                                                 // | || [B.2.1] PS_RNR  ||
    }                                                                                                                // | || [B.2.1] PS_ERN  ||
    role = role_label;                                                                                               // | || [B.2.1] PS_RLS  ||
  } else if ((proj->role_len > 0U)                                                                                   // | || [B.2.1] PS_RL2A ||
             && (((size_t)proj->role_offset + (size_t)proj->role_len) <= src_path.len)) {                            // | || [B.2.1] PS_RL2B ||
    role = omni_slice_from_parts(src_path.ptr + (size_t)proj->role_offset, (size_t)proj->role_len);                  // | || [B.2.1] PS_RL3  ||
  } else {                                                                                                           // | || [B.2.1] PS_RLE  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_DUAL_PROJ; }                                  // | || [B.2.1] PS_REE  ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.2.1] PS_RER  ||
  }                                                                                                                  // | || [B.2.1] PS_ERL  ||
  if (omni_scan_path_has_poison_bytes_(role.ptr, role.len)) {                                                        // | || [B.2.1] PS_PSN  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_WX_OR_LOCK; }                                 // | || [B.2.1] PS_PE   ||
    return OMNI_FS_TYPES_HALT;                                                                                       // | || [B.2.1] PS_PH   ||
  }                                                                                                                  // | || [B.2.1] PS_EPS  ||
  for (i = 0U; i < role.len; ++i) {                                                                                  // | || [B.2.1] PS_LP   ||
    const char rc = role.ptr[i];                                                                                     // | || [B.2.1] PS_RC   ||
    if ((rc == '{') || (rc == '}') || (rc == '/') || (rc == '\\')) {                                                 // | || [B.2.1] PS_BD   ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_DUAL_PROJ; }                                // | || [B.2.1] PS_BDE  ||
      return OMNI_FS_TYPES_ROLLBACK;                                                                                 // | || [B.2.1] PS_BDR  ||
    }                                                                                                                // | || [B.2.1] PS_EBD  ||
  }                                                                                                                  // | || [B.2.1] PS_ELP  ||
  need = (size_t)OMNI_FS_SEM_WRAP_BYTES + role.len + (size_t)proj->tail_len;                                         // | || [B.2.1] PS_CAL  ||
  if (cap <= need) {                                                                                                 // | || [B.2.1] PS_CAP  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_CFG_CORRIDOR; }                               // | || [B.2.1] PS_CE   ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.2.1] PS_CR   ||
  }                                                                                                                  // | || [B.2.1] PS_ECP  ||
  if (omni_memcpy_bytes(out_buf, k_pfx, (size_t)OMNI_FS_SEM_PFX_LEN) != OMNI_BYTES_PROCEED) {                        // | || [B.2.1] PS_M1   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_CFG_CORRIDOR; }                               // | || [B.2.1] PS_M1E  ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.2.1] PS_M1R  ||
  }                                                                                                                  // | || [B.2.1] PS_EM1  ||
  pos = (size_t)OMNI_FS_SEM_PFX_LEN;                                                                                 // | || [B.2.1] PS_P1   ||
  out_buf[pos] = (char)('0' + (char)proj->track_num);                                                                // | || [B.2.1] PS_TRK  ||
  ++pos;                                                                                                             // | || [B.2.1] PS_P2   ||
  if (omni_memcpy_bytes(out_buf + pos, k_mid, (size_t)OMNI_FS_SEM_MID_LEN) != OMNI_BYTES_PROCEED) {                  // | || [B.2.1] PS_M2   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_CFG_CORRIDOR; }                               // | || [B.2.1] PS_M2E  ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.2.1] PS_M2R  ||
  }                                                                                                                  // | || [B.2.1] PS_EM2  ||
  pos += (size_t)OMNI_FS_SEM_MID_LEN;                                                                                // | || [B.2.1] PS_P3   ||
  if (omni_memcpy_bytes(out_buf + pos, role.ptr, role.len) != OMNI_BYTES_PROCEED) {                                  // | || [B.2.1] PS_M3   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_CFG_CORRIDOR; }                               // | || [B.2.1] PS_M3E  ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.2.1] PS_M3R  ||
  }                                                                                                                  // | || [B.2.1] PS_EM3  ||
  pos += role.len;                                                                                                   // | || [B.2.1] PS_P4   ||
  if (omni_memcpy_bytes(out_buf + pos, k_end, (size_t)OMNI_FS_SEM_END_LEN) != OMNI_BYTES_PROCEED) {                  // | || [B.2.1] PS_M4   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_CFG_CORRIDOR; }                               // | || [B.2.1] PS_M4E  ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.2.1] PS_M4R  ||
  }                                                                                                                  // | || [B.2.1] PS_EM4  ||
  pos += (size_t)OMNI_FS_SEM_END_LEN;                                                                                // | || [B.2.1] PS_P5   ||
  if (omni_memcpy_bytes(                                                                                             // | || [B.2.1] PS_M5A  ||
          out_buf + pos, src_path.ptr + (size_t)proj->tail_offset, (size_t)proj->tail_len)                           // | || [B.2.1] PS_M5B  ||
      != OMNI_BYTES_PROCEED) {                                                                                       // | || [B.2.1] PS_M5C  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_CFG_CORRIDOR; }                               // | || [B.2.1] PS_M5E  ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.2.1] PS_M5R  ||
  }                                                                                                                  // | || [B.2.1] PS_EM5  ||
  out_buf[need] = '\0';                                                                                              // | || [B.2.1] PS_ZRO  ||
  *out_len = need;                                                                                                   // | || [B.2.1] PS_WLN  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] PS_E0   ||
  return OMNI_FS_TYPES_PROCEED;                                                                                    // ==| || [B.2.1] PS_OK   ||
}                                                                                                                    // | || [B.2.1] END_PS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Policy Resolver, Provenance Helpers & Twin-Rail Bridges | Z=0 POLICY ]------------------------+ || [B.3] POLICY    ||
// || | DOC: WHAT - Exposes default/fallback cfg, Null-Sink-Dominant resolver & CPI-<->-SI bridges for Leaf 0.          | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK > AWAIT > PROCEED lattice cleanly across Leaf 0 config resolution.         | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 supplies defaults + provenance; B.3.2 validates/resolves 8B policy PODs cleanly.              | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Defaults, Provenance Helpers & Twin-Rail Bridges ]------------------------------------------------- | || [B.3.1] HELPERS ||
/** @brief Return compiled active 8B Leaf 0 fs/types policy card. */                                                 // | || [B.3.1] DOC_DC  ||
OMNI_NODISCARD static inline omnicode_fs_types_cfg_t omni_fs_types_default_cfg(void) OMNI_NOEXCEPT {                 // | || [B.3.1] FN_DC   ||
  const omnicode_fs_types_cfg_t c = OMNI_FS_TYPES_DEFAULT_CFG;                                                       // | || [B.3.1] DC_C    ||
  return c;                                                                                                        // ==| || [B.3.1] DC_RET  ||
}                                                                                                                    // | || [B.3.1] END_DC  ||
/** @brief Return pure un-overridden 8B Leaf 0 survival fallback policy card. */                                     // | || [B.3.1] DOC_FC  ||
OMNI_NODISCARD static inline omnicode_fs_types_cfg_t                                                                 // | || [B.3.1] FN_FC0  ||
omni_fs_types_fallback_cfg(void) OMNI_NOEXCEPT {                                                                     // | || [B.3.1] FN_FC   ||
  const omnicode_fs_types_cfg_t c = OMNI_FS_TYPES_FALLBACK_CFG;                                                      // | || [B.3.1] FC_C    ||
  return c;                                                                                                        // ==| || [B.3.1] FC_RET  ||
}                                                                                                                    // | || [B.3.1] END_FC  ||
/** @brief Combine two Leaf 0 T4 statuses via meet-semilattice (-2 < -1 < 0 < +1). */                                // | || [B.3.1] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_fs_types_status omni_fs_types_t4_meet(                                    // | || [B.3.1] FN_MT   ||
    enum omnicode_fs_types_status a, enum omnicode_fs_types_status b) OMNI_NOEXCEPT {                                // | || [B.3.1] ARG_MT  ||
  return OMNI_CATCH_OR(a < b, a, b);                                                                               // ==| || [B.3.1] MT_RET  ||
}                                                                                                                    // | || [B.3.1] END_MT  ||
/** @brief Project Macro CPI- signal onto Micro -SI control floor. */                                                // | || [B.3.1] DOC_CS  ||
OMNI_NODISCARD static inline enum omnicode_fs_types_status omni_fs_types_cpi_to_si(                                  // | || [B.3.1] FN_CS   ||
    enum omnicode_fs_types_cpi_signal cpi) OMNI_NOEXCEPT {                                                           // | || [B.3.1] ARG_CS  ||
  if (cpi == OMNI_FS_TYPES_CPI_TRIP) { return OMNI_FS_TYPES_HALT; }                                                  // | || [B.3.1] CS_TRP  ||
  if (cpi == OMNI_FS_TYPES_CPI_THROW) { return OMNI_FS_TYPES_ROLLBACK; }                                             // | || [B.3.1] CS_THW  ||
  if (cpi == OMNI_FS_TYPES_CPI_CATCH) { return OMNI_FS_TYPES_AWAIT; }                                                // | || [B.3.1] CS_CAT  ||
  return OMNI_FS_TYPES_PROCEED;                                                                                    // ==| || [B.3.1] CS_CLR  ||
}                                                                                                                    // | || [B.3.1] END_CS  ||
/** @brief Derive Macro CPI- ground clarity from section ground status + config provenance. */                       // | || [B.3.1] DOC_MG  ||
OMNI_NODISCARD static inline enum omnicode_fs_types_cpi_signal                                                       // | || [B.3.1] FN_MG0  ||
omni_fs_types_macro_from_ground(enum omnicode_fs_types_status ground) OMNI_NOEXCEPT {                                // | || [B.3.1] FN_MG   ||
  if (ground == OMNI_FS_TYPES_HALT) { return OMNI_FS_TYPES_CPI_TRIP; }                                               // | || [B.3.1] MG_HLT  ||
  if (ground == OMNI_FS_TYPES_ROLLBACK) { return OMNI_FS_TYPES_CPI_THROW; }                                          // | || [B.3.1] MG_RBK  ||
  if ((ground == OMNI_FS_TYPES_AWAIT) || (OMNI_FS_TYPES_CFG_INJECTED > 0)) {                                         // | || [B.3.1] MG_CAT  ||
    return OMNI_FS_TYPES_CPI_CATCH;                                                                                  // | || [B.3.1] MG_CR   ||
  }                                                                                                                  // | || [B.3.1] MG_EC   ||
  return OMNI_FS_TYPES_CPI_CLEAR;                                                                                  // ==| || [B.3.1] MG_OK   ||
}                                                                                                                    // | || [B.3.1] END_MG  ||
/** @brief Provenance tag classifiers (valid, fallback, config bit, data bit). */                                    // | || [B.3.1] DOC_PR  ||
OMNI_NODISCARD static inline bool omni_fs_types_source_is_valid(                                                     // | || [B.3.1] FN_SV   ||
    omnicode_fs_types_source_t s) OMNI_NOEXCEPT {                                                                    // | || [B.3.1] ARG_SV  ||
  return (unsigned int)s <= (unsigned int)OMNI_FS_TYPES_SRC_CONFIG_DATA;                                           // ==| || [B.3.1] SV_RET  ||
}                                                                                                                    // | || [B.3.1] END_SV  ||
OMNI_NODISCARD static inline bool omni_fs_types_source_is_fallback(                                                  // | || [B.3.1] FN_SF   ||
    omnicode_fs_types_source_t s) OMNI_NOEXCEPT { return s == OMNI_FS_TYPES_SRC_FALLBACK; }                          // | || [B.3.1] SF_RET  ||
OMNI_NODISCARD static inline bool omni_fs_types_source_has_config(                                                   // | || [B.3.1] FN_SC   ||
    omnicode_fs_types_source_t s) OMNI_NOEXCEPT {                                                                    // | || [B.3.1] ARG_SC  ||
  return omni_fs_types_source_is_valid(s) && (((unsigned int)s & 1U) != 0U);                                       // ==| || [B.3.1] SC_RET  ||
}                                                                                                                    // | || [B.3.1] END_SC  ||
OMNI_NODISCARD static inline bool omni_fs_types_source_has_data(                                                     // | || [B.3.1] FN_SD   ||
    omnicode_fs_types_source_t s) OMNI_NOEXCEPT {                                                                    // | || [B.3.1] ARG_SD  ||
  return (s == OMNI_FS_TYPES_SRC_DATA) || (s == OMNI_FS_TYPES_SRC_CONFIG_DATA);                                    // ==| || [B.3.1] SD_RET  ||
}                                                                                                                    // | || [B.3.1] END_SD  ||
// || | ---[ B.3.2: 8B Policy Validator & Null-Sink-Dominant Atomic Resolver ]----------------------------------------- | || [B.3.2] RESOLVE ||
/** @brief Validate 8B Leaf 0 fs/types policy card (+1 PROCEED, 0 AWAIT, -1 ROLLBACK, -2 HALT). */                   // | || [B.3.2] DOC_VC  ||
OMNI_NODISCARD static inline enum omnicode_fs_types_status omni_fs_types_validate_cfg(                               // | || [B.3.2] FN_VC1  ||
    const omnicode_fs_types_cfg_t *cfg, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                             // | || [B.3.2] FN_VC2  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.3.2] VC_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_CFG_CORRIDOR; }                               // | || [B.3.2] VC_NE   ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.3.2] VC_NR   ||
  }                                                                                                                  // | || [B.3.2] VC_EN   ||
  if ((cfg->interface_rev == OMNI_FS_TYPES_VOID_REV0)                                                                // | || [B.3.2] VC_VR1  ||
      || (cfg->interface_rev == OMNI_FS_TYPES_VOID_REV16)) {                                                         // | || [B.3.2] VC_VR2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_VOID_REV; }                                   // | || [B.3.2] VC_VE   ||
    return OMNI_FS_TYPES_HALT;                                                                                       // | || [B.3.2] VC_VH   ||
  }                                                                                                                  // | || [B.3.2] VC_EV   ||
  if (((cfg->mode_mask & (uint8_t)OMNI_FS_TYPES_MODE_WX_LOCK) == 0U)                                                 // | || [B.3.2] VC_LK1  ||
      || (cfg->wx_strict != 1U)) {                                                                                   // | || [B.3.2] VC_LK2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_WX_OR_LOCK; }                                 // | || [B.3.2] VC_LE   ||
    return OMNI_FS_TYPES_HALT;                                                                                       // | || [B.3.2] VC_LH   ||
  }                                                                                                                  // | || [B.3.2] VC_EL   ||
  if ((cfg->max_open_fds < (uint8_t)OMNI_FS_MAX_OPEN_FDS_MIN_ABS)                                                    // | || [B.3.2] VC_F1   ||
      || (cfg->max_open_fds > (uint8_t)OMNI_FS_MAX_OPEN_FDS_ABS)                                                     // | || [B.3.2] VC_F2   ||
      || (cfg->max_mounts < (uint8_t)OMNI_FS_MAX_MOUNTS_MIN_ABS)                                                     // | || [B.3.2] VC_M1   ||
      || (cfg->max_mounts > (uint8_t)OMNI_FS_MAX_MOUNTS_ABS)) {                                                      // | || [B.3.2] VC_M2   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_EXT_OR_FD; }                                  // | || [B.3.2] VC_FE   ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.3.2] VC_FR   ||
  }                                                                                                                  // | || [B.3.2] VC_EF   ||
  if ((cfg->interface_rev != (uint16_t)OMNI_FS_TYPES_INTERFACE_REV)                                                  // | || [B.3.2] VC_B1   ||
      || (cfg->mode_mask > (uint8_t)OMNI_FS_TYPES_MODE_ALL)                                                          // | || [B.3.2] VC_B2   ||
      || (cfg->reserved[0] != 0U) || (cfg->reserved[1] != 0U)) {                                                     // | || [B.3.2] VC_B3   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_CFG_CORRIDOR; }                               // | || [B.3.2] VC_BE   ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.3.2] VC_BR   ||
  }                                                                                                                  // | || [B.3.2] VC_EB   ||
  if (cfg->mode_mask != (uint8_t)OMNI_FS_TYPES_MODE_ALL) {                                                           // | || [B.3.2] VC_AW   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_AWAIT_HOLD; }                                 // | || [B.3.2] VC_AE   ||
    return OMNI_FS_TYPES_AWAIT;                                                                                      // | || [B.3.2] VC_AR   ||
  }                                                                                                                  // | || [B.3.2] VC_EA   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.3.2] VC_E0   ||
  return OMNI_FS_TYPES_PROCEED;                                                                                    // ==| || [B.3.2] VC_OK   ||
}                                                                                                                    // | || [B.3.2] END_VC  ||
/** @brief Internal resolver exporting cfg, src & exact Rank-0 error (Null-Sink Dominance). */                       // | || [B.3.2] DOC_RE  ||
OMNI_NODISCARD static inline enum omnicode_fs_types_status omni_fs_types_resolve_cfg_err_(                           // | || [B.3.2] FN_RE1  ||
    const omnicode_fs_types_cfg_t *raw_cfg, omnicode_fs_types_source_t caller_src,                                   // | || [B.3.2] FN_RE2  ||
    omnicode_fs_types_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [B.3.2] FN_RE3  ||
    omnicode_fs_types_source_t *OMNI_RESTRICT out_src,                                                               // | || [B.3.2] FN_RE4  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.3.2] FN_RE5  ||
  const omnicode_fs_types_cfg_t def_cfg = omni_fs_types_default_cfg();                                               // | || [B.3.2] RE_DEF  ||
  const bool injected = (OMNI_FS_TYPES_CFG_INJECTED > 0);                                                            // | || [B.3.2] RE_INJ  ||
  uint16_t verr = 0U;                                                                                                // | || [B.3.2] RE_VE   ||
  enum omnicode_fs_types_status vst;                                                                                 // | || [B.3.2] RE_VS   ||
  if ((out_cfg == OMNI_NULL) || !omni_fs_types_source_is_valid(caller_src)) {                                        // | || [B.3.2] RE_SNK  ||
    if ((raw_cfg != OMNI_NULL)                                                                                       // | || [B.3.2] RE_SH1  ||
        && (omni_fs_types_validate_cfg(raw_cfg, &verr) == OMNI_FS_TYPES_HALT)) {                                     // | || [B.3.2] RE_SH2  ||
      if (out_err != OMNI_NULL) { *out_err = verr; }                                                                 // | || [B.3.2] RE_SHE  ||
      return OMNI_FS_TYPES_HALT;                                                                                     // | || [B.3.2] RE_SHR  ||
    }                                                                                                                // | || [B.3.2] RE_ESH  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_CFG_CORRIDOR; }                               // | || [B.3.2] RE_SE   ||
    return OMNI_FS_TYPES_ROLLBACK;                                                                                   // | || [B.3.2] RE_SR   ||
  }                                                                                                                  // | || [B.3.2] RE_ESK  ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.3.2] RE_FB   ||
    *out_cfg = def_cfg;                                                                                              // | || [B.3.2] RE_FW   ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [B.3.2] RE_FS1  ||
      *out_src = OMNI_CATCH_OR(injected, OMNI_FS_TYPES_SRC_CONFIG, OMNI_FS_TYPES_SRC_FALLBACK);                      // | || [B.3.2] RE_FS2  ||
    }                                                                                                                // | || [B.3.2] RE_FS3  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_AWAIT_HOLD; }                                 // | || [B.3.2] RE_FE   ||
    return OMNI_FS_TYPES_AWAIT;                                                                                      // | || [B.3.2] RE_FR   ||
  }                                                                                                                  // | || [B.3.2] RE_EFB  ||
  vst = omni_fs_types_validate_cfg(raw_cfg, &verr);                                                                  // | || [B.3.2] RE_VL   ||
  if (out_err != OMNI_NULL) { *out_err = verr; }                                                                     // | || [B.3.2] RE_VWE  ||
  OMNI_TRIPWIRE_GATE(vst != OMNI_FS_TYPES_HALT, OMNI_FS_TYPES_HALT);                                                 // | || [B.3.2] RE_VHL  ||
  OMNI_THROW_IF(vst < OMNI_FS_TYPES_AWAIT, vst);                                                                     // | || [B.3.2] RE_VTW  ||
  {                                                                                                                  // | || [B.3.2] RE_OK   ||
    const omnicode_fs_types_source_t eff_src = OMNI_CATCH_OR(                                                        // | || [B.3.2] RE_ES1  ||
        caller_src == OMNI_FS_TYPES_SRC_FALLBACK, OMNI_FS_TYPES_SRC_DATA, caller_src);                               // | || [B.3.2] RE_ES2  ||
    *out_cfg = *raw_cfg;                                                                                             // | || [B.3.2] RE_WC   ||
    if (out_src != OMNI_NULL) { *out_src = eff_src; }                                                                // | || [B.3.2] RE_WS   ||
    if (omni_fs_types_source_has_config(eff_src)) {                                                                  // | || [B.3.2] RE_CF   ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_AWAIT_HOLD; }                               // | || [B.3.2] RE_CE   ||
      return OMNI_FS_TYPES_AWAIT;                                                                                    // | || [B.3.2] RE_CR   ||
    }                                                                                                                // | || [B.3.2] RE_ECF  ||
  }                                                                                                                  // | || [B.3.2] RE_EOK  ||
  return vst;                                                                                                      // ==| || [B.3.2] RE_RT   ||
}                                                                                                                    // | || [B.3.2] END_RE  ||
/** @brief Resolve Leaf 0 policy card with explicit 2-bit caller provenance. */                                      // | || [B.3.2] DOC_RF  ||
OMNI_NODISCARD static inline enum omnicode_fs_types_status omni_fs_types_resolve_cfg_from(                           // | || [B.3.2] FN_RF1  ||
    const omnicode_fs_types_cfg_t *raw_cfg, omnicode_fs_types_source_t caller_src,                                   // | || [B.3.2] FN_RF2  ||
    omnicode_fs_types_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [B.3.2] FN_RF3  ||
    omnicode_fs_types_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                               // | || [B.3.2] FN_RF4  ||
  return omni_fs_types_resolve_cfg_err_(                                                                             // | || [B.3.2] RF_R1   ||
      raw_cfg, caller_src, out_cfg, out_src, (uint16_t *)OMNI_NULL);                                               // ==| || [B.3.2] RF_RET  ||
}                                                                                                                    // | || [B.3.2] END_RF  ||
/** @brief Resolve Leaf 0 policy card using default SRC_DATA provenance. */                                          // | || [B.3.2] DOC_RS  ||
OMNI_NODISCARD static inline enum omnicode_fs_types_status omni_fs_types_resolve_cfg(                                // | || [B.3.2] FN_RS1  ||
    const omnicode_fs_types_cfg_t *raw_cfg, omnicode_fs_types_cfg_t *OMNI_RESTRICT out_cfg,                          // | || [B.3.2] FN_RS2  ||
    omnicode_fs_types_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                               // | || [B.3.2] FN_RS3  ||
  return omni_fs_types_resolve_cfg_from(raw_cfg, OMNI_FS_TYPES_SRC_DATA, out_cfg, out_src);                        // ==| || [B.3.2] RS_RET  ||
}                                                                                                                    // | || [B.3.2] END_RS  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Labels every OmniCode file type, refuses writable+runnable tricks, caps open files     : || [B.4] HUMAN     ||
// ||   :   and mounts safely, and turns friendly Track paths into clean machine IDs with zero disk or heap touches.    : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Zero-heap Leaf 0 VaultFS types engine dogfooding scan/path.h across 13  : || [B.4] ENGINE    ||
// ||   :   sovereign extensions, W^X NULL:HALT checks, 243/27 ceilings & 16B dual-projection PODs; yielding to B4.     : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true          : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 0 4x4 Bench       | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: FS Types 4x4 Proof Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ]----------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 10 static calipers (16B/8B/20B PODs, Rev 5, 13 ext, 243/27, 0x0400) + sec1.   | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : W^X 0x06 HALT (0x0382), unknown ext/OOB (0x0383), dual-path & cfg traps.      | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Live 4-Signal Quad resolver gate enforcing HALT > ROLLBACK dominance.         | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward 0x01 baton & Track 3 dual-projection round-trip + DAR 0x0381..0x0386. | || [A.0] ITEM_4    ||
// || | - [A.5..A.6] [PROOF] O(1) upstream sealed joints, Proof Sheet (VALID+SOUND) & @audit_contract sanctuary.        | || [A.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers & Live Gate) | Z=0 VERIFY ]--------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 10 compile-time POD/ext/cap calipers and runtime sec1_always_pass() across Leaf 0.            | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero ABI padding drift, W^X relaxation, or FD/mount skew survives compilation on 32b or 64b hosts.  | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Static asserts pin 16B/8B/20B PODs & O.3 constants; sec1 gate mirrors T4_COND at runtime.           | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all 10 calipers & seals ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT upstream breach.  | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Section 1 Runtime Verification Gate ]---------------------------------------- | || [A.1.1] VERIFY  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_dual_path_t) == 16U, fs_types_path_16b, "16B");                                // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_types_cfg_t) == 8U, fs_types_cfg_8b, "8B");                                    // | || [A.1.1] SA_02   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_types_flight_card_t) == 20U, fs_types_fc_20b, "20B");                          // | || [A.1.1] SA_03   ||
OMNI_STATIC_ASSERT(OMNI_FS_TYPES_INTERFACE_REV == 5U, fs_types_rev5, "rev5");                                        // | || [A.1.1] SA_04   ||
OMNI_STATIC_ASSERT(OMNI_FS_BEDROCK_LIMB_BIT == 0x0400U, fs_types_limb400, "0x0400");                                 // | || [A.1.1] SA_05   ||
OMNI_STATIC_ASSERT(OMNI_FS_SOVEREIGN_EXT_COUNT == 13U, fs_types_ext13, "ext13");                                     // | || [A.1.1] SA_06   ||
OMNI_STATIC_ASSERT(OMNI_FS_MAX_OPEN_FDS_ABS == 243U, fs_types_fd243, "fd243");                                       // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(OMNI_FS_MAX_MOUNTS_ABS == 27U, fs_types_mnt27, "mnt27");                                          // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_FS_TYPES_CUMULATIVE_MASK == 0x01U, fs_types_b01, "0x01");                                    // | || [A.1.1] SA_09   ||
OMNI_TRIPWIRE(OMNI_SCAN_PATH_SEALED == 1U, fs_types_up_scan, "scan_path_sealed");                                    // | || [A.1.1] SA_10   ||
/** @brief Section 1 always-pass verifier checking Leaf 0 ABI bounds & upstream seals. */                            // | || [A.1.1] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_fs_types_status                                                           // | || [A.1.1] FN_S1   ||
omni_fs_types_sec1_always_pass(bool require_proceed) OMNI_NOEXCEPT {                                                 // | || [A.1.1] ARG_S1  ||
  const bool ok = (OMNI_FS_TYPES_INTERFACE_REV == OMNI_U_CONST(5))                                                   // | || [A.1.1] S1_OK1  ||
      && (OMNI_FS_SOVEREIGN_EXT_COUNT == OMNI_U_CONST(13))                                                           // | || [A.1.1] S1_OK2  ||
      && ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                                       // | || [A.1.1] S1_OK3  ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.1.1] S1_OK4  ||
      && ((uint32_t)OMNI_SCAN_PATH_SEALED != 0U);                                                                    // | || [A.1.1] S1_OK5  ||
  OMNI_TRIPWIRE_GATE(ok, OMNI_FS_TYPES_HALT);                                                                        // | || [A.1.1] S1_TRP  ||
  return require_proceed ? OMNI_FS_TYPES_PROCEED : OMNI_FS_TYPES_AWAIT;                                            // ==| || [A.1.1] S1_RET  ||
}                                                                                                                    // | || [A.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (W^X, Ext, Bounds & Cfg Traps) | Z=0 VALIDATE ]----------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies W+X HALT (0x0382), unknown ext/OOB (0x0383), bad path (0x0384) & cfg corridor traps.       | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves W^X, 243/27 ceilings & traversal firewall hold fail-closed without mutating caller sinks.    | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Exercises ext_classify, wx_perm_check, fd_mount_in_bounds, dual_project_parse & validate_cfg.       | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED W^X/ext/cfg traps ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT W^X breach.             | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Live W^X Firewall, Capacity & Negative Fault Inversion Bench ]------------------------------------- | || [A.2.1] VALID   ||
/** @brief Section 2 never-fail bench verifying W^X lock, extensions, bounds & cfg traps. */                         // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_fs_types_status                                                           // | || [A.2.1] FN_S20  ||
omni_fs_types_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                  // | || [A.2.1] FN_S2   ||
  omnicode_fs_ext_id_t eid = OMNI_FS_EXT_UNKNOWN;                                                                    // | || [A.2.1] VAR_EX  ||
  omnicode_fs_wx_class_t wx = OMNI_FS_WX_DENY;                                                                       // | || [A.2.1] VAR_WX  ||
  uint8_t prm = 0U;                                                                                                  // | || [A.2.1] VAR_PR  ||
  uint16_t err = 0U;                                                                                                 // | || [A.2.1] VAR_ER  ||
  omnicode_fs_types_cfg_t fb = omni_fs_types_fallback_cfg();                                                         // | || [A.2.1] VAR_FB  ||
  omnicode_fs_types_cfg_t bad = omni_fs_types_fallback_cfg();                                                        // | || [A.2.1] VAR_BD  ||
  omnicode_fs_dual_path_t dp = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U};                                         // | || [A.2.1] VAR_DP  ||
  bool ok = (omni_fs_ext_classify(OMNI_SLICE_LIT("root.ofd"), &eid, &wx, &prm, &err)                                 // | || [A.2.1] T_EX1   ||
             == OMNI_FS_TYPES_PROCEED)                                                                               // | || [A.2.1] T_EX2   ||
      && (eid == OMNI_FS_EXT_OFD) && (wx == OMNI_FS_WX_ROOM_INDEX_RO)                                                // | || [A.2.1] T_EX3   ||
      && (prm == (uint8_t)OMNI_FS_PERM_READ) && (err == 0U);                                                         // | || [A.2.1] T_EX4   ||
  ok = ok && (omni_fs_ext_classify(OMNI_SLICE_LIT("bad.exe"), &eid, &wx, &prm, &err)                                 // | || [A.2.1] T_UK1   ||
              == OMNI_FS_TYPES_ROLLBACK)                                                                             // | || [A.2.1] T_UK2   ||
      && (err == (uint16_t)OMNI_FS_TYPES_ERR_EXT_OR_FD);                                                             // | || [A.2.1] T_UK3   ||
  ok = ok && (omni_fs_wx_perm_check((uint8_t)OMNI_FS_PERM_WX_MASK, &err) == OMNI_FS_TYPES_HALT)                      // | || [A.2.1] T_WX1   ||
      && (err == (uint16_t)OMNI_FS_TYPES_ERR_WX_OR_LOCK);                                                            // | || [A.2.1] T_WX2   ||
  ok = ok && (omni_fs_fd_mount_in_bounds(242U, 26U, &fb, &err) == OMNI_FS_TYPES_PROCEED)                             // | || [A.2.1] T_FM1   ||
      && (omni_fs_fd_mount_in_bounds(243U, 0U, &fb, &err) == OMNI_FS_TYPES_ROLLBACK)                                 // | || [A.2.1] T_FM2   ||
      && (err == (uint16_t)OMNI_FS_TYPES_ERR_EXT_OR_FD);                                                             // | || [A.2.1] T_FM3   ||
  ok = ok && (omni_fs_dual_project_parse(OMNI_SLICE_LIT("bad/../x.ofd"), &dp, &err)                                  // | || [A.2.1] T_DP1   ||
              == OMNI_FS_TYPES_ROLLBACK)                                                                             // | || [A.2.1] T_DP2   ||
      && (err == (uint16_t)OMNI_FS_TYPES_ERR_DUAL_PROJ);                                                             // | || [A.2.1] T_DP3   ||
  bad.interface_rev = OMNI_FS_TYPES_VOID_REV0;                                                                       // | || [A.2.1] C_V0    ||
  ok = ok && (omni_fs_types_validate_cfg(&bad, &err) == OMNI_FS_TYPES_HALT)                                          // | || [A.2.1] C_V0A   ||
      && (err == (uint16_t)OMNI_FS_TYPES_ERR_VOID_REV);                                                              // | || [A.2.1] C_V0B   ||
  bad = omni_fs_types_fallback_cfg();                                                                                // | || [A.2.1] C_LK0   ||
  bad.mode_mask = OMNI_FS_TYPES_POISON_NO_LOCK;                                                                      // | || [A.2.1] C_LK1   ||
  ok = ok && (omni_fs_types_validate_cfg(&bad, &err) == OMNI_FS_TYPES_HALT)                                          // | || [A.2.1] C_LK2   ||
      && (err == (uint16_t)OMNI_FS_TYPES_ERR_WX_OR_LOCK);                                                            // | || [A.2.1] C_LK3   ||
  bad = omni_fs_types_fallback_cfg();                                                                                // | || [A.2.1] C_AW0   ||
  bad.mode_mask = OMNI_FS_TYPES_NARROWED_MODE;                                                                       // | || [A.2.1] C_AW1   ||
  ok = ok && (omni_fs_types_validate_cfg(&bad, &err) == OMNI_FS_TYPES_AWAIT)                                         // | || [A.2.1] C_AW2   ||
      && (err == (uint16_t)OMNI_FS_TYPES_ERR_AWAIT_HOLD);                                                            // | || [A.2.1] C_AW3   ||
  return ok ? OMNI_FS_TYPES_PROCEED : OMNI_FS_TYPES_HALT;                                                          // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Triad Gate & Zero-Mutation Resolver | Z=0 TRIAD ]----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs live 4-Signal Quad resolver gate over caller policy card without mutating faulted sinks.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK dominance cleanly before Block 5 builds the 20B Flight Card.               | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Section 2 soundness + 1x resolve_cfg_err_() before committing caller out_res/out_src.     | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED valid cfg | 0:AWAIT fallback/narrow | -1:ROLLBACK OOB | NULL:HALT void or lock breach.      | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Internal Single-Pass Triad Gate Core & Public Triad Gate ]----------------------------------------- | || [A.3.1] TRIAD   ||
/** @brief Internal Section 3 triad gate core returning resolved cfg, provenance & exact error. */                   // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_fs_types_status omni_fs_types_triad_gate_core_(                           // | || [A.3.1] FN_TGC1 ||
    const omnicode_fs_types_cfg_t *cfg, omnicode_fs_types_source_t caller_src, bool sec2_ok,                         // | || [A.3.1] FN_TGC2 ||
    omnicode_fs_types_cfg_t *OMNI_RESTRICT out_res,                                                                  // | || [A.3.1] FN_TGC3 ||
    omnicode_fs_types_source_t *OMNI_RESTRICT out_src,                                                               // | || [A.3.1] FN_TGC4 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [A.3.1] FN_TGC5 ||
  omnicode_fs_types_cfg_t tmp_cfg = omni_fs_types_default_cfg();                                                     // | || [A.3.1] TG_CF   ||
  omnicode_fs_types_source_t tmp_src = OMNI_FS_TYPES_SRC_FALLBACK;                                                   // | || [A.3.1] TG_SR   ||
  uint16_t rerr = 0U;                                                                                                // | || [A.3.1] TG_ER   ||
  enum omnicode_fs_types_status rst;                                                                                 // | || [A.3.1] TG_ST   ||
  if (!sec2_ok) {                                                                                                    // | || [A.3.1] TG_TRP  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_TYPES_ERR_WX_OR_LOCK; }                                 // | || [A.3.1] TG_TRE  ||
    return OMNI_FS_TYPES_HALT;                                                                                       // | || [A.3.1] TG_TRH  ||
  }                                                                                                                  // | || [A.3.1] TG_ETR  ||
  rst = omni_fs_types_resolve_cfg_err_(cfg, caller_src, &tmp_cfg, &tmp_src, &rerr);                                  // | || [A.3.1] TG_RES  ||
  if (out_err != OMNI_NULL) { *out_err = rerr; }                                                                     // | || [A.3.1] TG_WER  ||
  OMNI_TRIPWIRE_GATE(rst != OMNI_FS_TYPES_HALT, OMNI_FS_TYPES_HALT);                                                 // | || [A.3.1] TG_HLT  ||
  OMNI_THROW_IF(rst == OMNI_FS_TYPES_ROLLBACK, OMNI_FS_TYPES_ROLLBACK);                                              // | || [A.3.1] TG_RBK  ||
  if (out_res != OMNI_NULL) { *out_res = tmp_cfg; }                                                                  // | || [A.3.1] TG_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = tmp_src; }                                                                  // | || [A.3.1] TG_WSR  ||
  OMNI_CLEAR_IF(rst == OMNI_FS_TYPES_PROCEED, OMNI_FS_TYPES_PROCEED);                                                // | || [A.3.1] TG_CLR  ||
  return OMNI_CATCH_OR(rst == OMNI_FS_TYPES_AWAIT, OMNI_FS_TYPES_AWAIT, OMNI_FS_TYPES_HALT);                       // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Public Section 3 live triad gate validating caller fs/types policy card. */                               // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_fs_types_status omni_fs_types_triad_gate(                                 // | || [A.3.1] FN_TG   ||
    const omnicode_fs_types_cfg_t *cfg) OMNI_NOEXCEPT {                                                              // | || [A.3.1] ARG_TG  ||
  return omni_fs_types_triad_gate_core_(                                                                             // | || [A.3.1] TG_DL1  ||
      cfg, OMNI_FS_TYPES_SRC_DATA, omni_fs_types_sec2_never_fail() == OMNI_FS_TYPES_PROCEED,                         // | || [A.3.1] TG_DL2  ||
      (omnicode_fs_types_cfg_t *)OMNI_NULL, (omnicode_fs_types_source_t *)OMNI_NULL,                                 // | || [A.3.1] TG_DL3  ||
      (uint16_t *)OMNI_NULL);                                                                                      // ==| || [A.3.1] TG_DL4  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
/** @brief Alias Section 3 assertions entrypoint delegating cleanly to triad_gate(). */                              // | || [A.3.1] DOC_S3A ||
OMNI_NODISCARD static inline enum omnicode_fs_types_status omni_fs_types_sec3_assertions(                            // | || [A.3.1] FN_S3A  ||
    const omnicode_fs_types_cfg_t *cfg) OMNI_NOEXCEPT {                                                              // | || [A.3.1] ARG_S3A ||
  return omni_fs_types_triad_gate(cfg);                                                                            // ==| || [A.3.1] S3A_RET ||
}                                                                                                                    // | || [A.3.1] END_S3A ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR Map | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies forward 0x01 baton & Track 3 dual-projection round-trip for sector.h + DAR_MAP.            | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 0 projects `<TRACK 3> : {...}/root.ofd` <-> `/vaultfs/by-id/track3/root.ofd` cleanly. | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 probes 0x01 baton + round-trip projection; A.4.2 maps Signal Quad & DAR_MAP 0x0381..0x0386.   | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED baton 0x01 & round-trip ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT emergence err.    | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Forward Baton & Dual-Projection Round-Trip Probe ]------------------------------------ | || [A.4.1] EDGE    ||
/** @brief Section 4 emergence probe checking 0x01 baton & semantic<->by-id path round-trip. */                      // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_fs_types_status                                                           // | || [A.4.1] FN_EDG0 ||
omni_fs_types_edge_probe(void) OMNI_NOEXCEPT {                                                                       // | || [A.4.1] FN_EDG  ||
  const omni_slice_t sem = OMNI_SLICE_LIT("<TRACK 3> : {Storage}/bedrock/scripture/root.ofd");                       // | || [A.4.1] EDG_SM  ||
  omnicode_fs_dual_path_t p1 = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U};                                         // | || [A.4.1] EDG_P1  ||
  omnicode_fs_dual_path_t p2 = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U};                                         // | || [A.4.1] EDG_P2  ||
  char buf[96];                                                                                                      // | || [A.4.1] EDG_BF  ||
  size_t out_len = 0U;                                                                                               // | || [A.4.1] EDG_LN  ||
  uint16_t err = 0U;                                                                                                 // | || [A.4.1] EDG_ER  ||
  bool ok = ((uint32_t)OMNI_FS_TYPES_BATON_BIT == 0x01U)                                                             // | || [A.4.1] E_OK1   ||
      && ((uint32_t)OMNI_FS_TYPES_CUMULATIVE_MASK == 0x01U);                                                         // | || [A.4.1] E_OK2   ||
  ok = ok && (omni_fs_dual_project_parse(sem, &p1, &err) == OMNI_FS_TYPES_PROCEED)                                   // | || [A.4.1] E_OK3   ||
      && (p1.track_num == 3U) && (p1.is_by_id == 0U) && (p1.ext_id == (uint8_t)OMNI_FS_EXT_OFD);                     // | || [A.4.1] E_OK4   ||
  ok = ok && (omni_fs_dual_project_to_by_id(sem, &p1, buf, sizeof(buf), &out_len, &err)                              // | || [A.4.1] E_OK5A  ||
              == OMNI_FS_TYPES_PROCEED);                                                                             // | || [A.4.1] E_OK5B  ||
  {                                                                                                                  // | || [A.4.1] E_RTB   ||
    const omni_slice_t bid = {buf, out_len};                                                                         // | || [A.4.1] E_BID   ||
    const omni_slice_t vfs_u = OMNI_SLICE_LIT(                                                                       // | || [A.4.1] E_VFU1  ||
        "vaultfs://<TRACK 3> : {Storage}/bedrock/scripture/root.ofd");                                               // | || [A.4.1] E_VFU2  ||
    const omni_slice_t rom_u = OMNI_SLICE_LIT("rom://<TRACK 3> : {Storage}/abi.toml");                               // | || [A.4.1] E_RMU   ||
    const omni_slice_t fn_u = OMNI_SLICE_LIT("faithnet://<TRACK 4> : {Net}/peer.toml");                              // | || [A.4.1] E_FNU   ||
    omnicode_fs_dual_path_t p_uri = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U};                                    // | || [A.4.1] E_PUI   ||
    char sbuf[96];                                                                                                   // | || [A.4.1] E_SBF   ||
    size_t slen = 0U;                                                                                                // | || [A.4.1] E_SLN   ||
    ok = ok && (omni_fs_dual_project_parse(bid, &p2, &err) == OMNI_FS_TYPES_PROCEED)                                 // | || [A.4.1] E_OK6   ||
        && (p2.track_num == 3U) && (p2.is_by_id == 1U) && (p2.ext_id == (uint8_t)OMNI_FS_EXT_OFD)                    // | || [A.4.1] E_OK7   ||
        && (p2.tail_len == p1.tail_len) && (p2.segment_count == p1.segment_count);                                   // | || [A.4.1] E_OK8   ||
    ok = ok && (omni_fs_dual_project_to_semantic(                                                                    // | || [A.4.1] E_OK9A  ||
                    bid, &p2, OMNI_SLICE_LIT("Storage"), sbuf, sizeof(sbuf), &slen, &err)                            // | || [A.4.1] E_OK9B  ||
                == OMNI_FS_TYPES_PROCEED)                                                                            // | || [A.4.1] E_OK9C  ||
        && omni_slice_eq_slice(omni_slice_from_parts(sbuf, slen), sem);                                              // | || [A.4.1] E_OK10  ||
    ok = ok && (omni_fs_dual_project_parse(vfs_u, &p_uri, &err) == OMNI_FS_TYPES_PROCEED)                            // | || [A.4.1] E_U1    ||
        && (p_uri.track_num == 3U) && (p_uri.ext_id == (uint8_t)OMNI_FS_EXT_OFD)                                     // | || [A.4.1] E_U2    ||
        && (omni_fs_dual_project_parse(rom_u, &p_uri, &err) == OMNI_FS_TYPES_PROCEED)                                // | || [A.4.1] E_U3    ||
        && ((p_uri.perm_mask & (uint8_t)OMNI_FS_PERM_WRITE) == 0U)                                                   // | || [A.4.1] E_U4    ||
        && (omni_fs_dual_project_parse(fn_u, &p_uri, &err) == OMNI_FS_TYPES_ROLLBACK)                                // | || [A.4.1] E_U5    ||
        && (err == (uint16_t)OMNI_FS_TYPES_ERR_DUAL_PROJ);                                                           // | || [A.4.1] E_U6    ||
  }                                                                                                                  // | || [A.4.1] E_ERB   ||
  return ok ? OMNI_FS_TYPES_PROCEED : OMNI_FS_TYPES_HALT;                                                          // ==| || [A.4.1] E_RET   ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 0x0381..0x0386) ]----------------------- | || [A.4.2] DAR_MAP ||
// || | SIGNAL_QUAD: +1:CLEAR -> 13 ext, W^X & dual-path clean | 0:CATCH -> fallback/narrow mode (0x0386)               | || [A.4.2] QUAD_1  ||
// || | SIGNAL_QUAD: -1:THROW -> unknown ext, FD/mnt OOB, path/cfg (83..85) | NULL:TRIP -> W^X/void/lock (0x0381..82)   | || [A.4.2] QUAD_2  ||
// || | DAR_MAP 1: sec=A.1 | target=fs/types.h:O.3..O.4 | res=R20 | code=T0.F4B.TYPES.WX_OR_LOCK_BREACH | 0xF3          | || [A.4.2] DAR_A1  ||
// || | DAR_MAP 2: sec=A.2 | target=fs/types.h:B.1      | res=R10 | code=T0.F4B.TYPES.UNKNOWN_EXT_OR_FD | 0xF9          | || [A.4.2] DAR_A2  ||
// || | DAR_MAP 3: sec=A.3 | target=fs/types.h:B.3..cfg | res=R15 | code=T0.F4B.TYPES.CFG_CORRIDOR | 0xF4               | || [A.4.2] DAR_A3  ||
// || | DAR_MAP 4: sec=A.4 | target=fs/sector+track_3   | res=R5  | code=T0.F4B.TYPES.DUAL_PROJ_PATH_DRIFT | 0xFB       | || [A.4.2] DAR_A4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - O(1) Sealed Joints, Macro Clarity & Proof Sheet | Z=0 PROOF_SHEET ]----------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes O(1) upstream sealed joints, Macro CPI- clarity & VALID+SOUND proof sheet summary.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Zero cross-ladder runtime re-climbs: checks Floor 0/2A/2B SEALED macros in O(1).                    | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Meets A.1..A.4 verdicts cleanly ahead of Block 5 Flight Card synthesis.                             | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: O(1) Upstream Sealed-Joint Helper, Macro Clarity & Self-Audit ]------------------------------------ | || [A.5.1] PROOF   ||
/** @brief Internal O(1) upstream sealed-joint probe (Floor 0/2A & Floor 2B scan/path). */                           // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_fs_types_upstreams_ready_(void) OMNI_NOEXCEPT {                               // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                                       // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.5.1] UPR_2   ||
      && ((uint32_t)OMNI_SCAN_PATH_SEALED != 0U);                                                                  // ==| || [A.5.1] UPR_3   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/edge & O(1) upstream sealed joints. */                       // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_fs_types_cpi_signal                                                       // | || [A.5.1] RET_MAC ||
omni_fs_types_macro_clarity(void) OMNI_NOEXCEPT {                                                                    // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_fs_types_upstreams_ready_();                                                               // | || [A.5.1] MAC_UP  ||
  enum omnicode_fs_types_status s24;                                                                                 // | || [A.5.1] MAC_24  ||
  enum omnicode_fs_types_status s_ground;                                                                            // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_FS_TYPES_CPI_TRIP);                                                                 // | || [A.5.1] MAC_TRP ||
  s24 = omni_fs_types_t4_meet(omni_fs_types_sec2_never_fail(), omni_fs_types_edge_probe());                          // | || [A.5.1] MAC_C1  ||
  s_ground = omni_fs_types_t4_meet(omni_fs_types_sec1_always_pass(true), s24);                                       // | || [A.5.1] MAC_CGN ||
  return omni_fs_types_macro_from_ground(s_ground);                                                                // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 fs/types proof sections & Twin-Rail ground via T4 meet-lattice. */                          // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_fs_types_status omni_fs_types_audit_verdict(                              // | || [A.5.1] FN_VRD  ||
    const omnicode_fs_types_cfg_t *cfg) OMNI_NOEXCEPT {                                                              // | || [A.5.1] ARG_VRD ||
  const bool up_ok = omni_fs_types_upstreams_ready_();                                                               // | || [A.5.1] VRD_UP  ||
  const enum omnicode_fs_types_status s1 = OMNI_CATCH_OR(                                                            // | || [A.5.1] RUN_S1A ||
      up_ok, omni_fs_types_sec1_always_pass(true), OMNI_FS_TYPES_HALT);                                              // | || [A.5.1] RUN_S1B ||
  const enum omnicode_fs_types_status s2 = omni_fs_types_sec2_never_fail();                                          // | || [A.5.1] RUN_S2  ||
  const enum omnicode_fs_types_status s3 = omni_fs_types_triad_gate_core_(                                           // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_FS_TYPES_SRC_DATA, s2 == OMNI_FS_TYPES_PROCEED,                                                      // | || [A.5.1] RUN_S3B ||
      (omnicode_fs_types_cfg_t *)OMNI_NULL, (omnicode_fs_types_source_t *)OMNI_NULL,                                 // | || [A.5.1] RUN_S3C ||
      (uint16_t *)OMNI_NULL);                                                                                        // | || [A.5.1] RUN_S3D ||
  const enum omnicode_fs_types_status s4 = omni_fs_types_edge_probe();                                               // | || [A.5.1] RUN_S4  ||
  const enum omnicode_fs_types_status gnd =                                                                          // | || [A.5.1] VRD_G1  ||
      omni_fs_types_t4_meet(s1, omni_fs_types_t4_meet(s2, s4));                                                      // | || [A.5.1] VRD_G2  ||
  const enum omnicode_fs_types_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                 // | || [A.5.1] VRD_M1  ||
      up_ok, omni_fs_types_macro_from_ground(gnd), OMNI_FS_TYPES_CPI_TRIP);                                          // | || [A.5.1] VRD_M2  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] VRD_R1  ||
      up_ok, omni_fs_types_t4_meet(omni_fs_types_cpi_to_si(macro_cpi), s3), OMNI_FS_TYPES_HALT);                   // ==| || [A.5.1] VRD_RET ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
/** @brief Compat bool self-audit verifying Floor 4B Leaf 0 VaultFS types ground. */                                 // | || [A.5.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_fs_types_self_audit(void) OMNI_NOEXCEPT {                                     // | || [A.5.1] FN_SA   ||
  return omni_fs_types_upstreams_ready_()                                                                            // | || [A.5.1] SA_1    ||
      && (omni_fs_types_sec1_always_pass(true) >= OMNI_FS_TYPES_AWAIT)                                               // | || [A.5.1] SA_2    ||
      && (omni_fs_types_sec2_never_fail() == OMNI_FS_TYPES_PROCEED)                                                  // | || [A.5.1] SA_3    ||
      && (omni_fs_types_edge_probe() == OMNI_FS_TYPES_PROCEED);                                                    // ==| || [A.5.1] SA_4    ||
}                                                                                                                    // | || [A.5.1] END_SA  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves all 13 file kinds, W^X walls, 243/27 limits & human/machine path round-trips    : || [A.6] HUMAN     ||
// ||   :   hold straight before 512-byte sectors and Merkle CoW chains stack on top.                                   : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 0 4x4 bench pinning 9 static calipers, 1 OMNI_TRIPWIRE,       : || [A.6] ENGINE    ||
// ||   :   16B dual-path round-trip, W^X NULL:HALT traps (0x0382) & O(1) Floor 0/2A/2B sealed joints.                  : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=bedrock | subsystems=3 | archetype=operational                        : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=10 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & TWIN-RAIL GATE | AUDIT --> CLOSING | Leaf 0 Baton    | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Sandwich & Flight Card | [C.2] Safe-Stop | [C.3] Record | [C.4] Commit | [C.5]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 0 closing port (0x01 baton -> sector.h).     | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Execution & 20B Flight Card | Z=0 EXECUTION ]----------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Flight Card, runs Block 4 proofs once & exports omni_fs_types_is_ready().           | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x01 passes forward only after 13 ext, W^X lock & dual-projection clear.              | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, checks null/HALT dominance & emits 20B Flight Card.                     | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis & Readiness Probe ]------------------------------------------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 0 Flight Card builder returning cfg, src & exact last_err. */                            // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_fs_types_status omni_fs_types_flight_card_resolved_(                      // | || [C.1.1] FN_FCR1 ||
    const omnicode_fs_types_cfg_t *cfg, omnicode_fs_types_source_t caller_src,                                       // | || [C.1.1] FN_FCR2 ||
    omnicode_fs_types_cfg_t *OMNI_RESTRICT out_res,                                                                  // | || [C.1.1] FN_FCR3 ||
    omnicode_fs_types_source_t *OMNI_RESTRICT out_src,                                                               // | || [C.1.1] FN_FCR4 ||
    omnicode_fs_types_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_FCR5 ||
  omnicode_fs_types_cfg_t res_cfg = omni_fs_types_default_cfg();                                                     // | || [C.1.1] RES_CF  ||
  omnicode_fs_types_source_t res_src = OMNI_FS_TYPES_SRC_FALLBACK;                                                   // | || [C.1.1] RES_SR  ||
  uint16_t triad_err = 0U;                                                                                           // | || [C.1.1] TRD_ER  ||
  const bool up_ok = omni_fs_types_upstreams_ready_();                                                               // | || [C.1.1] UP_OK   ||
  const enum omnicode_fs_types_status s1 = OMNI_CATCH_OR(                                                            // | || [C.1.1] RUN_S1A ||
      up_ok, omni_fs_types_sec1_always_pass(true), OMNI_FS_TYPES_HALT);                                              // | || [C.1.1] RUN_S1B ||
  const enum omnicode_fs_types_status s2 = omni_fs_types_sec2_never_fail();                                          // | || [C.1.1] RUN_S2  ||
  const enum omnicode_fs_types_status s3 = omni_fs_types_triad_gate_core_(                                           // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_FS_TYPES_PROCEED, &res_cfg, &res_src, &triad_err);                                 // | || [C.1.1] RUN_S3B ||
  const enum omnicode_fs_types_status s4 = omni_fs_types_edge_probe();                                               // | || [C.1.1] RUN_S4  ||
  const enum omnicode_fs_types_status s_g =                                                                          // | || [C.1.1] RUN_MG1 ||
      omni_fs_types_t4_meet(s1, omni_fs_types_t4_meet(s2, s4));                                                      // | || [C.1.1] RUN_MG2 ||
  const enum omnicode_fs_types_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                 // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_fs_types_macro_from_ground(s_g), OMNI_FS_TYPES_CPI_TRIP);                                          // | || [C.1.1] RUN_MC2 ||
  const enum omnicode_fs_types_status final_st = OMNI_CATCH_OR(                                                      // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_fs_types_t4_meet(omni_fs_types_cpi_to_si(macro_cpi), s3), OMNI_FS_TYPES_HALT);                     // | || [C.1.1] TWIN_M2 ||
  uint16_t card_err = 0U;                                                                                            // | || [C.1.1] VAR_ER  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  if (out_card == OMNI_NULL) { return omni_fs_types_t4_meet(final_st, OMNI_FS_TYPES_ROLLBACK); }                     // | || [C.1.1] NUL_IF  ||
  if (up_ok && (final_st >= OMNI_FS_TYPES_AWAIT)) {                                                                  // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_FS_TYPES_CUMULATIVE_MASK;                                                             // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  if (!up_ok) { card_err = (uint16_t)OMNI_FS_TYPES_ERR_WX_OR_LOCK; }                                                 // | || [C.1.1] ER_UP   ||
  else if (final_st == OMNI_FS_TYPES_PROCEED) { card_err = 0U; }                                                     // | || [C.1.1] ER_OK   ||
  else if (triad_err != 0U) { card_err = triad_err; }                                                                // | || [C.1.1] ER_TD   ||
  else if (final_st == OMNI_FS_TYPES_AWAIT) { card_err = (uint16_t)OMNI_FS_TYPES_ERR_AWAIT_HOLD; }                   // | || [C.1.1] ER_AW   ||
  else { card_err = (uint16_t)OMNI_FS_TYPES_ERR_WX_OR_LOCK; }                                                        // | || [C.1.1] ER_EL   ||
  out_card->interface_rev = (uint32_t)OMNI_FS_TYPES_INTERFACE_REV;                                                   // | || [C.1.1] ST_REV  ||
  out_card->max_open_fds = (uint16_t)res_cfg.max_open_fds;                                                           // | || [C.1.1] ST_FDS  ||
  out_card->last_err = card_err;                                                                                     // | || [C.1.1] ST_ERR  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->max_mounts = res_cfg.max_mounts;                                                                         // | || [C.1.1] ST_MNT  ||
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
/** @brief Populate Leaf 0 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0x01 baton. */                    // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_fs_types_status omni_fs_types_flight_card_from(                           // | || [C.1.1] FN_FC1  ||
    const omnicode_fs_types_cfg_t *cfg, omnicode_fs_types_source_t caller_src,                                       // | || [C.1.1] FN_FC2  ||
    omnicode_fs_types_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_FC3  ||
  return omni_fs_types_flight_card_resolved_(                                                                        // | || [C.1.1] FCF_D0  ||
      cfg, caller_src, (omnicode_fs_types_cfg_t *)OMNI_NULL,                                                         // | || [C.1.1] FCF_D1  ||
      (omnicode_fs_types_source_t *)OMNI_NULL, out_card);                                                          // ==| || [C.1.1] FCF_D2  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Populate Leaf 0 20B Flight Card using default SRC_DATA provenance. */                                     // | || [C.1.1] DOC_FC2 ||
OMNI_NODISCARD static inline enum omnicode_fs_types_status omni_fs_types_flight_card(                                // | || [C.1.1] FN_FCW1 ||
    const omnicode_fs_types_cfg_t *cfg,                                                                              // | || [C.1.1] FN_FCW2 ||
    omnicode_fs_types_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_FCW3 ||
  return omni_fs_types_flight_card_from(cfg, OMNI_FS_TYPES_SRC_DATA, out_card);                                    // ==| || [C.1.1] FCW_RET ||
}                                                                                                                    // | || [C.1.1] END_FCW ||
/** @brief Sandwich-Effect closing gate with explicit 2-bit provenance & Null-Sink Dominance. */                     // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_fs_types_status omni_fs_types_execute_from(                               // | || [C.1.1] FN_EXF1 ||
    const omnicode_fs_types_cfg_t *cfg, omnicode_fs_types_source_t caller_src,                                       // | || [C.1.1] FN_EXF2 ||
    omnicode_fs_types_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [C.1.1] FN_EXF3 ||
    omnicode_fs_types_source_t *OMNI_RESTRICT out_src,                                                               // | || [C.1.1] FN_EXF4 ||
    omnicode_fs_types_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_EXF5 ||
  omnicode_fs_types_flight_card_t card = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0, 0, 0, 0, 0, 0, 0, 0U};                      // | || [C.1.1] EX_CRD  ||
  omnicode_fs_types_cfg_t res_cfg = omni_fs_types_default_cfg();                                                     // | || [C.1.1] EX_RCF  ||
  omnicode_fs_types_source_t res_src = OMNI_FS_TYPES_SRC_FALLBACK;                                                   // | || [C.1.1] EX_RSR  ||
  const enum omnicode_fs_types_status card_st =                                                                      // | || [C.1.1] EX_BL1  ||
      omni_fs_types_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                               // | || [C.1.1] EX_BL2  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.final_t4 == (int8_t)OMNI_FS_TYPES_HALT);                                             // | || [C.1.1] EX_WHL  ||
    const enum omnicode_fs_types_status final_st =                                                                   // | || [C.1.1] EX_NR1  ||
        omni_fs_types_t4_meet(card_st, OMNI_FS_TYPES_ROLLBACK);                                                      // | || [C.1.1] EX_NR2  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_FS_TYPES_HALT, OMNI_FS_TYPES_ROLLBACK);                     // | || [C.1.1] EX_NM1  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    if (!was_halt) { card.last_err = (uint16_t)OMNI_FS_TYPES_ERR_CFG_CORRIDOR; }                                     // | || [C.1.1] EX_NER  ||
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
OMNI_NODISCARD static inline enum omnicode_fs_types_status omni_fs_types_execute(                                    // | || [C.1.1] FN_EX1  ||
    const omnicode_fs_types_cfg_t *cfg, omnicode_fs_types_cfg_t *OMNI_RESTRICT out_cfg,                              // | || [C.1.1] FN_EX2  ||
    omnicode_fs_types_source_t *OMNI_RESTRICT out_src,                                                               // | || [C.1.1] FN_EX3  ||
    omnicode_fs_types_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_EX4  ||
  return omni_fs_types_execute_from(cfg, OMNI_FS_TYPES_SRC_DATA, out_cfg, out_src, out_card);                      // ==| || [C.1.1] EX_DL   ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 0 Flight Card commits baton 0x01 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_fs_types_is_ready(void) OMNI_NOEXCEPT {                                       // | || [C.1.1] FN_RDY  ||
  const omnicode_fs_types_cfg_t act_cfg = omni_fs_types_default_cfg();                                               // | || [C.1.1] RDY_CF  ||
  omnicode_fs_types_flight_card_t card = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0, 0, 0, 0, 0, 0, 0, 0U};                      // | || [C.1.1] RDY_CD  ||
  const enum omnicode_fs_types_status st = omni_fs_types_flight_card(&act_cfg, &card);                               // | || [C.1.1] RDY_G1  ||
  return (st >= OMNI_FS_TYPES_AWAIT) && (card.commit_ok != 0U)                                                       // | || [C.1.1] RDY_OK1 ||
      && (card.baton_mask == (uint8_t)OMNI_FS_TYPES_CUMULATIVE_MASK);                                              // ==| || [C.1.1] RDY_OK2 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 0 ABI) ]--------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 13 ext, W^X & dual-path ok; baton 0x01 )               | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback/injected config or narrow mode 0386 )  | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> unk ext, FD/mnt OOB, path/cfg 0383..85 )   | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> W^X 0x06 breach, void rev or lock disarm 0381..82 )        | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 0 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives sector.h..fs.h & ASM TUs verifiable Floor 4B Leaf 0 identity & clean C++ extern closure.      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[sector.h, ofd.h, zone.h, fs.h, track_3]             | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 4B Leaf 0 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_FS_TYPES_HEADER_ID "omnicode.track0.bedrock.fs.types.h"                                                 // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 4B Leaf 0 Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_FS_TYPES_SEALED OMNI_U_CONST(1)                                                                       // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x01 strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving every OmniCode file type, W^X wall & dual Track    : || [C.5] HUMAN     ||
// ||   :   path checks out before passing baton 0x01 upward to sector.h.                                               : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating over O(1) Floor 0/2A/2B sealed      : || [C.5] ENGINE    ||
// ||   :   joints, exporting OMNI_FS_TYPES_HEADER_ID/SEALED and closing extern "C" cleanly ahead of fs/sector.h.       : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 13 ext, W^X & dual-path ok, baton 0x01 out.                  : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback/injected config rests cleanly (0386).  : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; unk ext, FD/mnt OOB, path or cfg fault (0383..85).    : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; W^X 0x06 breach, void rev or lock disarm (0381..82).             : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Genesis 31:31 (open:WEB) [C3.175[+-000]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "Jacob answered Laban, "Because I was afraid, for I said, 'Lest you should take your daughters from me      : || [C.5] THIRD_TXT ||
// ||   :    by force.'"                                                                                                : || [C.5] THIRD_TX+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_FS_TYPES_H */
