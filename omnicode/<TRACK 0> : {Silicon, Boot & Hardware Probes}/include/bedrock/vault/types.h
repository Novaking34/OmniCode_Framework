// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 2G Leaf 0 Vault Types     | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 144B hull, Z-planes, VerseCoord & laws.  | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 0 types.h brief.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/vault/types.h                      | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.vault.types.h                                                            | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 2G Leaf 0 (Option A 144B Hull Geometry, Z-Planes & 8B VerseCoord POD)    | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_vault_leaf_0                                                             | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-19                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-19                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Floor 2G Vault Architecture Substrate (Limb 0x0040, Leaf 0 Geometry Base)       | || [M.4] SYSTEM    ||
// || | @role          Option A 144B Record Stride, 143/121/100/80 Ceilings, Z:+1/0/-1 Planes & 8B VerseCoord POD       | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 2G Leaf 0 Foundation, 0x01)                             | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | zero_float | zero_libc | c99..c23 + c++11..23 | asm | || [M.5] PROFILE   ||
// || | @scale         O(1) geometry & VerseCoord validators, 8B VerseCoord + 8B cfg + 20B Flight Card PODs (0 pad)     | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_vault_types | asm_safe                                              | || [EXT] FORMAT    ||
// || | @width_ladder  compact 80 -> active 100 -> audit 121 -> sovereign 143 + 1 LF = 144 B (4-rec slab = 576 B)       | || [EXT] LADDER    ||
// || | @envelope      GEOM_LOCK | 144B | Z:+1/0/-1 | VerseCoord 8B [1..31102] | MODE=0x08..0x0F | BATON=0x01 | 0641..6 | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:vault_types subsystems:3 class:c_header floor:2 leaf:0                  | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude.h, codes.h, chassis/view.h | out: vault/{block..vault}.h (0x03..0x3F), readers/, fs/ | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Cross-ladder O(1) sealed joints ONLY: zero runtime *_is_ready() calls into Floor 0/1/2A.      | || [M.6] INVAR 2   ||
// || |                3. Exact 8B omnicode_verse_coord_t matching trit/cube.h (243=9*27, 1..31102) & 0x0641..0x0646.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Chronicles 3:3                                                                               : || [Z:-1] KJV (0)  ||
// ||   :   "Now these are the things wherein Solomon was instructed for the building of the house of God. The length   : || [Z:-1] ANCHOR   ||
// ||   :    by cubits after the first measure was threescore cubits, and the breadth twenty cubits."                   : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Ezekiel 41:17                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "to [the space] above the door, even to the inner house, and outside, and by all the wall round about       : || [Z:-1] LIGHT    ||
// ||   :    inside and outside, by measure."                                                                           : || [Z:-1] LIGHT+   ||
// ||   : @principle     Measure every 144-byte vault record, depth plane, and 8-byte verse coordinate by exact rule    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:295890c2917c3e8f633116a9:9ff01e52b0434c97d588360f7b283656ef227648eeb76f80      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Sets the tape measure for every OmniCode file -- 144 bytes per row, 143 printable    : || [M.8] HUMAN     ||
// ||   :     columns, three depth layers (roof, workshop, sanctuary), and compact 8-byte Scripture verse tags.         : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2G Leaf 0 (0x01, Limb 0x0040) locking Option A stride,   : || [M.8] ENGINE    ||
// ||   :     Z:+1/0/-1 enums, wall classifiers, 8B omnicode_verse_coord_t (243=9*27), 8B/20B PODs & 0x0641..0x0646.    : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 144B hull constants, 8B VerseCoord POD & ALGO-02 V2 witness locked; yielding Static X -> Block 2.   : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Vault Types Intake & PODs         | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 2G Leaf 0 Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 2G Leaf 0 foundation.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Floor 0/1/2A Intake Firewall : Includes prelude.h, codes.h, chassis/view.h & opens extern "C".       | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, Limb 0x0040, 144B hull, Z:+1/0/-1, 0x0641..0646 & 0x01 baton.  | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 2 clamped valves & 8B VerseCoord + 8B/20B Flight Cards.  | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience geometry model + verified class=c_header intake seal.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 2G Leaf 0 once-guard closed at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops re-entry cycles across block.h..vault.h while anchoring clangd to vault/types.h.              | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_VAULT_TYPES_H outside !__ASSEMBLER__ for full GAS .S parity.          | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 2G Leaf 0 Option A 144B geometry, Z-planes & 8B VerseCoord ABI. */                    // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_VAULT_TYPES_H                                                                        // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_VAULT_TYPES_H                                                                      // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0/1/2A Intake Firewall & Extern-C Guard | Z=0 FIREWALL ]-----------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls Floor 0 prelude.h, Floor 2A codes.h, Floor 1 chassis/view.h & opens extern "C".               | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps downward DAG acyclic and cross-checks chassis/view.h 144B record stride with 0 redefinition.  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes ASM-safe bases before !__ASSEMBLER__; checks cross-ladder SEALED joints at compile time.   | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#include "bedrock/chassis/view.h"                                                                                    // | || [O.2] VIEW      ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, 144B Hull Geometry, Z-Planes, 0x0641..0646 & Baton Pins | Z=0 AXIOMS ]-----------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, Limb 0x0040, 144/143/121/100/80/576 hull pins, VerseCoord limits, errors & 0x01 baton. | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates magic literals across all 6 Floor 2G leaves, sub-hub & negative geometry fault probes.   | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Leaf 0 constants; O.3.2 mirrors axioms as hoverable enums & fault-probe tokens. | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Limb, Option A Geometry, Error & Baton Pins ]------------------------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 2G Leaf 0 vault/types ABI interface revision pin (Rev 5). */                              // | || [O.3.1] DOC_REV ||
#define OMNI_VAULT_TYPES_INTERFACE_REV OMNI_U_CONST(5)                                                             // ==| || [PIN] REV=5     ||
#ifndef OMNI_VAULT_INTERFACE_REV                                                                                     // | || [O.3.1] VRV_IF  ||
/** @brief Canonical Track 0 Floor 2G vault interface revision pinned to Rev 5 (5). */                               // | || [O.3.1] DOC_VRV ||
#define OMNI_VAULT_INTERFACE_REV OMNI_U_CONST(5)                                                                   // ==| || [PIN] VREV=5    ||
#endif /* OMNI_VAULT_INTERFACE_REV */                                                                                // | || [O.3.1] VRV_END ||
#if (OMNI_VAULT_INTERFACE_REV != OMNI_VAULT_TYPES_INTERFACE_REV)                                                     // | || [O.3.1] CLM_VRV ||
#error "O.3 OMNI_VAULT_INTERFACE_REV diverged from OMNI_VAULT_TYPES_INTERFACE_REV (5)"                               // | || [O.3.1] ERR_VRV ||
#endif                                                                                                               // | || [O.3.1] END_VRV ||
#ifndef OMNI_VAULT_BEDROCK_LIMB_BIT                                                                                  // | || [O.3.1] LMB_IF  ||
/** @brief Future Bedrock Bit 6 limb assignment for Floor 2G vault/ (0x0040, Wave D mount). */                       // | || [O.3.1] DOC_LMB ||
#define OMNI_VAULT_BEDROCK_LIMB_BIT OMNI_U_CONST(0x0040)                                                           // ==| || [PIN] LIMB_40   ||
#endif /* OMNI_VAULT_BEDROCK_LIMB_BIT */                                                                             // | || [O.3.1] LMB_END ||
/** @brief Immutable Option A fixed vault record stride in bytes (143 printable + 1 LF = 144 B). */                  // | || [O.3.1] DOC_REC ||
#define OMNI_VAULT_TYPES_RECORD_BYTES_ABS OMNI_U_CONST(144)                                                        // ==| || [PIN] REC=144   ||
/** @brief Immutable Option A Sovereign printable line ceiling (143 cols). */                                        // | || [O.3.1] DOC_143 ||
#define OMNI_VAULT_TYPES_SOVEREIGN_COLS OMNI_U_CONST(143)                                                          // ==| || [PIN] COL=143   ||
/** @brief Immutable Option A audit-rail divider column (121). */                                                    // | || [O.3.1] DOC_121 ||
#define OMNI_VAULT_TYPES_AUDIT_DIV_COL OMNI_U_CONST(121)                                                             // | || [PIN] AUD=121   ||
/** @brief Immutable Option A active code lane ceiling (100 cols). */                                                // | || [O.3.1] DOC_100 ||
#define OMNI_VAULT_TYPES_ACTIVE_COLS OMNI_U_CONST(100)                                                               // | || [PIN] ACT=100   ||
/** @brief Immutable Option A compact beam ceiling (80 cols). */                                                     // | || [O.3.1] DOC_80  ||
#define OMNI_VAULT_TYPES_COMPACT_COLS OMNI_U_CONST(80)                                                               // | || [PIN] CMP=80    ||
/** @brief Immutable 4-record slab depth (4 x 144 B = 576 B = 9 x 64B cachelines). */                                // | || [O.3.1] DOC_SL4 ||
#define OMNI_VAULT_TYPES_SLAB_RECORDS OMNI_U_CONST(4)                                                                // | || [PIN] SLB=4     ||
/** @brief Immutable ideal 4-record vault slab byte size (576 B). */                                                 // | || [O.3.1] DOC_576 ||
#define OMNI_VAULT_TYPES_SLAB_BYTES OMNI_U_CONST(576)                                                                // | || [PIN] SLB=576   ||
/** @brief Canonical VX02 bounds mirrored for passive 8B omnicode_verse_coord_t validation. */                       // | || [O.3.1] DOC_VCB ||
#define OMNI_VAULT_TYPES_CANON_VERSES OMNI_U_CONST(31102)                                                            // | || [PIN] VRS=31102 ||
#define OMNI_VAULT_TYPES_CUBE_STRIDE OMNI_U_CONST(243)                                                               // | || [PIN] STR=243   ||
#define OMNI_VAULT_TYPES_CUBE_COUNT OMNI_U_CONST(128)                                                                // | || [PIN] CUB=128   ||
#define OMNI_VAULT_TYPES_ANCHOR_COUNT OMNI_U_CONST(9)                                                                // | || [PIN] ANC=9     ||
#define OMNI_VAULT_TYPES_POS_COUNT OMNI_U_CONST(27)                                                                  // | || [PIN] POS=27    ||
/** @brief Leaf 0 mode lane bits (0x01 HULL | 0x02 ZPLANE | 0x04 VERSE_COORD | 0x08 GEOM_LOCK). */                   // | || [O.3.1] DOC_MOD ||
#define OMNI_VAULT_TYPES_MODE_HULL OMNI_U_CONST(0x01)                                                                // | || [PIN] M_HULL    ||
#define OMNI_VAULT_TYPES_MODE_ZPLANE OMNI_U_CONST(0x02)                                                              // | || [PIN] M_ZPLN    ||
#define OMNI_VAULT_TYPES_MODE_VCOORD OMNI_U_CONST(0x04)                                                              // | || [PIN] M_VCRD    ||
#define OMNI_VAULT_TYPES_MODE_GEOM_LOCK OMNI_U_CONST(0x08)                                                         // ==| || [PIN] G_LOCK    ||
#define OMNI_VAULT_TYPES_MODE_ALL OMNI_U_CONST(0x0F)                                                               // ==| || [PIN] MODE_0F   ||
/** @brief Required upstream cross-ladder compile-time masks (Floor 0 0xFF, Floor 2A 0x01). */                       // | || [O.3.1] DOC_UP  ||
#define OMNI_VAULT_TYPES_UPSTREAM_PRELUDE_MASK OMNI_U_CONST(0xFF)                                                    // | || [PIN] UP_PRE    ||
#define OMNI_VAULT_TYPES_UPSTREAM_CODES_BIT OMNI_U_CONST(0x01)                                                       // | || [PIN] UP_COD    ||
/** @brief Floor 2G Leaf 0 DAG bit & cumulative baton mask (0x01 = types.h). */                                      // | || [O.3.1] DOC_BT  ||
#define OMNI_VAULT_TYPES_LEAF_BIT OMNI_U_CONST(0x01)                                                                 // | || [PIN] LEAF_01   ||
#define OMNI_VAULT_TYPES_BATON_BIT OMNI_VAULT_TYPES_LEAF_BIT                                                       // ==| || [PIN] BATON_01  ||
#define OMNI_VAULT_TYPES_CUMULATIVE_MASK OMNI_U_CONST(0x01)                                                        // ==| || [PIN] CUMUL_01  ||
#define OMNI_VAULT_TYPES_BATON_MASK OMNI_VAULT_TYPES_CUMULATIVE_MASK                                                 // | || [PIN] BMASK_01  ||
/** @brief Exact ABI POD byte sizes for Leaf 0 (8B cfg, 8B VerseCoord, 20B Flight Card). */                          // | || [O.3.1] DOC_SZ  ||
#define OMNI_VAULT_TYPES_CFG_BYTES OMNI_U_CONST(8)                                                                   // | || [PIN] CFG_8B    ||
#define OMNI_VAULT_TYPES_VERSE_COORD_BYTES OMNI_U_CONST(8)                                                         // ==| || [PIN] VC_8B     ||
#define OMNI_VAULT_TYPES_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                          // | || [PIN] FC_20B    ||
/** @brief Exact Rank-0 error codes for bedrock/vault/types.h (0x0641..0x0646). */                                   // | || [O.3.1] DOC_EC  ||
#define OMNI_VAULT_TYPES_ERR_VOID_REV OMNI_U_CONST(0x0641)                                                           // | || [ERR] 0x0641    ||
#define OMNI_VAULT_TYPES_ERR_GEOM_LOCK OMNI_U_CONST(0x0642)                                                          // | || [ERR] 0x0642    ||
#define OMNI_VAULT_TYPES_ERR_STRIDE_BOUNDS OMNI_U_CONST(0x0643)                                                      // | || [ERR] 0x0643    ||
#define OMNI_VAULT_TYPES_ERR_VERSE_PARITY OMNI_U_CONST(0x0644)                                                       // | || [ERR] 0x0644    ||
#define OMNI_VAULT_TYPES_ERR_CFG_CORRIDOR OMNI_U_CONST(0x0645)                                                       // | || [ERR] 0x0645    ||
#define OMNI_VAULT_TYPES_ERR_AWAIT_HOLD OMNI_U_CONST(0x0646)                                                         // | || [ERR] 0x0646    ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors, Z-Plane Constants & Fault Probes (!__ASSEMBLER__) ]----------------------- | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 2G Leaf 0 axioms for IDE tooling. */                             // | || [O.3.2] DOC_AX  ||
enum omnicode_vault_types_axioms {                                                                                   // | || [O.3.2] EN_AX   ||
  OMNI_VAULT_TYPES_AXIOM_REV = 5,         /**< Immutable Rev 5 Leaf 0 ABI version pin. */                            // | || [AX] REV=5      ||
  OMNI_VAULT_TYPES_AXIOM_REC_BYTES = 144, /**< Fixed Option A 144-byte record stride. */                             // | || [AX] REC=144    ||
  OMNI_VAULT_TYPES_AXIOM_COLS = 143,      /**< Fixed Option A 143 printable columns. */                              // | || [AX] COL=143    ||
  OMNI_VAULT_TYPES_AXIOM_VC_BYTES = 8,    /**< Fixed 8-byte omnicode_verse_coord_t POD size. */                      // | || [AX] VC=8       ||
  OMNI_VAULT_TYPES_AXIOM_CFG_BYTES = 8,   /**< Fixed 8-byte Leaf 0 policy POD size. */                               // | || [AX] CFG=8      ||
  OMNI_VAULT_TYPES_AXIOM_FC_BYTES = 20,   /**< Fixed 20-byte Leaf 0 Flight Card size. */                             // | || [AX] FC=20      ||
  OMNI_VAULT_TYPES_AXIOM_BATON = 0x01     /**< Floor 2G Leaf 0 baton bit (0x01). */                                  // | || [AX] BATON=0X01 ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Z-depth architectural planes (+1 Roof, 0 Workshop, -1 Sanctuary). */                                      // | || [O.3.2] DOC_ZP  ||
typedef enum omnicode_vault_z_plane {                                                                                // | || [O.3.2] EN_ZP   ||
  OMNI_VAULT_Z_SANCTUARY = -1, /**< Z=-1 Recessed Sanctuary (Scripture seals & contracts). */                        // | || [Z:-1] SANCT    ||
  OMNI_VAULT_Z_WORKSHOP = 0,   /**< Z=0 Active Workshop floor (active C/TOML/stone chambers). */                     // | || [Z:0] WORK      ||
  OMNI_VAULT_Z_ROOF = 1        /**< Z=+1 Block Roof / Outer Hull perimeter banner. */                                // | || [Z:+1] ROOF     ||
} omnicode_vault_z_plane_t;                                                                                          // | || [O.3.2] END_ZP  ||
/** @brief Scripture witness translation tag for 8B omnicode_verse_coord_t. */                                       // | || [O.3.2] DOC_TR  ||
typedef enum omnicode_verse_translation {                                                                            // | || [O.3.2] EN_TR   ||
  OMNI_VERSE_TRANS_KJV = 0,       /**< 0: KJV (0) immutable anchor / encrypt witness. */                             // | || [TR] KJV=0      ||
  OMNI_VERSE_TRANS_WEB = 1,       /**< 1: WEB (+1) plain-speech light / decrypt witness. */                          // | || [TR] WEB=1      ||
  OMNI_VERSE_TRANS_THIRD_KEY = 2  /**< 2: Block 5 Triadic 3rd-key echo witness. */                                   // | || [TR] 3RD=2      ||
} omnicode_verse_translation_t;                                                                                      // | || [O.3.2] END_TR  ||
/** @brief VerseCoord flag bits (bit0=valid, bit1=nudge, bit2=sealed). */                                            // | || [O.3.2] DOC_VF  ||
#define OMNI_VERSE_COORD_FLAG_VALID ((uint8_t)OMNI_U_CONST(0x01))                                                    // | || [PIN] VF_VLD    ||
#define OMNI_VERSE_COORD_FLAG_NUDGE ((uint8_t)OMNI_U_CONST(0x02))                                                    // | || [PIN] VF_NDG    ||
#define OMNI_VERSE_COORD_FLAG_SEALED ((uint8_t)OMNI_U_CONST(0x04))                                                   // | || [PIN] VF_SLD    ||
#define OMNI_VERSE_COORD_FLAG_MASK ((uint8_t)OMNI_U_CONST(0x07))                                                     // | || [PIN] VF_MSK    ||
/** @brief Fault-probe tokens for Section 2 never-fail tests (0x0641..0x0646). */                                    // | || [O.3.2] DOC_FP  ||
#define OMNI_VAULT_TYPES_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                 // | || [PIN] VOID_16   ||
#define OMNI_VAULT_TYPES_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                       // | || [PIN] VOID_0    ||
#define OMNI_VAULT_TYPES_STALE_REV4 ((uint16_t)OMNI_U_CONST(4))                                                      // | || [PIN] STALE_4   ||
#define OMNI_VAULT_TYPES_POISON_NO_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                // | || [PIN] NO_LK     ||
#define OMNI_VAULT_TYPES_POISON_HIGH_MODE ((uint8_t)OMNI_U_CONST(0x1F))                                              // | || [PIN] HI_MD     ||
#define OMNI_VAULT_TYPES_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                 // | || [PIN] NRW_0B    ||
/** @brief Hoisted Z-classifier, record-ceiling & [C<cube>.<intra>] short-form constants. */                         // | || [O.3.2] DOC_SH  ||
#define OMNI_VAULT_TYPES_U32_MAX_REC ((uint64_t)0xFFFFFFFFULL)                                                       // | || [PIN] U32_REC   ||
#define OMNI_VAULT_TYPES_DEC_BASE ((uint32_t)OMNI_U_CONST(10))                                                       // | || [PIN] DEC_10    ||
#define OMNI_VAULT_VCOORD_SHORT_MIN_LEN ((size_t)OMNI_U_CONST(6))                                                    // | || [PIN] VCS_MN6   ||
#define OMNI_VAULT_VCOORD_SHORT_MAX_LEN ((size_t)OMNI_U_CONST(10))                                                   // | || [PIN] VCS_MX10  ||
#define OMNI_VAULT_VCOORD_SHORT_BUF_CAP ((size_t)OMNI_U_CONST(12))                                                   // | || [PIN] VCS_BP12  ||
#define OMNI_VAULT_VCOORD_DEC_CAP ((size_t)OMNI_U_CONST(4))                                                          // | || [PIN] VCS_DC4   ||
#define OMNI_VAULT_TYPES_Z_ACTIVE_LEN ((size_t)OMNI_U_CONST(122))                                                    // | || [PIN] Z_ACT122  ||
#define OMNI_VAULT_TYPES_Z_TAG_LEN ((size_t)OMNI_U_CONST(6))                                                         // | || [PIN] Z_TAG6    ||
#define OMNI_VAULT_TYPES_Z_ROOF_LEN ((size_t)OMNI_U_CONST(4))                                                        // | || [PIN] Z_RF4     ||
#define OMNI_VAULT_TYPES_Z_SANCT_LEN ((size_t)OMNI_U_CONST(5))                                                       // | || [PIN] Z_SN5     ||
#define OMNI_VAULT_TYPES_Z_COL_LEN ((size_t)OMNI_U_CONST(4))                                                         // | || [PIN] Z_CL4     ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Clamps & Fixed 8B/20B Vault Types PODs | Z=0 FALLBACK ]-----------------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps Leaf 0 valves & defines 8B VerseCoord, 8B cfg & 20B card.       | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps mode_mask & record_bytes bound cleanly to config/bedrock_config.toml with zero magic drift.   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps 2 valves; O.4.3 defines provenance, status & fixed-width PODs.    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 0 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_VAULT_TYPES_HAS_GEN_CONFIG 1                                                                            // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_VAULT_TYPES_HAS_GEN_CONFIG                                                                              // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_VAULT_TYPES_HAS_GEN_CONFIG 0                                                                            // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 2G Leaf 0 O.4.1 intake seam. */                             // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_VAULT_TYPES_HAS_GEN_CONFIG                                                  // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if !defined(OMNI_VAULT_TYPES_DEF_MODE_MASK) && defined(OMNI_VAULT_TYPES_DEF_MODE_HEX)                               // | || [O.4.1] BR_HEX  ||
#define OMNI_VAULT_TYPES_DEF_MODE_MASK OMNI_VAULT_TYPES_DEF_MODE_HEX                                                 // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if (OMNI_VAULT_TYPES_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                       // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_VAULT_TYPES_CFG_INJECTED 1                                                                              // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_VAULT_TYPES_DEF_MODE_MASK) || defined(OMNI_VAULT_TYPES_RECORD_BYTES)                              // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or RECORD_BYTES override was set. */                     // | || [O.4.1] DOC_IN2 ||
#define OMNI_VAULT_TYPES_CFG_INJECTED 1                                                                              // | || [O.4.1] INJ_ON2 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 fallback defaults apply. */                            // | || [O.4.1] DOC_IN0 ||
#define OMNI_VAULT_TYPES_CFG_INJECTED 0                                                                              // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Vault Types Policy Valves & Immutable O.3 Axiom Clamps ]------------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_VAULT_TYPES_DEF_MODE_MASK                                                                               // | || [O.4.2] IF_MOD  ||
#define OMNI_VAULT_TYPES_DEF_MODE_MASK OMNI_VAULT_TYPES_MODE_ALL                                                     // | || [DFLT] MOD=0X0F ||
#endif                                                                                                               // | || [O.4.2] END_MOD ||
#ifndef OMNI_VAULT_TYPES_RECORD_BYTES                                                                                // | || [O.4.2] IF_REC  ||
#define OMNI_VAULT_TYPES_RECORD_BYTES OMNI_VAULT_TYPES_RECORD_BYTES_ABS                                              // | || [DFLT] REC=144  ||
#endif                                                                                                               // | || [O.4.2] END_REC ||
#if (OMNI_VAULT_TYPES_DEF_MODE_MASK > OMNI_VAULT_TYPES_MODE_ALL)                                                     // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_VAULT_TYPES_DEF_MODE_MASK breached O.3 4-bit ceiling (0x0F)"                                        // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_VAULT_TYPES_DEF_MODE_MASK & OMNI_VAULT_TYPES_MODE_GEOM_LOCK) == 0U)                                       // | || [O.4.2] CLM_MLK ||
#error "O.4 OMNI_VAULT_TYPES_DEF_MODE_MASK disarmed mandatory bit 3 GEOM_LOCK (0x08)"                                // | || [O.4.2] ERR_MLK ||
#endif                                                                                                               // | || [O.4.2] END_CML ||
#if (OMNI_VAULT_TYPES_RECORD_BYTES != OMNI_VAULT_TYPES_RECORD_BYTES_ABS)                                             // | || [O.4.2] CLM_REC ||
#error "O.4 OMNI_VAULT_TYPES_RECORD_BYTES must equal immutable Option A 144 B"                                       // | || [O.4.2] ERR_REC ||
#endif                                                                                                               // | || [O.4.2] END_REC ||
// || | ---[ O.4.3: Twin-Rail Enums, 8B VerseCoord POD, 8B Policy POD & 20B Flight Card ]------------------------------ | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Orthogonal 2-bit provenance bitmask (FALLBACK=0, CONFIG=1, DATA=2, CONFIG_DATA=3). */                     // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_vault_types_source OMNI_ENUM_U32 {                                                             // | || [O.4.3] EN_SRC  ||
  OMNI_VAULT_TYPES_SRC_FALLBACK = 0,    /**< Pure O.4.2 survival fallback (0:AWAIT). */                              // | || [O.4.3] SRC_FLB ||
  OMNI_VAULT_TYPES_SRC_CONFIG = 1,      /**< Config bit: header/-D or config/ (0:AWAIT). */                          // | || [O.4.3] SRC_CFG ||
  OMNI_VAULT_TYPES_SRC_DATA = 2,        /**< Data bit: caller or data/abi/ payload. */                               // | || [O.4.3] SRC_DAT ||
  OMNI_VAULT_TYPES_SRC_CONFIG_DATA = 3  /**< Combined CONFIG|DATA overlay (0:AWAIT). */                              // | || [O.4.3] SRC_CFD ||
} omnicode_vault_types_source_t;                                                                                     // | || [O.4.3] END_SRC ||
/** @brief Quad-state -SI control status for Floor 2G Leaf 0 vault/types (+1/0/-1/-2). */                            // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_vault_types_status {                                                                           // | || [O.4.3] EN_ST   ||
  OMNI_VAULT_TYPES_PROCEED = 1,   /**< +1:PROCEED: 144B hull, Z-plane & VerseCoord verified. */                      // | || [+1] PROCEED    ||
  OMNI_VAULT_TYPES_AWAIT = 0,     /**< 0:AWAIT: Fallback/config hold or narrowed mode (0x0646). */                   // | || [0] AWAIT       ||
  OMNI_VAULT_TYPES_ROLLBACK = -1, /**< -1:ROLLBACK: Stride/Z/VerseCoord/null reject (0643..45). */                   // | || [-1] ROLLBACK   ||
  OMNI_VAULT_TYPES_HALT = -2      /**< NULL:HALT (-2): Void rev or GEOM_LOCK breach (0x0641..42). */                 // | || [NULL] HALT     ||
} omnicode_vault_types_status_t;                                                                                     // | || [O.4.3] END_ST  ||
/** @brief Quad-state CPI- perceptual clarity rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                   // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_vault_types_cpi_signal {                                                                       // | || [O.4.3] EN_CPI  ||
  OMNI_VAULT_TYPES_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed Leaf 0 geometry ground. */                            // | || [+1] CPI_CLEAR  ||
  OMNI_VAULT_TYPES_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on config or narrow mode. */                         // | || [0] CPI_CATCH   ||
  OMNI_VAULT_TYPES_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary throw on geometry/coord fault. */                 // | || [-1] CPI_THROW  ||
  OMNI_VAULT_TYPES_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed tripwire on void/lock breach. */                 // | || [NULL] CPI_TRIP ||
} omnicode_vault_types_cpi_signal_t;                                                                                 // | || [O.4.3] END_CPI ||
/** @brief Passive 8B Scripture coord POD shared by covenant.h & scripture.h (2B align, 0 pad). */                   // | || [O.4.3] DOC_VC  ||
typedef struct omnicode_verse_coord {                                                                                // | || [O.4.3] STR_VC  ||
  uint16_t ordinal;        /**< Canonical 1-based ordinal [1..31102] (0 = unset, bytes 0..1). */                     // | || [POD] ORDINAL   ||
  uint8_t cube_idx;        /**< VX02 hypercube index [0..127] = (ordinal - 1) / 243 (byte 2). */                     // | || [POD] CUBE_IDX  ||
  uint8_t intra_offset;    /**< Intra-cube offset [0..242] = (ordinal - 1) % 243 (byte 3). */                        // | || [POD] INTRA_OFF ||
  uint8_t anchor_idx;      /**< Anchor sub-cube [0..8] = intra_offset / 27 (byte 4). */                              // | || [POD] ANCHOR    ||
  uint8_t pos_idx;         /**< 3x3x3 anchor position [0..26] = intra_offset % 27 (byte 5). */                       // | || [POD] POS_27    ||
  uint8_t translation_tag; /**< Witness translation (0=KJV, 1=WEB, 2=THIRD_KEY, byte 6). */                          // | || [POD] TRANS     ||
  uint8_t flags;           /**< Flag mask (bit0=valid, bit1=nudge, bit2=sealed, byte 7). */                          // | || [POD] FLAGS     ||
} omnicode_verse_coord_t;                                                                                          // ==| || [POD] END_VC    ||
/** @brief Stack-only 8B POD Leaf 0 vault/types policy card (2B align, 0 pad, #[repr(C)] ready). */                  // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_vault_types_cfg {                                                                            // | || [O.4.3] STR_CFG ||
  uint16_t interface_rev; /**< Interface rev pinned at 5 (bytes 0..1). */                                            // | || [POD] REV       ||
  uint16_t record_bytes;  /**< Option A record stride pinned at 144 (bytes 2..3). */                                 // | || [POD] REC_144   ||
  uint8_t mode_mask;      /**< Mode lane mask (0x08..0x0F; bit 3 GEOM_LOCK, byte 4). */                              // | || [POD] MODE_MSK  ||
  uint8_t sovereign_cols; /**< Printable Option A line width pinned at 143 (byte 5). */                              // | || [POD] COLS_143  ||
  uint8_t audit_div_col;  /**< Audit divider column pinned at 121 (byte 6). */                                       // | || [POD] DIV_121   ||
  uint8_t reserved_pad;   /**< Zero-initialized ABI pad byte (must stay 0, byte 7). */                               // | || [POD] PAD_ZERO  ||
} omnicode_vault_types_cfg_t;                                                                                      // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 0 posture & 0x01 baton. */                                   // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_vault_types_flight_card {                                                                    // | || [O.4.3] STR_FC  ||
  uint32_t interface_rev;  /**< Interface rev pinned to 5 (bytes 0..3). */                                           // | || [FC] REV        ||
  uint16_t record_bytes;   /**< Active Option A record stride (144, bytes 4..5). */                                  // | || [FC] REC_BYTES  ||
  uint16_t last_err;       /**< Diagnostic error code (0 or 0x0641..0x0646, bytes 6..7). */                          // | || [FC] LAST_ERR   ||
  uint8_t mode_mask;       /**< Resolved 4-lane mode mask (0x08..0x0F, byte 8). */                                   // | || [FC] MODE_MSK   ||
  uint8_t upstream_mask;   /**< Verified upstream Floor 2A codes bit (0x01, byte 9). */                              // | || [FC] UP_MASK    ||
  uint8_t source;          /**< Provenance omnicode_vault_types_source_t (0..3, byte 10). */                         // | || [FC] SOURCE     ||
  uint8_t commit_ok;       /**< Commit gate latch (1 = committed, 0 = refused, byte 11). */                          // | || [FC] COMMIT     ||
  int8_t sec1_verify;      /**< Section 1 Always-Pass T4 signal (byte 12). */                                        // | || [FC] SEC1       ||
  int8_t sec2_validate;    /**< Section 2 Never-Fail T4 signal (byte 13). */                                         // | || [FC] SEC2       ||
  int8_t sec3_triad;       /**< Section 3 Triad Gate T4 signal (byte 14). */                                         // | || [FC] SEC3       ||
  int8_t sec4_emerge;      /**< Section 4 Emergence T4 signal (byte 15). */                                          // | || [FC] SEC4       ||
  int8_t macro_cpi;        /**< Macro CPI- clarity rail (+1/0/-1/-2, byte 16). */                                    // | || [FC] MACRO_CPI  ||
  int8_t micro_si;         /**< Micro -SI control rail (+1/0/-1/-2, byte 17). */                                     // | || [FC] MICRO_SI   ||
  int8_t final_t4;         /**< Final combined T4 verdict (+1/0/-1/-2, byte 18). */                                  // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;      /**< Cumulative Floor 2G baton handed forward (0x01 or 0x00, byte 19). */                 // | || [FC] BATON      ||
} omnicode_vault_types_flight_card_t;                                                                              // ==| || [FC] END_FC     ||
/** @brief Default Floor 2G Leaf 0 policy card reflecting active O.4.2 valves. */                                    // | || [O.4.3] DOC_DCF ||
#define OMNI_VAULT_TYPES_DEFAULT_CFG omni_vault_types_default_cfg()                                                  // | || [O.4.3] DEF_CF  ||
/** @brief Build default Floor 2G Leaf 0 policy card using O.4.2 active valves. */                                   // | || [O.4.3] DOC_DFN ||
OMNI_NODISCARD static inline omnicode_vault_types_cfg_t                                                              // | || [O.4.3] FN_DCF  ||
omni_vault_types_default_cfg(void) OMNI_NOEXCEPT {                                                                   // | || [O.4.3] FN_DCF2 ||
  omnicode_vault_types_cfg_t c;                                                                                      // | || [O.4.3] DCF_VAR ||
  c.interface_rev = (uint16_t)OMNI_VAULT_TYPES_INTERFACE_REV;                                                        // | || [O.4.3] DCF_RV  ||
  c.record_bytes = (uint16_t)OMNI_VAULT_TYPES_RECORD_BYTES;                                                          // | || [O.4.3] DCF_RC  ||
  c.mode_mask = (uint8_t)OMNI_VAULT_TYPES_DEF_MODE_MASK;                                                             // | || [O.4.3] DCF_MD  ||
  c.sovereign_cols = (uint8_t)OMNI_VAULT_TYPES_SOVEREIGN_COLS;                                                       // | || [O.4.3] DCF_CL  ||
  c.audit_div_col = (uint8_t)OMNI_VAULT_TYPES_AUDIT_DIV_COL;                                                         // | || [O.4.3] DCF_DV  ||
  c.reserved_pad = 0U;                                                                                               // | || [O.4.3] DCF_PD  ||
  return c;                                                                                                        // ==| || [O.4.3] DCF_RET ||
}                                                                                                                    // | || [O.4.3] END_DCF ||
/** @brief Pure immutable fallback policy card pinned to O.3 Option A geometry. */                                   // | || [O.4.3] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_vault_types_cfg_t                                                              // | || [O.4.3] FN_FCF  ||
omni_vault_types_fallback_cfg(void) OMNI_NOEXCEPT {                                                                  // | || [O.4.3] FN_FCF2 ||
  omnicode_vault_types_cfg_t c;                                                                                      // | || [O.4.3] FCF_VAR ||
  c.interface_rev = (uint16_t)OMNI_VAULT_TYPES_INTERFACE_REV;                                                        // | || [O.4.3] FCF_RV  ||
  c.record_bytes = (uint16_t)OMNI_VAULT_TYPES_RECORD_BYTES_ABS;                                                      // | || [O.4.3] FCF_RC  ||
  c.mode_mask = (uint8_t)OMNI_VAULT_TYPES_MODE_ALL;                                                                  // | || [O.4.3] FCF_MD  ||
  c.sovereign_cols = (uint8_t)OMNI_VAULT_TYPES_SOVEREIGN_COLS;                                                       // | || [O.4.3] FCF_CL  ||
  c.audit_div_col = (uint8_t)OMNI_VAULT_TYPES_AUDIT_DIV_COL;                                                         // | || [O.4.3] FCF_DV  ||
  c.reserved_pad = 0U;                                                                                               // | || [O.4.3] FCF_PD  ||
  return c;                                                                                                        // ==| || [O.4.3] FCF_RET ||
}                                                                                                                    // | || [O.4.3] END_FCF ||
/** @brief Immutable fallback Floor 2G Leaf 0 policy card pinned to O.3 axioms. */                                   // | || [O.4.3] DOC_FCM ||
#define OMNI_VAULT_TYPES_FALLBACK_CFG omni_vault_types_fallback_cfg()                                                // | || [O.4.3] FLB_CF  ||
/** @brief True iff provenance tag lies within the 2-bit bitmask corridor [0..3]. */                                 // | || [O.4.3] DOC_SV  ||
OMNI_NODISCARD static inline bool omni_vault_types_source_is_valid(                                                  // | || [O.4.3] FN_SV   ||
    omnicode_vault_types_source_t src) OMNI_NOEXCEPT {                                                               // | || [O.4.3] ARG_SV  ||
  return (unsigned int)src <= (unsigned int)OMNI_VAULT_TYPES_SRC_CONFIG_DATA;                                      // ==| || [O.4.3] SV_RET  ||
}                                                                                                                    // | || [O.4.3] END_SV  ||
/** @brief True iff provenance is pure Block 2 O.4.2 survival fallback (0). */                                       // | || [O.4.3] DOC_SF  ||
OMNI_NODISCARD static inline bool omni_vault_types_source_is_fallback(                                               // | || [O.4.3] FN_SF   ||
    omnicode_vault_types_source_t src) OMNI_NOEXCEPT {                                                               // | || [O.4.3] ARG_SF  ||
  return src == OMNI_VAULT_TYPES_SRC_FALLBACK;                                                                     // ==| || [O.4.3] SF_RET  ||
}                                                                                                                    // | || [O.4.3] END_SF  ||
/** @brief True iff valid provenance carries the config bit (CONFIG=1 or CONFIG_DATA=3). */                          // | || [O.4.3] DOC_SC  ||
OMNI_NODISCARD static inline bool omni_vault_types_source_has_config(                                                // | || [O.4.3] FN_SC   ||
    omnicode_vault_types_source_t src) OMNI_NOEXCEPT {                                                               // | || [O.4.3] ARG_SC  ||
  return omni_vault_types_source_is_valid(src)                                                                       // | || [O.4.3] SC_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_VAULT_TYPES_SRC_CONFIG) != 0U);                                  // ==| || [O.4.3] SC_2    ||
}                                                                                                                    // | || [O.4.3] END_SC  ||
/** @brief True iff valid provenance carries the data bit (DATA=2 or CONFIG_DATA=3). */                              // | || [O.4.3] DOC_SD  ||
OMNI_NODISCARD static inline bool omni_vault_types_source_has_data(                                                  // | || [O.4.3] FN_SD   ||
    omnicode_vault_types_source_t src) OMNI_NOEXCEPT {                                                               // | || [O.4.3] ARG_SD  ||
  return omni_vault_types_source_is_valid(src)                                                                       // | || [O.4.3] SD_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_VAULT_TYPES_SRC_DATA) != 0U);                                    // ==| || [O.4.3] SD_2    ||
}                                                                                                                    // | || [O.4.3] END_SD  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Locks the exact 144-byte line ruler, three depth layers (roof/workshop/sanctuary), and : || [O.5] HUMAN     ||
// ||   :   compact 8-byte Scripture verse coordinate card so every higher vault header speaks the same geometry.       : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Zero-heap, ASM-safe Leaf 0 geometry & 8B omnicode_verse_coord_t base    : || [O.5] ENGINE    ||
// ||   :   cross-checked against chassis/view.h (144 B) and trit/cube.h (243=9*27) via compile-time sealed joints.     : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Floor 0/1/2A intake, GEOM_LOCK & 8B/20B PODs locked; yielding cleanly to Block 3 Body.                        : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Option A Hull, VerseCoord & T4 Policy     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Option A Hull & Z-Planes | [B.2] 8B VerseCoord POD | [B.3] T4 Policy | [B.4] WHY    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header            : Pure header-only Option A hull geometry & 8B VerseCoord validator (0 heap).    | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Hull & Z    : Stride/col/slab checks, Z:+1/0/-1 plane validator & wall/rail classifier.      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> VerseCoord  : 8B omnicode_verse_coord_t constructor, ordinal math (243=9*27) & validator.    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   T4 Policy   : Meet-lattice, CPI<->SI map, 0x0641..0x0646 cfg validator & 1x resolver core.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY    : Everyday + Systems summary & @body_contract (subsystems=3, no_leak=true).      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] Option A 144B Hull Geometry & Z:+1/0/-1 Plane Validators | Z=0 HULL ]-------------------------+ || [B.1] HULL      ||
// || | DOC: WHAT - Validates Option A record stride (144 B), col ceilings (143/121/100/80), slab (576 B) & Z-planes.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives every higher vault & reader header one audited geometry predicate with explicit 0x0643 code.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Pure inline O(1) predicates writing optional uint16_t *out_err on failure without mutating state.   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Option A Stride, Width Ladder, Slab & Z-Plane Predicates ]----------------------------------------- | || [B.1.1] HULL_FN ||
/** @brief True iff Z-plane value lies in {-1 (Sanctuary), 0 (Workshop), +1 (Roof)}. */                              // | || [B.1.1] DOC_ZV  ||
OMNI_NODISCARD static inline bool omni_vault_types_z_valid(int8_t z_plane) OMNI_NOEXCEPT {                           // | || [B.1.1] FN_ZV   ||
  return (z_plane >= (int8_t)OMNI_VAULT_Z_SANCTUARY) && (z_plane <= (int8_t)OMNI_VAULT_Z_ROOF);                    // ==| || [B.1.1] ZV_RET  ||
}                                                                                                                    // | || [B.1.1] END_ZV  ||
/** @brief Validate Option A record stride (144 B), printable cols (143) & audit divider (121). */                   // | || [B.1.1] DOC_HV  ||
OMNI_NODISCARD static inline enum omnicode_vault_types_status omni_vault_types_validate_hull(                        // | || [B.1.1] FN_HV1  ||
    uint16_t record_bytes, uint16_t printable_cols, uint16_t audit_div_col,                                          // | || [B.1.1] FN_HV2  ||
    int8_t z_plane, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                 // | || [B.1.1] FN_HV3  ||
  const bool ok = (record_bytes == (uint16_t)OMNI_VAULT_TYPES_RECORD_BYTES_ABS)                                      // | || [B.1.1] HV_1    ||
      && (printable_cols == (uint16_t)OMNI_VAULT_TYPES_SOVEREIGN_COLS)                                               // | || [B.1.1] HV_2    ||
      && (audit_div_col == (uint16_t)OMNI_VAULT_TYPES_AUDIT_DIV_COL)                                                 // | || [B.1.1] HV_3    ||
      && omni_vault_types_z_valid(z_plane);                                                                          // | || [B.1.1] HV_4    ||
  if (!ok) {                                                                                                         // | || [B.1.1] HV_BAD  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_STRIDE_BOUNDS; }                           // | || [B.1.1] HV_ERR  ||
    return OMNI_VAULT_TYPES_ROLLBACK;                                                                                // | || [B.1.1] HV_RBK  ||
  }                                                                                                                  // | || [B.1.1] HV_END  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] HV_OK0  ||
  return OMNI_VAULT_TYPES_PROCEED;                                                                                 // ==| || [B.1.1] HV_RET  ||
}                                                                                                                    // | || [B.1.1] END_HV  ||
/** @brief Compute byte offset for zero-based Option A line index (line_idx * 144 B). */                             // | || [B.1.1] DOC_OFF ||
OMNI_NODISCARD static inline uint64_t                                                                                // | || [B.1.1] FN_OFF  ||
omni_vault_types_line_offset(uint32_t line_idx) OMNI_NOEXCEPT {                                                      // | || [B.1.1] FN_OFF2 ||
  return (uint64_t)line_idx * (uint64_t)OMNI_VAULT_TYPES_RECORD_BYTES_ABS;                                         // ==| || [B.1.1] OFF_RET ||
}                                                                                                                    // | || [B.1.1] END_OFF ||
/** @brief Verify file byte size is a non-empty exact multiple of 144 B (u32 record count). */                       // | || [B.1.1] DOC_FBV ||
OMNI_NODISCARD static inline enum omnicode_vault_types_status omni_vault_types_file_bytes_valid(                     // | || [B.1.1] FN_FBV1 ||
    uint64_t total_bytes, uint32_t *OMNI_RESTRICT out_records,                                                       // | || [B.1.1] FN_FBV2 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_FBV3 ||
  uint64_t recs = 0ULL;                                                                                              // | || [B.1.1] FBV_RC  ||
  if (out_records == OMNI_NULL) {                                                                                    // | || [B.1.1] FBV_NUL ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_CFG_CORRIDOR; }                            // | || [B.1.1] FBV_NE  ||
    return OMNI_VAULT_TYPES_ROLLBACK;                                                                                // | || [B.1.1] FBV_NR  ||
  }                                                                                                                  // | || [B.1.1] FBV_ENL ||
  if ((total_bytes == 0ULL)                                                                                          // | || [B.1.1] FBV_C1  ||
      || ((total_bytes % (uint64_t)OMNI_VAULT_TYPES_RECORD_BYTES_ABS) != 0ULL)) {                                    // | || [B.1.1] FBV_C2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_STRIDE_BOUNDS; }                           // | || [B.1.1] FBV_SE  ||
    return OMNI_VAULT_TYPES_ROLLBACK;                                                                                // | || [B.1.1] FBV_SR  ||
  }                                                                                                                  // | || [B.1.1] FBV_EC  ||
  recs = total_bytes / (uint64_t)OMNI_VAULT_TYPES_RECORD_BYTES_ABS;                                                  // | || [B.1.1] FBV_DIV ||
  if (recs > OMNI_VAULT_TYPES_U32_MAX_REC) {                                                                         // | || [B.1.1] FBV_OV  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_STRIDE_BOUNDS; }                           // | || [B.1.1] FBV_OE  ||
    return OMNI_VAULT_TYPES_ROLLBACK;                                                                                // | || [B.1.1] FBV_OR  ||
  }                                                                                                                  // | || [B.1.1] FBV_EOV ||
  *out_records = (uint32_t)recs;                                                                                     // | || [B.1.1] FBV_WR  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] FBV_OK0 ||
  return OMNI_VAULT_TYPES_PROCEED;                                                                                 // ==| || [B.1.1] FBV_RET ||
}                                                                                                                    // | || [B.1.1] END_FBV ||
/** @brief Classify a 143-col Option A line into Z=+1 Roof, Z=-1 Sanctuary or Z=0 Workshop. */                       // | || [B.1.1] DOC_CZ  ||
OMNI_NODISCARD static inline enum omnicode_vault_types_status omni_vault_types_classify_z_line(                      // | || [B.1.1] FN_CZ1  ||
    const char *line, size_t len, int8_t *OMNI_RESTRICT out_z,                                                       // | || [B.1.1] FN_CZ2  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_CZ3  ||
  size_t pos = 0U;                                                                                                   // | || [B.1.1] CZ_POS  ||
  if ((line == OMNI_NULL) || (out_z == OMNI_NULL)) {                                                                 // | || [B.1.1] CZ_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_CFG_CORRIDOR; }                            // | || [B.1.1] CZ_NE   ||
    return OMNI_VAULT_TYPES_ROLLBACK;                                                                                // | || [B.1.1] CZ_NR   ||
  }                                                                                                                  // | || [B.1.1] CZ_ENL  ||
  if (len != (size_t)OMNI_VAULT_TYPES_SOVEREIGN_COLS) {                                                              // | || [B.1.1] CZ_LEN  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_STRIDE_BOUNDS; }                           // | || [B.1.1] CZ_LE   ||
    return OMNI_VAULT_TYPES_ROLLBACK;                                                                                // | || [B.1.1] CZ_LR   ||
  }                                                                                                                  // | || [B.1.1] CZ_ELN  ||
  if (omni_span_find_span(line, len, "[Z:+1]", OMNI_VAULT_TYPES_Z_TAG_LEN, &pos)                                     // | || [B.1.1] CZ_RF1  ||
      || omni_span_find_span(line, OMNI_VAULT_TYPES_Z_ACTIVE_LEN, "+===",                                            // | || [B.1.1] CZ_RF2A ||
                             OMNI_VAULT_TYPES_Z_ROOF_LEN, &pos)) {                                                   // | || [B.1.1] CZ_RF2B ||
    *out_z = (int8_t)OMNI_VAULT_Z_ROOF;                                                                              // | || [B.1.1] CZ_WR1  ||
  } else if (omni_span_find_span(line, len, "[Z:-1]", OMNI_VAULT_TYPES_Z_TAG_LEN, &pos)                              // | || [B.1.1] CZ_SN1  ||
             || omni_span_find_span(line, OMNI_VAULT_TYPES_Z_ACTIVE_LEN, "+ - [",                                    // | || [B.1.1] CZ_SN2A ||
                                    OMNI_VAULT_TYPES_Z_SANCT_LEN, &pos)                                              // | || [B.1.1] CZ_SN2B ||
             || omni_span_find_span(line, OMNI_VAULT_TYPES_Z_ACTIVE_LEN, "+ - -",                                    // | || [B.1.1] CZ_SN3A ||
                                    OMNI_VAULT_TYPES_Z_SANCT_LEN, &pos)                                              // | || [B.1.1] CZ_SN3B ||
             || omni_span_find_span(line, OMNI_VAULT_TYPES_Z_ACTIVE_LEN, "  : ",                                     // | || [B.1.1] CZ_SN4A ||
                                    OMNI_VAULT_TYPES_Z_COL_LEN, &pos)) {                                             // | || [B.1.1] CZ_SN4B ||
    *out_z = (int8_t)OMNI_VAULT_Z_SANCTUARY;                                                                         // | || [B.1.1] CZ_WRM  ||
  } else {                                                                                                           // | || [B.1.1] CZ_EL   ||
    *out_z = (int8_t)OMNI_VAULT_Z_WORKSHOP;                                                                          // | || [B.1.1] CZ_WR0  ||
  }                                                                                                                  // | || [B.1.1] CZ_END  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] CZ_OK0  ||
  return OMNI_VAULT_TYPES_PROCEED;                                                                                 // ==| || [B.1.1] CZ_RET  ||
}                                                                                                                    // | || [B.1.1] END_CZ  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Passive 8B omnicode_verse_coord_t Builder & Validator | Z=0 VERSE_COORD ]-------------------+ || [B.2] VCOORD    ||
// || | DOC: WHAT - Encodes and validates 8B omnicode_verse_coord_t across 1..31102 (243 = 9 anchors x 27 positions).   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets covenant.h embed creator_nudge_coord without circularly depending on scripture.h.              | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Enforces exact division/mod parity against trit/cube.h stride (243/27) & flags mask (0x07).         | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: 8B VerseCoord Constructor & Canonical Parity Validator ]------------------------------------------- | || [B.2.1] VC_FN   ||
/** @brief Build canonical 8B omnicode_verse_coord_t from 1..31102 ordinal, trans & flags. */                        // | || [B.2.1] DOC_MK  ||
OMNI_NODISCARD static inline enum omnicode_vault_types_status omni_vault_verse_coord_make(                           // | || [B.2.1] FN_MK1  ||
    uint16_t ordinal, uint8_t translation_tag, uint8_t flags,                                                        // | || [B.2.1] FN_MK2  ||
    omnicode_verse_coord_t *OMNI_RESTRICT out_vc, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                   // | || [B.2.1] FN_MK3  ||
  uint32_t zidx = 0U;                                                                                                // | || [B.2.1] MK_Z    ||
  uint8_t intra = 0U;                                                                                                // | || [B.2.1] MK_IN   ||
  if (out_vc == OMNI_NULL) {                                                                                         // | || [B.2.1] MK_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_CFG_CORRIDOR; }                            // | || [B.2.1] MK_NLE  ||
    return OMNI_VAULT_TYPES_ROLLBACK;                                                                                // | || [B.2.1] MK_NLR  ||
  }                                                                                                                  // | || [B.2.1] MK_NLE2 ||
  if ((ordinal < 1U) || (ordinal > (uint16_t)OMNI_VAULT_TYPES_CANON_VERSES)                                          // | || [B.2.1] MK_C1   ||
      || (translation_tag > (uint8_t)OMNI_VERSE_TRANS_THIRD_KEY)                                                     // | || [B.2.1] MK_C2   ||
      || ((flags & (uint8_t)(~OMNI_VERSE_COORD_FLAG_MASK)) != 0U)) {                                                 // | || [B.2.1] MK_C3   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_VERSE_PARITY; }                            // | || [B.2.1] MK_CE   ||
    return OMNI_VAULT_TYPES_ROLLBACK;                                                                                // | || [B.2.1] MK_CR   ||
  }                                                                                                                  // | || [B.2.1] MK_CE2  ||
  zidx = (uint32_t)(ordinal - 1U);                                                                                   // | || [B.2.1] MK_ZI   ||
  intra = (uint8_t)(zidx % (uint32_t)OMNI_VAULT_TYPES_CUBE_STRIDE);                                                  // | || [B.2.1] MK_IO   ||
  out_vc->ordinal = ordinal;                                                                                         // | || [B.2.1] MK_SO   ||
  out_vc->cube_idx = (uint8_t)(zidx / (uint32_t)OMNI_VAULT_TYPES_CUBE_STRIDE);                                       // | || [B.2.1] MK_SC   ||
  out_vc->intra_offset = intra;                                                                                      // | || [B.2.1] MK_SI   ||
  out_vc->anchor_idx = (uint8_t)(intra / (uint8_t)OMNI_VAULT_TYPES_POS_COUNT);                                       // | || [B.2.1] MK_SA   ||
  out_vc->pos_idx = (uint8_t)(intra % (uint8_t)OMNI_VAULT_TYPES_POS_COUNT);                                          // | || [B.2.1] MK_SP   ||
  out_vc->translation_tag = translation_tag;                                                                         // | || [B.2.1] MK_ST   ||
  out_vc->flags = (uint8_t)(flags | OMNI_VERSE_COORD_FLAG_VALID);                                                    // | || [B.2.1] MK_SF   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] MK_OK0  ||
  return OMNI_VAULT_TYPES_PROCEED;                                                                                 // ==| || [B.2.1] MK_RET  ||
}                                                                                                                    // | || [B.2.1] END_MK  ||
/** @brief Validate an 8B omnicode_verse_coord_t for exact 1..31102 / 243 / 27 canonical parity. */                  // | || [B.2.1] DOC_VV  ||
OMNI_NODISCARD static inline bool omni_vault_verse_coord_valid(                                                      // | || [B.2.1] FN_VV   ||
    const omnicode_verse_coord_t *vc, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                               // | || [B.2.1] ARG_VV  ||
  omnicode_verse_coord_t ref;                                                                                        // | || [B.2.1] VV_REF  ||
  uint16_t mk_err = 0U;                                                                                              // | || [B.2.1] VV_ME   ||
  if (vc == OMNI_NULL) {                                                                                             // | || [B.2.1] VV_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_CFG_CORRIDOR; }                            // | || [B.2.1] VV_NE   ||
    return false;                                                                                                    // | || [B.2.1] VV_NR   ||
  }                                                                                                                  // | || [B.2.1] VV_NE2  ||
  if (omni_vault_verse_coord_make(vc->ordinal, vc->translation_tag, vc->flags, &ref, &mk_err)                        // | || [B.2.1] VV_MK1  ||
      != OMNI_VAULT_TYPES_PROCEED) {                                                                                 // | || [B.2.1] VV_MK2  ||
    if (out_err != OMNI_NULL) { *out_err = mk_err; }                                                                 // | || [B.2.1] VV_MKE  ||
    return false;                                                                                                    // | || [B.2.1] VV_MKR  ||
  }                                                                                                                  // | || [B.2.1] VV_MKE2 ||
  if ((vc->cube_idx != ref.cube_idx) || (vc->intra_offset != ref.intra_offset)                                       // | || [B.2.1] VV_C1   ||
      || (vc->anchor_idx != ref.anchor_idx) || (vc->pos_idx != ref.pos_idx)                                          // | || [B.2.1] VV_C2   ||
      || ((vc->flags & OMNI_VERSE_COORD_FLAG_VALID) == 0U)) {                                                        // | || [B.2.1] VV_C3   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_VERSE_PARITY; }                            // | || [B.2.1] VV_PE   ||
    return false;                                                                                                    // | || [B.2.1] VV_PR   ||
  }                                                                                                                  // | || [B.2.1] VV_CE   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] VV_OK0  ||
  return true;                                                                                                     // ==| || [B.2.1] VV_RET  ||
}                                                                                                                    // | || [B.2.1] END_VV  ||
/** @brief Format validated 8B VerseCoord as NUL-terminated "[C<cube>.<intra>]" (zero libc). */                      // | || [B.2.1] DOC_VFS ||
OMNI_NODISCARD static inline enum omnicode_vault_types_status omni_vault_verse_coord_format_short(                   // | || [B.2.1] FN_VFS1 ||
    const omnicode_verse_coord_t *vc, char *OMNI_RESTRICT dst, size_t cap,                                           // | || [B.2.1] FN_VFS2 ||
    size_t *OMNI_RESTRICT out_len, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                  // | || [B.2.1] FN_VFS3 ||
  char tmp[OMNI_VAULT_VCOORD_SHORT_BUF_CAP];                                                                         // | || [B.2.1] VFS_TMP ||
  size_t pos = 0U;                                                                                                   // | || [B.2.1] VFS_POS ||
  size_t dlen = 0U;                                                                                                  // | || [B.2.1] VFS_DL  ||
  if ((vc == OMNI_NULL) || (dst == OMNI_NULL) || (out_len == OMNI_NULL)) {                                           // | || [B.2.1] VFS_NUL ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_CFG_CORRIDOR; }                            // | || [B.2.1] VFS_NE  ||
    return OMNI_VAULT_TYPES_ROLLBACK;                                                                                // | || [B.2.1] VFS_NR  ||
  }                                                                                                                  // | || [B.2.1] VFS_ENL ||
  if (!omni_vault_verse_coord_valid(vc, out_err)) { return OMNI_VAULT_TYPES_ROLLBACK; }                              // | || [B.2.1] VFS_VV  ||
  tmp[pos++] = '[';                                                                                                  // | || [B.2.1] VFS_B0  ||
  tmp[pos++] = 'C';                                                                                                  // | || [B.2.1] VFS_B1  ||
  if (!omni_dec_write_u64(tmp + pos, OMNI_VAULT_VCOORD_DEC_CAP, (uint64_t)vc->cube_idx, &dlen)) {                    // | || [B.2.1] VFS_CB1 ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_VERSE_PARITY; }                            // | || [B.2.1] VFS_CBE ||
    return OMNI_VAULT_TYPES_ROLLBACK;                                                                                // | || [B.2.1] VFS_CBR ||
  }                                                                                                                  // | || [B.2.1] VFS_ECB ||
  pos += dlen;                                                                                                       // | || [B.2.1] VFS_P1  ||
  tmp[pos++] = '.';                                                                                                  // | || [B.2.1] VFS_DOT ||
  if (!omni_dec_write_u64(tmp + pos, OMNI_VAULT_VCOORD_DEC_CAP,                                                      // | || [B.2.1] VFS_IN1 ||
                          (uint64_t)vc->intra_offset, &dlen)) {                                                      // | || [B.2.1] VFS_IN2 ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_VERSE_PARITY; }                            // | || [B.2.1] VFS_INE ||
    return OMNI_VAULT_TYPES_ROLLBACK;                                                                                // | || [B.2.1] VFS_INR ||
  }                                                                                                                  // | || [B.2.1] VFS_EIN ||
  pos += dlen;                                                                                                       // | || [B.2.1] VFS_P2  ||
  tmp[pos++] = ']';                                                                                                  // | || [B.2.1] VFS_END ||
  if (cap < (pos + 1U)) {                                                                                            // | || [B.2.1] VFS_CAP ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_CFG_CORRIDOR; }                            // | || [B.2.1] VFS_CE  ||
    return OMNI_VAULT_TYPES_ROLLBACK;                                                                                // | || [B.2.1] VFS_CR  ||
  }                                                                                                                  // | || [B.2.1] VFS_ECP ||
  if (omni_memcpy_bytes(dst, tmp, pos) != OMNI_BYTES_PROCEED) {                                                      // | || [B.2.1] VFS_CP1 ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_CFG_CORRIDOR; }                            // | || [B.2.1] VFS_CPE ||
    return OMNI_VAULT_TYPES_ROLLBACK;                                                                                // | || [B.2.1] VFS_CPR ||
  }                                                                                                                  // | || [B.2.1] VFS_ECY ||
  dst[pos] = '\0';                                                                                                   // | || [B.2.1] VFS_NT  ||
  *out_len = pos;                                                                                                    // | || [B.2.1] VFS_WL  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] VFS_OK0 ||
  return OMNI_VAULT_TYPES_PROCEED;                                                                                 // ==| || [B.2.1] VFS_RET ||
}                                                                                                                    // | || [B.2.1] END_VFS ||
/** @brief Parse strict "[C<cube>.<intra>]" into canonical 8B omnicode_verse_coord_t (0 libc). */                    // | || [B.2.1] DOC_VPS ||
OMNI_NODISCARD static inline enum omnicode_vault_types_status omni_vault_verse_coord_parse_short(                    // | || [B.2.1] FN_VPS1 ||
    const char *src, size_t len, uint8_t translation_tag, uint8_t flags,                                             // | || [B.2.1] FN_VPS2 ||
    omnicode_verse_coord_t *OMNI_RESTRICT out_vc, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                   // | || [B.2.1] FN_VPS3 ||
  size_t pos = 0U;                                                                                                   // | || [B.2.1] VPS_POS ||
  size_t end = 0U;                                                                                                   // | || [B.2.1] VPS_END ||
  uint32_t cube = 0U;                                                                                                // | || [B.2.1] VPS_CB  ||
  uint32_t intra = 0U;                                                                                               // | || [B.2.1] VPS_IN  ||
  uint32_t ord = 0U;                                                                                                 // | || [B.2.1] VPS_OR  ||
  bool has_c = false;                                                                                                // | || [B.2.1] VPS_HC  ||
  bool has_i = false;                                                                                                // | || [B.2.1] VPS_HI  ||
  if ((src == OMNI_NULL) || (out_vc == OMNI_NULL)) {                                                                 // | || [B.2.1] VPS_NUL ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_CFG_CORRIDOR; }                            // | || [B.2.1] VPS_NE  ||
    return OMNI_VAULT_TYPES_ROLLBACK;                                                                                // | || [B.2.1] VPS_NR  ||
  }                                                                                                                  // | || [B.2.1] VPS_ENL ||
  if ((len < OMNI_VAULT_VCOORD_SHORT_MIN_LEN) || (len > OMNI_VAULT_VCOORD_SHORT_MAX_LEN)                             // | || [B.2.1] VPS_FM1 ||
      || (src[0] != '[') || (src[1] != 'C') || (src[len - 1U] != ']')) {                                             // | || [B.2.1] VPS_FM2 ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_VERSE_PARITY; }                            // | || [B.2.1] VPS_FE  ||
    return OMNI_VAULT_TYPES_ROLLBACK;                                                                                // | || [B.2.1] VPS_FR  ||
  }                                                                                                                  // | || [B.2.1] VPS_EFM ||
  pos = (size_t)OMNI_VAULT_VCOORD_SHORT_MIN_LEN - (size_t)OMNI_VAULT_VCOORD_DEC_CAP;                                 // | || [B.2.1] VPS_P2  ||
  end = len - 1U;                                                                                                    // | || [B.2.1] VPS_EN  ||
  while ((pos < end) && omni_is_ascii_digit(src[pos])) {                                                             // | || [B.2.1] VPS_LC  ||
    const uint32_t d = (uint32_t)((unsigned char)src[pos] - (unsigned char)'0');                                     // | || [B.2.1] VPS_DC  ||
    cube = (cube * OMNI_VAULT_TYPES_DEC_BASE) + d;                                                                   // | || [B.2.1] VPS_AC  ||
    has_c = true;                                                                                                    // | || [B.2.1] VPS_FC  ||
    ++pos;                                                                                                           // | || [B.2.1] VPS_IC  ||
    if (cube >= (uint32_t)OMNI_VAULT_TYPES_CUBE_COUNT) { break; }                                                    // | || [B.2.1] VPS_OC  ||
  }                                                                                                                  // | || [B.2.1] VPS_ELC ||
  if (!has_c || (cube >= (uint32_t)OMNI_VAULT_TYPES_CUBE_COUNT) || (pos >= end)                                      // | || [B.2.1] VPS_DT1 ||
      || (src[pos] != '.')) {                                                                                        // | || [B.2.1] VPS_DT2 ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_VERSE_PARITY; }                            // | || [B.2.1] VPS_DE  ||
    return OMNI_VAULT_TYPES_ROLLBACK;                                                                                // | || [B.2.1] VPS_DR  ||
  }                                                                                                                  // | || [B.2.1] VPS_EDT ||
  ++pos;                                                                                                             // | || [B.2.1] VPS_SK  ||
  while ((pos < end) && omni_is_ascii_digit(src[pos])) {                                                             // | || [B.2.1] VPS_LI  ||
    const uint32_t d = (uint32_t)((unsigned char)src[pos] - (unsigned char)'0');                                     // | || [B.2.1] VPS_DI  ||
    intra = (intra * OMNI_VAULT_TYPES_DEC_BASE) + d;                                                                 // | || [B.2.1] VPS_AI  ||
    has_i = true;                                                                                                    // | || [B.2.1] VPS_FI  ||
    ++pos;                                                                                                           // | || [B.2.1] VPS_II  ||
    if (intra >= (uint32_t)OMNI_VAULT_TYPES_CUBE_STRIDE) { break; }                                                  // | || [B.2.1] VPS_OI  ||
  }                                                                                                                  // | || [B.2.1] VPS_ELI ||
  if (!has_i || (pos != end) || (intra >= (uint32_t)OMNI_VAULT_TYPES_CUBE_STRIDE)) {                                 // | || [B.2.1] VPS_BD  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_VERSE_PARITY; }                            // | || [B.2.1] VPS_BE  ||
    return OMNI_VAULT_TYPES_ROLLBACK;                                                                                // | || [B.2.1] VPS_BR  ||
  }                                                                                                                  // | || [B.2.1] VPS_EBD ||
  ord = (cube * (uint32_t)OMNI_VAULT_TYPES_CUBE_STRIDE) + intra + 1U;                                                // | || [B.2.1] VPS_ORD ||
  if (ord > (uint32_t)OMNI_VAULT_TYPES_CANON_VERSES) {                                                               // | || [B.2.1] VPS_OVR ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_VERSE_PARITY; }                            // | || [B.2.1] VPS_OE  ||
    return OMNI_VAULT_TYPES_ROLLBACK;                                                                                // | || [B.2.1] VPS_OR2 ||
  }                                                                                                                  // | || [B.2.1] VPS_EOV ||
  return omni_vault_verse_coord_make((uint16_t)ord, translation_tag, flags, out_vc, out_err);                      // ==| || [B.2.1] VPS_RET ||
}                                                                                                                    // | || [B.2.1] END_VPS ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Twin-Rail Meet Lattice, Policy Validator & 1x Resolver Core | Z=0 POLICY ]--------------------+ || [B.3] POLICY    ||
// || | DOC: WHAT - Maps CPI-<->-SI rails, enforces HALT > ROLLBACK dominance & validates 8B omnicode_vault_types_cfg.  | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Ensures disarmed GEOM_LOCK (0x08) or void rev trips NULL:HALT even on NULL output sinks.            | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 provides meet & rail transducers; B.3.2 validates cfg before writing OMNI_RESTRICT sinks.     | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: T4 Meet-Lattice & CPI- <-> -SI Twin-Rail Transducers ]--------------------------------------------- | || [B.3.1] LATTICE ||
/** @brief Monotone T4 meet-semilattice: HALT (-2) < ROLLBACK (-1) < AWAIT (0) < PROCEED (+1). */                    // | || [B.3.1] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_vault_types_status omni_vault_types_t4_meet(                              // | || [B.3.1] FN_MT1  ||
    enum omnicode_vault_types_status a, enum omnicode_vault_types_status b) OMNI_NOEXCEPT {                          // | || [B.3.1] FN_MT2  ||
  if ((a == OMNI_VAULT_TYPES_HALT) || (b == OMNI_VAULT_TYPES_HALT)                                                   // | || [B.3.1] MT_H1   ||
      || ((int)a < (int)OMNI_VAULT_TYPES_ROLLBACK) || ((int)b < (int)OMNI_VAULT_TYPES_ROLLBACK)) {                   // | || [B.3.1] MT_H2   ||
    return OMNI_VAULT_TYPES_HALT;                                                                                    // | || [B.3.1] MT_HR   ||
  }                                                                                                                  // | || [B.3.1] MT_HE   ||
  if ((a == OMNI_VAULT_TYPES_ROLLBACK) || (b == OMNI_VAULT_TYPES_ROLLBACK)) {                                        // | || [B.3.1] MT_RB   ||
    return OMNI_VAULT_TYPES_ROLLBACK;                                                                                // | || [B.3.1] MT_RBR  ||
  }                                                                                                                  // | || [B.3.1] MT_RBE  ||
  if ((a == OMNI_VAULT_TYPES_AWAIT) || (b == OMNI_VAULT_TYPES_AWAIT)) {                                              // | || [B.3.1] MT_AW   ||
    return OMNI_VAULT_TYPES_AWAIT;                                                                                   // | || [B.3.1] MT_AWR  ||
  }                                                                                                                  // | || [B.3.1] MT_AWE  ||
  return OMNI_VAULT_TYPES_PROCEED;                                                                                 // ==| || [B.3.1] MT_RET  ||
}                                                                                                                    // | || [B.3.1] END_MT  ||
/** @brief Translate a -SI Leaf 0 status into its CPI- clarity rail value. */                                        // | || [B.3.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_vault_types_cpi_signal omni_vault_types_si_to_cpi(                        // | || [B.3.1] FN_S2C  ||
    enum omnicode_vault_types_status st) OMNI_NOEXCEPT {                                                             // | || [B.3.1] ARG_S2C ||
  OMNI_CLEAR_IF(st == OMNI_VAULT_TYPES_PROCEED, OMNI_VAULT_TYPES_CPI_CLEAR);                                         // | || [B.3.1] S2C_CL  ||
  if (st == OMNI_VAULT_TYPES_AWAIT) { return OMNI_VAULT_TYPES_CPI_CATCH; }                                           // | || [B.3.1] S2C_CT  ||
  OMNI_THROW_IF(st == OMNI_VAULT_TYPES_ROLLBACK, OMNI_VAULT_TYPES_CPI_THROW);                                        // | || [B.3.1] S2C_TH  ||
  return OMNI_VAULT_TYPES_CPI_TRIP;                                                                                // ==| || [B.3.1] S2C_TR  ||
}                                                                                                                    // | || [B.3.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI control rail value. */                              // | || [B.3.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_vault_types_status omni_vault_types_cpi_to_si(                            // | || [B.3.1] FN_C2S  ||
    enum omnicode_vault_types_cpi_signal sig) OMNI_NOEXCEPT {                                                        // | || [B.3.1] ARG_C2S ||
  OMNI_CLEAR_IF(sig == OMNI_VAULT_TYPES_CPI_CLEAR, OMNI_VAULT_TYPES_PROCEED);                                        // | || [B.3.1] C2S_PR  ||
  if (sig == OMNI_VAULT_TYPES_CPI_CATCH) { return OMNI_VAULT_TYPES_AWAIT; }                                          // | || [B.3.1] C2S_AW  ||
  OMNI_THROW_IF(sig == OMNI_VAULT_TYPES_CPI_THROW, OMNI_VAULT_TYPES_ROLLBACK);                                       // | || [B.3.1] C2S_RB  ||
  return OMNI_VAULT_TYPES_HALT;                                                                                    // ==| || [B.3.1] C2S_HL  ||
}                                                                                                                    // | || [B.3.1] END_C2S ||
/** @brief Project ground meet status onto Macro CPI- rail (injected config -> 0:CATCH). */                          // | || [B.3.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_vault_types_cpi_signal                                                    // | || [B.3.1] FN_MFG  ||
omni_vault_types_macro_from_ground(                                                                                  // | || [B.3.1] FN_MFG2 ||
    enum omnicode_vault_types_status s_ground) OMNI_NOEXCEPT {                                                       // | || [B.3.1] ARG_MFG ||
  if ((s_ground == OMNI_VAULT_TYPES_PROCEED) && (OMNI_VAULT_TYPES_CFG_INJECTED > 0)) {                               // | || [B.3.1] MFG_INJ ||
    return OMNI_VAULT_TYPES_CPI_CATCH;                                                                               // | || [B.3.1] MFG_CAT ||
  }                                                                                                                  // | || [B.3.1] MFG_END ||
  return omni_vault_types_si_to_cpi(s_ground);                                                                     // ==| || [B.3.1] MFG_RET ||
}                                                                                                                    // | || [B.3.1] END_MFG ||
// || | ---[ B.3.2: Atomic Leaf 0 Policy Card Validator & Single-Pass Resolver (0x0641..0x0646) ]---------------------- | || [B.3.2] RESOLVE ||
/** @brief Validate 8B Leaf 0 policy card (void/no-lock -> HALT; OOB/stale -> ROLLBACK). */                          // | || [B.3.2] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_vault_types_status omni_vault_types_validate_cfg(                         // | || [B.3.2] FN_VAL  ||
    const omnicode_vault_types_cfg_t *cfg, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                          // | || [B.3.2] ARG_VAL ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.3.2] V_NUL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_CFG_CORRIDOR; }                            // | || [B.3.2] V_NE    ||
    return OMNI_VAULT_TYPES_ROLLBACK;                                                                                // | || [B.3.2] V_NR    ||
  }                                                                                                                  // | || [B.3.2] V_NLE   ||
  if ((cfg->interface_rev == OMNI_VAULT_TYPES_VOID_REV0)                                                             // | || [B.3.2] V_VRV   ||
      || (cfg->interface_rev == OMNI_VAULT_TYPES_VOID_REV16)) {                                                      // | || [B.3.2] V_VRV2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_VOID_REV; }                                // | || [B.3.2] V_VE    ||
    return OMNI_VAULT_TYPES_HALT;                                                                                    // | || [B.3.2] V_VH    ||
  }                                                                                                                  // | || [B.3.2] V_VRE   ||
  if ((cfg->mode_mask & (uint8_t)OMNI_VAULT_TYPES_MODE_GEOM_LOCK) == 0U) {                                           // | || [B.3.2] V_GLK   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_GEOM_LOCK; }                               // | || [B.3.2] V_GE    ||
    return OMNI_VAULT_TYPES_HALT;                                                                                    // | || [B.3.2] V_GH    ||
  }                                                                                                                  // | || [B.3.2] V_GLE   ||
  if ((cfg->record_bytes != (uint16_t)OMNI_VAULT_TYPES_RECORD_BYTES_ABS)                                             // | || [B.3.2] V_B1    ||
      || (cfg->sovereign_cols != (uint8_t)OMNI_VAULT_TYPES_SOVEREIGN_COLS)                                           // | || [B.3.2] V_B2    ||
      || (cfg->audit_div_col != (uint8_t)OMNI_VAULT_TYPES_AUDIT_DIV_COL)) {                                          // | || [B.3.2] V_B3    ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_STRIDE_BOUNDS; }                           // | || [B.3.2] V_BE    ||
    return OMNI_VAULT_TYPES_ROLLBACK;                                                                                // | || [B.3.2] V_BR    ||
  }                                                                                                                  // | || [B.3.2] V_BLE   ||
  if ((cfg->interface_rev != (uint16_t)OMNI_VAULT_TYPES_INTERFACE_REV)                                               // | || [B.3.2] V_C1    ||
      || (cfg->mode_mask > (uint8_t)OMNI_VAULT_TYPES_MODE_ALL) || (cfg->reserved_pad != 0U)) {                       // | || [B.3.2] V_C2    ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_CFG_CORRIDOR; }                            // | || [B.3.2] V_CE    ||
    return OMNI_VAULT_TYPES_ROLLBACK;                                                                                // | || [B.3.2] V_CR    ||
  }                                                                                                                  // | || [B.3.2] V_CLE   ||
  if (cfg->mode_mask == (uint8_t)OMNI_VAULT_TYPES_MODE_ALL) {                                                        // | || [B.3.2] V_PRD   ||
    if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                     // | || [B.3.2] V_PE    ||
    return OMNI_VAULT_TYPES_PROCEED;                                                                                 // | || [B.3.2] V_PR    ||
  }                                                                                                                  // | || [B.3.2] V_PRE   ||
  if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_AWAIT_HOLD; }                                // | || [B.3.2] V_AE    ||
  return OMNI_VAULT_TYPES_AWAIT;                                                                                   // ==| || [B.3.2] V_AWT   ||
}                                                                                                                    // | || [B.3.2] END_VAL ||
/** @brief Internal Leaf 0 policy resolver returning exact diagnostic fault code in out_err. */                      // | || [B.3.2] DOC_RSE ||
OMNI_NODISCARD static inline enum omnicode_vault_types_status omni_vault_types_resolve_cfg_err_(                     // | || [B.3.2] FN_RSE1 ||
    const omnicode_vault_types_cfg_t *cfg, omnicode_vault_types_source_t caller_src,                                 // | || [B.3.2] FN_RSE2 ||
    omnicode_vault_types_cfg_t *OMNI_RESTRICT out_cfg,                                                               // | || [B.3.2] FN_RSE3 ||
    omnicode_vault_types_source_t *OMNI_RESTRICT out_src,                                                            // | || [B.3.2] FN_RSE4 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.3.2] FN_RSE5 ||
  const omnicode_vault_types_cfg_t def_cfg = omni_vault_types_default_cfg();                                         // | || [B.3.2] R_DEF   ||
  const omnicode_vault_types_cfg_t *const chosen = (cfg != OMNI_NULL) ? cfg : &def_cfg;                              // | || [B.3.2] R_CHS   ||
  const omnicode_vault_types_source_t flb_src = OMNI_CATCH_OR(                                                       // | || [B.3.2] R_FS1   ||
      OMNI_VAULT_TYPES_CFG_INJECTED > 0,                                                                             // | || [B.3.2] R_FS2   ||
      OMNI_VAULT_TYPES_SRC_CONFIG, OMNI_VAULT_TYPES_SRC_FALLBACK);                                                   // | || [B.3.2] R_FS3   ||
  omnicode_vault_types_source_t eff_src = flb_src;                                                                   // | || [B.3.2] R_ES1   ||
  uint16_t verr = 0U;                                                                                                // | || [B.3.2] R_VERR  ||
  enum omnicode_vault_types_status st = omni_vault_types_validate_cfg(chosen, &verr);                                // | || [B.3.2] R_VAL   ||
  if (st == OMNI_VAULT_TYPES_HALT) {                                                                                 // | || [B.3.2] R_HLT   ||
    if (out_err != OMNI_NULL) { *out_err = verr; }                                                                   // | || [B.3.2] R_HE    ||
    return OMNI_VAULT_TYPES_HALT;                                                                                    // | || [B.3.2] R_HR    ||
  }                                                                                                                  // | || [B.3.2] R_EHL   ||
  if (st == OMNI_VAULT_TYPES_ROLLBACK) {                                                                             // | || [B.3.2] R_RBK   ||
    if (out_err != OMNI_NULL) { *out_err = verr; }                                                                   // | || [B.3.2] R_RE    ||
    return OMNI_VAULT_TYPES_ROLLBACK;                                                                                // | || [B.3.2] R_RR    ||
  }                                                                                                                  // | || [B.3.2] R_ERB   ||
  if ((out_cfg == OMNI_NULL) || !omni_vault_types_source_is_valid(caller_src)) {                                     // | || [B.3.2] R_NUL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_CFG_CORRIDOR; }                            // | || [B.3.2] R_NE    ||
    return OMNI_VAULT_TYPES_ROLLBACK;                                                                                // | || [B.3.2] R_NLB   ||
  }                                                                                                                  // | || [B.3.2] R_ENL   ||
  if (cfg != OMNI_NULL) {                                                                                            // | || [B.3.2] R_ES2   ||
    eff_src = (caller_src == OMNI_VAULT_TYPES_SRC_FALLBACK)                                                          // | || [B.3.2] R_ES3   ||
        ? OMNI_VAULT_TYPES_SRC_DATA : caller_src;                                                                    // | || [B.3.2] R_ES3B  ||
  }                                                                                                                  // | || [B.3.2] R_ES4   ||
  if ((cfg == OMNI_NULL) || omni_vault_types_source_has_config(eff_src)) {                                           // | || [B.3.2] R_CFG   ||
    st = omni_vault_types_t4_meet(st, OMNI_VAULT_TYPES_AWAIT);                                                       // | || [B.3.2] R_AWT   ||
    verr = (uint16_t)OMNI_VAULT_TYPES_ERR_AWAIT_HOLD;                                                                // | || [B.3.2] R_AE    ||
  }                                                                                                                  // | || [B.3.2] R_ECF   ||
  *out_cfg = *chosen;                                                                                                // | || [B.3.2] R_WCF   ||
  if (out_src != OMNI_NULL) { *out_src = eff_src; }                                                                  // | || [B.3.2] R_WSR   ||
  if (out_err != OMNI_NULL) { *out_err = (st == OMNI_VAULT_TYPES_PROCEED) ? 0U : verr; }                             // | || [B.3.2] R_WER   ||
  return st;                                                                                                       // ==| || [B.3.2] R_RET   ||
}                                                                                                                    // | || [B.3.2] END_RSE ||
/** @brief Resolve Leaf 0 policy card atomically with Null-Sink Dominance & provenance tracking. */                  // | || [B.3.2] DOC_RSF ||
OMNI_NODISCARD static inline enum omnicode_vault_types_status omni_vault_types_resolve_cfg_from(                     // | || [B.3.2] FN_RSF1 ||
    const omnicode_vault_types_cfg_t *cfg, omnicode_vault_types_source_t caller_src,                                 // | || [B.3.2] FN_RSF2 ||
    omnicode_vault_types_cfg_t *OMNI_RESTRICT out_cfg,                                                               // | || [B.3.2] FN_RSF3 ||
    omnicode_vault_types_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                            // | || [B.3.2] FN_RSF4 ||
  return omni_vault_types_resolve_cfg_err_(cfg, caller_src, out_cfg, out_src,                                        // | || [B.3.2] RSF_D1  ||
                                           (uint16_t *)OMNI_NULL);                                                 // ==| || [B.3.2] RSF_D2  ||
}                                                                                                                    // | || [B.3.2] END_RSF ||
/** @brief Resolve Leaf 0 policy card using default SRC_DATA caller provenance. */                                   // | || [B.3.2] DOC_RS  ||
OMNI_NODISCARD static inline enum omnicode_vault_types_status omni_vault_types_resolve_cfg(                          // | || [B.3.2] FN_RS1  ||
    const omnicode_vault_types_cfg_t *cfg, omnicode_vault_types_cfg_t *OMNI_RESTRICT out_cfg,                        // | || [B.3.2] FN_RS2  ||
    omnicode_vault_types_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                            // | || [B.3.2] FN_RS3  ||
  return omni_vault_types_resolve_cfg_from(cfg, OMNI_VAULT_TYPES_SRC_DATA, out_cfg, out_src);                      // ==| || [B.3.2] RS_DL   ||
}                                                                                                                    // | || [B.3.2] END_RS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Turns Option A's 144-byte vault dimensions, three depth layers & 8-byte Scripture      : || [B.4] HUMAN     ||
// ||   :   verse tags into fast, zero-heap checks that catch broken line widths or bad coordinates immediately.        : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure inline hull geometry, Z-plane validator, 8B VerseCoord builder     : || [B.4] ENGINE    ||
// ||   :   (243=9*27) & 1x T4 resolver aligned to 0x0641..0x0646 with zero cross-ladder runtime re-climbs.             : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true          : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 0 Vault Types Bench| [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Floor 2G Leaf 0 4x4 Bench (class=c_header | A.0 -> A.1..A.6) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 10 static POD/stride/seal calipers + live sec1_always_pass(bool) check.       | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : 144B hull, Z:+1/0/-1, 8B VerseCoord (1,244,31102) & 0x0641..0x0646 traps.     | || [A.0] STEP_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Live 4-Signal Quad resolver gate validating caller policy cards.              | || [A.0] STEP_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward baton 0x01 check for block.h..vault.h, 4-Signal Quad & DAR_MAP.       | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : O(1) sealed-joint check, Macro CPI- clarity, audit_verdict & VALID+SOUND.     | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      WHY/Contract : Z=-1 dual WHY & @audit_contract (static_asserts=10, zero_heap=true).          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static ABI Calipers & Sealed Joints) | Z=0 VERIFY ]------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 8B VerseCoord, 8B cfg, 20B card, 144B chassis/view parity & Floor 0/1/2A sealed joints.       | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Catches any struct padding, stride mismatch, or upstream seal drift at compile time on 32/64-bit.   | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Emits 9 OMNI_STATIC_ASSERT pins + 1 OMNI_TRIPWIRE + sec1_always_pass(bool) live gate.               | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED 10 calipers & Floor 0/1/2A ok | 0:AWAIT hold | -1:ROLLBACK bad cfg | NULL:HALT seal breach. | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Compile-Time Tripwire ]------------------------------------------------------ | || [A.1.1] STATIC  ||
OMNI_STATIC_ASSERT(OMNI_VAULT_TYPES_INTERFACE_REV == 5U, vtyp_rev5, "vault/types Rev 5");                            // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_verse_coord_t) == OMNI_VAULT_TYPES_VERSE_COORD_BYTES,                             // | || [A.1.1] SA_02   ||
                   vtyp_vc8, "VerseCoord must be 8 B");                                                              // | || [A.1.1] SA_02B  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_vault_types_cfg_t) == OMNI_VAULT_TYPES_CFG_BYTES,                                 // | || [A.1.1] SA_03   ||
                   vtyp_cfg8, "vault/types cfg 8 B");                                                                // | || [A.1.1] SA_03B  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_vault_types_flight_card_t) == OMNI_VAULT_TYPES_FLIGHT_CARD_BYTES,                 // | || [A.1.1] SA_04   ||
                   vtyp_fc20, "vault/types card 20 B");                                                              // | || [A.1.1] SA_04B  ||
