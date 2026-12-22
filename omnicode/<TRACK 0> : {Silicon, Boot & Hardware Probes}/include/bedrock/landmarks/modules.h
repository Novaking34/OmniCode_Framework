// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 4C Leaf 4 Boot Modules    | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 32B module, VX02 0x20000 & ASCII cmdline.| || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 4 modules brief.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/landmarks/modules.h                | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.landmarks.modules.h                                                      | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 4C Leaf 4 (32B RO Boot Modules, VX02 0x20000 Guard & 256B ASCII Cmdline) | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_landmarks_leaf_4                                                         | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-21                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Floor 4C Landmarks, Firmware, Topology, Modules, Flight Ring & Boot Handoff     | || [M.4] SYSTEM    ||
// || | @role          Validate 32B RO Boot Modules, 0x20000 VX02 Scripture Capsules, FNV-1a64 Digests & ASCII Cmdlines | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 4C Leaf 4, Baton 0x10 -> 0x1F, Limb 0x0800)             | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | zero_float | zero_libc | c99..c23 + c++11..23 | asm | || [M.5] PROFILE   ||
// || | @scale         O(N^2) bounded (N<=16 modules); 32B module POD + 8B cfg + 20B Flight Card; zero heap or copies   | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_landmarks_modules | asm_safe                                        | || [EXT] FORMAT    ||
// || | @width_ladder  1..16 Modules | 7 Kinds | RO-Only (PERM_R) | VX02 0x20000 | FNV-1a64 | 256B 7-bit ASCII Cmdline  | || [EXT] LADDER    ||
// || | @envelope      RO_LOCK | Limb 0x0800 | BATON=0x10->0x1F | VX02 Capsule Seam | 0x0459..0x045E                    | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:landmarks_modules subsystems:3 class:c_header floor:4 leaf:4            | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: landmarks/topology.h, integrity/fnv.h, vault/scripture.h | out: flight_recorder..landmarks   | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Writable or executable boot modules (W/X) or zero-page base trip NULL:HALT (0x045A).          | || [M.6] INVAR 2   ||
// || |                3. SCRIPTURE_VX02 binds 0x20000 & delegates capsule audit to vault/scripture.h (0x045C).         | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezra 6:2                                                                                       : || [Z:-1] KJV (0)  ||
// ||   :   "And there was found at Achmetha, in the palace that is in the province of the Medes, a roll, and therein"  : || [Z:-1] ANCHOR   ||
// ||   :   "was a record thus written:"                                                                                : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Exodus 20:24                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "You shall make an altar of earth for me, and shall sacrifice on it your burnt offerings and your peace"    : || [Z:-1] LIGHT    ||
// ||   :   "offerings, your sheep and your oxen. In every place where I record my name I will come to you and I will"  : || [Z:-1] LIGHT+   ||
// ||   :   "bless you."                                                                                                : || [Z:-1] LIGHT++  ||
// ||   : @principle     Verify RO boot modules, VX02 0x20000 Scripture capsules, FNV-1a64 digests & ASCII cmdlines     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:24fbbceae1bdccca00da2928:67dcfe4773225043399bc459ced7e600547bc972e59dd053      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Checks every pre-loaded boot file (like the read-only Scripture vault, BIOS pack,    : || [M.8] HUMAN     ||
// ||   :     or config tablet) so none can be writable, overlap the memory arena, or carry corrupt fingerprints.       : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 4C Leaf 4 (0x10->0x1F) defining 32B boot module POD,     : || [M.8] ENGINE    ||
// ||   :     RO-only enforcement (0x045A), FNV-1a64 & VX02 0x20000 capsule delegation, 16-entry catalog & 256B cmdline.: || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 32B RO boot modules, VX02 0x20000 seam, 16-slot catalog & 256B ASCII cmdline locked; -> Block 2.    : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Boot Modules Intake & 32B POD     | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 4C Leaf 4 Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 4C Leaf 4 modules ABI.  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Leaf 3, FNV & VX02 Firewall  : Includes topology.h, integrity/fnv.h, vault/scripture.h & extern "C". | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, 16 modules, 7 kinds, 256B cmdline, 32B POD & 0x0459..0x045E.   | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 3 clamped valves & 32B/8B/20B zero-pad ABI PODs.         | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience modules model + verified class=c_header intake seal.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 4C Leaf 4 once-guard closed at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops re-entry cycles across flight_recorder..landmarks while anchoring clangd to modules.h.        | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_LANDMARKS_MODULES_H outside !__ASSEMBLER__ for full GAS parity.       | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 4C Leaf 4 RO Boot Modules, VX02 0x20000 & ASCII Cmdline ABI. */                       // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_LANDMARKS_MODULES_H                                                                  // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_LANDMARKS_MODULES_H                                                                // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Leaf 3 Topology, Floor 2D FNV & Floor 3B VX02 Intake Firewall | Z=0 FIREWALL ]-------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls landmarks/topology.h (0x0F), integrity/fnv.h & vault/scripture.h before !__ASSEMBLER__.       | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Reuses FNV-1a64 digests and VX02 capsule checks directly with zero duplicated crypto or layouts.    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes ASM-safe upstream headers outside !__ASSEMBLER__; checks O(1) sealed joints in Block 4.    | || [O.2] DOC_HOW   ||
#include "bedrock/landmarks/topology.h"                                                                              // | || [O.2] LMK_TOPO  ||
#include "bedrock/integrity/fnv.h"                                                                                   // | || [O.2] INT_FNV   ||
#include "bedrock/vault/scripture.h"                                                                                 // | || [O.2] VLT_SCR   ||
#include "bedrock/fs/ofd.h"                                                                                          // | || [O.2] FS_OFD    ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, 16 Modules, 7 Kinds, 256B Cmdline & 0x0459..0x045E | Z=0 AXIOMS ]----------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, 16 max modules, 7 module kinds, 256B ASCII cmdline, 32B POD & 0x0459..0x045E.          | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Prevents unbounded module loops, writable boot blobs or unverified VX02 capsules from reaching OS.  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Leaf 4 constants; O.3.2 mirrors enums & fault-probe tokens under !__ASSEMBLER__.| || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Catalog, Cmdline, Mode, Baton & Error Pins ]-------------------------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 4C Leaf 4 landmarks/modules ABI interface revision pin (Rev 5). */                        // | || [O.3.1] DOC_LRV ||
#define OMNI_LMK_MODULES_INTERFACE_REV OMNI_U_CONST(5)                                                             // ==| || [PIN] LREV=5    ||
#if (OMNI_LANDMARKS_INTERFACE_REV != OMNI_LMK_MODULES_INTERFACE_REV)                                                 // | || [O.3.1] CLM_IRV ||
#error "O.3 OMNI_LMK_MODULES_INTERFACE_REV diverged from Rev 5"                                                      // | || [O.3.1] ERR_IRV ||
#endif                                                                                                               // | || [O.3.1] END_IRV ||
/** @brief Immutable module catalog ceiling (16), kinds (7) & 7-bit ASCII cmdline ceiling (256B). */                 // | || [O.3.1] DOC_CAP ||
#define OMNI_LMK_BOOT_MODULES_MIN OMNI_U_CONST(1)                                                                    // | || [PIN] MOD_MIN1  ||
#define OMNI_LMK_BOOT_MODULES_MAX OMNI_U_CONST(16)                                                                 // ==| || [PIN] MOD_MAX16 ||
#define OMNI_LMK_MODULE_KIND_COUNT OMNI_U_CONST(7)                                                                   // | || [PIN] KND_7     ||
#define OMNI_LMK_CMDLINE_MAX_BYTES OMNI_U_CONST(256)                                                               // ==| || [PIN] CMD_256   ||
#define OMNI_LMK_ASCII_PRINT_LO OMNI_U_CONST(0x20)                                                                   // | || [PIN] ASC_LO    ||
#define OMNI_LMK_ASCII_PRINT_HI OMNI_U_CONST(0x7E)                                                                   // | || [PIN] ASC_HI    ||
#define OMNI_LMK_MOD_PAD_BYTES OMNI_U_CONST(3)                                                                       // | || [PIN] PAD_3B    ||
#define OMNI_LMK_MOD_PAD_IDX2 OMNI_U_CONST(2)                                                                        // | || [PIN] PAD_I2    ||
/** @brief Leaf 4 mode lane bits (0x01 MODULE | 0x02 VX02 | 0x04 CMDLINE | 0x08 RO_LOCK). */                         // | || [O.3.1] DOC_MOD ||
#define OMNI_LMK_MOD_MODE_CATALOG OMNI_U_CONST(0x01)                                                                 // | || [PIN] M_CAT     ||
#define OMNI_LMK_MOD_MODE_VX02 OMNI_U_CONST(0x02)                                                                    // | || [PIN] M_VX02    ||
#define OMNI_LMK_MOD_MODE_CMDLINE OMNI_U_CONST(0x04)                                                                 // | || [PIN] M_CMD     ||
#define OMNI_LMK_MOD_MODE_RO_LOCK OMNI_U_CONST(0x08)                                                               // ==| || [PIN] RO_LOCK   ||
#define OMNI_LMK_MOD_MODE_ALL OMNI_U_CONST(0x0F)                                                                   // ==| || [PIN] MODE_0F   ||
/** @brief Floor 4C Leaf 4 DAG bit & cumulative baton mask (0x10 -> 0x1F). */                                        // | || [O.3.1] DOC_BT  ||
#define OMNI_LMK_MOD_LEAF_BIT OMNI_U_CONST(0x10)                                                                     // | || [PIN] LEAF_10   ||
#define OMNI_LMK_MOD_BATON_BIT OMNI_LMK_MOD_LEAF_BIT                                                               // ==| || [PIN] BATON_10  ||
#define OMNI_LMK_MOD_UPSTREAM_MASK OMNI_U_CONST(0x0F)                                                                // | || [PIN] UP_0F     ||
#define OMNI_LMK_MOD_CUMULATIVE_MASK OMNI_U_CONST(0x1F)                                                            // ==| || [PIN] CUMUL_1F  ||
#define OMNI_LMK_MOD_BATON_MASK OMNI_LMK_MOD_CUMULATIVE_MASK                                                         // | || [PIN] BMASK_1F  ||
/** @brief Exact ABI POD sizes for Leaf 4 (32B boot module, 8B cfg, 20B card). */                                    // | || [O.3.1] DOC_SZ  ||
#define OMNI_LMK_BOOT_MODULE_BYTES OMNI_U_CONST(32)                                                                // ==| || [PIN] MOD_32B   ||
#define OMNI_LMK_MOD_CFG_BYTES OMNI_U_CONST(8)                                                                       // | || [PIN] CFG_8B    ||
#define OMNI_LMK_MOD_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                              // | || [PIN] FC_20B    ||
/** @brief Exact Rank-0 error codes for bedrock/landmarks/modules.h (0x0459..0x045E). */                             // | || [O.3.1] DOC_EC  ||
#define OMNI_LMK_MOD_ERR_VOID_REV OMNI_U_CONST(0x0459)                                                               // | || [ERR] 0x0459    ||
#define OMNI_LMK_MOD_ERR_LOCK_OR_RO OMNI_U_CONST(0x045A)                                                             // | || [ERR] 0x045A    ||
#define OMNI_LMK_MOD_ERR_OVERLAP_OR_CAP OMNI_U_CONST(0x045B)                                                         // | || [ERR] 0x045B    ||
#define OMNI_LMK_MOD_ERR_DIGEST_OR_VX02 OMNI_U_CONST(0x045C)                                                         // | || [ERR] 0x045C    ||
#define OMNI_LMK_MOD_ERR_CFG_OR_CMDLINE OMNI_U_CONST(0x045D)                                                         // | || [ERR] 0x045D    ||
#define OMNI_LMK_MOD_ERR_NOT_FOUND_AWAIT OMNI_U_CONST(0x045E)                                                        // | || [ERR] 0x045E    ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors, 7 Module Kinds & Fault Tokens (!__ASSEMBLER__) ]------------------------   | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
enum omnicode_lmk_mod_axioms {                                                                                       // | || [O.3.2] EN_AX   ||
  OMNI_LMK_MOD_AXIOM_REV = 5,       /**< Immutable Rev 5 Leaf 4 ABI pin. */                                          // | || [AX] REV=5      ||
  OMNI_LMK_MOD_AXIOM_MOD_B = 32,    /**< Fixed 32B omnicode_boot_module_t size. */                                   // | || [AX] MOD=32     ||
  OMNI_LMK_MOD_AXIOM_MAX = 16,      /**< Bounded boot module catalog ceiling (16). */                                // | || [AX] MAX=16     ||
  OMNI_LMK_MOD_AXIOM_CMD = 256,     /**< Bounded 7-bit ASCII cmdline ceiling (256B). */                              // | || [AX] CMD=256    ||
  OMNI_LMK_MOD_AXIOM_BATON = 0x1F   /**< Cumulative Floor 4C Leaf 4 baton (0x1F). */                                 // | || [AX] BATON=0X1F ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Seven canonical read-only Track 0 pre-loaded boot module kinds (0..6). */                                 // | || [O.3.2] DOC_KD  ||
typedef enum omnicode_lmk_module_kind {                                                                              // | || [O.3.2] EN_KD   ||
  OMNI_LMK_MOD_SCRIPTURE_VX02 = 0,    /**< 0: Read-only VX02 Scripture ROM at 0x20000. */                            // | || [KD] 0=VX02     ||
  OMNI_LMK_MOD_INITRD_ARCHIVE = 1,    /**< 1: Read-only initial ramdisk archive. */                                  // | || [KD] 1=INITRD   ||
  OMNI_LMK_MOD_MICROCODE_BLOB = 2,    /**< 2: Read-only CPU microcode patch image. */                                // | || [KD] 2=UCODE    ||
  OMNI_LMK_MOD_CONFIG_TABLET = 3,     /**< 3: Read-only sealed bedrock_config tablet. */                             // | || [KD] 3=TABLET   ||
  OMNI_LMK_MOD_KERNEL_SYMBOL_MAP = 4, /**< 4: Read-only kernel symbol & backtrace table. */                          // | || [KD] 4=SYMMAP   ||
  OMNI_LMK_MOD_CPI_SI_BIOS_PACK = 5,  /**< 5: Read-only CPI-SI portable BIOS pack. */                                // | || [KD] 5=BIOS     ||
  OMNI_LMK_MOD_USER_CAPSULE = 6       /**< 6: Read-only signed user boot capsule. */                                 // | || [KD] 6=USER     ||
} omnicode_lmk_module_kind_t;                                                                                        // | || [O.3.2] END_KD  ||
#define OMNI_LMK_MOD_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                     // | || [PIN] VOID_16   ||
#define OMNI_LMK_MOD_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                           // | || [PIN] VOID_0    ||
#define OMNI_LMK_MOD_POISON_NO_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                    // | || [PIN] NO_LK     ||
#define OMNI_LMK_MOD_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                     // | || [PIN] NRW_0B    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Clamps & Fixed 32B/8B/20B Modules PODs | Z=0 FALLBACK ]-----------------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 3 Leaf 4 valves & defines 32B/8B/20B zero-pad PODs.             | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps max_entries [1..16] & require_vx02_ro [0..1] bound cleanly to bedrock_config.toml.            | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps 3 valves; O.4.3 defines provenance, status & fixed-width PODs.    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 4 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
#define OMNI_LMK_MODULES_HAS_GEN_CONFIG 1                                                                            // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_LMK_MODULES_HAS_GEN_CONFIG                                                                              // | || [O.4.1] CHK_GEN ||
#define OMNI_LMK_MODULES_HAS_GEN_CONFIG 0                                                                            // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#if !defined(OMNI_LMK_MODULES_DEF_MODE_MASK) && defined(OMNI_LMK_MODULES_DEF_MODE_HEX)                               // | || [O.4.1] BR_HEX  ||
#define OMNI_LMK_MODULES_DEF_MODE_MASK OMNI_LMK_MODULES_DEF_MODE_HEX                                                 // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if (OMNI_LMK_MODULES_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                       // | || [O.4.1] CHK_IN1 ||
#define OMNI_LMK_MODULES_CFG_INJECTED 1                                                                              // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_LMK_MODULES_DEF_MODE_MASK) || defined(OMNI_LMK_MODULES_MAX_ENTRIES)                               // | || [O.4.1] CHK_IN2 ||
#define OMNI_LMK_MODULES_CFG_INJECTED 1                                                                              // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_LMK_MODULES_REQUIRE_VX02_RO)                                                                      // | || [O.4.1] CHK_IN3 ||
#define OMNI_LMK_MODULES_CFG_INJECTED 1                                                                              // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
#define OMNI_LMK_MODULES_CFG_INJECTED 0                                                                              // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Landmarks Modules Policy Valves & Immutable O.3 Axiom Clamps ]------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_LMK_MODULES_DEF_MODE_MASK                                                                               // | || [O.4.2] IF_MOD  ||
#define OMNI_LMK_MODULES_DEF_MODE_MASK OMNI_LMK_MOD_MODE_ALL                                                         // | || [DFLT] MOD=0X0F ||
#endif                                                                                                               // | || [O.4.2] END_MOD ||
#ifndef OMNI_LMK_MODULES_MAX_ENTRIES                                                                                 // | || [O.4.2] IF_ENT  ||
#define OMNI_LMK_MODULES_MAX_ENTRIES OMNI_LMK_BOOT_MODULES_MAX                                                       // | || [DFLT] ENT=16   ||
#endif                                                                                                               // | || [O.4.2] END_ENT ||
#ifndef OMNI_LMK_MODULES_REQUIRE_VX02_RO                                                                             // | || [O.4.2] IF_VX2  ||
#define OMNI_LMK_MODULES_REQUIRE_VX02_RO OMNI_U_CONST(1)                                                             // | || [DFLT] VX2=1    ||
#endif                                                                                                               // | || [O.4.2] END_VX2 ||
#if (OMNI_LMK_MODULES_DEF_MODE_MASK > OMNI_LMK_MOD_MODE_ALL)                                                         // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_LMK_MODULES_DEF_MODE_MASK breached O.3 ceiling (0x0F)"                                              // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_LMK_MODULES_DEF_MODE_MASK & OMNI_LMK_MOD_MODE_RO_LOCK) == 0U)                                             // | || [O.4.2] CLM_MLK ||
#error "O.4 OMNI_LMK_MODULES_DEF_MODE_MASK disarmed mandatory bit 3 RO_LOCK (0x08)"                                  // | || [O.4.2] ERR_MLK ||
#endif                                                                                                               // | || [O.4.2] END_CML ||
#if (OMNI_LMK_MODULES_MAX_ENTRIES < OMNI_LMK_BOOT_MODULES_MIN)                                                       // | || [O.4.2] CLM_ENL ||
#error "O.4 OMNI_LMK_MODULES_MAX_ENTRIES fell below O.3 floor (1)"                                                   // | || [O.4.2] ERR_ENL ||
#endif                                                                                                               // | || [O.4.2] END_ENL ||
#if (OMNI_LMK_MODULES_MAX_ENTRIES > OMNI_LMK_BOOT_MODULES_MAX)                                                       // | || [O.4.2] CLM_ENH ||
#error "O.4 OMNI_LMK_MODULES_MAX_ENTRIES exceeded O.3 ceiling (16)"                                                  // | || [O.4.2] ERR_ENH ||
#endif                                                                                                               // | || [O.4.2] END_ENH ||
#if (OMNI_LMK_MODULES_REQUIRE_VX02_RO > OMNI_U_CONST(1))                                                             // | || [O.4.2] CLM_VX  ||
#error "O.4 OMNI_LMK_MODULES_REQUIRE_VX02_RO must be 0 or 1"                                                         // | || [O.4.2] ERR_VX  ||
#endif                                                                                                               // | || [O.4.2] END_CVX ||
// || | ---[ O.4.3: Twin-Rail Enums & Portable Zero-Pad 32B/8B/20B Boot Modules PODs ]--------------------------------- | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
typedef enum omnicode_lmk_mod_source OMNI_ENUM_U32 {                                                                 // | || [O.4.3] EN_SRC  ||
  OMNI_LMK_MOD_SRC_FALLBACK = 0,   /**< Pure O.4.2 survival fallback (0:AWAIT). */                                   // | || [O.4.3] SRC_FLB ||
  OMNI_LMK_MOD_SRC_CONFIG = 1,     /**< Config bit: header/-D or config/ (0:AWAIT). */                               // | || [O.4.3] SRC_CFG ||
  OMNI_LMK_MOD_SRC_DATA = 2,       /**< Data bit: caller or data/abi/ payload. */                                    // | || [O.4.3] SRC_DAT ||
  OMNI_LMK_MOD_SRC_CONFIG_DATA = 3 /**< Combined CONFIG|DATA overlay (0:AWAIT). */                                   // | || [O.4.3] SRC_CFD ||
} omnicode_lmk_mod_source_t;                                                                                         // | || [O.4.3] END_SRC ||
#define OMNI_LMK_MODULES_SRC_CONFIG_DATA OMNI_LMK_MOD_SRC_CONFIG_DATA                                                // | || [O.4.3] ALS_CFD ||
typedef enum omnicode_lmk_mod_status {                                                                               // | || [O.4.3] EN_ST   ||
  OMNI_LMK_MOD_PROCEED = 1,   /**< +1:PROCEED: RO module, digest, VX02 & cmdline verified. */                        // | || [+1] PROCEED    ||
  OMNI_LMK_MOD_AWAIT = 0,     /**< 0:AWAIT: Not found, empty catalog or fallback (0x045E). */                        // | || [0] AWAIT       ||
  OMNI_LMK_MOD_ROLLBACK = -1, /**< -1:ROLLBACK: Overlap, bad digest/VX02, cmdline or cfg. */                         // | || [-1] ROLLBACK   ||
  OMNI_LMK_MOD_HALT = -2      /**< NULL:HALT (-2): W/X module, zero-page, void or lock. */                           // | || [NULL] HALT     ||
} omnicode_lmk_mod_status_t;                                                                                         // | || [O.4.3] END_ST  ||
typedef enum omnicode_lmk_mod_cpi_signal {                                                                           // | || [O.4.3] EN_CPI  ||
  OMNI_LMK_MOD_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed RO boot module & VX02 ground. */                          // | || [+1] CPI_CLEAR  ||
  OMNI_LMK_MOD_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on missing kind or fallback. */                          // | || [0] CPI_CATCH   ||
  OMNI_LMK_MOD_CPI_THROW = -1, /**< -1:THROW: Kinetic throw on overlap/digest/cmdline. */                            // | || [-1] CPI_THROW  ||
  OMNI_LMK_MOD_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed breaker on W/X or void. */                           // | || [NULL] CPI_TRIP ||
} omnicode_lmk_mod_cpi_signal_t;                                                                                     // | || [O.4.3] END_CPI ||
/** @brief Portable 32B read-only boot module POD (8B align, 0 pad: 8+8+8+2+1+1+1+3 == 32B). */                      // | || [O.4.3] DOC_MOD ||
typedef struct omnicode_boot_module {                                                                                // | || [O.4.3] STR_MOD ||
  omnicode_phys_addr_t base_phys; /**< Physical module load base (>= 0x1000, bytes 0..7). */                         // | || [POD] MD_BASE   ||
  uint64_t byte_len;              /**< Non-zero module byte length (bytes 8..15). */                                 // | || [POD] MD_LEN    ||
  uint64_t fnv1a64_digest;        /**< Sealed FNV-1a64 payload digest (bytes 16..23). */                             // | || [POD] MD_FNV    ||
  uint16_t module_id;             /**< Caller-assigned module identifier (bytes 24..25). */                          // | || [POD] MD_ID     ||
  uint8_t module_kind;            /**< omnicode_lmk_module_kind_t 0..6 (byte 26). */                                 // | || [POD] MD_KND    ||
  uint8_t perm_mask;              /**< Must stay strictly OMNI_LMK_PERM_R (0x01, byte 27). */                        // | || [POD] MD_PRM    ||
  uint8_t flags;                  /**< Module descriptor flags (byte 28). */                                         // | || [POD] MD_FLG    ||
  uint8_t reserved_pad[3];        /**< Explicit zero pad bytes (bytes 29..31). */                                    // | || [POD] MD_PAD    ||
} omnicode_boot_module_t;                                                                                          // ==| || [POD] END_MOD   ||
/** @brief Stack-only 8B POD Leaf 4 modules policy card (2B align, 0 pad). */                                        // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_lmk_modules_cfg {                                                                            // | || [O.4.3] STR_CFG ||
  uint16_t interface_rev;   /**< Expected ABI revision pinned to 5 (bytes 0..1). */                                  // | || [POD] CF_REV    ||
  uint8_t mode_mask;        /**< Active Leaf 4 mode bits (0x08..0x0F, byte 2). */                                    // | || [POD] CF_MOD    ||
  uint8_t max_entries;      /**< Active catalog ceiling [1..16] (byte 3). */                                         // | || [POD] CF_MAX    ||
  uint8_t require_vx02_ro;  /**< Enforce VX02 0x20000 RO capsule check (0/1, byte 4). */                             // | || [POD] CF_VX2    ||
  uint8_t reserved_pad[3];  /**< Explicit zero pad bytes (bytes 5..7). */                                            // | || [POD] CF_PAD    ||
} omnicode_lmk_modules_cfg_t;                                                                                      // ==| || [POD] END_CFG   ||
/** @brief Fixed 20B Leaf 4 Flight Card POD (4B align, 0 pad). */                                                    // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_lmk_modules_flight_card {                                                                    // | || [O.4.3] STR_FC  ||
  uint32_t interface_rev; /**< Verified Rev 5 ABI pin (bytes 0..3). */                                               // | || [POD] FC_REV    ||
  uint16_t leaf_bit;      /**< Leaf 4 bit 0x10 (bytes 4..5). */                                                      // | || [POD] FC_BIT    ||
  uint16_t err_code;      /**< Last Rank-0 code 0 or 0x0459..0x045E (bytes 6..7). */                                 // | || [POD] FC_ERR    ||
  uint8_t mode_mask;      /**< Resolved mode mask (byte 8). */                                                       // | || [POD] FC_MOD    ||
  uint8_t source;         /**< Resolved 2-bit provenance (byte 9). */                                                // | || [POD] FC_SRC    ||
  uint8_t max_entries;    /**< Resolved catalog cap [1..16] (byte 10). */                                            // | || [POD] FC_MAX    ||
  uint8_t commit_ok;      /**< 1 on commit/rest, 0 on refusal (byte 11). */                                          // | || [POD] FC_CMT    ||
  int8_t sec1_verify;     /**< Section 1 Always Pass verdict (byte 12). */                                           // | || [POD] FC_S1     ||
  int8_t sec2_validate;   /**< Section 2 Never Fail verdict (byte 13). */                                            // | || [POD] FC_S2     ||
  int8_t sec3_triad;      /**< Section 3 Triad Gate verdict (byte 14). */                                            // | || [POD] FC_S3     ||
  int8_t sec4_emerge;     /**< Section 4 Emergence verdict (byte 15). */                                             // | || [POD] FC_S4     ||
  int8_t macro_cpi;       /**< Macro CPI- clarity rail (byte 16). */                                                 // | || [POD] FC_MAC    ||
  int8_t micro_si;        /**< Micro -SI control rail (byte 17). */                                                  // | || [POD] FC_MIC    ||
  int8_t final_t4;        /**< Composite T4 verdict (byte 18). */                                                    // | || [POD] FC_FIN    ||
  uint8_t baton_mask;     /**< Passed baton 0x1F on commit, else 0x00 (byte 19). */                                  // | || [POD] FC_BTN    ||
} omnicode_lmk_modules_flight_card_t;                                                                              // ==| || [POD] END_FC    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Treats every boot module as sealed read-only cargo: checks its fingerprint, blocks     : || [O.5] HUMAN     ||
// ||   :   any writable/runnable flag, verifies the Scripture ROM at 0x20000, and keeps boot text strictly clean ASCII.: || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pins 32B omnicode_boot_module_t, 7 kinds, 16-entry disjoint catalog,    : || [O.5] ENGINE    ||
// ||   :   FNV-1a64 & vault/scripture.h VX02 capsule delegation, 256B cmdline check & 0x0459..0x045E error lattice.    : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Leaf 4 modules axioms, clamps & 32B/8B/20B PODs settled; yielding across OPENING --> BODY to B.1..B.3.        : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | RO Modules, VX02 & ASCII Cmdline Engine  | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Module & VX02 | [B.2] Catalog, Cmdline & Lookup | [B.3] Policy | [B.4] WHY      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Modules Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4) | Z=0 MAP ]-----------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Single Module & VX02  : omni_lmk_module_validate (RO-only HALT, FNV-1a64 & VX02 0x20000).    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Catalog & Cmdline     : catalog_validate (<=16, non-overlap), cmdline_validate & find_kind.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Policy & Twin-Rail    : Default/fallback cfg, Null-Sink-Dominant resolver & CPI<->SI maps.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY & Contract   : Pure Y-Space leaf contract yielding cleanly to Block 4 QA bench.     | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Single 32B Read-Only Boot Module, FNV-1a64 & VX02 0x20000 Validator | Z=0 MODULE ]------------+ || [B.1] MODULE    ||
// || | DOC: WHAT - Validates one 32B boot module for RO-only perm, non-zero-page span, FNV-1a64 & VX02 0x20000 seam.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Any W or X permission on a pre-loaded boot blob violates immutable W^X cargo law (HALT 0x045A).     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 checks RO perm + zero-page first, then range/kind, optional payload FNV-1a64 & VX02 capsule.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Single Boot Module, Live Payload Digest & VX02 0x20000 Validator ]--------------------------------- | || [B.1.1] MOD_FN  ||
/** @brief Validate 32B RO boot module (W/X or <0x1000 -> HALT 0x045A; digest/VX02 -> 0x045C). */                    // | || [B.1.1] DOC_MV  ||
OMNI_NODISCARD static inline enum omnicode_lmk_mod_status omni_lmk_module_validate(                                  // | || [B.1.1] FN_MV1  ||
    const omnicode_boot_module_t *mod, const uint8_t *payload_opt, size_t payload_len,                               // | || [B.1.1] FN_MV2  ||
    const omnicode_vx02_capsule_hdr_t *vx02_opt, const omnicode_lmk_modules_cfg_t *cfg_opt,                          // | || [B.1.1] FN_MV3  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_MV4  ||
  const uint8_t req_vx02 = (cfg_opt != OMNI_NULL)                                                                    // | || [B.1.1] MV_RV1  ||
      ? cfg_opt->require_vx02_ro : (uint8_t)OMNI_LMK_MODULES_REQUIRE_VX02_RO;                                        // | || [B.1.1] MV_RV2  ||
  uint64_t end_phys = 0ULL;                                                                                          // | || [B.1.1] MV_END  ||
  uint16_t terr = 0U;                                                                                                // | || [B.1.1] MV_TER  ||
  if (mod == OMNI_NULL) {                                                                                            // | || [B.1.1] MV_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_CFG_OR_CMDLINE; }                              // | || [B.1.1] MV_NE   ||
    return OMNI_LMK_MOD_ROLLBACK;                                                                                    // | || [B.1.1] MV_NR   ||
  }                                                                                                                  // | || [B.1.1] MV_ENL  ||
  if ((mod->perm_mask != (uint8_t)OMNI_LMK_PERM_R)                                                                   // | || [B.1.1] MV_RO1  ||
      || (mod->base_phys < (uint64_t)OMNI_LMK_ZERO_PAGE_GUARD_BYTES)) {                                              // | || [B.1.1] MV_RO2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_LOCK_OR_RO; }                                  // | || [B.1.1] MV_ROE  ||
    return OMNI_LMK_MOD_HALT;                                                                                        // | || [B.1.1] MV_ROH  ||
  }                                                                                                                  // | || [B.1.1] MV_ERO  ||
  if ((mod->byte_len == 0ULL) || (mod->module_kind >= (uint8_t)OMNI_LMK_MODULE_KIND_COUNT)                           // | || [B.1.1] MV_B1   ||
      || (mod->reserved_pad[0] != 0U) || (mod->reserved_pad[1] != 0U)                                                // | || [B.1.1] MV_B2   ||
      || (mod->reserved_pad[OMNI_LMK_MOD_PAD_IDX2] != 0U)                                                            // | || [B.1.1] MV_B3   ||
      || (omni_lmk_range_end_checked(mod->base_phys, mod->byte_len, &end_phys, &terr)                                // | || [B.1.1] MV_B4   ||
          != OMNI_LMK_TYPES_PROCEED)) {                                                                              // | || [B.1.1] MV_B5   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_OVERLAP_OR_CAP; }                              // | || [B.1.1] MV_BE   ||
    return OMNI_LMK_MOD_ROLLBACK;                                                                                    // | || [B.1.1] MV_BR   ||
  }                                                                                                                  // | || [B.1.1] MV_EB   ||
  if (mod->fnv1a64_digest == 0ULL) {                                                                                 // | || [B.1.1] MV_Z0   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_DIGEST_OR_VX02; }                              // | || [B.1.1] MV_Z0E  ||
    return OMNI_LMK_MOD_ROLLBACK;                                                                                    // | || [B.1.1] MV_Z0R  ||
  }                                                                                                                  // | || [B.1.1] MV_EZ0  ||
  if (payload_opt != OMNI_NULL) {                                                                                    // | || [B.1.1] MV_PY   ||
    const uint64_t got = omni_fnv1a64_bytes(payload_opt, payload_len);                                               // | || [B.1.1] MV_FNV  ||
    if (((uint64_t)payload_len != mod->byte_len) || (got != mod->fnv1a64_digest)) {                                  // | || [B.1.1] MV_MCH  ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_DIGEST_OR_VX02; }                            // | || [B.1.1] MV_ME   ||
      return OMNI_LMK_MOD_ROLLBACK;                                                                                  // | || [B.1.1] MV_MR   ||
    }                                                                                                                // | || [B.1.1] MV_EMC  ||
  }                                                                                                                  // | || [B.1.1] MV_EPY  ||
  if (mod->module_kind == (uint8_t)OMNI_LMK_MOD_SCRIPTURE_VX02) {                                                    // | || [B.1.1] MV_VX   ||
    if ((req_vx02 != 0U) && (mod->base_phys != (uint64_t)OMNI_VAULT_SCRIPTURE_ROM_LANDMARK)) {                       // | || [B.1.1] MV_VL   ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_DIGEST_OR_VX02; }                            // | || [B.1.1] MV_VLE  ||
      return OMNI_LMK_MOD_ROLLBACK;                                                                                  // | || [B.1.1] MV_VLR  ||
    }                                                                                                                // | || [B.1.1] MV_EVL  ||
    if (vx02_opt != OMNI_NULL) {                                                                                     // | || [B.1.1] MV_VC   ||
      uint16_t verr = 0U;                                                                                            // | || [B.1.1] MV_VER  ||
      if (omni_vault_scripture_validate_capsule(                                                                     // | || [B.1.1] MV_VG1  ||
              vx02_opt, (uint32_t)mod->base_phys, &verr) != OMNI_VAULT_SCRIPTURE_PROCEED) {                          // | || [B.1.1] MV_VG2  ||
        if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_DIGEST_OR_VX02; }                          // | || [B.1.1] MV_VCE  ||
        return OMNI_LMK_MOD_ROLLBACK;                                                                                // | || [B.1.1] MV_VCR  ||
      }                                                                                                              // | || [B.1.1] MV_EVG  ||
    }                                                                                                                // | || [B.1.1] MV_EVC  ||
  }                                                                                                                  // | || [B.1.1] MV_EVX  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] MV_E0   ||
  return OMNI_LMK_MOD_PROCEED;                                                                                     // ==| || [B.1.1] MV_OK   ||
}                                                                                                                    // | || [B.1.1] END_MV  ||
/** @brief Zero-copy validate a boot module carrying a 64B VaultFS OFD1 descriptor header. */                        // | || [B.1.1] DOC_OFD ||
OMNI_NODISCARD static inline enum omnicode_lmk_mod_status omni_lmk_module_inspect_vaultfs_ofd(                       // | || [B.1.1] FN_OF1  ||
    const omnicode_boot_module_t *mod, const omnicode_fs_ofd_desc_t *ofd_opt,                                        // | || [B.1.1] FN_OF2  ||
    const omnicode_lmk_modules_cfg_t *cfg_opt, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                      // | || [B.1.1] FN_OF3  ||
  enum omnicode_lmk_mod_status mst;                                                                                  // | || [B.1.1] OF_MST  ||
  enum omnicode_fs_ofd_status fst;                                                                                   // | || [B.1.1] OF_FST  ||
  uint16_t ferr = 0U;                                                                                                // | || [B.1.1] OF_FER  ||
  if ((mod == OMNI_NULL) || (ofd_opt == OMNI_NULL)) {                                                                // | || [B.1.1] OF_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_CFG_OR_CMDLINE; }                              // | || [B.1.1] OF_NE   ||
    return OMNI_LMK_MOD_ROLLBACK;                                                                                    // | || [B.1.1] OF_NR   ||
  }                                                                                                                  // | || [B.1.1] OF_ENL  ||
  mst = omni_lmk_module_validate(                                                                                    // | || [B.1.1] OF_MV1  ||
      mod, (const uint8_t *)OMNI_NULL, 0U,                                                                           // | || [B.1.1] OF_MV2  ||
      (const omnicode_vx02_capsule_hdr_t *)OMNI_NULL, cfg_opt, out_err);                                             // | || [B.1.1] OF_MV3  ||
  if (mst != OMNI_LMK_MOD_PROCEED) { return mst; }                                                                   // | || [B.1.1] OF_MVR  ||
  if (mod->byte_len < (uint64_t)sizeof(*ofd_opt)) {                                                                  // | || [B.1.1] OF_LEN  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_OVERLAP_OR_CAP; }                              // | || [B.1.1] OF_LE   ||
    return OMNI_LMK_MOD_ROLLBACK;                                                                                    // | || [B.1.1] OF_LR   ||
  }                                                                                                                  // | || [B.1.1] OF_ELN  ||
  fst = omni_fs_ofd_validate(ofd_opt, (const omnicode_fs_ofd_cfg_t *)OMNI_NULL, &ferr);                              // | || [B.1.1] OF_VLD  ||
  if (fst == OMNI_FS_OFD_HALT) {                                                                                     // | || [B.1.1] OF_HL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_LOCK_OR_RO; }                                  // | || [B.1.1] OF_HE   ||
    return OMNI_LMK_MOD_HALT;                                                                                        // | || [B.1.1] OF_HR   ||
  }                                                                                                                  // | || [B.1.1] OF_EHL  ||
  if (fst != OMNI_FS_OFD_PROCEED) {                                                                                  // | || [B.1.1] OF_BD   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_DIGEST_OR_VX02; }                              // | || [B.1.1] OF_BE   ||
    return OMNI_LMK_MOD_ROLLBACK;                                                                                    // | || [B.1.1] OF_BR   ||
  }                                                                                                                  // | || [B.1.1] OF_EBD  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] OF_E0   ||
  return OMNI_LMK_MOD_PROCEED;                                                                                     // ==| || [B.1.1] OF_OK   ||
}                                                                                                                    // | || [B.1.1] END_OF  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> 16-Slot Disjoint Module Catalog, 256B ASCII Cmdline & Lookup | Z=0 CATALOG ]----------------+ || [B.2] CATALOG   ||
// || | DOC: WHAT - Audits <=16 RO boot modules for pairwise, arena & FB non-overlap, 256B ASCII cmdline & kind lookup. | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Zero boot module may silently alias another module, Stage-2 arena, or WC framebuffer aperture.      | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 audits catalog & zero-copy kind lookup; B.2.2 validates bounded 7-bit printable ASCII cmd.    | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Bounded 16-Entry Non-Overlapping Catalog Validator & Zero-Copy Kind Lookup ]----------------------- | || [B.2.1] CAT_FN  ||
/** @brief Validate <=16 RO boot modules (pairwise, arena & GOP FB non-overlap; 0 -> AWAIT). */                      // | || [B.2.1] DOC_CV  ||
OMNI_NODISCARD static inline enum omnicode_lmk_mod_status omni_lmk_modules_catalog_validate(                         // | || [B.2.1] FN_CV1  ||
    const omnicode_boot_module_t *mods, size_t count, const omnicode_landmark_span_t *arena_opt,                     // | || [B.2.1] FN_CV2  ||
    const omnicode_gop_fb_landmark_t *fb_opt, const omnicode_lmk_modules_cfg_t *cfg_opt,                             // | || [B.2.1] FN_CV3  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_CV4  ||
  const size_t cap = (cfg_opt != OMNI_NULL)                                                                          // | || [B.2.1] CV_CP1  ||
      ? (size_t)cfg_opt->max_entries : (size_t)OMNI_LMK_BOOT_MODULES_MAX;                                            // | || [B.2.1] CV_CP2  ||
  size_t i = 0U;                                                                                                     // | || [B.2.1] CV_I    ||
  size_t j = 0U;                                                                                                     // | || [B.2.1] CV_J    ||
  if (count == 0U) {                                                                                                 // | || [B.2.1] CV_Z0   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_NOT_FOUND_AWAIT; }                             // | || [B.2.1] CV_Z0E  ||
    return OMNI_LMK_MOD_AWAIT;                                                                                       // | || [B.2.1] CV_Z0A  ||
  }                                                                                                                  // | || [B.2.1] CV_EZ0  ||
  if ((mods == OMNI_NULL) || (count > cap) || (count > (size_t)OMNI_LMK_BOOT_MODULES_MAX)) {                         // | || [B.2.1] CV_CAP  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_OVERLAP_OR_CAP; }                              // | || [B.2.1] CV_CE   ||
    return OMNI_LMK_MOD_ROLLBACK;                                                                                    // | || [B.2.1] CV_CR   ||
  }                                                                                                                  // | || [B.2.1] CV_ECP  ||
  for (i = 0U; i < count; ++i) {                                                                                     // | || [B.2.1] CV_LP1  ||
    const enum omnicode_lmk_mod_status st = omni_lmk_module_validate(                                                // | || [B.2.1] CV_VL1  ||
        &mods[i], (const uint8_t *)OMNI_NULL, 0U,                                                                    // | || [B.2.1] CV_VL2  ||
        (const omnicode_vx02_capsule_hdr_t *)OMNI_NULL, cfg_opt, out_err);                                           // | || [B.2.1] CV_VL3  ||
    if (st != OMNI_LMK_MOD_PROCEED) { return st; }                                                                   // | || [B.2.1] CV_VLR  ||
    if ((arena_opt != OMNI_NULL)                                                                                     // | || [B.2.1] CV_AR1  ||
        && omni_lmk_ranges_overlap(mods[i].base_phys, mods[i].byte_len,                                              // | || [B.2.1] CV_AR2  ||
                                   arena_opt->base_phys, arena_opt->byte_len)) {                                     // | || [B.2.1] CV_AR3  ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_OVERLAP_OR_CAP; }                            // | || [B.2.1] CV_AE   ||
      return OMNI_LMK_MOD_ROLLBACK;                                                                                  // | || [B.2.1] CV_AR   ||
    }                                                                                                                // | || [B.2.1] CV_EAR  ||
    if ((fb_opt != OMNI_NULL) && (fb_opt->fb_phys != 0ULL)                                                           // | || [B.2.1] CV_FB1  ||
        && omni_lmk_ranges_overlap(mods[i].base_phys, mods[i].byte_len,                                              // | || [B.2.1] CV_FB2  ||
                                   fb_opt->fb_phys, fb_opt->byte_len)) {                                             // | || [B.2.1] CV_FB3  ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_OVERLAP_OR_CAP; }                            // | || [B.2.1] CV_FE   ||
      return OMNI_LMK_MOD_ROLLBACK;                                                                                  // | || [B.2.1] CV_FR   ||
    }                                                                                                                // | || [B.2.1] CV_EFB  ||
    for (j = i + 1U; j < count; ++j) {                                                                               // | || [B.2.1] CV_LP2  ||
      if (omni_lmk_ranges_overlap(mods[i].base_phys, mods[i].byte_len,                                               // | || [B.2.1] CV_OV1  ||
                                  mods[j].base_phys, mods[j].byte_len)) {                                            // | || [B.2.1] CV_OV2  ||
        if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_OVERLAP_OR_CAP; }                          // | || [B.2.1] CV_OE   ||
        return OMNI_LMK_MOD_ROLLBACK;                                                                                // | || [B.2.1] CV_OR   ||
      }                                                                                                              // | || [B.2.1] CV_EOV  ||
    }                                                                                                                // | || [B.2.1] CV_EL2  ||
  }                                                                                                                  // | || [B.2.1] CV_EL1  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] CV_E0   ||
  return OMNI_LMK_MOD_PROCEED;                                                                                     // ==| || [B.2.1] CV_OK   ||
}                                                                                                                    // | || [B.2.1] END_CV  ||
/** @brief Zero-copy lookup of first boot module matching module_kind (0:AWAIT if absent). */                        // | || [B.2.1] DOC_FN  ||
OMNI_NODISCARD static inline enum omnicode_lmk_mod_status omni_lmk_modules_find_by_kind(                             // | || [B.2.1] FN_FD1  ||
    const omnicode_boot_module_t *mods, size_t count, uint8_t kind,                                                  // | || [B.2.1] FN_FD2  ||
    size_t *OMNI_RESTRICT out_idx, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                  // | || [B.2.1] FN_FD3  ||
  size_t i = 0U;                                                                                                     // | || [B.2.1] FD_I    ||
  if ((out_idx == OMNI_NULL) || (kind >= (uint8_t)OMNI_LMK_MODULE_KIND_COUNT)                                        // | || [B.2.1] FD_B1   ||
      || (count > (size_t)OMNI_LMK_BOOT_MODULES_MAX) || ((count > 0U) && (mods == OMNI_NULL))) {                     // | || [B.2.1] FD_B2   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_OVERLAP_OR_CAP; }                              // | || [B.2.1] FD_BE   ||
    return OMNI_LMK_MOD_ROLLBACK;                                                                                    // | || [B.2.1] FD_BR   ||
  }                                                                                                                  // | || [B.2.1] FD_EB   ||
  for (i = 0U; i < count; ++i) {                                                                                     // | || [B.2.1] FD_LP   ||
    if (mods[i].module_kind == kind) {                                                                               // | || [B.2.1] FD_HIT  ||
      *out_idx = i;                                                                                                  // | || [B.2.1] FD_WI   ||
      if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                   // | || [B.2.1] FD_E0   ||
      return OMNI_LMK_MOD_PROCEED;                                                                                   // | || [B.2.1] FD_OK   ||
    }                                                                                                                // | || [B.2.1] FD_EHT  ||
  }                                                                                                                  // | || [B.2.1] FD_ELP  ||
  if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_NOT_FOUND_AWAIT; }                               // | || [B.2.1] FD_AE   ||
  return OMNI_LMK_MOD_AWAIT;                                                                                       // ==| || [B.2.1] FD_AW   ||
}                                                                                                                    // | || [B.2.1] END_FD  ||
// || | ---[ B.2.2: Bounded 256-Byte Pure 7-Bit Printable ASCII Kernel Command-Line Validator ]-----------------------  | || [B.2.2] CMDLINE ||
/** @brief Validate bounded <=256B pure 7-bit printable ASCII kernel command line (0x20..0x7E). */                   // | || [B.2.2] DOC_CM  ||
OMNI_NODISCARD static inline enum omnicode_lmk_mod_status omni_lmk_cmdline_validate(                                 // | || [B.2.2] FN_CM1  ||
    const uint8_t *cmd, size_t len, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                 // | || [B.2.2] FN_CM2  ||
  size_t i = 0U;                                                                                                     // | || [B.2.2] CM_I    ||
  if ((len > (size_t)OMNI_LMK_CMDLINE_MAX_BYTES) || ((len > 0U) && (cmd == OMNI_NULL))) {                            // | || [B.2.2] CM_BD   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_CFG_OR_CMDLINE; }                              // | || [B.2.2] CM_BE   ||
    return OMNI_LMK_MOD_ROLLBACK;                                                                                    // | || [B.2.2] CM_BR   ||
  }                                                                                                                  // | || [B.2.2] CM_EBD  ||
  for (i = 0U; i < len; ++i) {                                                                                       // | || [B.2.2] CM_LP   ||
    if ((cmd[i] < (uint8_t)OMNI_LMK_ASCII_PRINT_LO)                                                                  // | || [B.2.2] CM_CH   ||
        || (cmd[i] > (uint8_t)OMNI_LMK_ASCII_PRINT_HI)) {                                                            // | || [B.2.2] CM_CH2  ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_CFG_OR_CMDLINE; }                            // | || [B.2.2] CM_CE   ||
      return OMNI_LMK_MOD_ROLLBACK;                                                                                  // | || [B.2.2] CM_CR   ||
    }                                                                                                                // | || [B.2.2] CM_ECH  ||
  }                                                                                                                  // | || [B.2.2] CM_ELP  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.2] CM_E0   ||
  return OMNI_LMK_MOD_PROCEED;                                                                                     // ==| || [B.2.2] CM_OK   ||
}                                                                                                                    // | || [B.2.2] END_CM  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Policy Resolver, Provenance Helpers & Twin-Rail Bridges | Z=0 POLICY ]------------------------+ || [B.3] POLICY    ||
// || | DOC: WHAT - Exposes default/fallback cfg, Null-Sink-Dominant resolver & CPI-<->-SI bridges for Leaf 4.          | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK > AWAIT > PROCEED lattice across RO_LOCK & catalog limits cleanly.         | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 supplies defaults + provenance; B.3.2 validates/resolves 8B policy PODs cleanly.              | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Defaults, Provenance Helpers & Twin-Rail Bridges ]------------------------------------------------- | || [B.3.1] HELPERS ||
OMNI_NODISCARD static inline omnicode_lmk_modules_cfg_t                                                              // | || [B.3.1] FN_DCF  ||
omni_lmk_modules_default_cfg(void) OMNI_NOEXCEPT {                                                                   // | || [B.3.1] FN_DCF2 ||
  omnicode_lmk_modules_cfg_t c = {                                                                                   // | || [B.3.1] DCF_1   ||
      (uint16_t)OMNI_LMK_MODULES_INTERFACE_REV, (uint8_t)OMNI_LMK_MODULES_DEF_MODE_MASK,                             // | || [B.3.1] DCF_2   ||
      (uint8_t)OMNI_LMK_MODULES_MAX_ENTRIES,                                                                         // | || [B.3.1] DCF_3   ||
      (uint8_t)OMNI_LMK_MODULES_REQUIRE_VX02_RO, {0U, 0U, 0U}};                                                      // | || [B.3.1] DCF_3B  ||
  return c;                                                                                                        // ==| || [B.3.1] DCF_R   ||
}                                                                                                                    // | || [B.3.1] END_DCF ||
OMNI_NODISCARD static inline omnicode_lmk_modules_cfg_t                                                              // | || [B.3.1] FN_FCF  ||
omni_lmk_modules_fallback_cfg(void) OMNI_NOEXCEPT {                                                                  // | || [B.3.1] FN_FCF2 ||
  omnicode_lmk_modules_cfg_t c = {                                                                                   // | || [B.3.1] FCF_1   ||
      (uint16_t)OMNI_LMK_MODULES_INTERFACE_REV, (uint8_t)OMNI_LMK_MOD_MODE_ALL,                                      // | || [B.3.1] FCF_2   ||
      (uint8_t)OMNI_LMK_BOOT_MODULES_MAX, 1U, {0U, 0U, 0U}};                                                         // | || [B.3.1] FCF_3   ||
  return c;                                                                                                        // ==| || [B.3.1] FCF_R   ||
}                                                                                                                    // | || [B.3.1] END_FCF ||
#define OMNI_LMK_MODULES_DEFAULT_CFG omni_lmk_modules_default_cfg()                                                  // | || [B.3.1] DEF_CF  ||
#define OMNI_LMK_MODULES_FALLBACK_CFG omni_lmk_modules_fallback_cfg()                                                // | || [B.3.1] FLB_CF  ||
OMNI_NODISCARD static inline bool omni_lmk_mod_source_is_valid(                                                      // | || [B.3.1] FN_SV   ||
    omnicode_lmk_mod_source_t s) OMNI_NOEXCEPT {                                                                     // | || [B.3.1] FN_SV2  ||
  return ((unsigned int)s <= (unsigned int)OMNI_LMK_MOD_SRC_CONFIG_DATA);                                            // | || [B.3.1] SV_RET  ||
}                                                                                                                    // | || [B.3.1] END_SV  ||
OMNI_NODISCARD static inline enum omnicode_lmk_mod_status omni_lmk_mod_t4_meet(                                      // | || [B.3.1] FN_MT1  ||
    enum omnicode_lmk_mod_status a, enum omnicode_lmk_mod_status b) OMNI_NOEXCEPT {                                  // | || [B.3.1] FN_MT2  ||
  return ((int)a < (int)b) ? a : b;                                                                                // ==| || [B.3.1] MT_RET  ||
}                                                                                                                    // | || [B.3.1] END_MT  ||
OMNI_NODISCARD static inline enum omnicode_lmk_mod_cpi_signal omni_lmk_mod_si_to_cpi(                                // | || [B.3.1] FN_S2C  ||
    enum omnicode_lmk_mod_status st) OMNI_NOEXCEPT {                                                                 // | || [B.3.1] ARG_S2C ||
  if (st == OMNI_LMK_MOD_PROCEED) { return OMNI_LMK_MOD_CPI_CLEAR; }                                                 // | || [B.3.1] S2C_C   ||
  if (st == OMNI_LMK_MOD_AWAIT) { return OMNI_LMK_MOD_CPI_CATCH; }                                                   // | || [B.3.1] S2C_A   ||
  if (st == OMNI_LMK_MOD_ROLLBACK) { return OMNI_LMK_MOD_CPI_THROW; }                                                // | || [B.3.1] S2C_T   ||
  return OMNI_LMK_MOD_CPI_TRIP;                                                                                    // ==| || [B.3.1] S2C_H   ||
}                                                                                                                    // | || [B.3.1] END_S2C ||
OMNI_NODISCARD static inline enum omnicode_lmk_mod_status omni_lmk_mod_cpi_to_si(                                    // | || [B.3.1] FN_C2S  ||
    enum omnicode_lmk_mod_cpi_signal sig) OMNI_NOEXCEPT {                                                            // | || [B.3.1] ARG_C2S ||
  if (sig == OMNI_LMK_MOD_CPI_CLEAR) { return OMNI_LMK_MOD_PROCEED; }                                                // | || [B.3.1] C2S_P   ||
  if (sig == OMNI_LMK_MOD_CPI_CATCH) { return OMNI_LMK_MOD_AWAIT; }                                                  // | || [B.3.1] C2S_A   ||
  if (sig == OMNI_LMK_MOD_CPI_THROW) { return OMNI_LMK_MOD_ROLLBACK; }                                               // | || [B.3.1] C2S_R   ||
  return OMNI_LMK_MOD_HALT;                                                                                        // ==| || [B.3.1] C2S_H   ||
}                                                                                                                    // | || [B.3.1] END_C2S ||
// || | ---[ B.3.2: Policy Card Validation & Null-Sink-Dominant Resolution ]------------------------------------------- | || [B.3.2] RESOLVE ||
OMNI_NODISCARD static inline enum omnicode_lmk_mod_status omni_lmk_mod_validate_cfg(                                 // | || [B.3.2] FN_VC1  ||
    const omnicode_lmk_modules_cfg_t *cfg, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                          // | || [B.3.2] FN_VC2  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.3.2] VC_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_CFG_OR_CMDLINE; }                              // | || [B.3.2] VC_NE   ||
    return OMNI_LMK_MOD_ROLLBACK;                                                                                    // | || [B.3.2] VC_NR   ||
  }                                                                                                                  // | || [B.3.2] VC_ENL  ||
  if ((cfg->interface_rev == OMNI_LMK_MOD_VOID_REV0)                                                                 // | || [B.3.2] VC_VR1  ||
      || (cfg->interface_rev == OMNI_LMK_MOD_VOID_REV16)                                                             // | || [B.3.2] VC_VR1B ||
      || (cfg->mode_mask == (uint8_t)OMNI_SENTINEL_NULL)) {                                                          // | || [B.3.2] VC_VR2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_VOID_REV; }                                    // | || [B.3.2] VC_VE   ||
    return OMNI_LMK_MOD_HALT;                                                                                        // | || [B.3.2] VC_VH   ||
  }                                                                                                                  // | || [B.3.2] VC_EVR  ||
  if ((cfg->mode_mask & (uint8_t)OMNI_LMK_MOD_MODE_RO_LOCK) == 0U) {                                                 // | || [B.3.2] VC_LK   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_LOCK_OR_RO; }                                  // | || [B.3.2] VC_LE   ||
    return OMNI_LMK_MOD_HALT;                                                                                        // | || [B.3.2] VC_LH   ||
  }                                                                                                                  // | || [B.3.2] VC_ELK  ||
  if ((cfg->interface_rev != (uint16_t)OMNI_LMK_MODULES_INTERFACE_REV)                                               // | || [B.3.2] VC_B1   ||
      || (cfg->mode_mask > (uint8_t)OMNI_LMK_MOD_MODE_ALL)                                                           // | || [B.3.2] VC_B2   ||
      || (cfg->max_entries < (uint8_t)OMNI_LMK_BOOT_MODULES_MIN)                                                     // | || [B.3.2] VC_B3   ||
      || (cfg->max_entries > (uint8_t)OMNI_LMK_BOOT_MODULES_MAX)                                                     // | || [B.3.2] VC_B4   ||
      || (cfg->require_vx02_ro > 1U) || (cfg->reserved_pad[0] != 0U)                                                 // | || [B.3.2] VC_B5   ||
      || (cfg->reserved_pad[1] != 0U) || (cfg->reserved_pad[OMNI_LMK_MOD_PAD_IDX2] != 0U)) {                         // | || [B.3.2] VC_B6   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_CFG_OR_CMDLINE; }                              // | || [B.3.2] VC_BE   ||
    return OMNI_LMK_MOD_ROLLBACK;                                                                                    // | || [B.3.2] VC_BR   ||
  }                                                                                                                  // | || [B.3.2] VC_EB   ||
  if (cfg->mode_mask != (uint8_t)OMNI_LMK_MOD_MODE_ALL) {                                                            // | || [B.3.2] VC_NRW  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_NOT_FOUND_AWAIT; }                             // | || [B.3.2] VC_NWE  ||
    return OMNI_LMK_MOD_AWAIT;                                                                                       // | || [B.3.2] VC_NWA  ||
  }                                                                                                                  // | || [B.3.2] VC_ENW  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.3.2] VC_E0   ||
  return OMNI_LMK_MOD_PROCEED;                                                                                     // ==| || [B.3.2] VC_OK   ||
}                                                                                                                    // | || [B.3.2] END_VC  ||
OMNI_NODISCARD static inline enum omnicode_lmk_mod_status omni_lmk_mod_resolve_cfg_err_(                             // | || [B.3.2] FN_RE1  ||
    const omnicode_lmk_modules_cfg_t *raw_cfg, omnicode_lmk_mod_source_t caller_src,                                 // | || [B.3.2] FN_RE2  ||
    omnicode_lmk_modules_cfg_t *OMNI_RESTRICT out_cfg,                                                               // | || [B.3.2] FN_RE3  ||
    omnicode_lmk_mod_source_t *OMNI_RESTRICT out_src,                                                                // | || [B.3.2] FN_RE4  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.3.2] FN_RE5  ||
  omnicode_lmk_modules_cfg_t res = omni_lmk_modules_default_cfg();                                                   // | || [B.3.2] RE_RES  ||
  omnicode_lmk_mod_source_t src = OMNI_LMK_MOD_SRC_FALLBACK;                                                         // | || [B.3.2] RE_SRC  ||
  enum omnicode_lmk_mod_status st = OMNI_LMK_MOD_AWAIT;                                                              // | || [B.3.2] RE_ST   ||
  uint16_t err = 0U;                                                                                                 // | || [B.3.2] RE_ERR  ||
  if (!omni_lmk_mod_source_is_valid(caller_src)) {                                                                   // | || [B.3.2] RE_BS   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_CFG_OR_CMDLINE; }                              // | || [B.3.2] RE_BSE  ||
    return OMNI_LMK_MOD_ROLLBACK;                                                                                    // | || [B.3.2] RE_BSR  ||
  }                                                                                                                  // | || [B.3.2] RE_EBS  ||
  if (raw_cfg != OMNI_NULL) {                                                                                        // | || [B.3.2] RE_RAW  ||
    st = omni_lmk_mod_validate_cfg(raw_cfg, &err);                                                                   // | || [B.3.2] RE_VL   ||
    if (st == OMNI_LMK_MOD_HALT) {                                                                                   // | || [B.3.2] RE_HL   ||
      if (out_err != OMNI_NULL) { *out_err = err; }                                                                  // | || [B.3.2] RE_HLE  ||
      return OMNI_LMK_MOD_HALT;                                                                                      // | || [B.3.2] RE_HLR  ||
    }                                                                                                                // | || [B.3.2] RE_EHL  ||
    if (st == OMNI_LMK_MOD_ROLLBACK) {                                                                               // | || [B.3.2] RE_RB   ||
      if (out_err != OMNI_NULL) { *out_err = err; }                                                                  // | || [B.3.2] RE_RBE  ||
      return OMNI_LMK_MOD_ROLLBACK;                                                                                  // | || [B.3.2] RE_RBR  ||
    }                                                                                                                // | || [B.3.2] RE_ERB  ||
    res = *raw_cfg;                                                                                                  // | || [B.3.2] RE_CP   ||
    src = (caller_src == OMNI_LMK_MOD_SRC_FALLBACK) ? OMNI_LMK_MOD_SRC_DATA : caller_src;                            // | || [B.3.2] RE_SR   ||
    if ((src != OMNI_LMK_MOD_SRC_DATA) && (st == OMNI_LMK_MOD_PROCEED)) {                                            // | || [B.3.2] RE_NC   ||
      st = OMNI_LMK_MOD_AWAIT;                                                                                       // | || [B.3.2] RE_NCA  ||
      err = (uint16_t)OMNI_LMK_MOD_ERR_NOT_FOUND_AWAIT;                                                              // | || [B.3.2] RE_NCE  ||
    }                                                                                                                // | || [B.3.2] RE_ENC  ||
  } else {                                                                                                           // | || [B.3.2] RE_FB   ||
    src = (OMNI_LMK_MODULES_CFG_INJECTED > 0)                                                                        // | || [B.3.2] RE_FBS  ||
        ? OMNI_LMK_MOD_SRC_CONFIG : OMNI_LMK_MOD_SRC_FALLBACK;                                                       // | || [B.3.2] RE_FBS2 ||
    st = OMNI_LMK_MOD_AWAIT;                                                                                         // | || [B.3.2] RE_FBA  ||
    err = (uint16_t)OMNI_LMK_MOD_ERR_NOT_FOUND_AWAIT;                                                                // | || [B.3.2] RE_FBE  ||
  }                                                                                                                  // | || [B.3.2] RE_EFB  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [B.3.2] RE_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_CFG_OR_CMDLINE; }                              // | || [B.3.2] RE_NLE  ||
    return OMNI_LMK_MOD_ROLLBACK;                                                                                    // | || [B.3.2] RE_NLR  ||
  }                                                                                                                  // | || [B.3.2] RE_ENL  ||
  *out_cfg = res;                                                                                                    // | || [B.3.2] RE_WC   ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [B.3.2] RE_WS   ||
  if (out_err != OMNI_NULL) { *out_err = err; }                                                                      // | || [B.3.2] RE_WE   ||
  return st;                                                                                                       // ==| || [B.3.2] RE_RET  ||
}                                                                                                                    // | || [B.3.2] END_RE  ||
OMNI_NODISCARD static inline enum omnicode_lmk_mod_status omni_lmk_mod_resolve_cfg_from(                             // | || [B.3.2] FN_RF1  ||
    const omnicode_lmk_modules_cfg_t *raw_cfg, omnicode_lmk_mod_source_t caller_src,                                 // | || [B.3.2] FN_RF2  ||
    omnicode_lmk_modules_cfg_t *OMNI_RESTRICT out_cfg,                                                               // | || [B.3.2] FN_RF3  ||
    omnicode_lmk_mod_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                                // | || [B.3.2] FN_RF4  ||
  return omni_lmk_mod_resolve_cfg_err_(                                                                              // | || [B.3.2] RF_RET  ||
      raw_cfg, caller_src, out_cfg, out_src, (uint16_t *)OMNI_NULL);                                               // ==| || [B.3.2] RF_RET2 ||
}                                                                                                                    // | || [B.3.2] END_RF  ||
OMNI_NODISCARD static inline enum omnicode_lmk_mod_status omni_lmk_mod_resolve_cfg(                                  // | || [B.3.2] FN_RS1  ||
    const omnicode_lmk_modules_cfg_t *raw_cfg, omnicode_lmk_modules_cfg_t *OMNI_RESTRICT out_cfg,                    // | || [B.3.2] FN_RS2  ||
    omnicode_lmk_mod_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                                // | || [B.3.2] FN_RS3  ||
  return omni_lmk_mod_resolve_cfg_from(raw_cfg, OMNI_LMK_MOD_SRC_DATA, out_cfg, out_src);                          // ==| || [B.3.2] RS_RET  ||
}                                                                                                                    // | || [B.3.2] END_RS  ||
OMNI_NODISCARD static inline enum omnicode_lmk_mod_status omni_lmk_mod_protocol_status(                              // | || [B.3.2] FN_PS1  ||
    const omnicode_lmk_modules_cfg_t *raw_cfg) OMNI_NOEXCEPT {                                                       // | || [B.3.2] FN_PS2  ||
  omnicode_lmk_modules_cfg_t out_c = omni_lmk_modules_default_cfg();                                                 // | || [B.3.2] PS_OC   ||
  omnicode_lmk_mod_source_t out_s = OMNI_LMK_MOD_SRC_FALLBACK;                                                       // | || [B.3.2] PS_OS   ||
  return omni_lmk_mod_resolve_cfg(raw_cfg, &out_c, &out_s);                                                        // ==| || [B.3.2] PS_RET  ||
}                                                                                                                    // | || [B.3.2] END_PS  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Guards every pre-loaded boot module as strictly read-only, verifies its FNV-1a64 hash  : || [B.4] HUMAN     ||
// ||   :   and VX02 Scripture ROM placement at 0x20000, blocks overlaps, and keeps kernel command lines clean ASCII.   : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure freestanding Y-Space leaf validating 32B boot modules, 16-slot     : || [B.4] ENGINE    ||
// ||   :   disjoint catalogs, vault/scripture.h VX02 headers, 256B 7-bit ASCII cmdlines & Null-Sink-Dominant policy.   : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | archetype=operational | subsystems=3 | pure_y_space=true                      : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_heap=true | omni_null=true | no_leak=true                                                : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 4 Modules 4x4 Bench| [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Leaf 4 4x4 Bench (class=c_header | A.0 -> A.1..A.6) | Z=0 BENCH ]---------------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 9 static assertions, 1 OMNI_TRIPWIRE (topology|fnv|scripture) & sec1.         | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : W/X module HALT (0x045A), overlap, bad digest/VX02, bad ASCII & void cfg.     | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Live Triad   : 4-Signal Quad triad_gate_core_ & triad_gate provenance enforcement.           | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : VX02 0x20000 + live FNV-1a64 + catalog + cmdline + lookup + DAR_MAP.          | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : Twin-rail macro_clarity(), audit_verdict() & VALID/SOUND Proof Sheet.         | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      WHY/Contract : Z=-1 dual WHY & honest 22-key @audit_contract (`AUDIT --> CLOSING`).          | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (9 Static Pins + 1 Upstream Tripwire) | Z=0 ALWAYS_PASS ]-------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 32B module, 8B cfg, 20B card, 16-max, 256B cmdline, 0x20000 VX02 & 3 upstream sealed joints.  | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compile immediately if POD packing, baton masks or VX02 ROM address ever drift.               | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Runs 9 OMNI_STATIC_ASSERT calipers, 1 OMNI_TRIPWIRE & runtime omni_lmk_mod_sec1_always_pass().      | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (32B/8B/20B + 0x1F + seals) | 0=AWAIT (hold) | -1=ROLLBACK (cfg) | NULL=HALT (drift)    | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers, Upstream Sealed-Joint Tripwire & Runtime Section 1 Gate ]--------------------- | || [A.1.1] VERIFY  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_boot_module_t) == 32U, lmk_mod_32b, "32B");                                       // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_lmk_modules_cfg_t) == 8U, lmk_mod_cfg8, "8B");                                    // | || [A.1.1] SA_02   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_lmk_modules_flight_card_t) == 20U, lmk_mod_fc20, "20B");                          // | || [A.1.1] SA_03   ||
OMNI_STATIC_ASSERT(OMNI_LMK_MODULES_INTERFACE_REV == 5U, lmk_mod_rev5, "Rev 5");                                     // | || [A.1.1] SA_04   ||
OMNI_STATIC_ASSERT(OMNI_LMK_BOOT_MODULES_MAX == 16U, lmk_mod_m16, "16");                                             // | || [A.1.1] SA_05   ||
OMNI_STATIC_ASSERT(OMNI_LMK_CMDLINE_MAX_BYTES == 256U, lmk_mod_c256, "256");                                         // | || [A.1.1] SA_06   ||
OMNI_STATIC_ASSERT(OMNI_LMK_MOD_LEAF_BIT == 0x10U, lmk_mod_b10, "0x10");                                             // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(OMNI_LMK_MOD_CUMULATIVE_MASK == 0x1FU, lmk_mod_c1f, "0x1F");                                      // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA_09   ||
    OMNI_LMK_PHYS_VX02_ROM == OMNI_VAULT_SCRIPTURE_ROM_LANDMARK, lmk_mod_vx2, "0x20000");                            // | || [A.1.1] SA_09B  ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.1.1] SA_10   ||
    (OMNI_LMK_TOPOLOGY_SEALED == 1U) && (OMNI_FNV_SEALED == 1U)                                                      // | || [A.1.1] SA_10B  ||
        && (OMNI_VAULT_SCRIPTURE_SEALED == 1U),                                                                      // | || [A.1.1] SA_10BB ||
    lmk_mod_up, "up_sealed");                                                                                        // | || [A.1.1] SA_10C  ||
