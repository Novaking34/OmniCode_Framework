// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 4B Leaf 2 OFD1 & Order    | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 64B OFD1, .omni-order DAG & 8 xattrs.    | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 2 ofd.h brief.     | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/fs/ofd.h                           | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.fs.ofd.h                                                                 | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 4B Leaf 2 (64B OFD1 Room, 16B Acyclic .omni-order & 8 Xattrs ABI)        | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_fs_leaf_2                                                                | || [M.2] KIND      ||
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
// || | @system        OmniCode Track 0 Floor 4B VaultFS Passive Storage Substrate (Limb 0x0400, Leaf 2 OFD1/DAG ABI)   | || [M.4] SYSTEM    ||
// || | @role          64B OFD1 Room Descriptor, 16B Acyclic .omni-order Causal Manifest & 8 user.vaultfs.* Xattrs      | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 4B Leaf 2, Baton 0x04 -> 0x07)                          | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | zero_float | zero_libc | c99..c23 + c++11..23 | asm | || [M.5] PROFILE   ||
// || | @scale         O(n) bounded <=32 node DAG walk; 64B OFD1 + 16B Order + 16B Xattr + 8B cfg + 20B Flight Card     | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_fs_ofd | asm_safe                                                   | || [EXT] FORMAT    ||
// || | @width_ladder  64B OFD1 (CRC-32C) | rev=1 | 31102 Verses | 16B .omni-order (<=32 DAG) | 8 user.vaultfs.* Xattrs | || [EXT] LADDER    ||
// || | @envelope      DAG_LOCK | OFD1 0x4F464431 | 31102 Verses | Signet->Xattr | BATON=0x07 | 0x038D..0x0392          | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:fs_ofd subsystems:3 class:c_header floor:4 leaf:2                       | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: fs/sector.h, vault/{types,signet,scripture}.h | out: fs/{zone,fs}.h, track_3 root.ofd        | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Train-track acyclicity: circular, duplicate, or forward `.omni-order` dep -> NULL:HALT 0x038E.| || [M.6] INVAR 2   ||
// || |                3. Scripture ROM rooms pin 31,102 verses; 8 `user.vaultfs.*` xattrs project vault/signet.h 1:1.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Genesis 21:30                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And he said, For these seven ewe lambs shalt thou take of my hand, that they may be a witness unto me,     : || [Z:-1] ANCHOR   ||
// ||   :    that I have digged this well."                                                                             : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Genesis 31:50                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "If you afflict my daughters, or if you take wives besides my daughters, no man is with us; behold, God is  : || [Z:-1] LIGHT    ||
// ||   :    witness between me and you.\""                                                                             : || [Z:-1] LIGHT+   ||
// ||   : @principle     Verify 64-byte OFD1 rooms, acyclic .omni-order DAGs & 8 Flip-the-Stone xattrs                  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:a6973699453945d1a63713f2:413cc94969e03be9d7e26b46ae87f323c3d9b9792a354074      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Seals every room's index card (`root.ofd`), ensures build manifests never tie        : || [M.8] HUMAN     ||
// ||   :     themselves in knots or loops, and projects every file's Block 1 identity badge into 8 clean xattr tags.   : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 4B Leaf 2 (0x04->0x07) dogfooding vault/signet.h and     : || [M.8] ENGINE    ||
// ||   :     vault/scripture.h for 64B OFD1 descriptors, 16B acyclic .omni-order DAGs, 8 xattrs & 0x038D..0x0392.      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 64B OFD1 descriptor, acyclic .omni-order DAG law, 8 xattrs & V2 seal locked; yielding -> Block 2.   : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | OFD1, Order & Xattr Intake        | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 4B Leaf 2 Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 4B Leaf 2 OFD1 & order. | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Leaf 1 + Vault Firewall      : Includes fs/sector.h, vault/{types,signet,scripture}.h & extern "C".  | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, 64B OFD1, rev=1, 31102 verses, 16B order, 8 xattrs, 038D..92.  | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 3 clamped valves & 64B/16B/16B/8B/20B zero-pad PODs.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience OFD/DAG model + verified class=c_header intake seal.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 4B Leaf 2 once-guard closed at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops re-entry cycles across zone.h & fs.h while anchoring clangd to fs/ofd.h.                      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_FS_OFD_H outside !__ASSEMBLER__ for full GAS .S parity.               | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 4B Leaf 2 64B OFD1 Room, Acyclic .omni-order & 8 Xattrs ABI. */                       // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_FS_OFD_H                                                                             // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_FS_OFD_H                                                                           // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Leaf 1 Sector & Floor 2G Vault (Types/Signet/Scripture) Intake Firewall | Z=0 FIREWALL ]---------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls fs/sector.h & vault/{types,signet,scripture}.h (all rank <= 2 + intra-folder) & extern "C".   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG & dogfoods verified 24B Vault Signet + 31,102-verse canon pins.        | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes ASM-safe bases before !__ASSEMBLER__; checks O(1) sealed joints at compile/run time.       | || [O.2] DOC_HOW   ||
#include "bedrock/fs/sector.h"                                                                                       // | || [O.2] FS_SECTOR ||
#include "bedrock/vault/types.h"                                                                                     // | || [O.2] V_TYPES   ||
#include "bedrock/vault/signet.h"                                                                                    // | || [O.2] V_SIGNET  ||
#include "bedrock/vault/scripture.h"                                                                                 // | || [O.2] V_SCRIPT  ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, 64B OFD1, 31102 Verses, 16B Order, 8 Xattrs & 0x038D..92 | Z=0 AXIOMS ]----------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, 64B OFD1, schema_rev=1, 31102 verses, 16B order, 8 xattrs & 0x038D..0x0392.            | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Track 3 `root.ofd` descriptors, acyclic manifests & xattr keys locked to one single source.   | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Leaf 2 constants; O.3.2 mirrors axioms as hoverable enums & fault-probe tokens. | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, OFD1, Canon Verses, Order DAG, Xattr, Error & Baton Pins ]------------ | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 4B Leaf 2 fs/ofd ABI interface revision pin (Rev 5). */                                   // | || [O.3.1] DOC_REV ||
#define OMNI_FS_OFD_INTERFACE_REV OMNI_U_CONST(5)                                                                  // ==| || [PIN] REV=5     ||
#if (OMNI_FS_INTERFACE_REV != OMNI_FS_OFD_INTERFACE_REV)                                                             // | || [O.3.1] CLM_IRV ||
#error "O.3 OMNI_FS_INTERFACE_REV diverged from OMNI_FS_OFD_INTERFACE_REV (5)"                                       // | || [O.3.1] ERR_IRV ||
#endif                                                                                                               // | || [O.3.1] END_IRV ||
/** @brief Immutable OFD1 schema rev (1), 31102 canonical verses & child cap corridor [1..255]. */                   // | || [O.3.1] DOC_OFD ||
#define OMNI_FS_OFD_SCHEMA_REV_ABS OMNI_U_CONST(1)                                                                 // ==| || [PIN] SCH_1     ||
#define OMNI_FS_OFD_CANON_VERSES_ABS OMNI_U_CONST(31102)                                                           // ==| || [PIN] VRS_31102 ||
#if (OMNI_FS_OFD_CANON_VERSES_ABS != OMNI_VAULT_SCRIPTURE_CANON_VERSES_ABS)                                          // | || [O.3.1] CLM_VRS ||
#error "O.3 OMNI_FS_OFD_CANON_VERSES_ABS diverged from vault/scripture.h (31102)"                                    // | || [O.3.1] ERR_VRS ||
#endif                                                                                                               // | || [O.3.1] END_VRS ||
#define OMNI_FS_OFD_MAX_CHILDREN_MIN_ABS OMNI_U_CONST(1)                                                             // | || [PIN] CHD_MN1   ||
#define OMNI_FS_OFD_MAX_CHILDREN_MAX_ABS OMNI_U_CONST(255)                                                           // | || [PIN] CHD_MX255 ||
#define OMNI_FS_OFD_MAX_CHILDREN_DEF OMNI_U_CONST(64)                                                              // ==| || [PIN] CHD_DEF64 ||
/** @brief Immutable OFD1 flag bits (0x01 SCRIPTURE_ROM | 0x02 SEAL_V2_OK | 0x04 WX_SAFE). */                        // | || [O.3.1] DOC_FLG ||
#define OMNI_FS_OFD_FLAG_SCRIPTURE_ROM OMNI_U_CONST(0x01)                                                            // | || [PIN] FL_SCR    ||
#define OMNI_FS_OFD_FLAG_SEAL_V2_OK OMNI_U_CONST(0x02)                                                               // | || [PIN] FL_V2     ||
#define OMNI_FS_OFD_FLAG_WX_SAFE OMNI_U_CONST(0x04)                                                                  // | || [PIN] FL_WX     ||
#define OMNI_FS_OFD_FLAG_MASK OMNI_U_CONST(0x07)                                                                     // | || [PIN] FL_MSK    ||
#define OMNI_FS_OFD_SCRIPTURE_TRACK OMNI_U_CONST(3)                                                                  // | || [PIN] TRK_SCR3  ||
/** @brief Exact ABI POD byte sizes & cardinalities (64B OFD1, 16B order <=32, 8 xattrs). */                         // | || [O.3.1] DOC_SZ  ||
#define OMNI_FS_OFD_DESC_BYTES OMNI_U_CONST(64)                                                                    // ==| || [PIN] OFD_64B   ||
#define OMNI_FS_OFD_CRC_OFFSET OMNI_U_CONST(60)                                                                      // | || [PIN] CRC_OFF60 ||
#define OMNI_FS_ORDER_ENTRY_BYTES OMNI_U_CONST(16)                                                                 // ==| || [PIN] ORD_16B   ||
#define OMNI_FS_ORDER_MAX_NODES OMNI_U_CONST(32)                                                                     // | || [PIN] ORD_32    ||
#define OMNI_FS_XATTR_COUNT_ABS OMNI_U_CONST(8)                                                                    // ==| || [PIN] XAT_8     ||
#define OMNI_FS_XATTR_ALL_MASK OMNI_U_CONST(0xFF)                                                                    // | || [PIN] XAT_FF    ||
#define OMNI_FS_XATTR_SUMMARY_BYTES OMNI_U_CONST(16)                                                                 // | || [PIN] XSM_16B   ||
#define OMNI_FS_OFD_CFG_BYTES OMNI_U_CONST(8)                                                                        // | || [PIN] CFG_8B    ||
#define OMNI_FS_OFD_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                               // | || [PIN] FC_20B    ||
/** @brief Leaf 2 mode lane bits (0x01 DESC | 0x02 ORDER | 0x04 XATTR | 0x08 DAG_LOCK). */                           // | || [O.3.1] DOC_MOD ||
#define OMNI_FS_OFD_MODE_DESC OMNI_U_CONST(0x01)                                                                     // | || [PIN] M_DESC    ||
#define OMNI_FS_OFD_MODE_ORDER OMNI_U_CONST(0x02)                                                                    // | || [PIN] M_ORDER   ||
#define OMNI_FS_OFD_MODE_XATTR OMNI_U_CONST(0x04)                                                                    // | || [PIN] M_XATTR   ||
#define OMNI_FS_OFD_MODE_DAG_LOCK OMNI_U_CONST(0x08)                                                               // ==| || [PIN] DAG_LK    ||
#define OMNI_FS_OFD_MODE_ALL OMNI_U_CONST(0x0F)                                                                    // ==| || [PIN] MODE_0F   ||
/** @brief Floor 4B Leaf 2 DAG bit & cumulative baton mask (0x04 -> 0x07 = types|sector|ofd). */                     // | || [O.3.1] DOC_BT  ||
#define OMNI_FS_OFD_LEAF_BIT OMNI_U_CONST(0x04)                                                                      // | || [PIN] LEAF_04   ||
#define OMNI_FS_OFD_BATON_BIT OMNI_FS_OFD_LEAF_BIT                                                                 // ==| || [PIN] BATON_04  ||
#define OMNI_FS_OFD_UPSTREAM_MASK OMNI_U_CONST(0x03)                                                                 // | || [PIN] UP_03     ||
#define OMNI_FS_OFD_CUMULATIVE_MASK OMNI_U_CONST(0x07)                                                             // ==| || [PIN] CUMUL_07  ||
#define OMNI_FS_OFD_BATON_MASK OMNI_FS_OFD_CUMULATIVE_MASK                                                           // | || [PIN] BMASK_07  ||
/** @brief Exact Rank-0 error codes for bedrock/fs/ofd.h (0x038D..0x0392). */                                        // | || [O.3.1] DOC_EC  ||
#define OMNI_FS_OFD_ERR_VOID_REV OMNI_U_CONST(0x038D)                                                                // | || [ERR] 0x038D    ||
#define OMNI_FS_OFD_ERR_CYCLE_OR_LOCK OMNI_U_CONST(0x038E)                                                           // | || [ERR] 0x038E    ||
#define OMNI_FS_OFD_ERR_MAGIC_OR_SCHEMA OMNI_U_CONST(0x038F)                                                         // | || [ERR] 0x038F    ||
#define OMNI_FS_OFD_ERR_XATTR_SEAL OMNI_U_CONST(0x0390)                                                              // | || [ERR] 0x0390    ||
#define OMNI_FS_OFD_ERR_CFG_CORRIDOR OMNI_U_CONST(0x0391)                                                            // | || [ERR] 0x0391    ||
#define OMNI_FS_OFD_ERR_AWAIT_HOLD OMNI_U_CONST(0x0392)                                                              // | || [ERR] 0x0392    ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors & Fault-Probe Tokens (!__ASSEMBLER__) ]-----------------------------------  | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 4B Leaf 2 axioms for IDE tooling. */                             // | || [O.3.2] DOC_AX  ||
enum omnicode_fs_ofd_axioms {                                                                                        // | || [O.3.2] EN_AX   ||
  OMNI_FS_OFD_AXIOM_REV = 5,         /**< Immutable Rev 5 Leaf 2 ABI version pin. */                                 // | || [AX] REV=5      ||
  OMNI_FS_OFD_AXIOM_SCHEMA = 1,      /**< Immutable OFD1 schema revision (1). */                                     // | || [AX] SCH=1      ||
  OMNI_FS_OFD_AXIOM_VERSES = 31102,  /**< Immutable Track 3 Scripture ROM canon verses. */                           // | || [AX] VRS=31102  ||
  OMNI_FS_OFD_AXIOM_DESC_B = 64,     /**< Fixed 64B omnicode_fs_ofd_desc_t POD size. */                              // | || [AX] OFD=64     ||
  OMNI_FS_OFD_AXIOM_ORD_B = 16,      /**< Fixed 16B omnicode_fs_order_entry_t POD size. */                           // | || [AX] ORD=16     ||
  OMNI_FS_OFD_AXIOM_XAT_CNT = 8,     /**< Canonical Flip-the-Stone user.vaultfs.* xattrs. */                         // | || [AX] XAT=8      ||
  OMNI_FS_OFD_AXIOM_CFG_B = 8,       /**< Fixed 8B Leaf 2 policy POD size. */                                        // | || [AX] CFG=8      ||
  OMNI_FS_OFD_AXIOM_FC_B = 20,       /**< Fixed 20B Leaf 2 Flight Card size. */                                      // | || [AX] FC=20      ||
  OMNI_FS_OFD_AXIOM_BATON = 0x07     /**< Cumulative Floor 4B Leaf 0..2 baton (0x07). */                             // | || [AX] BATON=0X07 ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Fault-probe tokens for Section 2 never-fail tests (0x038D..0x0392). */                                    // | || [O.3.2] DOC_FP  ||
#define OMNI_FS_OFD_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                      // | || [PIN] VOID_16   ||
#define OMNI_FS_OFD_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                            // | || [PIN] VOID_0    ||
#define OMNI_FS_OFD_POISON_NO_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                     // | || [PIN] NO_LK     ||
#define OMNI_FS_OFD_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                      // | || [PIN] NRW_0B    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Clamps & Fixed 64B/16B/8B/20B OFD PODs | Z=0 FALLBACK ]-----------------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 3 Leaf 2 valves & defines 64B/16B/16B/8B/20B zero-pad PODs.     | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps mode_mask, max_children [1..255] & require_xattr_seal [0..1] bound to bedrock_config.toml.    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps valves; O.4.3 defines provenance, status & fixed-width PODs.      | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 2 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_FS_OFD_HAS_GEN_CONFIG 1                                                                                 // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_FS_OFD_HAS_GEN_CONFIG                                                                                   // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_FS_OFD_HAS_GEN_CONFIG 0                                                                                 // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#if !defined(OMNI_FS_OFD_DEF_MODE_MASK) && defined(OMNI_FS_OFD_DEF_MODE_HEX)                                         // | || [O.4.1] BR_HEX  ||
#define OMNI_FS_OFD_DEF_MODE_MASK OMNI_FS_OFD_DEF_MODE_HEX                                                           // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if (OMNI_FS_OFD_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                            // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_FS_OFD_CFG_INJECTED 1                                                                                   // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_FS_OFD_DEF_MODE_MASK) || defined(OMNI_FS_OFD_MAX_CHILDREN)                                        // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or MAX_CHILDREN override was set. */                     // | || [O.4.1] DOC_IN2 ||
#define OMNI_FS_OFD_CFG_INJECTED 1                                                                                   // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_FS_OFD_REQUIRE_XATTR_SEAL) || (OMNI_FS_SECTOR_CFG_INJECTED > 0)                                   // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D REQUIRE_XATTR_SEAL or Leaf 1 override was set. */                      // | || [O.4.1] DOC_IN3 ||
#define OMNI_FS_OFD_CFG_INJECTED 1                                                                                   // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 fallback defaults apply. */                            // | || [O.4.1] DOC_IN0 ||
#define OMNI_FS_OFD_CFG_INJECTED 0                                                                                   // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined OFD Policy Valves & Immutable O.3 Axiom Clamps ]--------------------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_FS_OFD_DEF_MODE_MASK                                                                                    // | || [O.4.2] IF_MOD  ||
#define OMNI_FS_OFD_DEF_MODE_MASK OMNI_FS_OFD_MODE_ALL                                                               // | || [DFLT] MOD=0X0F ||
#endif                                                                                                               // | || [O.4.2] END_MOD ||
#ifndef OMNI_FS_OFD_MAX_CHILDREN                                                                                     // | || [O.4.2] IF_CHD  ||
#define OMNI_FS_OFD_MAX_CHILDREN OMNI_FS_OFD_MAX_CHILDREN_DEF                                                        // | || [DFLT] CHD=64   ||
#endif                                                                                                               // | || [O.4.2] END_CHD ||
#ifndef OMNI_FS_OFD_REQUIRE_XATTR_SEAL                                                                               // | || [O.4.2] IF_XAT  ||
#define OMNI_FS_OFD_REQUIRE_XATTR_SEAL OMNI_U_CONST(1)                                                               // | || [DFLT] XAT=1    ||
#endif                                                                                                               // | || [O.4.2] END_XAT ||
#if (OMNI_FS_OFD_DEF_MODE_MASK > OMNI_FS_OFD_MODE_ALL)                                                               // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_FS_OFD_DEF_MODE_MASK breached O.3 4-bit ceiling (0x0F)"                                             // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_FS_OFD_DEF_MODE_MASK & OMNI_FS_OFD_MODE_DAG_LOCK) == 0U)                                                  // | || [O.4.2] CLM_MLK ||
#error "O.4 OMNI_FS_OFD_DEF_MODE_MASK disarmed mandatory bit 3 DAG_LOCK (0x08)"                                      // | || [O.4.2] ERR_MLK ||
#endif                                                                                                               // | || [O.4.2] END_CML ||
#if (OMNI_FS_OFD_MAX_CHILDREN < OMNI_FS_OFD_MAX_CHILDREN_MIN_ABS)                                                    // | || [O.4.2] CLM_CL  ||
#error "O.4 OMNI_FS_OFD_MAX_CHILDREN fell below O.3 floor (1)"                                                       // | || [O.4.2] ERR_CL  ||
#endif                                                                                                               // | || [O.4.2] END_CCL ||
#if (OMNI_FS_OFD_MAX_CHILDREN > OMNI_FS_OFD_MAX_CHILDREN_MAX_ABS)                                                    // | || [O.4.2] CLM_CH  ||
#error "O.4 OMNI_FS_OFD_MAX_CHILDREN exceeded O.3 ceiling (255)"                                                     // | || [O.4.2] ERR_CH  ||
#endif                                                                                                               // | || [O.4.2] END_CCH ||
#if (OMNI_FS_OFD_REQUIRE_XATTR_SEAL > 1U)                                                                            // | || [O.4.2] CLM_XAT ||
#error "O.4 OMNI_FS_OFD_REQUIRE_XATTR_SEAL must lie in [0..1]"                                                       // | || [O.4.2] ERR_XAT ||
#endif                                                                                                               // | || [O.4.2] END_CXT ||
// || | ---[ O.4.3: Twin-Rail Enums & Portable Zero-Pad 64B/16B/16B/8B/20B OFD PODs ]---------------------------------- | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Orthogonal 2-bit provenance bitmask (FALLBACK=0, CONFIG=1, DATA=2, CONFIG_DATA=3). */                     // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_fs_ofd_source OMNI_ENUM_U32 {                                                                  // | || [O.4.3] EN_SRC  ||
  OMNI_FS_OFD_SRC_FALLBACK = 0,    /**< Pure O.4.2 survival fallback (0:AWAIT). */                                   // | || [O.4.3] SRC_FLB ||
  OMNI_FS_OFD_SRC_CONFIG = 1,      /**< Config bit: header/-D or config/ (0:AWAIT). */                               // | || [O.4.3] SRC_CFG ||
  OMNI_FS_OFD_SRC_DATA = 2,        /**< Data bit: caller or data/abi/ payload. */                                    // | || [O.4.3] SRC_DAT ||
  OMNI_FS_OFD_SRC_CONFIG_DATA = 3  /**< Combined CONFIG|DATA overlay (0:AWAIT). */                                   // | || [O.4.3] SRC_CFD ||
} omnicode_fs_ofd_source_t;                                                                                          // | || [O.4.3] END_SRC ||
/** @brief Quad-state -SI control status for Floor 4B Leaf 2 fs/ofd (+1/0/-1/-2). */                                 // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_fs_ofd_status {                                                                                // | || [O.4.3] EN_ST   ||
  OMNI_FS_OFD_PROCEED = 1,   /**< +1:PROCEED: OFD1 room, acyclic order or xattrs valid. */                           // | || [+1] PROCEED    ||
  OMNI_FS_OFD_AWAIT = 0,     /**< 0:AWAIT: Fallback, empty room standby or narrow (0x0392). */                       // | || [0] AWAIT       ||
  OMNI_FS_OFD_ROLLBACK = -1, /**< -1:ROLLBACK: Bad magic/schema, xattr drift or cfg (8F..91). */                     // | || [-1] ROLLBACK   ||
  OMNI_FS_OFD_HALT = -2      /**< NULL:HALT (-2): Void rev, DAG cycle or CRC breach (8D..8E). */                     // | || [NULL] HALT     ||
} omnicode_fs_ofd_status_t;                                                                                          // | || [O.4.3] END_ST  ||
/** @brief Quad-state CPI- perceptual clarity rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                   // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_fs_ofd_cpi_signal {                                                                            // | || [O.4.3] EN_CPI  ||
  OMNI_FS_OFD_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed OFD1 & acyclic DAG ground. */                              // | || [+1] CPI_CLEAR  ||
  OMNI_FS_OFD_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on empty room or narrow mode. */                          // | || [0] CPI_CATCH   ||
  OMNI_FS_OFD_CPI_THROW = -1, /**< -1:THROW: Kinetic throw on bad magic/schema or xattr drift. */                    // | || [-1] CPI_THROW  ||
  OMNI_FS_OFD_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed breaker on DAG cycle/CRC/void. */                     // | || [NULL] CPI_TRIP ||
} omnicode_fs_ofd_cpi_signal_t;                                                                                      // | || [O.4.3] END_CPI ||
/** @brief Portable 64B binary `"OFD1"` room descriptor POD (8B align, 0 pad, CRC-32C @60). */                       // | || [O.4.3] DOC_OD  ||
typedef struct omnicode_fs_ofd_desc {                                                                                // | || [O.4.3] STR_OD  ||
  uint64_t content_hash64;    /**< FNV-1a64 digest of room contents (bytes 0..7). */                                 // | || [POD] OD_H64    ||
  uint64_t created_epoch_s;   /**< Creation Unix UTC epoch seconds (bytes 8..15). */                                 // | || [POD] OD_CRT    ||
  uint64_t updated_epoch_s;   /**< Last update Unix UTC epoch seconds (bytes 16..23). */                             // | || [POD] OD_UPD    ||
  uint32_t magic;             /**< ASCII magic "OFD1" = 0x4F464431 (bytes 24..27). */                                // | || [POD] OD_MAG    ||
  uint32_t room_id_hash32;    /**< FNV-1a32 tag over room `@id` (bytes 28..31). */                                   // | || [POD] OD_RID    ||
  uint32_t canon_verses;      /**< 31102 for Scripture ROM rooms, 0 otherwise (bytes 32..35). */                     // | || [POD] OD_VRS    ||
  uint32_t child_count;       /**< Active child entries in room (bytes 36..39). */                                   // | || [POD] OD_CHD    ||
  uint32_t total_records;     /**< Total indexed records in room (bytes 40..43). */                                  // | || [POD] OD_REC    ||
  uint16_t schema_rev;        /**< OFD1 schema revision pinned at 1 (bytes 44..45). */                               // | || [POD] OD_SRV    ||
  uint16_t interface_rev;     /**< Interface revision pinned at 5 (bytes 46..47). */                                 // | || [POD] OD_IRV    ||
  uint8_t track_num;          /**< Sovereign Track index in [0..7] (byte 48). */                                     // | || [POD] OD_TRK    ||
  int8_t t4_zone_state;       /**< Room T4 zone state in [-2..+1] (byte 49). */                                      // | || [POD] OD_ZON    ||
  uint8_t xattr_mask;         /**< Projected 8-bit `user.vaultfs.*` mask (0xFF full, byte 50). */                    // | || [POD] OD_XAT    ||
  uint8_t flags;              /**< Room flags (SCRIPTURE_ROM | SEAL_V2_OK | WX_SAFE, byte 51). */                    // | || [POD] OD_FLG    ||
  uint32_t order_root_hash32; /**< FNV-1a32 hash of room `.omni-order` manifest (bytes 52..55). */                   // | || [POD] OD_ORD    ||
  uint32_t reserved_u32;      /**< Zero-initialized ABI pad word (must stay 0, bytes 56..59). */                     // | || [POD] OD_RSV    ||
  uint32_t crc32c;            /**< Castagnoli CRC-32C over bytes 0..59 (bytes 60..63). */                            // | || [POD] OD_CRC    ||
} omnicode_fs_ofd_desc_t;                                                                                          // ==| || [POD] END_OD    ||
/** @brief Portable 16B `.omni-order` causal DAG entry POD (4B align, 0 pad). */                                     // | || [O.4.3] DOC_OE  ||
typedef struct omnicode_fs_order_entry {                                                                             // | || [O.4.3] STR_OE  ||
  uint32_t name_hash32; /**< FNV-1a32 tag over entry filename (bytes 0..3). */                                       // | || [POD] OE_NM     ||
  uint32_t dep_mask32;  /**< Prerequisite node bitmask (must be subset of seen, bytes 4..7). */                      // | || [POD] OE_DEP    ||
  uint16_t step_rank;   /**< Monotonic causal ladder rank (non-decreasing, bytes 8..9). */                           // | || [POD] OE_RNK    ||
  uint8_t node_idx;     /**< Unique node bit index in [0..31] (byte 10). */                                          // | || [POD] OE_IDX    ||
  uint8_t ext_id;       /**< Sovereign extension ID in [1..13] (byte 11). */                                         // | || [POD] OE_EXT    ||
  uint32_t flags;       /**< Reserved entry flags (must stay 0, bytes 12..15). */                                    // | || [POD] OE_FLG    ||
} omnicode_fs_order_entry_t;                                                                                       // ==| || [POD] END_OE    ||
/** @brief Portable 16B projected `user.vaultfs.*` Flip-the-Stone xattr summary POD (4B align). */                   // | || [O.4.3] DOC_XS  ||
typedef struct omnicode_fs_xattr_summary {                                                                           // | || [O.4.3] STR_XS  ||
  uint32_t id_hash32;   /**< Projected FNV-1a32 tag from vault/signet.h `@id` (bytes 0..3). */                       // | || [POD] XS_ID     ||
  uint32_t ofd_hash32;  /**< Parent room OFD1 CRC/hash binding (bytes 4..7). */                                      // | || [POD] XS_OFD    ||
  uint8_t tag_mask;     /**< 8-bit `user.vaultfs.*` projected key presence mask (byte 8). */                         // | || [POD] XS_MSK    ||
  uint8_t seal_version; /**< Projected ALGO-02 seal version (must equal 2, byte 9). */                               // | || [POD] XS_SV2    ||
  uint8_t wx_safe;      /**< Projected W^X safety bit (0 or 1, byte 10). */                                          // | || [POD] XS_WX     ||
  int8_t t4_zone;       /**< Projected T4 zone state in [-2..+1] (byte 11). */                                       // | || [POD] XS_ZON    ||
  uint32_t reserved;    /**< Zero-initialized ABI tail (must stay 0, bytes 12..15). */                               // | || [POD] XS_RSV    ||
} omnicode_fs_xattr_summary_t;                                                                                     // ==| || [POD] END_XS    ||
/** @brief Stack-only 8B POD Leaf 2 fs/ofd policy card (2B align, 0 pad). */                                         // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_fs_ofd_cfg {                                                                                 // | || [O.4.3] STR_CFG ||
  uint16_t interface_rev;     /**< Interface rev pinned at 5 (bytes 0..1). */                                        // | || [POD] REV       ||
  uint8_t mode_mask;          /**< Mode lane mask (0x08..0x0F; bit 3 DAG_LOCK, byte 2). */                           // | || [POD] MODE_MSK  ||
  uint8_t max_children;       /**< Max room children in [1..255] (default 64, byte 3). */                            // | || [POD] MAX_CHD   ||
  uint8_t require_xattr_seal; /**< Require full 8-xattr projection [0..1] (default 1, byte 4). */                    // | || [POD] REQ_XAT   ||
  uint8_t schema_rev;         /**< Required OFD1 schema rev pinned at 1 (byte 5). */                                 // | || [POD] SCH_REV   ||
  uint8_t reserved[2];        /**< Zero-initialized ABI pad bytes (must stay 0, bytes 6..7). */                      // | || [POD] PAD_ZERO  ||
} omnicode_fs_ofd_cfg_t;                                                                                           // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 2 posture & 0x07 baton. */                                   // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_fs_ofd_flight_card {                                                                         // | || [O.4.3] STR_FC  ||
  uint32_t interface_rev; /**< Interface rev pinned to 5 (bytes 0..3). */                                            // | || [FC] REV        ||
  uint16_t max_children;  /**< Resolved room child ceiling (64, bytes 4..5). */                                      // | || [FC] MAX_CHD    ||
  uint16_t last_err;      /**< Diagnostic error code (0 or 0x038D..0x0392, bytes 6..7). */                           // | || [FC] LAST_ERR   ||
  uint8_t mode_mask;      /**< Resolved 4-lane mode mask (0x08..0x0F, byte 8). */                                    // | || [FC] MODE_MSK   ||
  uint8_t upstream_mask;  /**< Verified Leaf 0..1 baton (0x03, byte 9). */                                           // | || [FC] UP_MASK    ||
  uint8_t source;         /**< Provenance omnicode_fs_ofd_source_t (0..3, byte 10). */                               // | || [FC] SOURCE     ||
  uint8_t commit_ok;      /**< Commit gate latch (1 = committed, 0 = refused, byte 11). */                           // | || [FC] COMMIT     ||
  int8_t sec1_verify;     /**< Section 1 Always-Pass T4 signal (byte 12). */                                         // | || [FC] SEC1       ||
  int8_t sec2_validate;   /**< Section 2 Never-Fail T4 signal (byte 13). */                                          // | || [FC] SEC2       ||
  int8_t sec3_triad;      /**< Section 3 Triad Gate T4 signal (byte 14). */                                          // | || [FC] SEC3       ||
  int8_t sec4_emerge;     /**< Section 4 Emergence T4 signal (byte 15). */                                           // | || [FC] SEC4       ||
  int8_t macro_cpi;       /**< Macro CPI- clarity (+1/0/-1/-2, byte 16). */                                          // | || [FC] MACRO_CPI  ||
  int8_t micro_si;        /**< Micro -SI execution control (+1/0/-1/-2, byte 17). */                                 // | || [FC] MICRO_SI   ||
  int8_t final_t4;        /**< Twin-rail composite verdict (byte 18). */                                             // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;     /**< Cumulative Floor 4B baton (0x07 on commit, else 0, byte 19). */                       // | || [FC] BATON_MSK  ||
} omnicode_fs_ofd_flight_card_t;                                                                                   // ==| || [FC] END_FC     ||
/** @brief Internal short aliases for single-line default & fallback policy initializers. */                         // | || [O.4.3] DOC_INI ||
#define OMNI_FO_R ((uint16_t)OMNI_FS_OFD_AXIOM_REV)                                                                  // | || [O.4.3] FO_R    ||
#define OMNI_FO_M ((uint8_t)OMNI_FS_OFD_DEF_MODE_MASK)                                                               // | || [O.4.3] FO_M    ||
#define OMNI_FO_C ((uint8_t)OMNI_FS_OFD_MAX_CHILDREN)                                                                // | || [O.4.3] FO_C    ||
#define OMNI_FO_X ((uint8_t)OMNI_FS_OFD_REQUIRE_XATTR_SEAL)                                                          // | || [O.4.3] FO_X    ||
#define OMNI_FO_S ((uint8_t)OMNI_FS_OFD_SCHEMA_REV_ABS)                                                              // | || [O.4.3] FO_S    ||
#define OMNI_FS_OFD_DEFAULT_CFG {OMNI_FO_R, OMNI_FO_M, OMNI_FO_C, OMNI_FO_X, OMNI_FO_S, {0U, 0U}}                    // | || [O.4.3] DFLT_CF ||
#define OMNI_FO_FM ((uint8_t)OMNI_FS_OFD_MODE_ALL)                                                                   // | || [O.4.3] FO_FM   ||
#define OMNI_FO_FC ((uint8_t)OMNI_FS_OFD_MAX_CHILDREN_DEF)                                                           // | || [O.4.3] FO_FC   ||
#define OMNI_FS_OFD_FALLBACK_CFG {OMNI_FO_R, OMNI_FO_FM, OMNI_FO_FC, 1U, OMNI_FO_S, {0U, 0U}}                        // | || [O.4.3] FLBK_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & O.6: Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - + || [O.5/O.6] Z=-1  ||
// ||   : For Everyday Builders: Seals every room's 64-byte index card, blocks circular build manifests cold, and       : || [O.5] HUMAN     ||
// ||   :   projects Block 1 metadata badges onto 8 standard `user.vaultfs.*` file tags with zero live disk touches.    : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure freestanding Leaf 2 (0x04->0x07) over fs/sector.h & vault/         : || [O.5] ENGINE    ||
// ||   :   pinning 64B OFD1 CRC-32C rooms, 16B acyclic .omni-order DAGs, 8 xattrs & 0x038D..0x0392 ahead of zone.h.    : || [O.5] ENGINE+   ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | OFD1 Seal, Acyclic Order & 8 Xattrs       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] 64B OFD1 Seal/Verify | [B.2] Order DAG & 8 Xattrs | [B.3] T4 Policy | [B.4] WHY     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header            : Pure header-only Floor 4B Leaf 2 OFD1, acyclic `.omni-order` & xattr ABI.      | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   64B OFD1    : Seals & validates 64B OFD1 room descriptors (magic, rev=1, 31102, CRC-32C).    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> DAG & Xattr : Enforces acyclic `.omni-order` train-track DAG & projects 8 xattr keys.        | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   T4 Policy   : Default/fallback 8B cfg, meet-lattice, CPI<->SI & Null-Sink resolver.          | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY    : Everyday + Systems summary & @body_contract (subsystems=3, no_leak=true).      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] 64B OFD1 Room Descriptor Seal & Validator | Z=0 OFD1 ]----------------------------------------+ || [B.1] OFD1      ||
// || | DOC: WHAT - Seals & validates 64B omnicode_fs_ofd_desc_t (OFD1 magic, rev=1, 31102 canon verses & CRC-32C).     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Rejects malformed room descriptors (0x038F) & traps tampered CRC-32C seals with NULL:HALT (0x038E). | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 checks structural header invariants & computes Castagnoli CRC-32C over bytes 0..59 cleanly.   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: 64B OFD1 Structural Check, CRC-32C Seal & Validator ]---------------------------------------------- | || [B.1.1] OFD_FN  ||
/** @brief Internal structural check for 64B OFD1 descriptor fields before CRC-32C. */                               // | || [B.1.1] DOC_OH  ||
OMNI_NODISCARD static inline enum omnicode_fs_ofd_status omni_fs_ofd_header_ok_(                                     // | || [B.1.1] FN_OH1  ||
    const omnicode_fs_ofd_desc_t *desc, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                             // | || [B.1.1] FN_OH2  ||
  const bool is_scr = (desc != OMNI_NULL)                                                                            // | || [B.1.1] OH_SC1  ||
      && ((desc->flags & (uint8_t)OMNI_FS_OFD_FLAG_SCRIPTURE_ROM) != 0U);                                            // | || [B.1.1] OH_SC2  ||
  if (desc == OMNI_NULL) {                                                                                           // | || [B.1.1] OH_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_OFD_ERR_CFG_CORRIDOR; }                                 // | || [B.1.1] OH_NE   ||
    return OMNI_FS_OFD_ROLLBACK;                                                                                     // | || [B.1.1] OH_NR   ||
  }                                                                                                                  // | || [B.1.1] OH_ENL  ||
  if ((desc->interface_rev == OMNI_FS_OFD_VOID_REV0)                                                                 // | || [B.1.1] OH_VR1  ||
      || (desc->interface_rev == OMNI_FS_OFD_VOID_REV16)) {                                                          // | || [B.1.1] OH_VR2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_OFD_ERR_VOID_REV; }                                     // | || [B.1.1] OH_VE   ||
    return OMNI_FS_OFD_HALT;                                                                                         // | || [B.1.1] OH_VH   ||
  }                                                                                                                  // | || [B.1.1] OH_EVR  ||
  if ((desc->magic != (uint32_t)OMNI_FS_OFD_MAGIC)                                                                   // | || [B.1.1] OH_M1   ||
      || (desc->schema_rev != (uint16_t)OMNI_FS_OFD_SCHEMA_REV_ABS)                                                  // | || [B.1.1] OH_M2   ||
      || (desc->interface_rev != (uint16_t)OMNI_FS_OFD_INTERFACE_REV)                                                // | || [B.1.1] OH_M3   ||
      || (desc->track_num > (uint8_t)OMNI_FS_TRACK_MAX_ABS)                                                          // | || [B.1.1] OH_M4A  ||
      || (desc->t4_zone_state < (int8_t)OMNI_FS_T4_ZONE_MIN_ABS)                                                     // | || [B.1.1] OH_M4B  ||
      || (desc->t4_zone_state > (int8_t)OMNI_FS_T4_ZONE_MAX_ABS)                                                     // | || [B.1.1] OH_M4C  ||
      || ((desc->flags & (uint8_t)(~(uint8_t)OMNI_FS_OFD_FLAG_MASK)) != 0U)                                          // | || [B.1.1] OH_M5   ||
      || (desc->reserved_u32 != 0U)                                                                                  // | || [B.1.1] OH_M6   ||
      || (is_scr && (desc->canon_verses != (uint32_t)OMNI_FS_OFD_CANON_VERSES_ABS))                                  // | || [B.1.1] OH_M7   ||
      || (!is_scr && (desc->canon_verses != 0U))) {                                                                  // | || [B.1.1] OH_M8   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_OFD_ERR_MAGIC_OR_SCHEMA; }                              // | || [B.1.1] OH_ME   ||
    return OMNI_FS_OFD_ROLLBACK;                                                                                     // | || [B.1.1] OH_MR   ||
  }                                                                                                                  // | || [B.1.1] OH_EM   ||
  return OMNI_FS_OFD_PROCEED;                                                                                      // ==| || [B.1.1] OH_OK   ||
}                                                                                                                    // | || [B.1.1] END_OH  ||
/** @brief Seal 64B OFD1 descriptor by computing Castagnoli CRC-32C over bytes 0..59. */                             // | || [B.1.1] DOC_OS  ||
OMNI_NODISCARD static inline enum omnicode_fs_ofd_status omni_fs_ofd_seal(                                           // | || [B.1.1] FN_OS1  ||
    omnicode_fs_ofd_desc_t *OMNI_RESTRICT desc, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                     // | || [B.1.1] FN_OS2  ||
  const enum omnicode_fs_ofd_status hst = omni_fs_ofd_header_ok_(desc, out_err);                                     // | || [B.1.1] OS_CHK  ||
  if (hst != OMNI_FS_OFD_PROCEED) { return hst; }                                                                    // | || [B.1.1] OS_RET  ||
  desc->crc32c = omni_crc32c((const void *)desc, (size_t)OMNI_FS_OFD_CRC_OFFSET);                                    // | || [B.1.1] OS_CRC  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] OS_E0   ||
  return OMNI_FS_OFD_PROCEED;                                                                                      // ==| || [B.1.1] OS_OK   ||
}                                                                                                                    // | || [B.1.1] END_OS  ||
/** @brief Validate 64B OFD1 room descriptor against policy, CRC-32C & xattr seal. */                                // | || [B.1.1] DOC_OV  ||
OMNI_NODISCARD static inline enum omnicode_fs_ofd_status omni_fs_ofd_validate(                                       // | || [B.1.1] FN_OV1  ||
    const omnicode_fs_ofd_desc_t *desc, const omnicode_fs_ofd_cfg_t *cfg,                                            // | || [B.1.1] FN_OV2  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_OV3  ||
  const uint32_t max_ch = (cfg != OMNI_NULL)                                                                         // | || [B.1.1] OV_MC1  ||
      ? (uint32_t)cfg->max_children : (uint32_t)OMNI_FS_OFD_MAX_CHILDREN;                                            // | || [B.1.1] OV_MC2  ||
  const uint8_t req_xat = (cfg != OMNI_NULL)                                                                         // | || [B.1.1] OV_RX1  ||
      ? cfg->require_xattr_seal : (uint8_t)OMNI_FS_OFD_REQUIRE_XATTR_SEAL;                                           // | || [B.1.1] OV_RX2  ||
  const enum omnicode_fs_ofd_status hst = omni_fs_ofd_header_ok_(desc, out_err);                                     // | || [B.1.1] OV_CHK  ||
  uint32_t want = 0U;                                                                                                // | || [B.1.1] OV_WNT  ||
  if (hst != OMNI_FS_OFD_PROCEED) { return hst; }                                                                    // | || [B.1.1] OV_RET  ||
  want = omni_crc32c((const void *)desc, (size_t)OMNI_FS_OFD_CRC_OFFSET);                                            // | || [B.1.1] OV_CRC  ||
  if (want != desc->crc32c) {                                                                                        // | || [B.1.1] OV_CBD  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_OFD_ERR_CYCLE_OR_LOCK; }                                // | || [B.1.1] OV_CBE  ||
    return OMNI_FS_OFD_HALT;                                                                                         // | || [B.1.1] OV_CBH  ||
  }                                                                                                                  // | || [B.1.1] OV_ECBD ||
  if (desc->child_count > max_ch) {                                                                                  // | || [B.1.1] OV_CH   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_OFD_ERR_CFG_CORRIDOR; }                                 // | || [B.1.1] OV_CHE  ||
    return OMNI_FS_OFD_ROLLBACK;                                                                                     // | || [B.1.1] OV_CHR  ||
  }                                                                                                                  // | || [B.1.1] OV_ECH  ||
  if ((req_xat != 0U) && (desc->xattr_mask != (uint8_t)OMNI_FS_XATTR_ALL_MASK)) {                                    // | || [B.1.1] OV_XA   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_OFD_ERR_XATTR_SEAL; }                                   // | || [B.1.1] OV_XAE  ||
    return OMNI_FS_OFD_ROLLBACK;                                                                                     // | || [B.1.1] OV_XAR  ||
  }                                                                                                                  // | || [B.1.1] OV_EXA  ||
  if ((desc->child_count == 0U) && (desc->total_records == 0U)) {                                                    // | || [B.1.1] OV_EMP  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_OFD_ERR_AWAIT_HOLD; }                                   // | || [B.1.1] OV_EME  ||
    return OMNI_FS_OFD_AWAIT;                                                                                        // | || [B.1.1] OV_EMA  ||
  }                                                                                                                  // | || [B.1.1] OV_EEM  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] OV_E0   ||
  return OMNI_FS_OFD_PROCEED;                                                                                      // ==| || [B.1.1] OV_OK   ||
}                                                                                                                    // | || [B.1.1] END_OV  ||
/** @brief Validate 64B VX02 capsule via vault/scripture.h & seal Track 3 +1 ROM OFD1 card. */                       // | || [B.1.1] DOC_BV  ||
OMNI_NODISCARD static inline enum omnicode_fs_ofd_status omni_fs_ofd_bind_vx02_capsule(                              // | || [B.1.1] FN_BV1  ||
    const omnicode_vx02_capsule_hdr_t *cap, uint32_t load_addr, uint64_t content_hash64,                             // | || [B.1.1] FN_BV2  ||
    uint64_t epoch_s, uint32_t room_id_hash32, omnicode_fs_ofd_desc_t *OMNI_RESTRICT out_desc,                       // | || [B.1.1] FN_BV3  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_BV4  ||
  omnicode_fs_ofd_desc_t tmp = {0ULL, 0ULL, 0ULL, 0U, 0U, 0U, 0U, 0U, 0U,                                            // | || [B.1.1] BV_TMP1 ||
      0U, 0U, 0, 0U, 0U, 0U, 0U, 0U};                                                                                // | || [B.1.1] BV_TMP2 ||
  uint16_t serr = 0U;                                                                                                // | || [B.1.1] BV_SER  ||
  enum omnicode_vault_scripture_status vst;                                                                          // | || [B.1.1] BV_VST  ||
  enum omnicode_fs_ofd_status ost;                                                                                   // | || [B.1.1] BV_OST  ||
  if ((cap == OMNI_NULL) || (out_desc == OMNI_NULL)) {                                                               // | || [B.1.1] BV_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_OFD_ERR_CFG_CORRIDOR; }                                 // | || [B.1.1] BV_NE   ||
    return OMNI_FS_OFD_ROLLBACK;                                                                                     // | || [B.1.1] BV_NR   ||
  }                                                                                                                  // | || [B.1.1] BV_ENL  ||
  vst = omni_vault_scripture_validate_capsule(cap, load_addr, &serr);                                                // | || [B.1.1] BV_VAL  ||
  if (vst == OMNI_VAULT_SCRIPTURE_HALT) {                                                                            // | || [B.1.1] BV_HL   ||
    if (out_err != OMNI_NULL) {                                                                                      // | || [B.1.1] BV_HE0  ||
      *out_err = (serr == (uint16_t)OMNI_VAULT_SCRIPTURE_ERR_VOID_REV)                                               // | || [B.1.1] BV_HE1  ||
          ? (uint16_t)OMNI_FS_OFD_ERR_VOID_REV : (uint16_t)OMNI_FS_OFD_ERR_CYCLE_OR_LOCK;                            // | || [B.1.1] BV_HE2  ||
    }                                                                                                                // | || [B.1.1] BV_HE3  ||
    return OMNI_FS_OFD_HALT;                                                                                         // | || [B.1.1] BV_HR   ||
  }                                                                                                                  // | || [B.1.1] BV_EHL  ||
  if (vst != OMNI_VAULT_SCRIPTURE_PROCEED) {                                                                         // | || [B.1.1] BV_RB   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_OFD_ERR_MAGIC_OR_SCHEMA; }                              // | || [B.1.1] BV_RE   ||
    return OMNI_FS_OFD_ROLLBACK;                                                                                     // | || [B.1.1] BV_RR   ||
  }                                                                                                                  // | || [B.1.1] BV_ERB  ||
  tmp.content_hash64 = content_hash64;                                                                               // | || [B.1.1] BV_W1   ||
  tmp.created_epoch_s = epoch_s;                                                                                     // | || [B.1.1] BV_W2   ||
  tmp.updated_epoch_s = epoch_s;                                                                                     // | || [B.1.1] BV_W3   ||
  tmp.magic = (uint32_t)OMNI_FS_OFD_MAGIC;                                                                           // | || [B.1.1] BV_W4   ||
  tmp.room_id_hash32 = room_id_hash32;                                                                               // | || [B.1.1] BV_W5   ||
  tmp.canon_verses = (uint32_t)OMNI_FS_OFD_CANON_VERSES_ABS;                                                         // | || [B.1.1] BV_W6   ||
  tmp.child_count = 1U;                                                                                              // | || [B.1.1] BV_W7   ||
  tmp.total_records = (uint32_t)OMNI_FS_OFD_CANON_VERSES_ABS;                                                        // | || [B.1.1] BV_W8   ||
  tmp.schema_rev = (uint16_t)OMNI_FS_OFD_SCHEMA_REV_ABS;                                                             // | || [B.1.1] BV_W9   ||
  tmp.interface_rev = (uint16_t)OMNI_FS_OFD_INTERFACE_REV;                                                           // | || [B.1.1] BV_W10  ||
  tmp.track_num = (uint8_t)OMNI_FS_OFD_SCRIPTURE_TRACK;                                                              // | || [B.1.1] BV_W11  ||
  tmp.t4_zone_state = (int8_t)OMNI_FS_T4_ZONE_MAX_ABS;                                                               // | || [B.1.1] BV_W12  ||
  tmp.xattr_mask = (uint8_t)OMNI_FS_XATTR_ALL_MASK;                                                                  // | || [B.1.1] BV_W13  ||
  tmp.flags = (uint8_t)(OMNI_FS_OFD_FLAG_SCRIPTURE_ROM | OMNI_FS_OFD_FLAG_SEAL_V2_OK                                 // | || [B.1.1] BV_W14A ||
                        | OMNI_FS_OFD_FLAG_WX_SAFE);                                                                 // | || [B.1.1] BV_W14B ||
  tmp.order_root_hash32 = cap->crc32_guard;                                                                          // | || [B.1.1] BV_W15  ||
  ost = omni_fs_ofd_seal(&tmp, out_err);                                                                             // | || [B.1.1] BV_SL   ||
  if (ost != OMNI_FS_OFD_PROCEED) { return ost; }                                                                    // | || [B.1.1] BV_SLR  ||
  *out_desc = tmp;                                                                                                   // | || [B.1.1] BV_OUT  ||
  return OMNI_FS_OFD_PROCEED;                                                                                      // ==| || [B.1.1] BV_OK   ||
}                                                                                                                    // | || [B.1.1] END_BV  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Acyclic .omni-order Train-Track Validator & 8 user.vaultfs.* Xattrs | Z=0 ORDER_XATTR ]-----+ || [B.2] ORDER     ||
// || | DOC: WHAT - Enforces monotonic acyclic `.omni-order` DAGs & projects 8 `user.vaultfs.*` xattrs from Signet.     | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Circular or forward dependencies cannot move at all (`NULL:HALT 0x038E`); xattrs match Block 1 1:1. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 walks entries checking `(dep_mask32 & ~seen) == 0 && (bit & seen) == 0` & maps signet tags.   | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Acyclic .omni-order Validator, 8 Xattr Key Lookup & Signet Projection ]---------------------------- | || [B.2.1] ORD_FN  ||
/** @brief Validate acyclic `.omni-order` DAG (cycle, dup or forward dep -> NULL:HALT 0x038E). */                    // | || [B.2.1] DOC_OA  ||
OMNI_NODISCARD static inline enum omnicode_fs_ofd_status omni_fs_order_validate_acyclic(                             // | || [B.2.1] FN_OA1  ||
    const omnicode_fs_order_entry_t *entries, size_t count,                                                          // | || [B.2.1] FN_OA2  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_OA3  ||
  uint32_t seen = 0U;                                                                                                // | || [B.2.1] OA_SN   ||
  uint16_t prev_rank = 0U;                                                                                           // | || [B.2.1] OA_PR   ||
  size_t i = 0U;                                                                                                     // | || [B.2.1] OA_I    ||
  if (count == 0U) {                                                                                                 // | || [B.2.1] OA_Z0   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_OFD_ERR_AWAIT_HOLD; }                                   // | || [B.2.1] OA_Z0E  ||
    return OMNI_FS_OFD_AWAIT;                                                                                        // | || [B.2.1] OA_Z0A  ||
  }                                                                                                                  // | || [B.2.1] OA_EZ0  ||
  if ((entries == OMNI_NULL) || (count > (size_t)OMNI_FS_ORDER_MAX_NODES)) {                                         // | || [B.2.1] OA_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_OFD_ERR_CFG_CORRIDOR; }                                 // | || [B.2.1] OA_NLE  ||
    return OMNI_FS_OFD_ROLLBACK;                                                                                     // | || [B.2.1] OA_NLR  ||
  }                                                                                                                  // | || [B.2.1] OA_ENL  ||
  for (i = 0U; i < count; ++i) {                                                                                     // | || [B.2.1] OA_LP   ||
    const omnicode_fs_order_entry_t *const e = &entries[i];                                                          // | || [B.2.1] OA_E    ||
    uint32_t bit = 0U;                                                                                               // | || [B.2.1] OA_BT   ||
    if ((e->node_idx >= (uint8_t)OMNI_FS_ORDER_MAX_NODES) || (e->ext_id == 0U)                                       // | || [B.2.1] OA_BD1  ||
        || (e->ext_id > (uint8_t)OMNI_FS_SOVEREIGN_EXT_COUNT) || (e->flags != 0U)) {                                 // | || [B.2.1] OA_BD2  ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_OFD_ERR_MAGIC_OR_SCHEMA; }                            // | || [B.2.1] OA_BDE  ||
      return OMNI_FS_OFD_ROLLBACK;                                                                                   // | || [B.2.1] OA_BDR  ||
    }                                                                                                                // | || [B.2.1] OA_EBD  ||
    bit = ((uint32_t)1U) << e->node_idx;                                                                             // | || [B.2.1] OA_SH   ||
    if (((bit & seen) != 0U) || ((e->dep_mask32 & bit) != 0U)                                                        // | || [B.2.1] OA_CY1  ||
        || ((e->dep_mask32 & ~seen) != 0U) || ((i > 0U) && (e->step_rank < prev_rank))) {                            // | || [B.2.1] OA_CY2  ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_OFD_ERR_CYCLE_OR_LOCK; }                              // | || [B.2.1] OA_CYE  ||
      return OMNI_FS_OFD_HALT;                                                                                       // | || [B.2.1] OA_CYH  ||
    }                                                                                                                // | || [B.2.1] OA_ECY  ||
    seen |= bit;                                                                                                     // | || [B.2.1] OA_ADD  ||
    prev_rank = e->step_rank;                                                                                        // | || [B.2.1] OA_WRK  ||
  }                                                                                                                  // | || [B.2.1] OA_ELP  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] OA_E0   ||
  return OMNI_FS_OFD_PROCEED;                                                                                      // ==| || [B.2.1] OA_OK   ||
}                                                                                                                    // | || [B.2.1] END_OA  ||
/** @brief Return canonical `user.vaultfs.*` xattr key name for index [0..7], else OMNI_NULL. */                     // | || [B.2.1] DOC_XK  ||
OMNI_NODISCARD static inline const char *omni_fs_xattr_key_name(uint8_t idx) OMNI_NOEXCEPT {                         // | || [B.2.1] FN_XK   ||
  static const char *const k_keys[OMNI_FS_XATTR_COUNT_ABS] = {                                                       // | || [B.2.1] XK_TBL  ||
      "user.vaultfs.id", "user.vaultfs.layer", "user.vaultfs.archetype", "user.vaultfs.ontology",                    // | || [B.2.1] XK_0_3  ||
      "user.vaultfs.wx_safe", "user.vaultfs.seal_v2",                                                                // | || [B.2.1] XK_4_5  ||
      "user.vaultfs.t4_zone", "user.vaultfs.ofd_hash"};                                                              // | || [B.2.1] XK_6_7  ||
  if (idx >= (uint8_t)OMNI_FS_XATTR_COUNT_ABS) { return (const char *)OMNI_NULL; }                                   // | || [B.2.1] XK_OOB  ||
  return k_keys[omni_index_nospec((size_t)idx, (size_t)OMNI_FS_XATTR_COUNT_ABS)];                                  // ==| || [B.2.1] XK_RET  ||
}                                                                                                                    // | || [B.2.1] END_XK  ||
/** @brief Project 24B vault/signet.h pod into 16B 8-xattr Flip-the-Stone summary (0x0390 drift). */                 // | || [B.2.1] DOC_XP  ||
OMNI_NODISCARD static inline enum omnicode_fs_ofd_status omni_fs_xattr_project_from_signet(                          // | || [B.2.1] FN_XP1  ||
    const omnicode_vault_signet_pod_t *sig, uint32_t ofd_hash32, int8_t t4_zone,                                     // | || [B.2.1] FN_XP2  ||
    omnicode_fs_xattr_summary_t *OMNI_RESTRICT out_xattr,                                                            // | || [B.2.1] FN_XP3  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_XP4  ||
  if ((sig == OMNI_NULL) || (out_xattr == OMNI_NULL)) {                                                              // | || [B.2.1] XP_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_OFD_ERR_CFG_CORRIDOR; }                                 // | || [B.2.1] XP_NE   ||
    return OMNI_FS_OFD_ROLLBACK;                                                                                     // | || [B.2.1] XP_NR   ||
  }                                                                                                                  // | || [B.2.1] XP_ENL  ||
  if (((sig->tag_mask & (uint16_t)OMNI_VAULT_SIGNET_CORE_MASK)                                                       // | || [B.2.1] XP_C1   ||
       != (uint16_t)OMNI_VAULT_SIGNET_CORE_MASK)                                                                     // | || [B.2.1] XP_C2   ||
      || (sig->interface_rev != (uint16_t)OMNI_FS_OFD_INTERFACE_REV)                                                 // | || [B.2.1] XP_C3   ||
      || (sig->seal_version != (uint8_t)OMNI_VAULT_SIGNET_SEAL_VER_V2)                                               // | || [B.2.1] XP_C4   ||
      || (sig->flip_stone_ok != 1U) || (sig->wx_safe > 1U)                                                           // | || [B.2.1] XP_C5A  ||
      || (t4_zone < (int8_t)OMNI_FS_T4_ZONE_MIN_ABS)                                                                 // | || [B.2.1] XP_C5B  ||
      || (t4_zone > (int8_t)OMNI_FS_T4_ZONE_MAX_ABS)) {                                                              // | || [B.2.1] XP_C5C  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_OFD_ERR_XATTR_SEAL; }                                   // | || [B.2.1] XP_CE   ||
    return OMNI_FS_OFD_ROLLBACK;                                                                                     // | || [B.2.1] XP_CR   ||
  }                                                                                                                  // | || [B.2.1] XP_EC   ||
  out_xattr->id_hash32 = sig->id_hash32;                                                                             // | || [B.2.1] XP_W1   ||
  out_xattr->ofd_hash32 = ofd_hash32;                                                                                // | || [B.2.1] XP_W2   ||
  out_xattr->tag_mask = (uint8_t)OMNI_FS_XATTR_ALL_MASK;                                                             // | || [B.2.1] XP_W3   ||
  out_xattr->seal_version = sig->seal_version;                                                                       // | || [B.2.1] XP_W4   ||
  out_xattr->wx_safe = sig->wx_safe;                                                                                 // | || [B.2.1] XP_W5   ||
  out_xattr->t4_zone = t4_zone;                                                                                      // | || [B.2.1] XP_W6   ||
  out_xattr->reserved = 0U;                                                                                          // | || [B.2.1] XP_W7   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] XP_E0   ||
  return OMNI_FS_OFD_PROCEED;                                                                                      // ==| || [B.2.1] XP_OK   ||
}                                                                                                                    // | || [B.2.1] END_XP  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Policy Resolver, Provenance Helpers & Twin-Rail Bridges | Z=0 POLICY ]------------------------+ || [B.3] POLICY    ||
// || | DOC: WHAT - Exposes default/fallback cfg, Null-Sink-Dominant resolver & CPI-<->-SI bridges for Leaf 2.          | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK > AWAIT > PROCEED lattice cleanly across Leaf 2 config resolution.         | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 supplies defaults + provenance; B.3.2 validates/resolves 8B policy PODs cleanly.              | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Defaults, Provenance Helpers & Twin-Rail Bridges ]------------------------------------------------- | || [B.3.1] HELPERS ||
/** @brief Return compiled active 8B Leaf 2 fs/ofd policy card. */                                                   // | || [B.3.1] DOC_DC  ||
OMNI_NODISCARD static inline omnicode_fs_ofd_cfg_t omni_fs_ofd_default_cfg(void) OMNI_NOEXCEPT {                     // | || [B.3.1] FN_DC   ||
  const omnicode_fs_ofd_cfg_t c = OMNI_FS_OFD_DEFAULT_CFG;                                                           // | || [B.3.1] DC_C    ||
  return c;                                                                                                        // ==| || [B.3.1] DC_RET  ||
}                                                                                                                    // | || [B.3.1] END_DC  ||
/** @brief Return pure un-overridden 8B Leaf 2 survival fallback policy card. */                                     // | || [B.3.1] DOC_FC  ||
OMNI_NODISCARD static inline omnicode_fs_ofd_cfg_t omni_fs_ofd_fallback_cfg(void) OMNI_NOEXCEPT {                    // | || [B.3.1] FN_FC   ||
  const omnicode_fs_ofd_cfg_t c = OMNI_FS_OFD_FALLBACK_CFG;                                                          // | || [B.3.1] FC_C    ||
  return c;                                                                                                        // ==| || [B.3.1] FC_RET  ||
}                                                                                                                    // | || [B.3.1] END_FC  ||
/** @brief Combine two Leaf 2 T4 statuses via meet-semilattice (-2 < -1 < 0 < +1). */                                // | || [B.3.1] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_fs_ofd_status omni_fs_ofd_t4_meet(                                        // | || [B.3.1] FN_MT   ||
    enum omnicode_fs_ofd_status a, enum omnicode_fs_ofd_status b) OMNI_NOEXCEPT {                                    // | || [B.3.1] ARG_MT  ||
  return OMNI_CATCH_OR(a < b, a, b);                                                                               // ==| || [B.3.1] MT_RET  ||
}                                                                                                                    // | || [B.3.1] END_MT  ||
/** @brief Project Macro CPI- signal onto Micro -SI control floor. */                                                // | || [B.3.1] DOC_CS  ||
OMNI_NODISCARD static inline enum omnicode_fs_ofd_status omni_fs_ofd_cpi_to_si(                                      // | || [B.3.1] FN_CS   ||
    enum omnicode_fs_ofd_cpi_signal cpi) OMNI_NOEXCEPT {                                                             // | || [B.3.1] ARG_CS  ||
  if (cpi == OMNI_FS_OFD_CPI_TRIP) { return OMNI_FS_OFD_HALT; }                                                      // | || [B.3.1] CS_TRP  ||
  if (cpi == OMNI_FS_OFD_CPI_THROW) { return OMNI_FS_OFD_ROLLBACK; }                                                 // | || [B.3.1] CS_THW  ||
  if (cpi == OMNI_FS_OFD_CPI_CATCH) { return OMNI_FS_OFD_AWAIT; }                                                    // | || [B.3.1] CS_CAT  ||
  return OMNI_FS_OFD_PROCEED;                                                                                      // ==| || [B.3.1] CS_CLR  ||
}                                                                                                                    // | || [B.3.1] END_CS  ||
/** @brief Derive Macro CPI- ground clarity from section ground status + config provenance. */                       // | || [B.3.1] DOC_MG  ||
OMNI_NODISCARD static inline enum omnicode_fs_ofd_cpi_signal                                                         // | || [B.3.1] FN_MG0  ||
omni_fs_ofd_macro_from_ground(enum omnicode_fs_ofd_status ground) OMNI_NOEXCEPT {                                    // | || [B.3.1] FN_MG   ||
  if (ground == OMNI_FS_OFD_HALT) { return OMNI_FS_OFD_CPI_TRIP; }                                                   // | || [B.3.1] MG_HLT  ||
  if (ground == OMNI_FS_OFD_ROLLBACK) { return OMNI_FS_OFD_CPI_THROW; }                                              // | || [B.3.1] MG_RBK  ||
  if ((ground == OMNI_FS_OFD_AWAIT) || (OMNI_FS_OFD_CFG_INJECTED > 0)) {                                             // | || [B.3.1] MG_CAT  ||
    return OMNI_FS_OFD_CPI_CATCH;                                                                                    // | || [B.3.1] MG_CR   ||
  }                                                                                                                  // | || [B.3.1] MG_EC   ||
  return OMNI_FS_OFD_CPI_CLEAR;                                                                                    // ==| || [B.3.1] MG_OK   ||
}                                                                                                                    // | || [B.3.1] END_MG  ||
/** @brief Provenance tag classifiers (valid, fallback, config bit, data bit). */                                    // | || [B.3.1] DOC_PR  ||
OMNI_NODISCARD static inline bool omni_fs_ofd_source_is_valid(                                                       // | || [B.3.1] FN_SV   ||
    omnicode_fs_ofd_source_t s) OMNI_NOEXCEPT {                                                                      // | || [B.3.1] ARG_SV  ||
  return (unsigned int)s <= (unsigned int)OMNI_FS_OFD_SRC_CONFIG_DATA;                                             // ==| || [B.3.1] SV_RET  ||
}                                                                                                                    // | || [B.3.1] END_SV  ||
OMNI_NODISCARD static inline bool omni_fs_ofd_source_is_fallback(                                                    // | || [B.3.1] FN_SF   ||
    omnicode_fs_ofd_source_t s) OMNI_NOEXCEPT { return s == OMNI_FS_OFD_SRC_FALLBACK; }                              // | || [B.3.1] SF_RET  ||