OMNI_STATIC_ASSERT(OMNI_VAULT_TYPES_RECORD_BYTES == OMNI_VAULT_RECORD_BYTES,                                         // | || [A.1.1] SA_05   ||
                   vtyp_144, "144B matches chassis/view.h");                                                         // | || [A.1.1] SA_05B  ||
OMNI_STATIC_ASSERT((OMNI_VAULT_TYPES_SLAB_RECORDS * OMNI_VAULT_TYPES_RECORD_BYTES_ABS)                               // | || [A.1.1] SA_06   ||
                   == OMNI_VAULT_TYPES_SLAB_BYTES, vtyp_576, "4*144==576");                                          // | || [A.1.1] SA_06B  ||
OMNI_STATIC_ASSERT(OMNI_VAULT_TYPES_MODE_ALL == 0x0FU, vtyp_m0f, "mode mask 0x0F");                                  // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(OMNI_VAULT_TYPES_BATON_BIT == 0x01U, vtyp_b01, "baton bit 0x01");                                 // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_VAULT_TYPES_SRC_CONFIG_DATA == 3, vtyp_src3, "CONFIG_DATA==3");                              // | || [A.1.1] SA_09   ||
OMNI_TRIPWIRE((OMNI_PRELUDE_ACTIVE_MASK == OMNI_VAULT_TYPES_UPSTREAM_PRELUDE_MASK)                                   // | || [A.1.1] TRP_10  ||
              && (OMNI_CHASSIS_VIEW_SEALED == 1U), vtyp_up, "Floor 0/1 sealed");                                     // | || [A.1.1] TRP_10B ||