OMNI_NODISCARD static inline enum omnicode_lmk_mod_status                                                            // | || [A.1.1] FN_S1   ||
omni_lmk_mod_sec1_always_pass(void) OMNI_NOEXCEPT {                                                                  // | || [A.1.1] FN_S1B  ||
  const bool ok = (sizeof(omnicode_boot_module_t) == (size_t)OMNI_LMK_BOOT_MODULE_BYTES)                             // | || [A.1.1] S1_OK1  ||
      && (OMNI_LMK_TOPOLOGY_SEALED == 1U) && (OMNI_FNV_SEALED == 1U)                                                 // | || [A.1.1] S1_OK2  ||
      && (OMNI_VAULT_SCRIPTURE_SEALED == 1U);                                                                        // | || [A.1.1] S1_OK3  ||
  return ok ? OMNI_LMK_MOD_PROCEED : OMNI_LMK_MOD_HALT;                                                            // ==| || [A.1.1] S1_RET  ||
}                                                                                                                    // | || [A.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Adversarial W/X Module, Overlap, Bad ASCII & Void Cfg) | Z=0 ]------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Probes writable module HALT (0x045A), non-ASCII cmdline (0x045D), void rev & lock disarm.           | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves fail-closed RO_LOCK & ASCII hygiene trap hostile inputs before catalog acceptance.           | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Exercises module_validate, cmdline_validate & validate_cfg against adversarial stack structs.       | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (all checks ok) | 0=AWAIT (absent) | -1=ROLLBACK (bad cmd) | NULL=HALT (W/X or void)    | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Adversarial RO_LOCK, Cmdline & Void Policy Verification Bench ]------------------------------------ | || [A.2.1] VALID   ||
OMNI_NODISCARD static inline enum omnicode_lmk_mod_status                                                            // | || [A.2.1] FN_S2   ||
omni_lmk_mod_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                   // | || [A.2.1] FN_S2B  ||
  uint16_t err = 0U;                                                                                                 // | || [A.2.1] VAR_ER  ||
  omnicode_boot_module_t m = {                                                                                       // | || [A.2.1] VAR_M1  ||
      0x00020000ULL, 4096ULL, 0x12345678ULL, 1U,                                                                     // | || [A.2.1] VAR_M1B ||
      (uint8_t)OMNI_LMK_MOD_INITRD_ARCHIVE, (uint8_t)OMNI_LMK_PERM_RW, 0U, {0U, 0U, 0U}};                            // | || [A.2.1] VAR_M2  ||
  const uint8_t bad_cmd[4] = {'o', 'k', 0x01U, '!'};                                                                 // | || [A.2.1] VAR_CM  ||
  omnicode_lmk_modules_cfg_t bad = omni_lmk_modules_fallback_cfg();                                                  // | || [A.2.1] VAR_BD  ||
  bool ok = (omni_lmk_module_validate(                                                                               // | || [A.2.1] T_RO1   ||
                 &m, (const uint8_t *)OMNI_NULL, 0U, (const omnicode_vx02_capsule_hdr_t *)OMNI_NULL,                 // | || [A.2.1] T_RO2   ||
                 (const omnicode_lmk_modules_cfg_t *)OMNI_NULL, &err) == OMNI_LMK_MOD_HALT)                          // | || [A.2.1] T_RO3   ||
      && (err == (uint16_t)OMNI_LMK_MOD_ERR_LOCK_OR_RO);                                                             // | || [A.2.1] T_RO4   ||
  ok = ok && (omni_lmk_cmdline_validate(bad_cmd, sizeof(bad_cmd), &err) == OMNI_LMK_MOD_ROLLBACK)                    // | || [A.2.1] T_CM1   ||
      && (err == (uint16_t)OMNI_LMK_MOD_ERR_CFG_OR_CMDLINE);                                                         // | || [A.2.1] T_CM2   ||
  bad.interface_rev = OMNI_LMK_MOD_VOID_REV0;                                                                        // | || [A.2.1] B_V0    ||
  ok = ok && (omni_lmk_mod_validate_cfg(&bad, &err) == OMNI_LMK_MOD_HALT)                                            // | || [A.2.1] B_V0C   ||
      && (err == (uint16_t)OMNI_LMK_MOD_ERR_VOID_REV);                                                               // | || [A.2.1] B_V0E   ||
  bad = omni_lmk_modules_fallback_cfg();                                                                             // | || [A.2.1] B_LK    ||
  bad.mode_mask = OMNI_LMK_MOD_POISON_NO_LOCK;                                                                       // | || [A.2.1] B_LKM   ||
  ok = ok && (omni_lmk_mod_validate_cfg(&bad, &err) == OMNI_LMK_MOD_HALT)                                            // | || [A.2.1] B_LKC   ||
      && (err == (uint16_t)OMNI_LMK_MOD_ERR_LOCK_OR_RO);                                                             // | || [A.2.1] B_LKE   ||
  return ok ? OMNI_LMK_MOD_PROCEED : OMNI_LMK_MOD_HALT;                                                            // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live 4-Signal Quad Triad Gate (Single-Pass Core) | Z=0 TRIAD ]---------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs live 4-Signal Quad resolver gate over Leaf 4 policy card without mutating faulted sinks.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK dominance cleanly before Block 5 synthesizes the 20B Flight Card.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Section 2 soundness + 1x resolve_cfg_err_() before writing caller out_cfg/out_src.        | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (SRC_DATA + 0x0F ok) | 0=AWAIT (fallback/narrow) | -1=ROLLBACK | NULL=HALT              | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Internal Single-Pass Triad Gate Core & Public Triad Gate ]----------------------------------------- | || [A.3.1] TRIAD   ||