OMNI_NODISCARD static inline bool omni_fs_ofd_source_has_config(                                                     // | || [B.3.1] FN_SC   ||
    omnicode_fs_ofd_source_t s) OMNI_NOEXCEPT {                                                                      // | || [B.3.1] ARG_SC  ||
  return omni_fs_ofd_source_is_valid(s) && (((unsigned int)s & 1U) != 0U);                                         // ==| || [B.3.1] SC_RET  ||
}                                                                                                                    // | || [B.3.1] END_SC  ||
OMNI_NODISCARD static inline bool omni_fs_ofd_source_has_data(                                                       // | || [B.3.1] FN_SD   ||
    omnicode_fs_ofd_source_t s) OMNI_NOEXCEPT {                                                                      // | || [B.3.1] ARG_SD  ||
  return (s == OMNI_FS_OFD_SRC_DATA) || (s == OMNI_FS_OFD_SRC_CONFIG_DATA);                                        // ==| || [B.3.1] SD_RET  ||
}                                                                                                                    // | || [B.3.1] END_SD  ||
// || | ---[ B.3.2: 8B Policy Validator & Null-Sink-Dominant Atomic Resolver ]----------------------------------------- | || [B.3.2] RESOLVE ||
/** @brief Validate 8B Leaf 2 fs/ofd policy card (+1 PROCEED, 0 AWAIT, -1 ROLLBACK, -2 HALT). */                     // | || [B.3.2] DOC_VC  ||
OMNI_NODISCARD static inline enum omnicode_fs_ofd_status omni_fs_ofd_validate_cfg(                                   // | || [B.3.2] FN_VC1  ||
    const omnicode_fs_ofd_cfg_t *cfg, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                               // | || [B.3.2] FN_VC2  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.3.2] VC_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_OFD_ERR_CFG_CORRIDOR; }                                 // | || [B.3.2] VC_NE   ||
    return OMNI_FS_OFD_ROLLBACK;                                                                                     // | || [B.3.2] VC_NR   ||
  }                                                                                                                  // | || [B.3.2] VC_EN   ||
  if ((cfg->interface_rev == OMNI_FS_OFD_VOID_REV0)                                                                  // | || [B.3.2] VC_VR1  ||
      || (cfg->interface_rev == OMNI_FS_OFD_VOID_REV16)) {                                                           // | || [B.3.2] VC_VR2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_OFD_ERR_VOID_REV; }                                     // | || [B.3.2] VC_VE   ||
    return OMNI_FS_OFD_HALT;                                                                                         // | || [B.3.2] VC_VH   ||
  }                                                                                                                  // | || [B.3.2] VC_EV   ||
  if ((cfg->mode_mask & (uint8_t)OMNI_FS_OFD_MODE_DAG_LOCK) == 0U) {                                                 // | || [B.3.2] VC_LK1  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_OFD_ERR_CYCLE_OR_LOCK; }                                // | || [B.3.2] VC_LE   ||
    return OMNI_FS_OFD_HALT;                                                                                         // | || [B.3.2] VC_LH   ||
  }                                                                                                                  // | || [B.3.2] VC_EL   ||
  if (cfg->schema_rev != (uint8_t)OMNI_FS_OFD_SCHEMA_REV_ABS) {                                                      // | || [B.3.2] VC_SR   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_OFD_ERR_MAGIC_OR_SCHEMA; }                              // | || [B.3.2] VC_SE   ||
    return OMNI_FS_OFD_ROLLBACK;                                                                                     // | || [B.3.2] VC_SRR  ||
  }                                                                                                                  // | || [B.3.2] VC_ESR  ||
  if ((cfg->interface_rev != (uint16_t)OMNI_FS_OFD_INTERFACE_REV)                                                    // | || [B.3.2] VC_B1   ||
      || (cfg->mode_mask > (uint8_t)OMNI_FS_OFD_MODE_ALL)                                                            // | || [B.3.2] VC_B2   ||
      || (cfg->max_children < (uint8_t)OMNI_FS_OFD_MAX_CHILDREN_MIN_ABS)                                             // | || [B.3.2] VC_B3   ||
      || (cfg->require_xattr_seal > 1U) || (cfg->reserved[0] != 0U) || (cfg->reserved[1] != 0U)) {                   // | || [B.3.2] VC_B4   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_OFD_ERR_CFG_CORRIDOR; }                                 // | || [B.3.2] VC_BE   ||
    return OMNI_FS_OFD_ROLLBACK;                                                                                     // | || [B.3.2] VC_BR   ||
  }                                                                                                                  // | || [B.3.2] VC_EB   ||
  if (cfg->mode_mask != (uint8_t)OMNI_FS_OFD_MODE_ALL) {                                                             // | || [B.3.2] VC_AW   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_OFD_ERR_AWAIT_HOLD; }                                   // | || [B.3.2] VC_AE   ||
    return OMNI_FS_OFD_AWAIT;                                                                                        // | || [B.3.2] VC_AR   ||
  }                                                                                                                  // | || [B.3.2] VC_EA   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.3.2] VC_E0   ||
  return OMNI_FS_OFD_PROCEED;                                                                                      // ==| || [B.3.2] VC_OK   ||
}                                                                                                                    // | || [B.3.2] END_VC  ||
/** @brief Internal resolver exporting cfg, src & exact Rank-0 error (Null-Sink Dominance). */                       // | || [B.3.2] DOC_RE  ||
OMNI_NODISCARD static inline enum omnicode_fs_ofd_status omni_fs_ofd_resolve_cfg_err_(                               // | || [B.3.2] FN_RE1  ||
    const omnicode_fs_ofd_cfg_t *raw_cfg, omnicode_fs_ofd_source_t caller_src,                                       // | || [B.3.2] FN_RE2  ||
    omnicode_fs_ofd_cfg_t *OMNI_RESTRICT out_cfg,                                                                    // | || [B.3.2] FN_RE3  ||
    omnicode_fs_ofd_source_t *OMNI_RESTRICT out_src,                                                                 // | || [B.3.2] FN_RE4  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.3.2] FN_RE5  ||
  const omnicode_fs_ofd_cfg_t def_cfg = omni_fs_ofd_default_cfg();                                                   // | || [B.3.2] RE_DEF  ||
  const bool injected = (OMNI_FS_OFD_CFG_INJECTED > 0);                                                              // | || [B.3.2] RE_INJ  ||
  uint16_t verr = 0U;                                                                                                // | || [B.3.2] RE_VE   ||
  enum omnicode_fs_ofd_status vst;                                                                                   // | || [B.3.2] RE_VS   ||
  if ((out_cfg == OMNI_NULL) || !omni_fs_ofd_source_is_valid(caller_src)) {                                          // | || [B.3.2] RE_SNK  ||
    if ((raw_cfg != OMNI_NULL)                                                                                       // | || [B.3.2] RE_SH1  ||
        && (omni_fs_ofd_validate_cfg(raw_cfg, &verr) == OMNI_FS_OFD_HALT)) {                                         // | || [B.3.2] RE_SH2  ||
      if (out_err != OMNI_NULL) { *out_err = verr; }                                                                 // | || [B.3.2] RE_SHE  ||
      return OMNI_FS_OFD_HALT;                                                                                       // | || [B.3.2] RE_SHR  ||
    }                                                                                                                // | || [B.3.2] RE_ESH  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_OFD_ERR_CFG_CORRIDOR; }                                 // | || [B.3.2] RE_SE   ||
    return OMNI_FS_OFD_ROLLBACK;                                                                                     // | || [B.3.2] RE_SR   ||
  }                                                                                                                  // | || [B.3.2] RE_ESK  ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.3.2] RE_FB   ||
    *out_cfg = def_cfg;                                                                                              // | || [B.3.2] RE_FW   ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [B.3.2] RE_FS1  ||
      *out_src = OMNI_CATCH_OR(injected, OMNI_FS_OFD_SRC_CONFIG, OMNI_FS_OFD_SRC_FALLBACK);                          // | || [B.3.2] RE_FS2  ||
    }                                                                                                                // | || [B.3.2] RE_FS3  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_OFD_ERR_AWAIT_HOLD; }                                   // | || [B.3.2] RE_FE   ||
    return OMNI_FS_OFD_AWAIT;                                                                                        // | || [B.3.2] RE_FR   ||
  }                                                                                                                  // | || [B.3.2] RE_EFB  ||
  vst = omni_fs_ofd_validate_cfg(raw_cfg, &verr);                                                                    // | || [B.3.2] RE_VL   ||
  if (out_err != OMNI_NULL) { *out_err = verr; }                                                                     // | || [B.3.2] RE_VWE  ||
  OMNI_TRIPWIRE_GATE(vst != OMNI_FS_OFD_HALT, OMNI_FS_OFD_HALT);                                                     // | || [B.3.2] RE_VHL  ||
  OMNI_THROW_IF(vst < OMNI_FS_OFD_AWAIT, vst);                                                                       // | || [B.3.2] RE_VTW  ||
  {                                                                                                                  // | || [B.3.2] RE_OK   ||
    const omnicode_fs_ofd_source_t eff_src = OMNI_CATCH_OR(                                                          // | || [B.3.2] RE_ES1  ||
        caller_src == OMNI_FS_OFD_SRC_FALLBACK, OMNI_FS_OFD_SRC_DATA, caller_src);                                   // | || [B.3.2] RE_ES2  ||
    *out_cfg = *raw_cfg;                                                                                             // | || [B.3.2] RE_WC   ||
    if (out_src != OMNI_NULL) { *out_src = eff_src; }                                                                // | || [B.3.2] RE_WS   ||
    if (omni_fs_ofd_source_has_config(eff_src)) {                                                                    // | || [B.3.2] RE_CF   ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_OFD_ERR_AWAIT_HOLD; }                                 // | || [B.3.2] RE_CE   ||
      return OMNI_FS_OFD_AWAIT;                                                                                      // | || [B.3.2] RE_CR   ||
    }                                                                                                                // | || [B.3.2] RE_ECF  ||
  }                                                                                                                  // | || [B.3.2] RE_EOK  ||
  return vst;                                                                                                      // ==| || [B.3.2] RE_RT   ||
}                                                                                                                    // | || [B.3.2] END_RE  ||
/** @brief Resolve Leaf 2 policy card with explicit 2-bit caller provenance. */                                      // | || [B.3.2] DOC_RF  ||
OMNI_NODISCARD static inline enum omnicode_fs_ofd_status omni_fs_ofd_resolve_cfg_from(                               // | || [B.3.2] FN_RF1  ||
    const omnicode_fs_ofd_cfg_t *raw_cfg, omnicode_fs_ofd_source_t caller_src,                                       // | || [B.3.2] FN_RF2  ||
    omnicode_fs_ofd_cfg_t *OMNI_RESTRICT out_cfg,                                                                    // | || [B.3.2] FN_RF3  ||
    omnicode_fs_ofd_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                                 // | || [B.3.2] FN_RF4  ||
  return omni_fs_ofd_resolve_cfg_err_(                                                                               // | || [B.3.2] RF_R1   ||
      raw_cfg, caller_src, out_cfg, out_src, (uint16_t *)OMNI_NULL);                                               // ==| || [B.3.2] RF_RET  ||
}                                                                                                                    // | || [B.3.2] END_RF  ||
/** @brief Resolve Leaf 2 policy card using default SRC_DATA provenance. */                                          // | || [B.3.2] DOC_RS  ||
OMNI_NODISCARD static inline enum omnicode_fs_ofd_status omni_fs_ofd_resolve_cfg(                                    // | || [B.3.2] FN_RS1  ||
    const omnicode_fs_ofd_cfg_t *raw_cfg, omnicode_fs_ofd_cfg_t *OMNI_RESTRICT out_cfg,                              // | || [B.3.2] FN_RS2  ||
    omnicode_fs_ofd_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                                 // | || [B.3.2] FN_RS3  ||
  return omni_fs_ofd_resolve_cfg_from(raw_cfg, OMNI_FS_OFD_SRC_DATA, out_cfg, out_src);                            // ==| || [B.3.2] RS_RET  ||
}                                                                                                                    // | || [B.3.2] END_RS  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Keeps room cards tamper-checked, refuses circular build steps on sight, and maps       : || [B.4] HUMAN     ||
// ||   :   every file's Block 1 identity badge into 8 crisp `user.vaultfs.*` file attributes with zero OS calls.       : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Zero-heap Leaf 2 (0x04->0x07) sealing 64B OFD1 rooms, checking acyclic  : || [B.4] ENGINE    ||
// ||   :   16B `.omni-order` DAGs & projecting vault/signet.h onto 8 xattrs; yielding cleanly to Block 4.              : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true          : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 2 4x4 Bench       | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: FS OFD 4x4 Proof Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ]------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 10 static calipers (64B/16B/16B/8B/20B, 31102, 8 xattrs, 0x07) + sec1.        | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : OFD1 seal/bad magic (0x038F), .omni-order cycle HALT (0x038E), xattr & cfg.   | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Live 4-Signal Quad resolver gate enforcing HALT > ROLLBACK dominance.         | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward 0x07 baton & Signet -> 8 xattr projection + DAR 0x038D..0x0392.       | || [A.0] ITEM_4    ||
// || | - [A.5..A.6] [PROOF] O(1) upstream sealed joints, Proof Sheet (VALID+SOUND) & @audit_contract sanctuary.        | || [A.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers & Live Gate) | Z=0 VERIFY ]--------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 10 compile-time POD/OFD1/verse/xattr calipers and runtime sec1_always_pass() across Leaf 2.   | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero ABI padding drift, verse count skew, or xattr count drift survives compilation.                | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Static asserts pin 64B/16B/16B/8B/20B PODs & O.3 constants; sec1 mirrors T4_COND at runtime.        | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all 10 calipers & seals ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT upstream breach.  | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Section 1 Runtime Verification Gate ]---------------------------------------- | || [A.1.1] VERIFY  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_ofd_desc_t) == 64U, fs_ofd_desc_64b, "64B");                                   // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_order_entry_t) == 16U, fs_ofd_ord_16b, "16B");                                 // | || [A.1.1] SA_02   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_xattr_summary_t) == 16U, fs_ofd_xat_16b, "16B");                               // | || [A.1.1] SA_03   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_ofd_cfg_t) == 8U, fs_ofd_cfg_8b, "8B");                                        // | || [A.1.1] SA_04   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_ofd_flight_card_t) == 20U, fs_ofd_fc_20b, "20B");                              // | || [A.1.1] SA_05   ||
OMNI_STATIC_ASSERT(OMNI_FS_OFD_SCHEMA_REV_ABS == 1U, fs_ofd_sch1, "sch1");                                           // | || [A.1.1] SA_06   ||
OMNI_STATIC_ASSERT(OMNI_FS_OFD_CANON_VERSES_ABS == 31102U, fs_ofd_vrs31102, "31102");                                // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(OMNI_FS_XATTR_COUNT_ABS == 8U, fs_ofd_xat8, "xat8");                                              // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_FS_OFD_CUMULATIVE_MASK == 0x07U, fs_ofd_b07, "0x07");                                        // | || [A.1.1] SA_09   ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.1.1] SA_10A  ||
    (OMNI_FS_SECTOR_SEALED == 1U) && (OMNI_VAULT_SIGNET_SEALED == 1U)                                                // | || [A.1.1] SA_10B  ||
        && (OMNI_VAULT_SCRIPTURE_SEALED == 1U),                                                                      // | || [A.1.1] SA_10C  ||
    fs_ofd_up, "sec_sig_scr");                                                                                       // | || [A.1.1] SA_10D  ||