// || | ---[ A.1.2: Live Section 1 Always-Pass Verification Probe ]---------------------------------------------------- | || [A.1.2] LIVE_S1 ||
/** @brief Live Section 1 probe confirming Leaf 0 default cfg & Floor 0/1/2A sealed joints. */                       // | || [A.1.2] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_vault_types_status omni_vault_types_sec1_always_pass(                     // | || [A.1.2] FN_S1   ||
    bool allow_injected_proceed) OMNI_NOEXCEPT {                                                                     // | || [A.1.2] ARG_S1  ||
  const omnicode_vault_types_cfg_t d = omni_vault_types_default_cfg();                                               // | || [A.1.2] S1_CFG  ||
  uint16_t err = 0U;                                                                                                 // | || [A.1.2] S1_ERR  ||
  const enum omnicode_vault_types_status vst = omni_vault_types_validate_cfg(&d, &err);                              // | || [A.1.2] S1_VAL  ||
  const bool injected = (OMNI_VAULT_TYPES_CFG_INJECTED > 0);                                                         // | || [A.1.2] S1_INJ  ||
  const bool up_ok = ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                           // | || [A.1.2] S1_UP1  ||
      && ((uint32_t)OMNI_PRELUDE_ACTIVE_MASK == (uint32_t)OMNI_VAULT_TYPES_UPSTREAM_PRELUDE_MASK)                    // | || [A.1.2] S1_UP2  ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.1.2] S1_UP3  ||
      && ((uint32_t)OMNI_CODES_BATON_BIT == (uint32_t)OMNI_VAULT_TYPES_UPSTREAM_CODES_BIT)                           // | || [A.1.2] S1_UP4  ||
      && ((uint32_t)OMNI_CHASSIS_VIEW_SEALED != 0U);                                                                 // | || [A.1.2] S1_UP5  ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_VAULT_TYPES_HALT);                                                                  // | || [A.1.2] S1_TRP  ||
  if (vst < OMNI_VAULT_TYPES_AWAIT) { return vst; }                                                                  // | || [A.1.2] S1_FLT  ||
  if ((injected && !allow_injected_proceed) || (vst == OMNI_VAULT_TYPES_AWAIT)) {                                    // | || [A.1.2] S1_REQ  ||
    return OMNI_VAULT_TYPES_AWAIT;                                                                                   // | || [A.1.2] S1_AWT  ||
  }                                                                                                                  // | || [A.1.2] S1_EREQ ||
  return OMNI_VAULT_TYPES_PROCEED;                                                                                 // ==| || [A.1.2] S1_RET  ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Hull, Z-Plane, VerseCoord & 0x0641..0646 Bench) | Z=0 VALIDATE ]----+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Runs live 144B hull, Z-plane, 8B VerseCoord (1,244,31102) & 0x0641..0x0646 negative traps.          | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves zero heap use, exact 243/27 math & fail-closed rejection on bad widths, Z-planes & locks.    | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive stack-only self-audit exercising golden vectors and all 6 error codes.              | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED hull/coord & traps pass | 0:AWAIT held | -1:ROLLBACK fault | NULL:HALT invariant breach.    | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Live Option A Geometry, 8B VerseCoord & Config Fault Probe ]--------------------------------------- | || [A.2.1] LIVE_S2 ||
/** @brief Live Section 2 self-audit verifying 144B hull, VerseCoord parity & 0x0641..0646 traps. */                 // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_vault_types_status                                                        // | || [A.2.1] FN_S2   ||
omni_vault_types_sec2_never_fail(void) OMNI_NOEXCEPT {                                                               // | || [A.2.1] FN_S2B  ||
  omnicode_verse_coord_t vc;                                                                                         // | || [A.2.1] VC_V    ||
  omnicode_verse_coord_t vc2;                                                                                        // | || [A.2.1] VC2_V   ||
  char vbuf[OMNI_VAULT_VCOORD_SHORT_BUF_CAP];                                                                        // | || [A.2.1] VBUF_V  ||
  char zbuf[OMNI_VAULT_TYPES_SOVEREIGN_COLS] = {0};                                                                  // | || [A.2.1] ZBUF_V  ||
  size_t vlen = 0U;                                                                                                  // | || [A.2.1] VLEN_V  ||
  uint32_t recs = 0U;                                                                                                // | || [A.2.1] RECS_V  ||
  int8_t zp = 0;                                                                                                     // | || [A.2.1] ZP_V    ||
  omnicode_vault_types_cfg_t bad = omni_vault_types_fallback_cfg();                                                  // | || [A.2.1] BAD_CF  ||
  uint16_t err = 0U;                                                                                                 // | || [A.2.1] ERR_V   ||
  bool ok = (omni_vault_types_validate_hull(144U, 143U, 121U, (int8_t)OMNI_VAULT_Z_SANCTUARY, &err)                  // | || [A.2.1] H_OK1   ||
             == OMNI_VAULT_TYPES_PROCEED) && (err == 0U);                                                            // | || [A.2.1] H_OK2   ||
  omni_zero_bytes(vbuf, sizeof(vbuf));                                                                               // | || [A.2.1] Z_VB    ||
  ok = ok && (omni_memset_bytes(zbuf, (uint8_t)' ', sizeof(zbuf)) == OMNI_BYTES_PROCEED);                            // | || [A.2.1] Z_ZB    ||
  ok = ok && (omni_vault_types_file_bytes_valid((uint64_t)OMNI_VAULT_TYPES_SLAB_BYTES, &recs, &err)                  // | || [A.2.1] FB_OK1  ||
              == OMNI_VAULT_TYPES_PROCEED)                                                                           // | || [A.2.1] FB_OK2  ||
       && (recs == (uint32_t)OMNI_VAULT_TYPES_SLAB_RECORDS)                                                          // | || [A.2.1] FB_OK3  ||
       && (omni_vault_types_file_bytes_valid((uint64_t)OMNI_VAULT_TYPES_SLAB_BYTES - 1ULL, &recs,                    // | || [A.2.1] FB_BD1  ||
                                             &err) == OMNI_VAULT_TYPES_ROLLBACK)                                     // | || [A.2.1] FB_BD2  ||
       && (omni_vault_types_classify_z_line(zbuf, sizeof(zbuf), &zp, &err)                                           // | || [A.2.1] ZC_W0   ||
           == OMNI_VAULT_TYPES_PROCEED) && (zp == (int8_t)OMNI_VAULT_Z_WORKSHOP);                                    // | || [A.2.1] ZC_W0V  ||
  zbuf[0] = '+';                                                                                                     // | || [A.2.1] ZR_0    ||
  zbuf[1] = '=';                                                                                                     // | || [A.2.1] ZR_1    ||
  zbuf[OMNI_VAULT_VCOORD_SHORT_MIN_LEN - OMNI_VAULT_VCOORD_DEC_CAP] = '=';                                           // | || [A.2.1] ZR_2    ||
  zbuf[OMNI_VAULT_VCOORD_DEC_CAP - 1U] = '=';                                                                        // | || [A.2.1] ZR_3    ||
  ok = ok && (omni_vault_types_classify_z_line(zbuf, sizeof(zbuf), &zp, &err)                                        // | || [A.2.1] ZC_R1A  ||
              == OMNI_VAULT_TYPES_PROCEED) && (zp == (int8_t)OMNI_VAULT_Z_ROOF);                                     // | || [A.2.1] ZC_R1V  ||
  ok = ok && (omni_vault_types_validate_hull(140U, 143U, 121U, 0, &err)                                              // | || [A.2.1] H_BD1   ||
              == OMNI_VAULT_TYPES_ROLLBACK)                                                                          // | || [A.2.1] H_BD1B  ||
       && (err == (uint16_t)OMNI_VAULT_TYPES_ERR_STRIDE_BOUNDS);                                                     // | || [A.2.1] H_BD2   ||
  ok = ok && (omni_vault_types_validate_hull(144U, 143U, 121U, 2, &err)                                              // | || [A.2.1] H_BZ1   ||
              == OMNI_VAULT_TYPES_ROLLBACK)                                                                          // | || [A.2.1] H_BZ1B  ||
       && (err == (uint16_t)OMNI_VAULT_TYPES_ERR_STRIDE_BOUNDS);                                                     // | || [A.2.1] H_BZ2   ||
  ok = ok && (omni_vault_verse_coord_make(31102U, (uint8_t)OMNI_VERSE_TRANS_KJV, 0U, &vc, &err)                      // | || [A.2.1] V_OK1   ||
              == OMNI_VAULT_TYPES_PROCEED) && (vc.cube_idx == 127U) && (vc.intra_offset == 240U)                     // | || [A.2.1] V_OK2   ||
       && (vc.anchor_idx == 8U) && (vc.pos_idx == 24U) && omni_vault_verse_coord_valid(&vc, &err)                    // | || [A.2.1] V_OK3   ||
       && (omni_vault_verse_coord_format_short(&vc, vbuf, sizeof(vbuf), &vlen, &err)                                 // | || [A.2.1] V_FS1   ||
           == OMNI_VAULT_TYPES_PROCEED)                                                                              // | || [A.2.1] V_FS2   ||
       && (vlen == OMNI_VAULT_VCOORD_SHORT_MAX_LEN)                                                                  // | || [A.2.1] V_FS3   ||
       && (omni_vault_verse_coord_parse_short(vbuf, vlen, (uint8_t)OMNI_VERSE_TRANS_KJV, 0U, &vc2,                   // | || [A.2.1] V_PS1   ||
                                              &err) == OMNI_VAULT_TYPES_PROCEED)                                     // | || [A.2.1] V_PS2   ||
       && (vc2.ordinal == vc.ordinal)                                                                                // | || [A.2.1] V_PS3   ||
       && omni_vault_types_source_is_fallback(OMNI_VAULT_TYPES_SRC_FALLBACK)                                         // | || [A.2.1] S_FB    ||
       && omni_vault_types_source_has_data(OMNI_VAULT_TYPES_SRC_DATA);                                               // | || [A.2.1] S_DT    ||
  ok = ok && (omni_vault_verse_coord_make(0U, 0U, 0U, &vc, &err) == OMNI_VAULT_TYPES_ROLLBACK)                       // | || [A.2.1] V_BD1   ||
       && (err == (uint16_t)OMNI_VAULT_TYPES_ERR_VERSE_PARITY);                                                      // | || [A.2.1] V_BD2   ||
  bad.interface_rev = OMNI_VAULT_TYPES_VOID_REV0;                                                                    // | || [A.2.1] C_V0    ||
  ok = ok && (omni_vault_types_validate_cfg(&bad, &err) == OMNI_VAULT_TYPES_HALT)                                    // | || [A.2.1] C_V0A   ||
       && (err == (uint16_t)OMNI_VAULT_TYPES_ERR_VOID_REV);                                                          // | || [A.2.1] C_V0B   ||
  bad = omni_vault_types_fallback_cfg();                                                                             // | || [A.2.1] C_NL0   ||
  bad.mode_mask = OMNI_VAULT_TYPES_POISON_NO_LOCK;                                                                   // | || [A.2.1] C_NL1   ||
  ok = ok && (omni_vault_types_validate_cfg(&bad, &err) == OMNI_VAULT_TYPES_HALT)                                    // | || [A.2.1] C_NL2   ||
       && (err == (uint16_t)OMNI_VAULT_TYPES_ERR_GEOM_LOCK);                                                         // | || [A.2.1] C_NL3   ||
  bad = omni_vault_types_fallback_cfg();                                                                             // | || [A.2.1] C_AW0   ||
  bad.mode_mask = OMNI_VAULT_TYPES_NARROWED_MODE;                                                                    // | || [A.2.1] C_AW1   ||
  ok = ok && (omni_vault_types_validate_cfg(&bad, &err) == OMNI_VAULT_TYPES_AWAIT)                                   // | || [A.2.1] C_AW2   ||
       && (err == (uint16_t)OMNI_VAULT_TYPES_ERR_AWAIT_HOLD);                                                        // | || [A.2.1] C_AW3   ||
  return ok ? OMNI_VAULT_TYPES_PROCEED : OMNI_VAULT_TYPES_HALT;                                                    // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Triad Gate & Zero-Mutation Resolver | Z=0 TRIAD ]----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs live 4-Signal Quad resolver gate over caller policy card without mutating faulted sinks.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK dominance cleanly before Block 5 builds the 20B Flight Card.               | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Section 2 soundness + 1x resolve_cfg_from() before committing caller out_res/out_src.     | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED valid cfg | 0:AWAIT fallback/narrow | -1:ROLLBACK OOB | NULL:HALT void or lock breach.      | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Internal Single-Pass Triad Gate Core & Public Triad Gate ]----------------------------------------- | || [A.3.1] TRIAD   ||
/** @brief Internal Section 3 triad gate core returning resolved cfg, provenance & exact error. */                   // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_vault_types_status omni_vault_types_triad_gate_core_(                     // | || [A.3.1] FN_TGC1 ||
    const omnicode_vault_types_cfg_t *cfg, omnicode_vault_types_source_t caller_src, bool sec2_ok,                   // | || [A.3.1] FN_TGC2 ||
    omnicode_vault_types_cfg_t *OMNI_RESTRICT out_res,                                                               // | || [A.3.1] FN_TGC3 ||
    omnicode_vault_types_source_t *OMNI_RESTRICT out_src,                                                            // | || [A.3.1] FN_TGC4 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [A.3.1] FN_TGC5 ||
  omnicode_vault_types_cfg_t tmp_cfg = omni_vault_types_default_cfg();                                               // | || [A.3.1] TG_CF   ||
  omnicode_vault_types_source_t tmp_src = OMNI_VAULT_TYPES_SRC_FALLBACK;                                             // | || [A.3.1] TG_SR   ||
  uint16_t rerr = 0U;                                                                                                // | || [A.3.1] TG_ER   ||
  enum omnicode_vault_types_status rst;                                                                              // | || [A.3.1] TG_ST   ||
  if (!sec2_ok) {                                                                                                    // | || [A.3.1] TG_TRP  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_TYPES_ERR_GEOM_LOCK; }                               // | || [A.3.1] TG_TRE  ||
    return OMNI_VAULT_TYPES_HALT;                                                                                    // | || [A.3.1] TG_TRH  ||
  }                                                                                                                  // | || [A.3.1] TG_ETR  ||
  rst = omni_vault_types_resolve_cfg_err_(cfg, caller_src, &tmp_cfg, &tmp_src, &rerr);                               // | || [A.3.1] TG_RES  ||
  if (out_err != OMNI_NULL) { *out_err = rerr; }                                                                     // | || [A.3.1] TG_WER  ||
  OMNI_TRIPWIRE_GATE(rst != OMNI_VAULT_TYPES_HALT, OMNI_VAULT_TYPES_HALT);                                           // | || [A.3.1] TG_HLT  ||
  OMNI_THROW_IF(rst == OMNI_VAULT_TYPES_ROLLBACK, OMNI_VAULT_TYPES_ROLLBACK);                                        // | || [A.3.1] TG_RBK  ||
  if (out_res != OMNI_NULL) { *out_res = tmp_cfg; }                                                                  // | || [A.3.1] TG_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = tmp_src; }                                                                  // | || [A.3.1] TG_WSR  ||
  OMNI_CLEAR_IF(rst == OMNI_VAULT_TYPES_PROCEED, OMNI_VAULT_TYPES_PROCEED);                                          // | || [A.3.1] TG_CLR  ||
  return OMNI_CATCH_OR(rst == OMNI_VAULT_TYPES_AWAIT,                                                                // | || [A.3.1] TG_RET  ||
                       OMNI_VAULT_TYPES_AWAIT, OMNI_VAULT_TYPES_HALT);                                             // ==| || [A.3.1] TG_RET2 ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Public Section 3 live triad gate validating caller vault/types policy card. */                            // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_vault_types_status omni_vault_types_triad_gate(                           // | || [A.3.1] FN_TG   ||
    const omnicode_vault_types_cfg_t *cfg) OMNI_NOEXCEPT {                                                           // | || [A.3.1] ARG_TG  ||
  return omni_vault_types_triad_gate_core_(                                                                          // | || [A.3.1] TG_DL1  ||
      cfg, OMNI_VAULT_TYPES_SRC_DATA,                                                                                // | || [A.3.1] TG_DL2A ||
      omni_vault_types_sec2_never_fail() == OMNI_VAULT_TYPES_PROCEED,                                                // | || [A.3.1] TG_DL2B ||
      (omnicode_vault_types_cfg_t *)OMNI_NULL, (omnicode_vault_types_source_t *)OMNI_NULL,                           // | || [A.3.1] TG_DL3  ||
      (uint16_t *)OMNI_NULL);                                                                                      // ==| || [A.3.1] TG_DL4  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
/** @brief Alias Section 3 assertions entrypoint delegating cleanly to triad_gate(). */                              // | || [A.3.1] DOC_S3A ||
OMNI_NODISCARD static inline enum omnicode_vault_types_status omni_vault_types_sec3_assertions(                      // | || [A.3.1] FN_S3A  ||
    const omnicode_vault_types_cfg_t *cfg) OMNI_NOEXCEPT {                                                           // | || [A.3.1] ARG_S3A ||
  return omni_vault_types_triad_gate(cfg);                                                                         // ==| || [A.3.1] S3A_RET ||
}                                                                                                                    // | || [A.3.1] END_S3A ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR Map | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies forward 0x01 baton & line-offset scaling for block.h..vault.h, 4-Signal Quad & DAR_MAP.    | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 0 exports deterministic 144B offsets & 0x01 baton one layer up without cycles.        | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 probes 4-line slab offset == 576 B & baton bits; A.4.2 maps all 4 signals & DAR_MAP.          | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED baton 0x01 & 576B slab ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT emergence err.     | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Forward Baton Emergence Probe ]------------------------------------------------------- | || [A.4.1] EDGE    ||
/** @brief Section 4 emergence probe checking 0x01 baton & 4-line slab offset (576 B). */                            // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_vault_types_status                                                        // | || [A.4.1] FN_EDG  ||
omni_vault_types_edge_probe(void) OMNI_NOEXCEPT {                                                                    // | || [A.4.1] FN_EDG2 ||
  const bool ok = ((uint32_t)OMNI_VAULT_TYPES_BATON_BIT == 0x01U)                                                    // | || [A.4.1] E_OK1   ||
      && ((uint32_t)OMNI_VAULT_TYPES_CUMULATIVE_MASK == 0x01U)                                                       // | || [A.4.1] E_OK2   ||
      && (omni_vault_types_line_offset(4U) == (uint64_t)OMNI_VAULT_TYPES_SLAB_BYTES);                                // | || [A.4.1] E_OK3   ||
  return ok ? OMNI_VAULT_TYPES_PROCEED : OMNI_VAULT_TYPES_HALT;                                                    // ==| || [A.4.1] E_RET   ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad Semantics & DAR Fault-Localization Coordinates (0x0641..0x0646) ]----------------- | || [A.4.2] DAR     ||
// || | SIGNAL_QUAD: +1:CLEAR -> 144B hull, Z-planes & 8B VerseCoord clean | 0:CATCH -> fallback/narrow (0x0646)        | || [A.4.2] QUAD_1  ||
// || | SIGNAL_QUAD: -1:THROW -> bad stride/width/Z/VerseCoord/cfg (0x0643..45) | NULL:TRIP -> void/GEOM_LOCK (41..42)  | || [A.4.2] QUAD_2  ||
// || | DAR_MAP 1: sec=A.1 | target=vault/types.h:O.3..O.4 | res=R20 | code=T0.F2G.TYP.GEOM_LOCK_BREACH | 0xF3          | || [A.4.2] DAR_A1  ||
// || | DAR_MAP 2: sec=A.2 | target=vault/types.h:B.1..B.2 | res=R10 | code=T0.F2G.TYP.VOID_REV | 0xFF                  | || [A.4.2] DAR_A2  ||
// || | DAR_MAP 3: sec=A.3 | target=vault/types.h:B.3..cfg | res=R15 | code=T0.F2G.TYP.VERSE_COORD_OR_PARITY | 0xFB     | || [A.4.2] DAR_A3  ||
// || | DAR_MAP 4: sec=A.4 | target=vault/block+covenant   | res=R5  | code=T0.F2G.TYP.STRIDE_OR_WIDTH_BOUNDS | 0xF9    | || [A.4.2] DAR_A4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - O(1) Sealed Joints, Macro Clarity & Proof Sheet | Z=0 PROOF_SHEET ]----------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes O(1) cross-ladder sealed joints, Macro CPI- clarity & VALID+SOUND proof sheet summary.  | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Zero cross-ladder runtime re-climbs: checks Floor 0/1/2A compile-time SEALED macros in O(1).        | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Meets A.1..A.4 verdicts cleanly ahead of Block 5 Flight Card synthesis.                             | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: O(1) Upstream Sealed-Joint Helper, Macro Clarity & Self-Audit ]------------------------------------ | || [A.5.1] PROOF   ||
/** @brief Internal O(1) cross-ladder sealed-joint probe (Floor 0/2A & Floor 1 view.h). */                           // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_vault_types_upstreams_ready_(void) OMNI_NOEXCEPT {                            // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                                       // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_PRELUDE_ACTIVE_MASK == (uint32_t)OMNI_VAULT_TYPES_UPSTREAM_PRELUDE_MASK)                    // | || [A.5.1] UPR_2   ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.5.1] UPR_3   ||
      && ((uint32_t)OMNI_CODES_BATON_BIT == (uint32_t)OMNI_VAULT_TYPES_UPSTREAM_CODES_BIT)                           // | || [A.5.1] UPR_4   ||
      && ((uint32_t)OMNI_CHASSIS_VIEW_SEALED != 0U);                                                               // ==| || [A.5.1] UPR_5   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/edge & Floor 0/1/2A sealed joints. */                        // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_vault_types_cpi_signal                                                    // | || [A.5.1] RET_MAC ||
omni_vault_types_macro_clarity(void) OMNI_NOEXCEPT {                                                                 // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_vault_types_upstreams_ready_();                                                            // | || [A.5.1] MAC_UP  ||
  enum omnicode_vault_types_status s24;                                                                              // | || [A.5.1] MAC_24  ||
  enum omnicode_vault_types_status s_ground;                                                                         // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_VAULT_TYPES_CPI_TRIP);                                                              // | || [A.5.1] MAC_TRP ||
  s24 = omni_vault_types_t4_meet(omni_vault_types_sec2_never_fail(), omni_vault_types_edge_probe());                 // | || [A.5.1] MAC_C1  ||
  s_ground = omni_vault_types_t4_meet(omni_vault_types_sec1_always_pass(true), s24);                                 // | || [A.5.1] MAC_CGN ||
  return omni_vault_types_macro_from_ground(s_ground);                                                             // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 vault/types proof sections & Twin-Rail ground via T4 meet-lattice. */                       // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_vault_types_status omni_vault_types_audit_verdict(                        // | || [A.5.1] FN_VRD  ||
    const omnicode_vault_types_cfg_t *cfg) OMNI_NOEXCEPT {                                                           // | || [A.5.1] ARG_VRD ||
  const bool up_ok = omni_vault_types_upstreams_ready_();                                                            // | || [A.5.1] VRD_UP  ||
  const enum omnicode_vault_types_status s1 = OMNI_CATCH_OR(                                                         // | || [A.5.1] RUN_S1A ||
      up_ok, omni_vault_types_sec1_always_pass(true), OMNI_VAULT_TYPES_HALT);                                        // | || [A.5.1] RUN_S1B ||
  const enum omnicode_vault_types_status s2 = omni_vault_types_sec2_never_fail();                                    // | || [A.5.1] RUN_S2  ||
  const enum omnicode_vault_types_status s3 = omni_vault_types_triad_gate_core_(                                     // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_VAULT_TYPES_SRC_DATA, s2 == OMNI_VAULT_TYPES_PROCEED,                                                // | || [A.5.1] RUN_S3B ||
      (omnicode_vault_types_cfg_t *)OMNI_NULL, (omnicode_vault_types_source_t *)OMNI_NULL,                           // | || [A.5.1] RUN_S3C ||
      (uint16_t *)OMNI_NULL);                                                                                        // | || [A.5.1] RUN_S3D ||
  const enum omnicode_vault_types_status s4 = omni_vault_types_edge_probe();                                         // | || [A.5.1] RUN_S4  ||
  const enum omnicode_vault_types_status gnd =                                                                       // | || [A.5.1] VRD_GN1 ||
      omni_vault_types_t4_meet(s1, omni_vault_types_t4_meet(s2, s4));                                                // | || [A.5.1] VRD_GN2 ||
  const enum omnicode_vault_types_cpi_signal macro_cpi = OMNI_CATCH_OR(                                              // | || [A.5.1] VRD_M1  ||
      up_ok, omni_vault_types_macro_from_ground(gnd), OMNI_VAULT_TYPES_CPI_TRIP);                                    // | || [A.5.1] VRD_M2  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] VRD_R1  ||
      up_ok, omni_vault_types_t4_meet(omni_vault_types_cpi_to_si(macro_cpi), s3),                                    // | || [A.5.1] VRD_R2  ||
      OMNI_VAULT_TYPES_HALT);                                                                                      // ==| || [A.5.1] VRD_RET ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
/** @brief Compat bool self-audit verifying Floor 2G Leaf 0 geometry & VerseCoord ground. */                         // | || [A.5.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_vault_types_self_audit(void) OMNI_NOEXCEPT {                                  // | || [A.5.1] FN_SA   ||
  return omni_vault_types_upstreams_ready_()                                                                         // | || [A.5.1] SA_1    ||
      && (omni_vault_types_sec1_always_pass(true) >= OMNI_VAULT_TYPES_AWAIT)                                         // | || [A.5.1] SA_2    ||
      && (omni_vault_types_sec2_never_fail() == OMNI_VAULT_TYPES_PROCEED)                                            // | || [A.5.1] SA_3    ||
      && (omni_vault_types_edge_probe() == OMNI_VAULT_TYPES_PROCEED);                                              // ==| || [A.5.1] SA_4    ||
}                                                                                                                    // | || [A.5.1] END_SA  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves every 144-byte vault line, depth layer & 8-byte verse coordinate obeys the      : || [A.6] HUMAN     ||
// ||   :   exact Option A tape measure before block lifecycle, covenant, or Scripture headers build on top.            : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 0 4x4 bench pinning 9 static calipers, 1 OMNI_TRIPWIRE,       : || [A.6] ENGINE    ||
// ||   :   144B chassis parity, 243/27 VerseCoord math, 0x0641..0x0646 traps, O(1) sealed joints & DAR_MAP.            : || [A.6] ENGINE+   ||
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
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 0 closing port (0x01 baton -> block.h).      | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Execution & 20B Flight Card | Z=0 EXECUTION ]----------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Flight Card, runs Block 4 proofs once & exports omni_vault_types_is_ready().        | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x01 passes forward only after 144B hull, VerseCoord & sealed joints clear cleanly.   | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, checks null/HALT dominance & emits 20B Flight Card.                     | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis & Readiness Probe ]------------------------------------------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 0 Flight Card builder returning cfg, src & exact last_err. */                            // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_vault_types_status                                                        // | || [C.1.1] FN_FCR0 ||
omni_vault_types_flight_card_resolved_(                                                                              // | || [C.1.1] FN_FCR1 ||
    const omnicode_vault_types_cfg_t *cfg, omnicode_vault_types_source_t caller_src,                                 // | || [C.1.1] FN_FCR2 ||
    omnicode_vault_types_cfg_t *OMNI_RESTRICT out_res,                                                               // | || [C.1.1] FN_FCR3 ||
    omnicode_vault_types_source_t *OMNI_RESTRICT out_src,                                                            // | || [C.1.1] FN_FCR4 ||
    omnicode_vault_types_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_FCR5 ||
  omnicode_vault_types_cfg_t res_cfg = omni_vault_types_default_cfg();                                               // | || [C.1.1] RES_CF  ||
  omnicode_vault_types_source_t res_src = OMNI_VAULT_TYPES_SRC_FALLBACK;                                             // | || [C.1.1] RES_SR  ||
  uint16_t triad_err = 0U;                                                                                           // | || [C.1.1] TRD_ER  ||
  const bool up_ok = omni_vault_types_upstreams_ready_();                                                            // | || [C.1.1] UP_OK   ||
  const enum omnicode_vault_types_status s1 = OMNI_CATCH_OR(                                                         // | || [C.1.1] RUN_S1A ||
      up_ok, omni_vault_types_sec1_always_pass(true), OMNI_VAULT_TYPES_HALT);                                        // | || [C.1.1] RUN_S1B ||
  const enum omnicode_vault_types_status s2 = omni_vault_types_sec2_never_fail();                                    // | || [C.1.1] RUN_S2  ||
  const enum omnicode_vault_types_status s3 = omni_vault_types_triad_gate_core_(                                     // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_VAULT_TYPES_PROCEED, &res_cfg, &res_src, &triad_err);                              // | || [C.1.1] RUN_S3B ||
  const enum omnicode_vault_types_status s4 = omni_vault_types_edge_probe();                                         // | || [C.1.1] RUN_S4  ||
  const enum omnicode_vault_types_status s_g =                                                                       // | || [C.1.1] RUN_MG  ||
      omni_vault_types_t4_meet(s1, omni_vault_types_t4_meet(s2, s4));                                                // | || [C.1.1] RUN_MG2 ||
  const enum omnicode_vault_types_cpi_signal macro_cpi = OMNI_CATCH_OR(                                              // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_vault_types_macro_from_ground(s_g), OMNI_VAULT_TYPES_CPI_TRIP);                                    // | || [C.1.1] RUN_MC2 ||
  const enum omnicode_vault_types_status final_st = OMNI_CATCH_OR(                                                   // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_vault_types_t4_meet(omni_vault_types_cpi_to_si(macro_cpi), s3),                                    // | || [C.1.1] TWIN_M2 ||
      OMNI_VAULT_TYPES_HALT);                                                                                        // | || [C.1.1] TWIN_M3 ||
  uint16_t card_err = 0U;                                                                                            // | || [C.1.1] VAR_ER  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_vault_types_t4_meet(final_st, OMNI_VAULT_TYPES_ROLLBACK);                                            // | || [C.1.1] NUL_RT  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_VAULT_TYPES_AWAIT)) {                                                               // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_VAULT_TYPES_CUMULATIVE_MASK;                                                          // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  if (!up_ok) {                                                                                                      // | || [C.1.1] ER_UP   ||
    card_err = (uint16_t)OMNI_VAULT_TYPES_ERR_GEOM_LOCK;                                                             // | || [C.1.1] ER_UPL  ||
  } else if (final_st == OMNI_VAULT_TYPES_PROCEED) {                                                                 // | || [C.1.1] ER_OK   ||
    card_err = 0U;                                                                                                   // | || [C.1.1] ER_OK0  ||
  } else if (triad_err != 0U) {                                                                                      // | || [C.1.1] ER_TD   ||
    card_err = triad_err;                                                                                            // | || [C.1.1] ER_TDV  ||
  } else if (final_st == OMNI_VAULT_TYPES_AWAIT) {                                                                   // | || [C.1.1] ER_AW   ||
    card_err = (uint16_t)OMNI_VAULT_TYPES_ERR_AWAIT_HOLD;                                                            // | || [C.1.1] ER_AWV  ||
  } else {                                                                                                           // | || [C.1.1] ER_EL   ||
    card_err = (uint16_t)OMNI_VAULT_TYPES_ERR_GEOM_LOCK;                                                             // | || [C.1.1] ER_ELV  ||
  }                                                                                                                  // | || [C.1.1] ER_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_VAULT_TYPES_INTERFACE_REV;                                                // | || [C.1.1] ST_REV  ||
  out_card->record_bytes = res_cfg.record_bytes;                                                                     // | || [C.1.1] ST_REC  ||
  out_card->last_err = card_err;                                                                                     // | || [C.1.1] ST_ERR  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->upstream_mask = (uint8_t)OMNI_VAULT_TYPES_UPSTREAM_CODES_BIT;                                            // | || [C.1.1] ST_UPM  ||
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
OMNI_NODISCARD static inline enum omnicode_vault_types_status omni_vault_types_flight_card_from(                     // | || [C.1.1] FN_FC1  ||
    const omnicode_vault_types_cfg_t *cfg, omnicode_vault_types_source_t caller_src,                                 // | || [C.1.1] FN_FC2  ||
    omnicode_vault_types_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_FC3  ||
  return omni_vault_types_flight_card_resolved_(                                                                     // | || [C.1.1] FCF_D0  ||
      cfg, caller_src, (omnicode_vault_types_cfg_t *)OMNI_NULL,                                                      // | || [C.1.1] FCF_D1  ||
      (omnicode_vault_types_source_t *)OMNI_NULL, out_card);                                                       // ==| || [C.1.1] FCF_D2  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Populate Leaf 0 20B Flight Card using default SRC_DATA provenance. */                                     // | || [C.1.1] DOC_FC2 ||
OMNI_NODISCARD static inline enum omnicode_vault_types_status omni_vault_types_flight_card(                          // | || [C.1.1] FN_FCW1 ||
    const omnicode_vault_types_cfg_t *cfg,                                                                           // | || [C.1.1] FN_FCW2 ||
    omnicode_vault_types_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_FCW3 ||
  return omni_vault_types_flight_card_from(cfg, OMNI_VAULT_TYPES_SRC_DATA, out_card);                              // ==| || [C.1.1] FCW_RET ||
}                                                                                                                    // | || [C.1.1] END_FCW ||
/** @brief Sandwich-Effect closing gate with explicit 2-bit provenance & Null-Sink Dominance. */                     // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_vault_types_status omni_vault_types_execute_from(                         // | || [C.1.1] FN_EXF1 ||
    const omnicode_vault_types_cfg_t *cfg, omnicode_vault_types_source_t caller_src,                                 // | || [C.1.1] FN_EXF2 ||
    omnicode_vault_types_cfg_t *OMNI_RESTRICT out_cfg,                                                               // | || [C.1.1] FN_EXF3 ||
    omnicode_vault_types_source_t *OMNI_RESTRICT out_src,                                                            // | || [C.1.1] FN_EXF4 ||
    omnicode_vault_types_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_EXF5 ||
  omnicode_vault_types_flight_card_t card;                                                                           // | || [C.1.1] EX_CRD  ||
  omnicode_vault_types_cfg_t res_cfg = omni_vault_types_default_cfg();                                               // | || [C.1.1] EX_RCF  ||
  omnicode_vault_types_source_t res_src = OMNI_VAULT_TYPES_SRC_FALLBACK;                                             // | || [C.1.1] EX_RSR  ||
  const enum omnicode_vault_types_status card_st =                                                                   // | || [C.1.1] EX_BL1  ||
      omni_vault_types_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                            // | || [C.1.1] EX_BL2  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.final_t4 == (int8_t)OMNI_VAULT_TYPES_HALT);                                          // | || [C.1.1] EX_WHL  ||
    const enum omnicode_vault_types_status final_st =                                                                // | || [C.1.1] EX_NR1  ||
        omni_vault_types_t4_meet(card_st, OMNI_VAULT_TYPES_ROLLBACK);                                                // | || [C.1.1] EX_NR2  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_VAULT_TYPES_HALT,                                           // | || [C.1.1] EX_NM1  ||
                                          OMNI_VAULT_TYPES_ROLLBACK);                                                // | || [C.1.1] EX_NM2  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    if (!was_halt) { card.last_err = (uint16_t)OMNI_VAULT_TYPES_ERR_CFG_CORRIDOR; }                                  // | || [C.1.1] EX_NER  ||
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
OMNI_NODISCARD static inline enum omnicode_vault_types_status omni_vault_types_execute(                              // | || [C.1.1] FN_EX1  ||
    const omnicode_vault_types_cfg_t *cfg, omnicode_vault_types_cfg_t *OMNI_RESTRICT out_cfg,                        // | || [C.1.1] FN_EX2  ||
    omnicode_vault_types_source_t *OMNI_RESTRICT out_src,                                                            // | || [C.1.1] FN_EX3  ||
    omnicode_vault_types_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_EX4  ||
  return omni_vault_types_execute_from(cfg, OMNI_VAULT_TYPES_SRC_DATA, out_cfg, out_src, out_card);                // ==| || [C.1.1] EX_DL   ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 0 Flight Card commits baton 0x01 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_vault_types_is_ready(void) OMNI_NOEXCEPT {                                    // | || [C.1.1] FN_RDY  ||
  const omnicode_vault_types_cfg_t act_cfg = omni_vault_types_default_cfg();                                         // | || [C.1.1] RDY_CF  ||
  omnicode_vault_types_flight_card_t card;                                                                           // | || [C.1.1] RDY_CD  ||
  const enum omnicode_vault_types_status st = omni_vault_types_flight_card(&act_cfg, &card);                         // | || [C.1.1] RDY_G1  ||
  return (st >= OMNI_VAULT_TYPES_AWAIT) && (card.commit_ok != 0U)                                                    // | || [C.1.1] RDY_OK1 ||
      && (card.baton_mask == (uint8_t)OMNI_VAULT_TYPES_CUMULATIVE_MASK);                                           // ==| || [C.1.1] RDY_OK2 ||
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
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 144B hull, Z-planes & 8B VerseCoord ok; baton 0x01 )   | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback/injected config or narrow mode 0646 )  | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> bad stride/width/Z/VerseCoord/null sink )  | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> GEOM_LOCK off, void rev or Floor 0/1/2A seal breach )      | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 0 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives block.h..vault.h & ASM TUs verifiable Floor 2G Leaf 0 identity & clean C++ extern closure.    | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[block.h, signet.h, covenant.h, scripture.h, wire.h] | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 2G Leaf 0 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_VAULT_TYPES_HEADER_ID "omnicode.track0.bedrock.vault.types.h"                                           // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 2G Leaf 0 Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_VAULT_TYPES_SEALED OMNI_U_CONST(1)                                                                    // ==| || [C.3.1] SEALED  ||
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
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving Option A's 144-byte line ruler, three depth layers,: || [C.5] HUMAN     ||
// ||   :   and 8-byte Scripture verse coordinates hold steady before passing baton 0x01 upward to block.h.             : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating over O(1) Floor 0/1/2A sealed       : || [C.5] ENGINE    ||
// ||   :   joints, exporting OMNI_VAULT_TYPES_HEADER_ID/SEALED and closing extern "C" cleanly ahead of vault/block.h.  : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 144B hull, Z-planes & 8B VerseCoord ok, baton 0x01 out.      : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback/injected config rests cleanly (0646).  : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; bad stride/width/Z/VerseCoord/null sink (0643..45).   : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; GEOM_LOCK off, void rev or Floor 0/1/2A seal breach (0641..42).  : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Jeremiah 42:4 (open:WEB) [C82.57[-+-0-]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "Then Jeremiah the prophet said to them, I have heard you; behold, I will pray to Yahweh your God           : || [C.5] THIRD_TXT ||
// ||   :    according to your words; ... whatever thing Yahweh shall answer you, I will declare it to you."            : || [C.5] THIRD_TX2 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_VAULT_TYPES_H */