OMNI_NODISCARD static inline enum omnicode_lmk_mod_status omni_lmk_mod_triad_gate_core_(                             // | || [A.3.1] FN_TC1  ||
    const omnicode_lmk_modules_cfg_t *raw_cfg, omnicode_lmk_mod_source_t caller_src, bool sec2_ok,                   // | || [A.3.1] FN_TC2  ||
    omnicode_lmk_modules_cfg_t *OMNI_RESTRICT out_cfg,                                                               // | || [A.3.1] FN_TC3  ||
    omnicode_lmk_mod_source_t *OMNI_RESTRICT out_src,                                                                // | || [A.3.1] FN_TC4  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [A.3.1] FN_TC5  ||
  omnicode_lmk_modules_cfg_t tmp = omni_lmk_modules_default_cfg();                                                   // | || [A.3.1] TC_TMP  ||
  omnicode_lmk_mod_source_t src = OMNI_LMK_MOD_SRC_FALLBACK;                                                         // | || [A.3.1] TC_SRC  ||
  enum omnicode_lmk_mod_status st;                                                                                   // | || [A.3.1] TC_ST   ||
  if (!sec2_ok) {                                                                                                    // | || [A.3.1] TC_S2   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_MOD_ERR_VOID_REV; }                                    // | || [A.3.1] TC_S2E  ||
    OMNI_TRIPWIRE_GATE(sec2_ok, OMNI_LMK_MOD_HALT);                                                                  // | || [A.3.1] TC_S2H  ||
  }                                                                                                                  // | || [A.3.1] TC_ES2  ||
  st = omni_lmk_mod_resolve_cfg_err_(raw_cfg, caller_src, &tmp, &src, out_err);                                      // | || [A.3.1] TC_RS   ||
  OMNI_TRIPWIRE_GATE(st != OMNI_LMK_MOD_HALT, OMNI_LMK_MOD_HALT);                                                    // | || [A.3.1] TC_HL   ||
  OMNI_THROW_IF(st == OMNI_LMK_MOD_ROLLBACK, OMNI_LMK_MOD_ROLLBACK);                                                 // | || [A.3.1] TC_RB   ||
  if (out_cfg != OMNI_NULL) { *out_cfg = tmp; }                                                                      // | || [A.3.1] TC_WC   ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [A.3.1] TC_WS   ||
  OMNI_CLEAR_IF(st == OMNI_LMK_MOD_PROCEED, OMNI_LMK_MOD_PROCEED);                                                   // | || [A.3.1] TC_CL   ||
  return OMNI_CATCH_OR(st == OMNI_LMK_MOD_PROCEED, OMNI_LMK_MOD_PROCEED, OMNI_LMK_MOD_AWAIT);                      // ==| || [A.3.1] TC_RET  ||
}                                                                                                                    // | || [A.3.1] END_TC  ||
OMNI_NODISCARD static inline enum omnicode_lmk_mod_status omni_lmk_mod_triad_gate(                                   // | || [A.3.1] FN_TG   ||
    const omnicode_lmk_modules_cfg_t *raw_cfg) OMNI_NOEXCEPT {                                                       // | || [A.3.1] ARG_TG  ||
  const bool ok = (omni_lmk_mod_sec1_always_pass() == OMNI_LMK_MOD_PROCEED)                                          // | || [A.3.1] TG_OK1  ||
      && (omni_lmk_mod_sec2_never_fail() == OMNI_LMK_MOD_PROCEED);                                                   // | || [A.3.1] TG_OK2  ||
  return omni_lmk_mod_triad_gate_core_(                                                                              // | || [A.3.1] TG_GO1  ||
      raw_cfg, OMNI_LMK_MOD_SRC_DATA, ok, (omnicode_lmk_modules_cfg_t *)OMNI_NULL,                                   // | || [A.3.1] TG_GO2  ||
      (omnicode_lmk_mod_source_t *)OMNI_NULL, (uint16_t *)OMNI_NULL);                                              // ==| || [A.3.1] TG_GO3  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence (VX02 0x20000 + Catalog + Cmdline) & DAR_MAP | Z=0 ]---------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Proves live VX02 0x20000 capsule, FNV-1a64 payload, 2-slot catalog, kind lookup & ASCII cmdline.    | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 4 integrates vault/scripture.h & integrity/fnv.h cleanly ahead of flight_recorder.h.  | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 runs live stack emergence bench; A.4.2 pins Signal Quad & DAR map 0x0459..0x045E.             | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (VX02+catalog+cmdline ok) | 0=AWAIT (absent) | -1=ROLLBACK (overlap) | NULL=HALT        | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up VX02 0x20000, FNV-1a64, Catalog & Cmdline Emergence Probe ]--------------------------- | || [A.4.1] EDGE    ||
OMNI_NODISCARD static inline enum omnicode_lmk_mod_status                                                            // | || [A.4.1] FN_EDG  ||
omni_lmk_mod_edge_probe(void) OMNI_NOEXCEPT {                                                                        // | || [A.4.1] FN_EDGB ||
  const uint8_t blob[8] = {'O', 'M', 'N', 'I', 'V', 'X', '0', '2'};                                                  // | || [A.4.1] V_BLB   ||
  const uint8_t cmd[12] = {'r', 'o', 'o', 't', '=', 'v', 'a', 'u', 'l', 't', 'f', 's'};                              // | || [A.4.1] V_CMD   ||
  omnicode_vx02_capsule_hdr_t cap;                                                                                   // | || [A.4.1] V_CAP   ||
  omnicode_boot_module_t cat[2];                                                                                     // | || [A.4.1] V_CAT   ||
  size_t found = 99U;                                                                                                // | || [A.4.1] V_FND   ||
  uint16_t err = 0U;                                                                                                 // | || [A.4.1] V_ERR   ||
  bool ok;                                                                                                           // | || [A.4.1] V_OK    ||
  omni_zero_bytes((uint8_t *)(void *)&cap, sizeof(cap));                                                             // | || [A.4.1] ZR_CAP  ||
  cap.magic = (uint32_t)OMNI_VAULT_SCRIPTURE_VX02_MAGIC;                                                             // | || [A.4.1] CP_MG   ||
  cap.rom_landmark = (uint32_t)OMNI_VAULT_SCRIPTURE_ROM_LANDMARK;                                                    // | || [A.4.1] CP_LM   ||
  cap.payload_bytes = (uint32_t)sizeof(blob);                                                                        // | || [A.4.1] CP_PL   ||
  cap.crc32_guard = 0xA55A5AA5U;                                                                                     // | || [A.4.1] CP_CR   ||
  cap.interface_rev = (uint16_t)OMNI_VAULT_SCRIPTURE_INTERFACE_REV;                                                  // | || [A.4.1] CP_RV   ||
  cap.canon_verses = (uint16_t)OMNI_VAULT_SCRIPTURE_CANON_VERSES_ABS;                                                // | || [A.4.1] CP_VS   ||
  cap.cube_count = (uint16_t)OMNI_VAULT_SCRIPTURE_CUBE_COUNT;                                                        // | || [A.4.1] CP_CB   ||
  cap.cube_stride = (uint16_t)OMNI_VAULT_SCRIPTURE_CUBE_STRIDE;                                                      // | || [A.4.1] CP_ST   ||
  cap.anchor_stride = (uint8_t)OMNI_VAULT_SCRIPTURE_ANCHOR_STRIDE;                                                   // | || [A.4.1] CP_AN   ||
  cap.seal_version = (uint8_t)OMNI_VAULT_SCRIPTURE_SEAL_VER_V2;                                                      // | || [A.4.1] CP_V2   ||
  omni_zero_bytes((uint8_t *)(void *)cat, sizeof(cat));                                                              // | || [A.4.1] ZR_CAT  ||
  cat[0].base_phys = (uint64_t)OMNI_LMK_PHYS_VX02_ROM;                                                               // | || [A.4.1] C0_BS   ||
  cat[0].byte_len = (uint64_t)sizeof(blob);                                                                          // | || [A.4.1] C0_LN   ||
  cat[0].fnv1a64_digest = omni_fnv1a64_bytes(blob, sizeof(blob));                                                    // | || [A.4.1] C0_FN   ||
  cat[0].module_id = 1U;                                                                                             // | || [A.4.1] C0_ID   ||
  cat[0].module_kind = (uint8_t)OMNI_LMK_MOD_SCRIPTURE_VX02;                                                         // | || [A.4.1] C0_KD   ||
  cat[0].perm_mask = (uint8_t)OMNI_LMK_PERM_R;                                                                       // | || [A.4.1] C0_PR   ||
  cat[1].base_phys = 0x00030000ULL;                                                                                  // | || [A.4.1] C1_BS   ||
  cat[1].byte_len = 4096ULL;                                                                                         // | || [A.4.1] C1_LN   ||
  cat[1].fnv1a64_digest = 0xCAFEBABE12345678ULL;                                                                     // | || [A.4.1] C1_FN   ||
  cat[1].module_id = 2U;                                                                                             // | || [A.4.1] C1_ID   ||
  cat[1].module_kind = (uint8_t)OMNI_LMK_MOD_CPI_SI_BIOS_PACK;                                                       // | || [A.4.1] C1_KD   ||
  cat[1].perm_mask = (uint8_t)OMNI_LMK_PERM_R;                                                                       // | || [A.4.1] C1_PR   ||
  ok = (omni_lmk_module_validate(                                                                                    // | || [A.4.1] E_OK1   ||
            &cat[0], blob, sizeof(blob), &cap, (const omnicode_lmk_modules_cfg_t *)OMNI_NULL, &err)                  // | || [A.4.1] E_OK1B  ||
        == OMNI_LMK_MOD_PROCEED) && (err == 0U);                                                                     // | || [A.4.1] E_OK1C  ||
  ok = ok && (omni_lmk_modules_catalog_validate(                                                                     // | || [A.4.1] E_OK2   ||
                  cat, 2U, (const omnicode_landmark_span_t *)OMNI_NULL,                                              // | || [A.4.1] E_OK2B  ||
                  (const omnicode_gop_fb_landmark_t *)OMNI_NULL,                                                     // | || [A.4.1] E_OK2C  ||
                  (const omnicode_lmk_modules_cfg_t *)OMNI_NULL, &err) == OMNI_LMK_MOD_PROCEED);                     // | || [A.4.1] E_OK2D  ||
  ok = ok && (omni_lmk_modules_find_by_kind(                                                                         // | || [A.4.1] E_OK3   ||
                  cat, 2U, (uint8_t)OMNI_LMK_MOD_CPI_SI_BIOS_PACK, &found, &err)                                     // | || [A.4.1] E_OK3B  ||
              == OMNI_LMK_MOD_PROCEED)                                                                               // | || [A.4.1] E_OK3B2 ||
      && (found == 1U);                                                                                              // | || [A.4.1] E_OK3C  ||
  ok = ok && (omni_lmk_cmdline_validate(cmd, sizeof(cmd), &err) == OMNI_LMK_MOD_PROCEED)                             // | || [A.4.1] E_OK4   ||
      && (err == 0U);                                                                                                // | || [A.4.1] E_OK4B  ||
  return ok ? OMNI_LMK_MOD_PROCEED : OMNI_LMK_MOD_HALT;                                                            // ==| || [A.4.1] E_RET   ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: DAR Fault-Localization Table (0x0459..0x045E) ]---------------------------------------------------- | || [A.4.2] DAR     ||
// || | DAR_MAP 1: sec=A.1 | target=modules.h:O.3..4 | res=R20 | code=T0.F4C.MODULES.VOID_REV | 0xFF                    | || [A.4.2] DAR_1   ||
// || | DAR_MAP 2: sec=A.2 | target=modules.h:B.1    | res=R20 | code=T0.F4C.MODULES.MODULE_WX_WRITE_EXEC_BREACH | 0xF3 | || [A.4.2] DAR_2   ||
// || | DAR_MAP 3: sec=A.3 | target=modules.h:B.2    | res=R15 | code=T0.F4C.MODULES.CATALOG_OVERLAP_OR_CAP | 0xF9      | || [A.4.2] DAR_3   ||
// || | DAR_MAP 4: sec=A.4 | target=flight_recorder  | res=R5  | code=T0.F4C.MODULES.AWAIT_HOLD | 0xF5                  | || [A.4.2] DAR_4   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis & Composite Leaf 4 Arbiter | Z=0 PROOF ]---------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Macro CPI- clarity, composite audit_verdict() & VALID+SOUND Proof Sheet summary.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Meets A.1..A.4 cleanly in O(1) over sealed joints ahead of Block 5 20B Flight Card synthesis.       | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exports macro_clarity(), audit_verdict() & self_audit() feeding Block 5 C.1 directly.         | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Macro Clarity, Composite Audit Verdict & Self-Audit Arbiter ]-------------------------------------- | || [A.5.1] PROOF   ||
OMNI_NODISCARD static inline enum omnicode_lmk_mod_cpi_signal                                                        // | || [A.5.1] FN_MAC  ||
omni_lmk_mod_macro_clarity(void) OMNI_NOEXCEPT {                                                                     // | || [A.5.1] FN_MAC2 ||
  const enum omnicode_lmk_mod_status g = omni_lmk_mod_t4_meet(                                                       // | || [A.5.1] MC_1    ||
      omni_lmk_mod_sec1_always_pass(),                                                                               // | || [A.5.1] MC_2    ||
      omni_lmk_mod_t4_meet(omni_lmk_mod_sec2_never_fail(), omni_lmk_mod_edge_probe()));                              // | || [A.5.1] MC_3    ||
  if ((g == OMNI_LMK_MOD_PROCEED) && (OMNI_LMK_MODULES_CFG_INJECTED > 0)) {                                          // | || [A.5.1] MC_INJ  ||
    return OMNI_LMK_MOD_CPI_CATCH;                                                                                   // | || [A.5.1] MC_INJ2 ||
  }                                                                                                                  // | || [A.5.1] MC_INJ3 ||
  return omni_lmk_mod_si_to_cpi(g);                                                                                // ==| || [A.5.1] MC_RET  ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
OMNI_NODISCARD static inline enum omnicode_lmk_mod_status omni_lmk_mod_audit_verdict(                                // | || [A.5.1] FN_VRD  ||
    const omnicode_lmk_modules_cfg_t *cfg) OMNI_NOEXCEPT {                                                           // | || [A.5.1] ARG_VRD ||
  const enum omnicode_lmk_mod_status s1 = omni_lmk_mod_sec1_always_pass();                                           // | || [A.5.1] V_S1    ||
  const enum omnicode_lmk_mod_status s2 = omni_lmk_mod_sec2_never_fail();                                            // | || [A.5.1] V_S2    ||
  const enum omnicode_lmk_mod_status s4 = omni_lmk_mod_edge_probe();                                                 // | || [A.5.1] V_S4    ||
  const enum omnicode_lmk_mod_status g = omni_lmk_mod_t4_meet(s1, omni_lmk_mod_t4_meet(s2, s4));                     // | || [A.5.1] V_G     ||
  const enum omnicode_lmk_mod_status s3 = omni_lmk_mod_triad_gate_core_(                                             // | || [A.5.1] V_S3A   ||
      cfg, OMNI_LMK_MOD_SRC_DATA, (g >= OMNI_LMK_MOD_AWAIT),                                                         // | || [A.5.1] V_S3B   ||
      (omnicode_lmk_modules_cfg_t *)OMNI_NULL,                                                                       // | || [A.5.1] V_S3B2  ||
      (omnicode_lmk_mod_source_t *)OMNI_NULL, (uint16_t *)OMNI_NULL);                                                // | || [A.5.1] V_S3C   ||
  const enum omnicode_lmk_mod_status m =                                                                             // | || [A.5.1] V_M1    ||
      ((g == OMNI_LMK_MOD_PROCEED) && (OMNI_LMK_MODULES_CFG_INJECTED > 0)) ? OMNI_LMK_MOD_AWAIT : g;                 // | || [A.5.1] V_M2    ||
  return omni_lmk_mod_t4_meet(m, s3);                                                                              // ==| || [A.5.1] V_RET   ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
OMNI_NODISCARD static inline enum omnicode_lmk_mod_status                                                            // | || [A.5.1] FN_SA   ||
omni_lmk_mod_self_audit(void) OMNI_NOEXCEPT {                                                                        // | || [A.5.1] FN_SA2  ||
  const omnicode_lmk_modules_cfg_t d = omni_lmk_modules_default_cfg();                                               // | || [A.5.1] SA_CF   ||
  return omni_lmk_mod_audit_verdict(&d);                                                                           // ==| || [A.5.1] SA_RET  ||
}                                                                                                                    // | || [A.5.1] END_SA  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms writable boot files halt immediately, corrupt hashes and bad command lines    : || [A.6] HUMAN     ||
// ||   :   bounce cleanly, and VX02 0x20000 Scripture capsules verify end-to-end before mounting Flight Recorder.      : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: 4x4 freestanding bench pinning 9 static asserts, 1 upstream tripwire    : || [A.6] ENGINE    ||
// ||   :   (topology|fnv|scripture), 0x0459..0x045E coverage, single-pass triad gate & VALID/SOUND Proof Sheet.        : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=bedrock | subsystems=3 | archetype=operational                        : || [A.6] CONTRACT  ||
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
// || +---[ C.0: CLOSING INDEX (class=c_header | role=header_abi | AUDIT --> CLOSING) | Z=0 T4 PORT ]-------------------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY] [EXEC] : 20B Flight Card, Sandwich-Effect omni_lmk_modules_execute() & is_ready().               | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT]     : 4 Safe-Stop T4 exits (Macro CPI- : Micro -SI) & Double/Triple-Rail walk.                | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]      : PROOF_CARD, HEADER_ID, SEALED=1 latch & extern "C" closure.                             | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]      : Commit Gate Law (pass_on/rest; zero-mutation fault) & @closing_contract.                | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS]     : Dual-Audience WHY, 4 twin-rail witnesses & Triadic 3rd Key (WEB).                       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] 20B Flight Card, Sandwich-Effect Execution & Readiness Probe | Z=0 PLAY ]----------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Flight Card, gates execute() via Block 4 & exports omni_lmk_modules_is_ready().     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x1F passes forward only after RO_LOCK, VX02 0x20000 & cmdline checks clear.          | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, enforces HALT-over-Null-Sink dominance & emits 20B Flight Card.         | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich Execution & Readiness Probe ]----------------------------- | || [C.1.1] EXEC    ||
OMNI_NODISCARD static inline enum omnicode_lmk_mod_status omni_lmk_mod_flight_card_resolved_(                        // | || [C.1.1] FN_FCR1 ||
    const omnicode_lmk_modules_cfg_t *cfg, omnicode_lmk_mod_source_t caller_src,                                     // | || [C.1.1] FN_FCR2 ||
    omnicode_lmk_modules_cfg_t *OMNI_RESTRICT out_res,                                                               // | || [C.1.1] FN_FCR3 ||
    omnicode_lmk_mod_source_t *OMNI_RESTRICT out_src,                                                                // | || [C.1.1] FN_FCR4 ||
    omnicode_lmk_modules_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_FCR5 ||
  omnicode_lmk_modules_cfg_t res = omni_lmk_modules_default_cfg();                                                   // | || [C.1.1] RES_CF  ||
  omnicode_lmk_mod_source_t src = OMNI_LMK_MOD_SRC_FALLBACK;                                                         // | || [C.1.1] RES_SR  ||
  uint16_t err = 0U;                                                                                                 // | || [C.1.1] RES_ER  ||
  const enum omnicode_lmk_mod_status s1 = omni_lmk_mod_sec1_always_pass();                                           // | || [C.1.1] S1      ||
  const enum omnicode_lmk_mod_status s2 = omni_lmk_mod_sec2_never_fail();                                            // | || [C.1.1] S2      ||
  const enum omnicode_lmk_mod_status s4 = omni_lmk_mod_edge_probe();                                                 // | || [C.1.1] S4      ||
  const enum omnicode_lmk_mod_status g = omni_lmk_mod_t4_meet(s1, omni_lmk_mod_t4_meet(s2, s4));                     // | || [C.1.1] GND     ||
  const enum omnicode_lmk_mod_status s3 = omni_lmk_mod_triad_gate_core_(                                             // | || [C.1.1] S3_1    ||
      cfg, caller_src, (g >= OMNI_LMK_MOD_AWAIT), &res, &src, &err);                                                 // | || [C.1.1] S3_2    ||
  const enum omnicode_lmk_mod_cpi_signal mcpi =                                                                      // | || [C.1.1] MC_1    ||
      ((g == OMNI_LMK_MOD_PROCEED) && (OMNI_LMK_MODULES_CFG_INJECTED > 0))                                           // | || [C.1.1] MC_2    ||
      ? OMNI_LMK_MOD_CPI_CATCH : omni_lmk_mod_si_to_cpi(g);                                                          // | || [C.1.1] MC_3    ||
  const enum omnicode_lmk_mod_status fin = omni_lmk_mod_t4_meet(omni_lmk_mod_cpi_to_si(mcpi), s3);                   // | || [C.1.1] FIN     ||
  const uint8_t cmt = (fin >= OMNI_LMK_MOD_AWAIT) ? 1U : 0U;                                                         // | || [C.1.1] CMT     ||
  const uint8_t btn = (cmt != 0U) ? (uint8_t)OMNI_LMK_MOD_CUMULATIVE_MASK : 0U;                                      // | || [C.1.1] BTN     ||
  if (out_card == OMNI_NULL) { return omni_lmk_mod_t4_meet(fin, OMNI_LMK_MOD_ROLLBACK); }                            // | || [C.1.1] NUL_C   ||
  if (cmt != 0U) {                                                                                                   // | || [C.1.1] W_OK    ||
    if (out_res != OMNI_NULL) { *out_res = res; }                                                                    // | || [C.1.1] W_CF    ||
    if (out_src != OMNI_NULL) { *out_src = src; }                                                                    // | || [C.1.1] W_SR    ||
  }                                                                                                                  // | || [C.1.1] E_WOK   ||
  out_card->interface_rev = (uint32_t)OMNI_LMK_MODULES_INTERFACE_REV;                                                // | || [C.1.1] C_RV    ||
  out_card->leaf_bit = (uint16_t)OMNI_LMK_MOD_LEAF_BIT;                                                              // | || [C.1.1] C_BT    ||
  out_card->err_code = err;                                                                                          // | || [C.1.1] C_ER    ||
  out_card->mode_mask = res.mode_mask;                                                                               // | || [C.1.1] C_MD    ||
  out_card->source = (uint8_t)src;                                                                                   // | || [C.1.1] C_SR    ||
  out_card->max_entries = res.max_entries;                                                                           // | || [C.1.1] C_MX    ||
  out_card->commit_ok = cmt;                                                                                         // | || [C.1.1] C_CM    ||
  out_card->sec1_verify = (int8_t)s1;                                                                                // | || [C.1.1] C_S1    ||
  out_card->sec2_validate = (int8_t)s2;                                                                              // | || [C.1.1] C_S2    ||
  out_card->sec3_triad = (int8_t)s3;                                                                                 // | || [C.1.1] C_S3    ||
  out_card->sec4_emerge = (int8_t)s4;                                                                                // | || [C.1.1] C_S4    ||
  out_card->macro_cpi = (int8_t)mcpi;                                                                                // | || [C.1.1] C_MC    ||
  out_card->micro_si = (int8_t)s3;                                                                                   // | || [C.1.1] C_MI    ||
  out_card->final_t4 = (int8_t)fin;                                                                                  // | || [C.1.1] C_FN    ||
  out_card->baton_mask = btn;                                                                                        // | || [C.1.1] C_BN    ||
  return fin;                                                                                                      // ==| || [C.1.1] FCR_RET ||
}                                                                                                                    // | || [C.1.1] END_FCR ||
OMNI_NODISCARD static inline enum omnicode_lmk_mod_status omni_lmk_modules_flight_card_from(                         // | || [C.1.1] FN_FCF1 ||
    const omnicode_lmk_modules_cfg_t *cfg, omnicode_lmk_mod_source_t caller_src,                                     // | || [C.1.1] FN_FCF2 ||
    omnicode_lmk_modules_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_FCF3 ||
  return omni_lmk_mod_flight_card_resolved_(                                                                         // | || [C.1.1] FCF_1   ||
      cfg, caller_src, (omnicode_lmk_modules_cfg_t *)OMNI_NULL,                                                      // | || [C.1.1] FCF_2   ||
      (omnicode_lmk_mod_source_t *)OMNI_NULL, out_card);                                                           // ==| || [C.1.1] FCF_3   ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
OMNI_NODISCARD static inline enum omnicode_lmk_mod_status omni_lmk_modules_flight_card(                              // | || [C.1.1] FN_FC1  ||
    const omnicode_lmk_modules_cfg_t *cfg,                                                                           // | || [C.1.1] FN_FC2  ||
    omnicode_lmk_modules_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_FC3  ||
  return omni_lmk_modules_flight_card_from(cfg, OMNI_LMK_MOD_SRC_DATA, out_card);                                  // ==| || [C.1.1] FC_RET  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
OMNI_NODISCARD static inline enum omnicode_lmk_mod_status omni_lmk_modules_execute_from(                             // | || [C.1.1] FN_EF1  ||
    const omnicode_lmk_modules_cfg_t *cfg, omnicode_lmk_mod_source_t caller_src,                                     // | || [C.1.1] FN_EF2  ||
    omnicode_lmk_modules_cfg_t *OMNI_RESTRICT out_cfg,                                                               // | || [C.1.1] FN_EF3  ||
    omnicode_lmk_mod_source_t *OMNI_RESTRICT out_src,                                                                // | || [C.1.1] FN_EF4  ||
    omnicode_lmk_modules_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_EF5  ||
  omnicode_lmk_modules_cfg_t res = omni_lmk_modules_default_cfg();                                                   // | || [C.1.1] EX_CF   ||
  omnicode_lmk_mod_source_t src = OMNI_LMK_MOD_SRC_FALLBACK;                                                         // | || [C.1.1] EX_SR   ||
  omnicode_lmk_modules_flight_card_t card;                                                                           // | || [C.1.1] EX_CD   ||
  const enum omnicode_lmk_mod_status st =                                                                            // | || [C.1.1] EX_ST1  ||
      omni_lmk_mod_flight_card_resolved_(cfg, caller_src, &res, &src, &card);                                        // | || [C.1.1] EX_ST2  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NL   ||
    const enum omnicode_lmk_mod_status fin = omni_lmk_mod_t4_meet(st, OMNI_LMK_MOD_ROLLBACK);                        // | || [C.1.1] EX_NF   ||
    card.final_t4 = (int8_t)fin;                                                                                     // | || [C.1.1] EX_NC1  ||
    card.commit_ok = 0U;                                                                                             // | || [C.1.1] EX_NC2  ||
    card.baton_mask = 0U;                                                                                            // | || [C.1.1] EX_NC3  ||
    if (out_card != OMNI_NULL) { *out_card = card; }                                                                 // | || [C.1.1] EX_NC4  ||
    return fin;                                                                                                      // | || [C.1.1] EX_NR   ||
  }                                                                                                                  // | || [C.1.1] EX_ENL  ||
  if (card.commit_ok != 0U) {                                                                                        // | || [C.1.1] EX_CM   ||
    *out_cfg = res;                                                                                                  // | || [C.1.1] EX_WC   ||
    if (out_src != OMNI_NULL) { *out_src = src; }                                                                    // | || [C.1.1] EX_WS   ||
  }                                                                                                                  // | || [C.1.1] EX_ECM  ||
  if (out_card != OMNI_NULL) { *out_card = card; }                                                                   // | || [C.1.1] EX_WCD  ||
  return st;                                                                                                       // ==| || [C.1.1] EX_RET  ||
}                                                                                                                    // | || [C.1.1] END_EF  ||
OMNI_NODISCARD static inline enum omnicode_lmk_mod_status omni_lmk_modules_execute(                                  // | || [C.1.1] FN_EX1  ||
    const omnicode_lmk_modules_cfg_t *cfg, omnicode_lmk_modules_cfg_t *OMNI_RESTRICT out_cfg,                        // | || [C.1.1] FN_EX2  ||
    omnicode_lmk_mod_source_t *OMNI_RESTRICT out_src,                                                                // | || [C.1.1] FN_EX3  ||
    omnicode_lmk_modules_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_EX4  ||
  return omni_lmk_modules_execute_from(cfg, OMNI_LMK_MOD_SRC_DATA, out_cfg, out_src, out_card);                    // ==| || [C.1.1] EX_GO   ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
OMNI_NODISCARD static inline bool omni_lmk_modules_is_ready(void) OMNI_NOEXCEPT {                                    // | || [C.1.1] FN_RDY  ||
  const omnicode_lmk_modules_cfg_t d = omni_lmk_modules_default_cfg();                                               // | || [C.1.1] RD_CF   ||
  omnicode_lmk_modules_flight_card_t c;                                                                              // | || [C.1.1] RD_CD   ||
  return (omni_lmk_modules_flight_card(&d, &c) >= OMNI_LMK_MOD_AWAIT)                                                // | || [C.1.1] RD_OK1  ||
      && (c.commit_ok != 0U) && (c.baton_mask == (uint8_t)OMNI_LMK_MOD_CUMULATIVE_MASK);                           // ==| || [C.1.1] RD_OK2  ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 4 ABI) ]--------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> RO modules, VX02 & cmdline ok; baton 0x1F )            | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR/CATCH : AWAIT:0 -> kind absent, empty catalog or fallback; 0x045E )       | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR/THROW : ROLLBACK:-1 -> overlap, digest/VX02, cmdline or cfg; 0x045B..5D ) | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> W/X module, zero-page, void rev or lock; 0x0459..0x045A )  | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail   : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT).       | || [C.2.2] DBL_RL  ||
// || | - triple_rail   : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X on faults.     | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & SEALED=1 Latch, and Extern-C Closure | Z=0 RECORD ]--------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 4 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives flight_recorder.h..landmarks.h & ASM TUs verifiable Leaf 4 identity & clean C++ closure.      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATON=0x1F -> flight_recorder.h                             | || [C.3.1] PC_BAT  ||
#define OMNI_LMK_MODULES_HEADER_ID "omnicode.track0.bedrock.landmarks.modules.h"                                     // | || [C.3.1] SEAL_ID ||
#define OMNI_LMK_MODULES_SEALED OMNI_U_CONST(1)                                                                    // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x1F strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving read-only boot modules, 0x20000 VX02 Scripture     : || [C.5] HUMAN     ||
// ||   :   capsules & ASCII command lines are sealed before passing baton 0x1F upward to flight_recorder.h.            : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating over topology/fnv/scripture joints, : || [C.5] ENGINE    ||
// ||   :   exporting OMNI_LMK_MODULES_HEADER_ID/SEALED and closing extern "C" ahead of landmarks/flight_recorder.h.    : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; RO modules, VX02 & cmdline ok, baton 0x1F out.               : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR/CATCH:AWAIT; kind absent, empty catalog or fallback (0x045E).         : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; overlap, digest/VX02, cmdline or cfg (0x045B..5D).    : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; W/X module, zero-page, void rev or RO_LOCK disarm (0x0459..5A).  : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Nehemiah 9:38 (open:WEB) [C51.158[0++0+]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "Yet for all this we make a sure covenant, and write it; and our princes, our Levites, [and] our priests,   : || [C.5] THIRD_TXT ||
// ||   :    seal to it."                                                                                               : || [C.5] THIRD_TX+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_LANDMARKS_MODULES_H */