/** @brief Section 1 always-pass verifier checking Leaf 2 ABI bounds & upstream seals. */                            // | || [A.1.1] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_fs_ofd_status                                                             // | || [A.1.1] FN_S1   ||
omni_fs_ofd_sec1_always_pass(bool require_proceed) OMNI_NOEXCEPT {                                                   // | || [A.1.1] ARG_S1  ||
  const bool ok = (OMNI_FS_OFD_INTERFACE_REV == OMNI_U_CONST(5))                                                     // | || [A.1.1] S1_OK1  ||
      && (OMNI_FS_OFD_CANON_VERSES_ABS == OMNI_U_CONST(31102))                                                       // | || [A.1.1] S1_OK2  ||
      && ((uint32_t)OMNI_FS_SECTOR_SEALED != 0U)                                                                     // | || [A.1.1] S1_OK3  ||
      && ((uint32_t)OMNI_VAULT_TYPES_SEALED != 0U) && ((uint32_t)OMNI_VAULT_SIGNET_SEALED != 0U)                     // | || [A.1.1] S1_OK4  ||
      && ((uint32_t)OMNI_VAULT_SCRIPTURE_SEALED != 0U);                                                              // | || [A.1.1] S1_OK5  ||
  OMNI_TRIPWIRE_GATE(ok, OMNI_FS_OFD_HALT);                                                                          // | || [A.1.1] S1_TRP  ||
  return require_proceed ? OMNI_FS_OFD_PROCEED : OMNI_FS_OFD_AWAIT;                                                // ==| || [A.1.1] S1_RET  ||
}                                                                                                                    // | || [A.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (OFD1 Seal, Cycle HALT & Cfg Traps) | Z=0 VALIDATE ]-----------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies OFD1 seal/bad magic (0x038F), `.omni-order` cycle -> 0x038E HALT, xattr & cfg traps.       | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves circular `.omni-order` graphs and bad OFD1 schemas cannot bypass Track 0 fail-closed traps.  | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Exercises ofd_seal/validate, order_validate_acyclic (valid & cyclic) & validate_cfg cleanly.        | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED OFD1/DAG/cfg traps ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT DAG cycle breach.      | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Live OFD1, Acyclic/Cyclic Order & Negative Fault Inversion Bench ]--------------------------------- | || [A.2.1] VALID   ||
/** @brief Section 2 never-fail bench verifying OFD1 seal, .omni-order cycle HALT & cfg traps. */                    // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_fs_ofd_status                                                             // | || [A.2.1] FN_S20  ||
omni_fs_ofd_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                    // | || [A.2.1] FN_S2   ||
  omnicode_fs_ofd_desc_t desc = {0x1234ULL, 100ULL, 200ULL, (uint32_t)OMNI_FS_OFD_MAGIC,                             // | || [A.2.1] D_1     ||
      0xAAU, 31102U, 2U, 31102U, 1U, 5U, 3U, 1, 0xFFU, 0x07U, 0xBBU, 0U, 0U};                                        // | || [A.2.1] D_2     ||
  const omnicode_fs_order_entry_t dag[2] = {                                                                         // | || [A.2.1] G_1     ||
      {0x11U, 0x00U, 0U, 0U, (uint8_t)OMNI_FS_EXT_OFD, 0U},                                                          // | || [A.2.1] G_2     ||
      {0x22U, 0x01U, 1U, 1U, (uint8_t)OMNI_FS_EXT_HEALTH, 0U}};                                                      // | || [A.2.1] G_3     ||
  const omnicode_fs_order_entry_t cyc[2] = {                                                                         // | || [A.2.1] CY_1    ||
      {0x11U, 0x02U, 0U, 0U, (uint8_t)OMNI_FS_EXT_OFD, 0U},                                                          // | || [A.2.1] CY_2    ||
      {0x22U, 0x01U, 1U, 1U, (uint8_t)OMNI_FS_EXT_HEALTH, 0U}};                                                      // | || [A.2.1] CY_3    ||
  omnicode_fs_ofd_cfg_t fb = omni_fs_ofd_fallback_cfg();                                                             // | || [A.2.1] VAR_FB  ||
  omnicode_fs_ofd_cfg_t bad = omni_fs_ofd_fallback_cfg();                                                            // | || [A.2.1] VAR_BD  ||
  uint16_t err = 0U;                                                                                                 // | || [A.2.1] VAR_ER  ||
  bool ok = (omni_fs_ofd_seal(&desc, &err) == OMNI_FS_OFD_PROCEED)                                                   // | || [A.2.1] T_OD1   ||
      && (omni_fs_ofd_validate(&desc, &fb, &err) == OMNI_FS_OFD_PROCEED);                                            // | || [A.2.1] T_OD2   ||
  desc.canon_verses = 100U;                                                                                          // | || [A.2.1] T_VBD   ||
  ok = ok && (omni_fs_ofd_validate(&desc, &fb, &err) == OMNI_FS_OFD_ROLLBACK)                                        // | || [A.2.1] T_OD3   ||
      && (err == (uint16_t)OMNI_FS_OFD_ERR_MAGIC_OR_SCHEMA);                                                         // | || [A.2.1] T_OD4   ||
  ok = ok && (omni_fs_order_validate_acyclic(dag, 2U, &err) == OMNI_FS_OFD_PROCEED)                                  // | || [A.2.1] T_DG1   ||
      && (omni_fs_order_validate_acyclic(cyc, 2U, &err) == OMNI_FS_OFD_HALT)                                         // | || [A.2.1] T_DG2   ||
      && (err == (uint16_t)OMNI_FS_OFD_ERR_CYCLE_OR_LOCK);                                                           // | || [A.2.1] T_DG3   ||
  bad.interface_rev = OMNI_FS_OFD_VOID_REV0;                                                                         // | || [A.2.1] C_V0    ||
  ok = ok && (omni_fs_ofd_validate_cfg(&bad, &err) == OMNI_FS_OFD_HALT)                                              // | || [A.2.1] C_V0A   ||
      && (err == (uint16_t)OMNI_FS_OFD_ERR_VOID_REV);                                                                // | || [A.2.1] C_V0B   ||
  bad = omni_fs_ofd_fallback_cfg();                                                                                  // | || [A.2.1] C_LK0   ||
  bad.mode_mask = OMNI_FS_OFD_POISON_NO_LOCK;                                                                        // | || [A.2.1] C_LK1   ||
  ok = ok && (omni_fs_ofd_validate_cfg(&bad, &err) == OMNI_FS_OFD_HALT)                                              // | || [A.2.1] C_LK2   ||
      && (err == (uint16_t)OMNI_FS_OFD_ERR_CYCLE_OR_LOCK);                                                           // | || [A.2.1] C_LK3   ||
  bad = omni_fs_ofd_fallback_cfg();                                                                                  // | || [A.2.1] C_AW0   ||
  bad.mode_mask = OMNI_FS_OFD_NARROWED_MODE;                                                                         // | || [A.2.1] C_AW1   ||
  ok = ok && (omni_fs_ofd_validate_cfg(&bad, &err) == OMNI_FS_OFD_AWAIT)                                             // | || [A.2.1] C_AW2   ||
      && (err == (uint16_t)OMNI_FS_OFD_ERR_AWAIT_HOLD);                                                              // | || [A.2.1] C_AW3   ||
  return ok ? OMNI_FS_OFD_PROCEED : OMNI_FS_OFD_HALT;                                                              // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Triad Gate & Zero-Mutation Resolver | Z=0 TRIAD ]----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs live 4-Signal Quad resolver gate over caller policy card without mutating faulted sinks.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK dominance cleanly before Block 5 builds the 20B Flight Card.               | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Section 2 soundness + 1x resolve_cfg_err_() before committing caller out_res/out_src.     | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED valid cfg | 0:AWAIT fallback/narrow | -1:ROLLBACK OOB | NULL:HALT void or lock breach.      | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Internal Single-Pass Triad Gate Core & Public Triad Gate ]----------------------------------------- | || [A.3.1] TRIAD   ||
/** @brief Internal Section 3 triad gate core returning resolved cfg, provenance & exact error. */                   // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_fs_ofd_status omni_fs_ofd_triad_gate_core_(                               // | || [A.3.1] FN_TGC1 ||
    const omnicode_fs_ofd_cfg_t *cfg, omnicode_fs_ofd_source_t caller_src, bool sec2_ok,                             // | || [A.3.1] FN_TGC2 ||
    omnicode_fs_ofd_cfg_t *OMNI_RESTRICT out_res,                                                                    // | || [A.3.1] FN_TGC3 ||
    omnicode_fs_ofd_source_t *OMNI_RESTRICT out_src,                                                                 // | || [A.3.1] FN_TGC4 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [A.3.1] FN_TGC5 ||
  omnicode_fs_ofd_cfg_t tmp_cfg = omni_fs_ofd_default_cfg();                                                         // | || [A.3.1] TG_CF   ||
  omnicode_fs_ofd_source_t tmp_src = OMNI_FS_OFD_SRC_FALLBACK;                                                       // | || [A.3.1] TG_SR   ||
  uint16_t rerr = 0U;                                                                                                // | || [A.3.1] TG_ER   ||
  enum omnicode_fs_ofd_status rst;                                                                                   // | || [A.3.1] TG_ST   ||
  if (!sec2_ok) {                                                                                                    // | || [A.3.1] TG_TRP  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_OFD_ERR_CYCLE_OR_LOCK; }                                // | || [A.3.1] TG_TRE  ||
    return OMNI_FS_OFD_HALT;                                                                                         // | || [A.3.1] TG_TRH  ||
  }                                                                                                                  // | || [A.3.1] TG_ETR  ||
  rst = omni_fs_ofd_resolve_cfg_err_(cfg, caller_src, &tmp_cfg, &tmp_src, &rerr);                                    // | || [A.3.1] TG_RES  ||
  if (out_err != OMNI_NULL) { *out_err = rerr; }                                                                     // | || [A.3.1] TG_WER  ||
  OMNI_TRIPWIRE_GATE(rst != OMNI_FS_OFD_HALT, OMNI_FS_OFD_HALT);                                                     // | || [A.3.1] TG_HLT  ||
  OMNI_THROW_IF(rst == OMNI_FS_OFD_ROLLBACK, OMNI_FS_OFD_ROLLBACK);                                                  // | || [A.3.1] TG_RBK  ||
  if (out_res != OMNI_NULL) { *out_res = tmp_cfg; }                                                                  // | || [A.3.1] TG_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = tmp_src; }                                                                  // | || [A.3.1] TG_WSR  ||
  OMNI_CLEAR_IF(rst == OMNI_FS_OFD_PROCEED, OMNI_FS_OFD_PROCEED);                                                    // | || [A.3.1] TG_CLR  ||
  return OMNI_CATCH_OR(rst == OMNI_FS_OFD_AWAIT, OMNI_FS_OFD_AWAIT, OMNI_FS_OFD_HALT);                             // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Public Section 3 live triad gate validating caller fs/ofd policy card. */                                 // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_fs_ofd_status omni_fs_ofd_triad_gate(                                     // | || [A.3.1] FN_TG   ||
    const omnicode_fs_ofd_cfg_t *cfg) OMNI_NOEXCEPT {                                                                // | || [A.3.1] ARG_TG  ||
  return omni_fs_ofd_triad_gate_core_(                                                                               // | || [A.3.1] TG_DL1  ||
      cfg, OMNI_FS_OFD_SRC_DATA, omni_fs_ofd_sec2_never_fail() == OMNI_FS_OFD_PROCEED,                               // | || [A.3.1] TG_DL2  ||
      (omnicode_fs_ofd_cfg_t *)OMNI_NULL, (omnicode_fs_ofd_source_t *)OMNI_NULL,                                     // | || [A.3.1] TG_DL3  ||
      (uint16_t *)OMNI_NULL);                                                                                      // ==| || [A.3.1] TG_DL4  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
/** @brief Alias Section 3 assertions entrypoint delegating cleanly to triad_gate(). */                              // | || [A.3.1] DOC_S3A ||
OMNI_NODISCARD static inline enum omnicode_fs_ofd_status omni_fs_ofd_sec3_assertions(                                // | || [A.3.1] FN_S3A  ||
    const omnicode_fs_ofd_cfg_t *cfg) OMNI_NOEXCEPT {                                                                // | || [A.3.1] ARG_S3A ||
  return omni_fs_ofd_triad_gate(cfg);                                                                              // ==| || [A.3.1] S3A_RET ||
}                                                                                                                    // | || [A.3.1] END_S3A ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR Map | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies forward 0x07 baton & vault/signet.h -> 8 xattr projection for zone.h + DAR_MAP.            | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 2 exports Flip-the-Stone xattrs cleanly one layer up to T4 Zone airlocks.             | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 probes 0x07 baton + Signet->Xattr projection; A.4.2 maps Signal Quad & DAR 0x038D..0x0392.    | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED baton 0x07 & xattr proj ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT emergence err.    | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Forward Baton & Signet -> 8 Xattr Projection Probe ]---------------------------------- | || [A.4.1] EDGE    ||
/** @brief Section 4 emergence probe checking 0x07 baton & Signet -> 8 xattr projection. */                          // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_fs_ofd_status                                                             // | || [A.4.1] FN_EDG0 ||
omni_fs_ofd_edge_probe(void) OMNI_NOEXCEPT {                                                                         // | || [A.4.1] FN_EDG  ||
  const omnicode_vault_signet_pod_t sig = {1U, 60U, 0x00FFU, 5U, 24U, 2U, 1U, 1U, 0x7788U, 0U};                      // | || [A.4.1] EDG_SG  ||
  omnicode_fs_xattr_summary_t xs = {0U, 0U, 0U, 0U, 0U, 0, 0U};                                                      // | || [A.4.1] EDG_XS  ||
  uint16_t err = 0U;                                                                                                 // | || [A.4.1] EDG_ER  ||
  bool ok = ((uint32_t)OMNI_FS_OFD_BATON_BIT == 0x04U)                                                               // | || [A.4.1] E_OK1   ||
      && ((uint32_t)OMNI_FS_OFD_CUMULATIVE_MASK == 0x07U)                                                            // | || [A.4.1] E_OK2   ||
      && (omni_fs_xattr_key_name(0U) != OMNI_NULL) && (omni_fs_xattr_key_name(7U) != OMNI_NULL)                      // | || [A.4.1] E_OK3   ||
      && (omni_fs_xattr_key_name(8U) == OMNI_NULL);                                                                  // | || [A.4.1] E_OK4   ||
  ok = ok && (omni_fs_xattr_project_from_signet(&sig, 0x1122U, 1, &xs, &err) == OMNI_FS_OFD_PROCEED)                 // | || [A.4.1] E_OK5   ||
      && (xs.tag_mask == 0xFFU) && (xs.seal_version == 2U) && (xs.t4_zone == 1) && (err == 0U);                      // | || [A.4.1] E_OK6   ||
  {                                                                                                                  // | || [A.4.1] E_VXB   ||
    const omnicode_vx02_capsule_hdr_t cap = {                                                                        // | || [A.4.1] E_CP1   ||
        (uint32_t)OMNI_VAULT_SCRIPTURE_VX02_MAGIC, (uint32_t)OMNI_VAULT_SCRIPTURE_ROM_LANDMARK,                      // | || [A.4.1] E_CP2   ||
        (uint32_t)OMNI_VAULT_SCRIPTURE_SEC2_PAY_LEN, OMNI_VAULT_SCRIPTURE_PROBE_CRC,                                 // | || [A.4.1] E_CP3   ||
        (uint16_t)OMNI_VAULT_SCRIPTURE_INTERFACE_REV,                                                                // | || [A.4.1] E_CP4A  ||
        (uint16_t)OMNI_VAULT_SCRIPTURE_CANON_VERSES_ABS,                                                             // | || [A.4.1] E_CP4B  ||
        (uint16_t)OMNI_VAULT_SCRIPTURE_CUBE_COUNT, (uint16_t)OMNI_VAULT_SCRIPTURE_CUBE_STRIDE,                       // | || [A.4.1] E_CP5   ||
        (uint8_t)OMNI_VAULT_SCRIPTURE_ANCHOR_STRIDE, (uint8_t)OMNI_VAULT_SCRIPTURE_SEAL_VER_V2,                      // | || [A.4.1] E_CP6   ||
        0U, 0U, {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U}};                                                               // | || [A.4.1] E_CP7   ||
    omnicode_fs_ofd_desc_t rom_d = {0ULL, 0ULL, 0ULL, 0U, 0U, 0U, 0U, 0U, 0U,                                        // | || [A.4.1] E_RMD1  ||
        0U, 0U, 0, 0U, 0U, 0U, 0U, 0U};                                                                              // | || [A.4.1] E_RMD2  ||
    const omnicode_fs_ofd_cfg_t fb = omni_fs_ofd_fallback_cfg();                                                     // | || [A.4.1] E_FB    ||
    ok = ok && (omni_fs_ofd_bind_vx02_capsule(                                                                       // | || [A.4.1] E_BV1A  ||
                    &cap, (uint32_t)OMNI_VAULT_SCRIPTURE_ROM_LANDMARK,                                               // | || [A.4.1] E_BV1B1 ||
                    0xCAFEULL, 100ULL, 0x77U, &rom_d, &err)                                                          // | || [A.4.1] E_BV1B2 ||
                == OMNI_FS_OFD_PROCEED)                                                                              // | || [A.4.1] E_BV1C  ||
        && (omni_fs_ofd_validate(&rom_d, &fb, &err) == OMNI_FS_OFD_PROCEED)                                          // | || [A.4.1] E_BV2   ||
        && (rom_d.track_num == (uint8_t)OMNI_FS_OFD_SCRIPTURE_TRACK) && (rom_d.t4_zone_state == 1)                   // | || [A.4.1] E_BV3   ||
        && (omni_fs_ofd_bind_vx02_capsule(                                                                           // | || [A.4.1] E_BV4A  ||
                &cap, OMNI_VAULT_SCRIPTURE_PROBE_BAD_LND, 0xCAFEULL,                                                 // | || [A.4.1] E_BV4B1 ||
                100ULL, 0x77U, &rom_d, &err)                                                                         // | || [A.4.1] E_BV4B2 ||
            == OMNI_FS_OFD_ROLLBACK)                                                                                 // | || [A.4.1] E_BV4C  ||
        && (err == (uint16_t)OMNI_FS_OFD_ERR_MAGIC_OR_SCHEMA);                                                       // | || [A.4.1] E_BV5   ||
  }                                                                                                                  // | || [A.4.1] E_EVXB  ||
  return ok ? OMNI_FS_OFD_PROCEED : OMNI_FS_OFD_HALT;                                                              // ==| || [A.4.1] E_RET   ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 0x038D..0x0392) ]----------------------- | || [A.4.2] DAR_MAP ||
// || | SIGNAL_QUAD: +1:CLEAR -> OFD1, acyclic DAG & 8 xattrs clean | 0:CATCH -> empty room / narrow mode (0x0392)      | || [A.4.2] QUAD_1  ||
// || | SIGNAL_QUAD: -1:THROW -> bad magic/schema, xattr/cfg (8F..91) | NULL:TRIP -> DAG cycle / CRC / void (8D..8E)    | || [A.4.2] QUAD_2  ||
// || | DAR_MAP 1: sec=A.1 | target=fs/ofd.h:O.3..O.4 | res=R20 | code=T0.F4B.OFD.CYCLE_OR_LOCK_BREACH | 0xF3           | || [A.4.2] DAR_A1  ||
// || | DAR_MAP 2: sec=A.2 | target=fs/ofd.h:B.1      | res=R10 | code=T0.F4B.OFD.BAD_MAGIC_OR_SCHEMA | 0xF9            | || [A.4.2] DAR_A2  ||
// || | DAR_MAP 3: sec=A.3 | target=fs/ofd.h:B.3..cfg | res=R15 | code=T0.F4B.OFD.CFG_CORRIDOR | 0xF4                   | || [A.4.2] DAR_A3  ||
// || | DAR_MAP 4: sec=A.4 | target=fs/zone+track_3   | res=R5  | code=T0.F4B.OFD.XATTR_SEAL_DRIFT | 0xFB               | || [A.4.2] DAR_A4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - O(1) Sealed Joints, Macro Clarity & Proof Sheet | Z=0 PROOF_SHEET ]----------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes O(1) upstream sealed joints, Macro CPI- clarity & VALID+SOUND proof sheet summary.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Zero cross-ladder runtime re-climbs: checks Floor 2G + Leaf 1 SEALED macros & sector_is_ready 1x.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Meets A.1..A.4 verdicts cleanly ahead of Block 5 Flight Card synthesis.                             | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: O(1) Upstream Sealed-Joint Helper, Macro Clarity & Self-Audit ]------------------------------------ | || [A.5.1] PROOF   ||
/** @brief Internal O(1) upstream sealed-joint probe (Floor 2G Vault & Leaf 1 fs/sector). */                         // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_fs_ofd_upstreams_ready_(void) OMNI_NOEXCEPT {                                 // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_VAULT_TYPES_SEALED != 0U)                                                                   // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_VAULT_SIGNET_SEALED != 0U)                                                                  // | || [A.5.1] UPR_2   ||
      && ((uint32_t)OMNI_VAULT_SCRIPTURE_SEALED != 0U)                                                               // | || [A.5.1] UPR_3   ||
      && ((uint32_t)OMNI_FS_SECTOR_SEALED != 0U)                                                                     // | || [A.5.1] UPR_4   ||
      && omni_fs_sector_is_ready();                                                                                // ==| || [A.5.1] UPR_5   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/edge & O(1) upstream sealed joints. */                       // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_fs_ofd_cpi_signal                                                         // | || [A.5.1] RET_MAC ||
omni_fs_ofd_macro_clarity(void) OMNI_NOEXCEPT {                                                                      // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_fs_ofd_upstreams_ready_();                                                                 // | || [A.5.1] MAC_UP  ||
  enum omnicode_fs_ofd_status s24;                                                                                   // | || [A.5.1] MAC_24  ||
  enum omnicode_fs_ofd_status s_ground;                                                                              // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_FS_OFD_CPI_TRIP);                                                                   // | || [A.5.1] MAC_TRP ||
  s24 = omni_fs_ofd_t4_meet(omni_fs_ofd_sec2_never_fail(), omni_fs_ofd_edge_probe());                                // | || [A.5.1] MAC_C1  ||
  s_ground = omni_fs_ofd_t4_meet(omni_fs_ofd_sec1_always_pass(true), s24);                                           // | || [A.5.1] MAC_CGN ||
  return omni_fs_ofd_macro_from_ground(s_ground);                                                                  // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 fs/ofd proof sections & Twin-Rail ground via T4 meet-lattice. */                            // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_fs_ofd_status omni_fs_ofd_audit_verdict(                                  // | || [A.5.1] FN_VRD  ||
    const omnicode_fs_ofd_cfg_t *cfg) OMNI_NOEXCEPT {                                                                // | || [A.5.1] ARG_VRD ||
  const bool up_ok = omni_fs_ofd_upstreams_ready_();                                                                 // | || [A.5.1] VRD_UP  ||
  const enum omnicode_fs_ofd_status s1 = OMNI_CATCH_OR(                                                              // | || [A.5.1] RUN_S1A ||
      up_ok, omni_fs_ofd_sec1_always_pass(true), OMNI_FS_OFD_HALT);                                                  // | || [A.5.1] RUN_S1B ||
  const enum omnicode_fs_ofd_status s2 = omni_fs_ofd_sec2_never_fail();                                              // | || [A.5.1] RUN_S2  ||
  const enum omnicode_fs_ofd_status s3 = omni_fs_ofd_triad_gate_core_(                                               // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_FS_OFD_SRC_DATA, s2 == OMNI_FS_OFD_PROCEED,                                                          // | || [A.5.1] RUN_S3B ||
      (omnicode_fs_ofd_cfg_t *)OMNI_NULL, (omnicode_fs_ofd_source_t *)OMNI_NULL,                                     // | || [A.5.1] RUN_S3C ||
      (uint16_t *)OMNI_NULL);                                                                                        // | || [A.5.1] RUN_S3D ||
  const enum omnicode_fs_ofd_status s4 = omni_fs_ofd_edge_probe();                                                   // | || [A.5.1] RUN_S4  ||
  const enum omnicode_fs_ofd_status gnd =                                                                            // | || [A.5.1] VRD_G1  ||
      omni_fs_ofd_t4_meet(s1, omni_fs_ofd_t4_meet(s2, s4));                                                          // | || [A.5.1] VRD_G2  ||
  const enum omnicode_fs_ofd_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                   // | || [A.5.1] VRD_M1  ||
      up_ok, omni_fs_ofd_macro_from_ground(gnd), OMNI_FS_OFD_CPI_TRIP);                                              // | || [A.5.1] VRD_M2  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] VRD_R1  ||
      up_ok, omni_fs_ofd_t4_meet(omni_fs_ofd_cpi_to_si(macro_cpi), s3), OMNI_FS_OFD_HALT);                         // ==| || [A.5.1] VRD_RET ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
/** @brief Compat bool self-audit verifying Floor 4B Leaf 2 OFD1 & acyclic order ground. */                          // | || [A.5.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_fs_ofd_self_audit(void) OMNI_NOEXCEPT {                                       // | || [A.5.1] FN_SA   ||
  return omni_fs_ofd_upstreams_ready_()                                                                              // | || [A.5.1] SA_1    ||
      && (omni_fs_ofd_sec1_always_pass(true) >= OMNI_FS_OFD_AWAIT)                                                   // | || [A.5.1] SA_2    ||
      && (omni_fs_ofd_sec2_never_fail() == OMNI_FS_OFD_PROCEED)                                                      // | || [A.5.1] SA_3    ||
      && (omni_fs_ofd_edge_probe() == OMNI_FS_OFD_PROCEED);                                                        // ==| || [A.5.1] SA_4    ||
}                                                                                                                    // | || [A.5.1] END_SA  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms 64-byte room cards stay sealed, circular manifests halt cleanly, and all 8    : || [A.6] HUMAN     ||
// ||   :   `user.vaultfs.*` file tags project from Block 1 metadata before zone airlocks stack on top.                 : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 2 4x4 bench pinning 9 static calipers, 1 OMNI_TRIPWIRE,       : || [A.6] ENGINE    ||
// ||   :   64B OFD1 CRC-32C, 16B acyclic DAG cycle trap (0x038E), 8 xattr projection & O(1) Leaf 1 + Floor 2G joints.  : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=bedrock | subsystems=3 | archetype=operational                        : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=10 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & TWIN-RAIL GATE | AUDIT --> CLOSING | Leaf 2 Baton    | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Sandwich & Flight Card | [C.2] Safe-Stop | [C.3] Record | [C.4] Commit | [C.5]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 2 closing port (0x07 baton -> zone.h).       | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Execution & 20B Flight Card | Z=0 EXECUTION ]----------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Flight Card, runs Block 4 proofs once & exports omni_fs_ofd_is_ready().             | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x07 passes forward only after OFD1, acyclic order & 8 xattr checks clear.            | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, checks null/HALT dominance & emits 20B Flight Card.                     | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis & Readiness Probe ]------------------------------------------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 2 Flight Card builder returning cfg, src & exact last_err. */                            // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_fs_ofd_status omni_fs_ofd_flight_card_resolved_(                          // | || [C.1.1] FN_FCR1 ||
    const omnicode_fs_ofd_cfg_t *cfg, omnicode_fs_ofd_source_t caller_src,                                           // | || [C.1.1] FN_FCR2 ||
    omnicode_fs_ofd_cfg_t *OMNI_RESTRICT out_res,                                                                    // | || [C.1.1] FN_FCR3 ||
    omnicode_fs_ofd_source_t *OMNI_RESTRICT out_src,                                                                 // | || [C.1.1] FN_FCR4 ||
    omnicode_fs_ofd_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                           // | || [C.1.1] FN_FCR5 ||
  omnicode_fs_ofd_cfg_t res_cfg = omni_fs_ofd_default_cfg();                                                         // | || [C.1.1] RES_CF  ||
  omnicode_fs_ofd_source_t res_src = OMNI_FS_OFD_SRC_FALLBACK;                                                       // | || [C.1.1] RES_SR  ||
  uint16_t triad_err = 0U;                                                                                           // | || [C.1.1] TRD_ER  ||
  const bool up_ok = omni_fs_ofd_upstreams_ready_();                                                                 // | || [C.1.1] UP_OK   ||
  const enum omnicode_fs_ofd_status s1 = OMNI_CATCH_OR(                                                              // | || [C.1.1] RUN_S1A ||
      up_ok, omni_fs_ofd_sec1_always_pass(true), OMNI_FS_OFD_HALT);                                                  // | || [C.1.1] RUN_S1B ||
  const enum omnicode_fs_ofd_status s2 = omni_fs_ofd_sec2_never_fail();                                              // | || [C.1.1] RUN_S2  ||
  const enum omnicode_fs_ofd_status s3 = omni_fs_ofd_triad_gate_core_(                                               // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_FS_OFD_PROCEED, &res_cfg, &res_src, &triad_err);                                   // | || [C.1.1] RUN_S3B ||
  const enum omnicode_fs_ofd_status s4 = omni_fs_ofd_edge_probe();                                                   // | || [C.1.1] RUN_S4  ||
  const enum omnicode_fs_ofd_status s_g =                                                                            // | || [C.1.1] RUN_MG1 ||
      omni_fs_ofd_t4_meet(s1, omni_fs_ofd_t4_meet(s2, s4));                                                          // | || [C.1.1] RUN_MG2 ||
  const enum omnicode_fs_ofd_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                   // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_fs_ofd_macro_from_ground(s_g), OMNI_FS_OFD_CPI_TRIP);                                              // | || [C.1.1] RUN_MC2 ||
  const enum omnicode_fs_ofd_status final_st = OMNI_CATCH_OR(                                                        // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_fs_ofd_t4_meet(omni_fs_ofd_cpi_to_si(macro_cpi), s3), OMNI_FS_OFD_HALT);                           // | || [C.1.1] TWIN_M2 ||
  uint16_t card_err = 0U;                                                                                            // | || [C.1.1] VAR_ER  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  if (out_card == OMNI_NULL) { return omni_fs_ofd_t4_meet(final_st, OMNI_FS_OFD_ROLLBACK); }                         // | || [C.1.1] NUL_IF  ||
  if (up_ok && (final_st >= OMNI_FS_OFD_AWAIT)) {                                                                    // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_FS_OFD_CUMULATIVE_MASK;                                                               // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  if (!up_ok) { card_err = (uint16_t)OMNI_FS_OFD_ERR_CYCLE_OR_LOCK; }                                                // | || [C.1.1] ER_UP   ||
  else if (final_st == OMNI_FS_OFD_PROCEED) { card_err = 0U; }                                                       // | || [C.1.1] ER_OK   ||
  else if (triad_err != 0U) { card_err = triad_err; }                                                                // | || [C.1.1] ER_TD   ||
  else if (final_st == OMNI_FS_OFD_AWAIT) { card_err = (uint16_t)OMNI_FS_OFD_ERR_AWAIT_HOLD; }                       // | || [C.1.1] ER_AW   ||
  else { card_err = (uint16_t)OMNI_FS_OFD_ERR_CYCLE_OR_LOCK; }                                                       // | || [C.1.1] ER_EL   ||
  out_card->interface_rev = (uint32_t)OMNI_FS_OFD_INTERFACE_REV;                                                     // | || [C.1.1] ST_REV  ||
  out_card->max_children = (uint16_t)res_cfg.max_children;                                                           // | || [C.1.1] ST_CHD  ||
  out_card->last_err = card_err;                                                                                     // | || [C.1.1] ST_ERR  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->upstream_mask = (uint8_t)OMNI_FS_OFD_UPSTREAM_MASK;                                                      // | || [C.1.1] ST_UPM  ||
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
/** @brief Populate Leaf 2 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0x07 baton. */                    // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_fs_ofd_status omni_fs_ofd_flight_card_from(                               // | || [C.1.1] FN_FC1  ||
    const omnicode_fs_ofd_cfg_t *cfg, omnicode_fs_ofd_source_t caller_src,                                           // | || [C.1.1] FN_FC2  ||
    omnicode_fs_ofd_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                           // | || [C.1.1] FN_FC3  ||
  return omni_fs_ofd_flight_card_resolved_(                                                                          // | || [C.1.1] FCF_D0  ||
      cfg, caller_src, (omnicode_fs_ofd_cfg_t *)OMNI_NULL,                                                           // | || [C.1.1] FCF_D1  ||
      (omnicode_fs_ofd_source_t *)OMNI_NULL, out_card);                                                            // ==| || [C.1.1] FCF_D2  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Populate Leaf 2 20B Flight Card using default SRC_DATA provenance. */                                     // | || [C.1.1] DOC_FC2 ||
OMNI_NODISCARD static inline enum omnicode_fs_ofd_status omni_fs_ofd_flight_card(                                    // | || [C.1.1] FN_FCW1 ||
    const omnicode_fs_ofd_cfg_t *cfg,                                                                                // | || [C.1.1] FN_FCW2 ||
    omnicode_fs_ofd_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                           // | || [C.1.1] FN_FCW3 ||
  return omni_fs_ofd_flight_card_from(cfg, OMNI_FS_OFD_SRC_DATA, out_card);                                        // ==| || [C.1.1] FCW_RET ||
}                                                                                                                    // | || [C.1.1] END_FCW ||
/** @brief Sandwich-Effect closing gate with explicit 2-bit provenance & Null-Sink Dominance. */                     // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_fs_ofd_status omni_fs_ofd_execute_from(                                   // | || [C.1.1] FN_EXF1 ||
    const omnicode_fs_ofd_cfg_t *cfg, omnicode_fs_ofd_source_t caller_src,                                           // | || [C.1.1] FN_EXF2 ||
    omnicode_fs_ofd_cfg_t *OMNI_RESTRICT out_cfg,                                                                    // | || [C.1.1] FN_EXF3 ||
    omnicode_fs_ofd_source_t *OMNI_RESTRICT out_src,                                                                 // | || [C.1.1] FN_EXF4 ||
    omnicode_fs_ofd_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                           // | || [C.1.1] FN_EXF5 ||
  omnicode_fs_ofd_flight_card_t card = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0, 0, 0, 0, 0, 0, 0, 0U};                        // | || [C.1.1] EX_CRD  ||
  omnicode_fs_ofd_cfg_t res_cfg = omni_fs_ofd_default_cfg();                                                         // | || [C.1.1] EX_RCF  ||
  omnicode_fs_ofd_source_t res_src = OMNI_FS_OFD_SRC_FALLBACK;                                                       // | || [C.1.1] EX_RSR  ||
  const enum omnicode_fs_ofd_status card_st =                                                                        // | || [C.1.1] EX_BL1  ||
      omni_fs_ofd_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                                 // | || [C.1.1] EX_BL2  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.final_t4 == (int8_t)OMNI_FS_OFD_HALT);                                               // | || [C.1.1] EX_WHL  ||
    const enum omnicode_fs_ofd_status final_st =                                                                     // | || [C.1.1] EX_NR1  ||
        omni_fs_ofd_t4_meet(card_st, OMNI_FS_OFD_ROLLBACK);                                                          // | || [C.1.1] EX_NR2  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_FS_OFD_HALT, OMNI_FS_OFD_ROLLBACK);                         // | || [C.1.1] EX_NM1  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    if (!was_halt) { card.last_err = (uint16_t)OMNI_FS_OFD_ERR_CFG_CORRIDOR; }                                       // | || [C.1.1] EX_NER  ||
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
OMNI_NODISCARD static inline enum omnicode_fs_ofd_status omni_fs_ofd_execute(                                        // | || [C.1.1] FN_EX1  ||
    const omnicode_fs_ofd_cfg_t *cfg, omnicode_fs_ofd_cfg_t *OMNI_RESTRICT out_cfg,                                  // | || [C.1.1] FN_EX2  ||
    omnicode_fs_ofd_source_t *OMNI_RESTRICT out_src,                                                                 // | || [C.1.1] FN_EX3  ||
    omnicode_fs_ofd_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                           // | || [C.1.1] FN_EX4  ||
  return omni_fs_ofd_execute_from(cfg, OMNI_FS_OFD_SRC_DATA, out_cfg, out_src, out_card);                          // ==| || [C.1.1] EX_DL   ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 2 Flight Card commits baton 0x07 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_fs_ofd_is_ready(void) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_RDY  ||
  const omnicode_fs_ofd_cfg_t act_cfg = omni_fs_ofd_default_cfg();                                                   // | || [C.1.1] RDY_CF  ||
  omnicode_fs_ofd_flight_card_t card = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0, 0, 0, 0, 0, 0, 0, 0U};                        // | || [C.1.1] RDY_CD  ||
  const enum omnicode_fs_ofd_status st = omni_fs_ofd_flight_card(&act_cfg, &card);                                   // | || [C.1.1] RDY_G1  ||
  return (st >= OMNI_FS_OFD_AWAIT) && (card.commit_ok != 0U)                                                         // | || [C.1.1] RDY_OK1 ||
      && (card.baton_mask == (uint8_t)OMNI_FS_OFD_CUMULATIVE_MASK);                                                // ==| || [C.1.1] RDY_OK2 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 2 ABI) ]--------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> OFD1, acyclic order & 8 xattrs ok; baton 0x07 )        | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback, empty room or narrow mode 0392 )      | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> bad magic/schema, xattr or cfg 038F..91 )  | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> DAG cycle, CRC flip, void rev or lock disarm 038D..8E )    | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 2 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives zone.h, fs.h & ASM TUs verifiable Floor 4B Leaf 2 identity & clean C++ extern closure.        | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[zone.h, fs.h, track_3]                              | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 4B Leaf 2 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_FS_OFD_HEADER_ID "omnicode.track0.bedrock.fs.ofd.h"                                                     // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 4B Leaf 2 Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_FS_OFD_SEALED OMNI_U_CONST(1)                                                                         // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x07 strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving OFD1 rooms, loop-free manifests & 8 xattr tags     : || [C.5] HUMAN     ||
// ||   :   check out cleanly before passing baton 0x07 upward to zone.h.                                               : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating over O(1) Floor 2G + Leaf 1         : || [C.5] ENGINE    ||
// ||   :   sealed joints, exporting OMNI_FS_OFD_HEADER_ID/SEALED and closing extern "C" cleanly ahead of fs/zone.h.    : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; OFD1, acyclic order & 8 xattrs ok, baton 0x07 out.           : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback, empty room or narrow mode (0392).     : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; bad magic/schema, xattr or cfg fault (038F..91).      : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; DAG cycle, CRC flip, void rev or lock disarm (038D..8E).         : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Psalms 102:13 (open:WEB) [C63.229[++000]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "You will arise and have mercy on Zion; for it is time to have pity on her. Yes, the set time has come."    : || [C.5] THIRD_TXT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_FS_OFD_H */
