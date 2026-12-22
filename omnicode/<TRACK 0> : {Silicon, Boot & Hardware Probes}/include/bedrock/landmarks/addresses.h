// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 4C Leaf 1 Landmarks Addr  | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 24B spans, 96B linker & 32-slot mem map. | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 1 addresses brief. | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/landmarks/addresses.h              | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.landmarks.addresses.h                                                    | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 4C Leaf 1 (6 W^X 24B Spans, Zero-Page Trap, 96B Linker & 32-Slot Map)    | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_landmarks_leaf_1                                                         | || [M.2] KIND      ||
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
// || | @role          Verify 24B W^X Spans, Zero-Page [0,4096) Trap, 96B Linker Sections & 32-Slot E820/UEFI RAM Map   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 4C Leaf 1, Baton 0x02 -> 0x03, Limb 0x0800)             | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | zero_float | zero_libc | c99..c23 + c++11..23 | asm | || [M.5] PROFILE   ||
// || | @scale         O(N^2) bounded (N<=6 spans / M<=32 E820 slots); 24B span + 96B linker + 24B mmap + 8B/20B cards  | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_landmarks_addresses | asm_safe                                      | || [EXT] FORMAT    ||
// || | @width_ladder  24B Span | Zero-Page <0x1000 HALT | 512B Sector | 96B Linker | 32x24B E820/UEFI/FDT Map          | || [EXT] LADDER    ||
// || | @envelope      WX_LOCK | Limb 0x0800 | BATON=0x02->0x03 | 6 Regions Non-Overlap | 0x0447..0x044C                | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:landmarks_addresses subsystems:3 class:c_header floor:4 leaf:1          | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: landmarks/types.h | out: landmarks/{firmware..landmarks}.h, Track 2 boot                     | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Zero-Page trap: any active span with base_phys < 0x1000 OR W+X trips NULL:HALT (0x0448).      | || [M.6] INVAR 2   ||
// || |                3. Every span must align cleanly, stay pairwise disjoint & fit inside usable RAM when checked.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Numbers 21:22                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "Let me pass through thy land: we will not turn into the fields, or into the vineyards; we will not drink"  : || [Z:-1] ANCHOR   ||
// ||   :   "of the waters of the well: but we will go along by the king's high way, until we be past thy borders."     : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Numbers 20:21                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "Thus Edom refused to give Israel passage through his border, so Israel turned away from him."              : || [Z:-1] LIGHT    ||
// ||   : @principle     Keep physical spans aligned, non-overlapping, outside zero-page & inside usable RAM borders    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:8c10e431797e0ea0e9fd9859:c4338482c21757f89ff5880484227658f2358a4bd5df8533      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Checks every physical memory block so none trespass on the null trap at address 0,   : || [M.8] HUMAN     ||
// ||   :     collide with neighbors, scramble linker sections, or spill outside real usable RAM reported by firmware.  : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 4C Leaf 1 (0x02->0x03) enforcing 24B W^X span geometry,  : || [M.8] ENGINE    ||
// ||   :     zero-page [0,0x1000) NULL:HALT fence, 96B linker order & 32-slot E820/UEFI usable-RAM containment.        : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 24B span geometry, zero-page trap, 96B linker & 32-slot RAM map locked; yielding Static X -> B2.    : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Landmarks Addr Intake & 24B/96B   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 4C Leaf 1 Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 4C Leaf 1 addresses ABI.| || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Leaf 0 Types Firewall        : Includes landmarks/types.h (0x01) & opens extern "C".                 | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, 24B span, 96B linker, 32-slot E820/UEFI map & 0x0447..0x044C.  | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 4 clamped valves & 24B/96B/24B/8B/20B zero-pad ABI PODs. | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience address-map model + verified class=c_header gate.       | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 4C Leaf 1 once-guard closed at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops re-entry cycles across firmware.h..landmarks.h while anchoring clangd to addresses.h.         | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_LANDMARKS_ADDRESSES_H outside !__ASSEMBLER__ for full GAS parity.     | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 4C Leaf 1 Spans, Zero-Page Guard, Linker & Memory Map ABI. */                         // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_LANDMARKS_ADDRESSES_H                                                                // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_LANDMARKS_ADDRESSES_H                                                              // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 4C Leaf 0 Types Intake Firewall | Z=0 FIREWALL ]-------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls landmarks/types.h (0x01 baton) before !__ASSEMBLER__ & opens extern "C".                      | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves linear Floor 4C DAG (types -> addresses) with single-hop O(1) upstream sealed joint.      | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes ASM-safe types.h outside !__ASSEMBLER__; checks OMNI_LMK_TYPES_SEALED in Block 4.          | || [O.2] DOC_HOW   ||
#include "bedrock/landmarks/types.h"                                                                                 // | || [O.2] LMK_TYPES ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, 24B Span, 96B Linker, 32-Slot Map & 0x0447..0x044C | Z=0 AXIOMS ]----------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, 24B span, 96B linker, 32-slot mem map ceiling, baton 0x02->0x03 & 0x0447..0x044C.      | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Zero undocumented span layouts or unbounded E820 loops can leak into freestanding boot kernels.     | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Leaf 1 constants; O.3.2 mirrors enums & fault-probe tokens under !__ASSEMBLER__.| || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Capacity, POD Size, Mode, Baton & Error Pins ]------------------------ | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 4C Leaf 1 landmarks/addresses ABI interface revision pin (Rev 5). */                      // | || [O.3.1] DOC_LRV ||
#define OMNI_LMK_ADDRESSES_INTERFACE_REV OMNI_U_CONST(5)                                                           // ==| || [PIN] LREV=5    ||
#if (OMNI_LANDMARKS_INTERFACE_REV != OMNI_LMK_ADDRESSES_INTERFACE_REV)                                               // | || [O.3.1] CLM_IRV ||
#error "O.3 OMNI_LMK_ADDRESSES_INTERFACE_REV diverged from Rev 5"                                                    // | || [O.3.1] ERR_IRV ||
#endif                                                                                                               // | || [O.3.1] END_IRV ||
/** @brief Bounded E820/UEFI/FDT memory-map slot bounds ([1..32]) & entry kinds (6). */                              // | || [O.3.1] DOC_MAP ||
#define OMNI_LMK_MEM_MAP_MIN_SLOTS OMNI_U_CONST(1)                                                                   // | || [PIN] MAP_MN1   ||
#define OMNI_LMK_MEM_MAP_MAX_SLOTS OMNI_U_CONST(32)                                                                // ==| || [PIN] MAP_MX32  ||
#define OMNI_LMK_MEM_KIND_COUNT OMNI_U_CONST(6)                                                                      // | || [PIN] MKND_6    ||
#define OMNI_LMK_LINKER_SPAN_COUNT OMNI_U_CONST(4)                                                                   // | || [PIN] LNK_4     ||
#define OMNI_LMK_LINKER_IDX_DATA OMNI_U_CONST(2)                                                                     // | || [PIN] LNK_I2    ||
#define OMNI_LMK_LINKER_IDX_BSS OMNI_U_CONST(3)                                                                      // | || [PIN] LNK_I3    ||
/** @brief Leaf 1 mode lane bits (0x01 SPAN | 0x02 LINKER | 0x04 MMAP | 0x08 WX_LOCK). */                            // | || [O.3.1] DOC_MOD ||
#define OMNI_LMK_ADDR_MODE_SPAN OMNI_U_CONST(0x01)                                                                   // | || [PIN] M_SPAN    ||
#define OMNI_LMK_ADDR_MODE_LINKER OMNI_U_CONST(0x02)                                                                 // | || [PIN] M_LINK    ||
#define OMNI_LMK_ADDR_MODE_MMAP OMNI_U_CONST(0x04)                                                                   // | || [PIN] M_MMAP    ||
#define OMNI_LMK_ADDR_MODE_WX_LOCK OMNI_U_CONST(0x08)                                                              // ==| || [PIN] WX_LOCK   ||
#define OMNI_LMK_ADDR_MODE_ALL OMNI_U_CONST(0x0F)                                                                  // ==| || [PIN] MODE_0F   ||
/** @brief Floor 4C Leaf 1 DAG bit & cumulative baton mask (0x02 -> 0x03). */                                        // | || [O.3.1] DOC_BT  ||
#define OMNI_LMK_ADDR_LEAF_BIT OMNI_U_CONST(0x02)                                                                    // | || [PIN] LEAF_02   ||
#define OMNI_LMK_ADDR_BATON_BIT OMNI_LMK_ADDR_LEAF_BIT                                                             // ==| || [PIN] BATON_02  ||
#define OMNI_LMK_ADDR_UPSTREAM_MASK OMNI_U_CONST(0x01)                                                               // | || [PIN] UP_01     ||
#define OMNI_LMK_ADDR_CUMULATIVE_MASK OMNI_U_CONST(0x03)                                                           // ==| || [PIN] CUMUL_03  ||
#define OMNI_LMK_ADDR_BATON_MASK OMNI_LMK_ADDR_CUMULATIVE_MASK                                                       // | || [PIN] BMASK_03  ||
/** @brief Exact ABI POD sizes for Leaf 1 (24B span, 96B linker, 24B mmap, 8B cfg, 20B fc). */                       // | || [O.3.1] DOC_SZ  ||
#define OMNI_LMK_SPAN_BYTES OMNI_U_CONST(24)                                                                       // ==| || [PIN] SPN_24B   ||
#define OMNI_LMK_LINKER_SECTIONS_BYTES OMNI_U_CONST(96)                                                            // ==| || [PIN] LNK_96B   ||
#define OMNI_LMK_MEM_MAP_ENTRY_BYTES OMNI_U_CONST(24)                                                              // ==| || [PIN] MMP_24B   ||
#define OMNI_LMK_ADDR_CFG_BYTES OMNI_U_CONST(8)                                                                      // | || [PIN] CFG_8B    ||
#define OMNI_LMK_ADDR_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                             // | || [PIN] FC_20B    ||
/** @brief Exact Rank-0 error codes for bedrock/landmarks/addresses.h (0x0447..0x044C). */                           // | || [O.3.1] DOC_EC  ||
#define OMNI_LMK_ADDR_ERR_VOID_REV OMNI_U_CONST(0x0447)                                                              // | || [ERR] 0x0447    ||
#define OMNI_LMK_ADDR_ERR_WX_OR_ZERO_PAGE OMNI_U_CONST(0x0448)                                                       // | || [ERR] 0x0448    ||
#define OMNI_LMK_ADDR_ERR_SPAN_OVERLAP_ALIGN OMNI_U_CONST(0x0449)                                                    // | || [ERR] 0x0449    ||
#define OMNI_LMK_ADDR_ERR_MMAP_OR_LINKER OMNI_U_CONST(0x044A)                                                        // | || [ERR] 0x044A    ||
#define OMNI_LMK_ADDR_ERR_CFG_CORRIDOR OMNI_U_CONST(0x044B)                                                          // | || [ERR] 0x044B    ||
#define OMNI_LMK_ADDR_ERR_AWAIT_HOLD OMNI_U_CONST(0x044C)                                                            // | || [ERR] 0x044C    ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors, Memory-Map Entry Kinds & Fault Tokens (!__ASSEMBLER__) ]-----------------  | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
enum omnicode_lmk_addr_axioms {                                                                                      // | || [O.3.2] EN_AX   ||
  OMNI_LMK_ADDR_AXIOM_REV = 5,      /**< Immutable Rev 5 Leaf 1 ABI pin. */                                          // | || [AX] REV=5      ||
  OMNI_LMK_ADDR_AXIOM_SPAN_B = 24,  /**< Fixed 24B omnicode_landmark_span_t size. */                                 // | || [AX] SPN=24     ||
  OMNI_LMK_ADDR_AXIOM_LNK_B = 96,   /**< Fixed 96B omnicode_linker_sections_t size. */                               // | || [AX] LNK=96     ||
  OMNI_LMK_ADDR_AXIOM_MMP_B = 24,   /**< Fixed 24B omnicode_mem_map_entry_t size. */                                 // | || [AX] MMP=24     ||
  OMNI_LMK_ADDR_AXIOM_SLOTS = 32,   /**< Bounded E820/UEFI/FDT slot ceiling (32). */                                 // | || [AX] SLT=32     ||
  OMNI_LMK_ADDR_AXIOM_BATON = 0x03  /**< Cumulative Floor 4C Leaf 1 baton (0x03). */                                 // | || [AX] BATON=0X03 ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Six firmware E820 / UEFI / FDT physical memory map entry classifications. */                              // | || [O.3.2] DOC_MK  ||
typedef enum omnicode_lmk_mem_kind {                                                                                 // | || [O.3.2] EN_MK   ||
  OMNI_LMK_MEM_USABLE_RAM = 0,     /**< 0: Usable general-purpose DRAM available to OS. */                           // | || [MK] 0=USABLE   ||
  OMNI_LMK_MEM_RESERVED = 1,       /**< 1: Firmware/BIOS reserved non-allocatable span. */                           // | || [MK] 1=RSVD     ||
  OMNI_LMK_MEM_ACPI_RECLAIM = 2,   /**< 2: ACPI reclaimable table memory. */                                         // | || [MK] 2=ACPI_R   ||
  OMNI_LMK_MEM_ACPI_NVS = 3,       /**< 3: ACPI non-volatile storage (preserve across sleep). */                     // | || [MK] 3=ACPI_N   ||
  OMNI_LMK_MEM_MMIO_DEV = 4,       /**< 4: Memory-mapped I/O / PCI ECAM aperture. */                                 // | || [MK] 4=MMIO     ||
  OMNI_LMK_MEM_PERSIST_FLIGHT = 5  /**< 5: Warm-reset-persistent Flight Recorder DRAM span. */                       // | || [MK] 5=FLIGHT   ||
} omnicode_lmk_mem_kind_t;                                                                                           // | || [O.3.2] END_MK  ||
#define OMNI_LMK_ADDR_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                    // | || [PIN] VOID_16   ||
#define OMNI_LMK_ADDR_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                          // | || [PIN] VOID_0    ||
#define OMNI_LMK_ADDR_POISON_NO_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                   // | || [PIN] NO_LK     ||
#define OMNI_LMK_ADDR_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                    // | || [PIN] NRW_0B    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Clamps & Fixed 24B/96B/24B/8B/20B Addresses PODs | Z=0 FALLBACK ]-------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 4 Leaf 1 valves & defines 24B/96B/24B/8B/20B zero-pad PODs.     | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps strict_wx, require_512b_sector & max_map_entries [1..32] bound cleanly to bedrock_config.     | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps 4 valves; O.4.3 defines provenance, status & fixed-width PODs.    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 1 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
#define OMNI_LMK_ADDRESSES_HAS_GEN_CONFIG 1                                                                          // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_LMK_ADDRESSES_HAS_GEN_CONFIG                                                                            // | || [O.4.1] CHK_GEN ||
#define OMNI_LMK_ADDRESSES_HAS_GEN_CONFIG 0                                                                          // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#if !defined(OMNI_LMK_ADDRESSES_DEF_MODE_MASK) && defined(OMNI_LMK_ADDRESSES_DEF_MODE_HEX)                           // | || [O.4.1] BR_HEX  ||
#define OMNI_LMK_ADDRESSES_DEF_MODE_MASK OMNI_LMK_ADDRESSES_DEF_MODE_HEX                                             // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if (OMNI_LMK_ADDRESSES_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                     // | || [O.4.1] CHK_IN1 ||
#define OMNI_LMK_ADDRESSES_CFG_INJECTED 1                                                                            // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_LMK_ADDRESSES_DEF_MODE_MASK) || defined(OMNI_LMK_ADDRESSES_STRICT_WX)                             // | || [O.4.1] CHK_IN2 ||
#define OMNI_LMK_ADDRESSES_CFG_INJECTED 1                                                                            // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_LMK_ADDRESSES_REQUIRE_512B_SECTOR) || defined(OMNI_LMK_ADDRESSES_MAX_MAP_ENTRIES)                 // | || [O.4.1] CHK_IN3 ||
#define OMNI_LMK_ADDRESSES_CFG_INJECTED 1                                                                            // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
#define OMNI_LMK_ADDRESSES_CFG_INJECTED 0                                                                            // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Landmarks Addresses Policy Valves & Immutable O.3 Axiom Clamps ]----------------------  | || [O.4.2] CLAMPS  ||
#ifndef OMNI_LMK_ADDRESSES_DEF_MODE_MASK                                                                             // | || [O.4.2] IF_MOD  ||
#define OMNI_LMK_ADDRESSES_DEF_MODE_MASK OMNI_LMK_ADDR_MODE_ALL                                                      // | || [DFLT] MOD=0X0F ||
#endif                                                                                                               // | || [O.4.2] END_MOD ||
#ifndef OMNI_LMK_ADDRESSES_STRICT_WX                                                                                 // | || [O.4.2] IF_WX   ||
#define OMNI_LMK_ADDRESSES_STRICT_WX OMNI_U_CONST(1)                                                                 // | || [DFLT] WX=1     ||
#endif                                                                                                               // | || [O.4.2] END_WX  ||
#ifndef OMNI_LMK_ADDRESSES_REQUIRE_512B_SECTOR                                                                       // | || [O.4.2] IF_512  ||
#define OMNI_LMK_ADDRESSES_REQUIRE_512B_SECTOR OMNI_U_CONST(1)                                                       // | || [DFLT] S512=1   ||
#endif                                                                                                               // | || [O.4.2] END_512 ||
#ifndef OMNI_LMK_ADDRESSES_MAX_MAP_ENTRIES                                                                           // | || [O.4.2] IF_MAP  ||
#define OMNI_LMK_ADDRESSES_MAX_MAP_ENTRIES OMNI_LMK_MEM_MAP_MAX_SLOTS                                                // | || [DFLT] MAP=32   ||
#endif                                                                                                               // | || [O.4.2] END_MAP ||
#if (OMNI_LMK_ADDRESSES_DEF_MODE_MASK > OMNI_LMK_ADDR_MODE_ALL)                                                      // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_LMK_ADDRESSES_DEF_MODE_MASK breached O.3 ceiling (0x0F)"                                            // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_LMK_ADDRESSES_DEF_MODE_MASK & OMNI_LMK_ADDR_MODE_WX_LOCK) == 0U)                                          // | || [O.4.2] CLM_MLK ||
#error "O.4 OMNI_LMK_ADDRESSES_DEF_MODE_MASK disarmed mandatory bit 3 WX_LOCK (0x08)"                                // | || [O.4.2] ERR_MLK ||
#endif                                                                                                               // | || [O.4.2] END_CML ||
#if (OMNI_LMK_ADDRESSES_STRICT_WX > 1U) || (OMNI_LMK_ADDRESSES_REQUIRE_512B_SECTOR > 1U)                             // | || [O.4.2] CLM_BL  ||
#error "O.4 OMNI_LMK_ADDRESSES boolean valves must lie in [0..1]"                                                    // | || [O.4.2] ERR_BL  ||
#endif                                                                                                               // | || [O.4.2] END_CBL ||
#if (OMNI_LMK_ADDRESSES_MAX_MAP_ENTRIES < OMNI_LMK_MEM_MAP_MIN_SLOTS)                                                // | || [O.4.2] CLM_ML  ||
#error "O.4 OMNI_LMK_ADDRESSES_MAX_MAP_ENTRIES fell below O.3 floor (1)"                                             // | || [O.4.2] ERR_ML  ||
#endif                                                                                                               // | || [O.4.2] END_CLM ||
#if (OMNI_LMK_ADDRESSES_MAX_MAP_ENTRIES > OMNI_LMK_MEM_MAP_MAX_SLOTS)                                                // | || [O.4.2] CLM_MH  ||
#error "O.4 OMNI_LMK_ADDRESSES_MAX_MAP_ENTRIES exceeded O.3 ceiling (32)"                                            // | || [O.4.2] ERR_MH  ||
#endif                                                                                                               // | || [O.4.2] END_CHM ||
// || | ---[ O.4.3: Twin-Rail Enums & Portable Zero-Pad 24B/96B/24B/8B/20B Addresses PODs ]---------------------------  | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
typedef enum omnicode_lmk_addr_source OMNI_ENUM_U32 {                                                                // | || [O.4.3] EN_SRC  ||
  OMNI_LMK_ADDR_SRC_FALLBACK = 0,   /**< Pure O.4.2 survival fallback (0:AWAIT). */                                  // | || [O.4.3] SRC_FLB ||
  OMNI_LMK_ADDR_SRC_CONFIG = 1,     /**< Config bit: header/-D or config/ (0:AWAIT). */                              // | || [O.4.3] SRC_CFG ||
  OMNI_LMK_ADDR_SRC_DATA = 2,       /**< Data bit: caller or data/abi/ payload. */                                   // | || [O.4.3] SRC_DAT ||
  OMNI_LMK_ADDR_SRC_CONFIG_DATA = 3 /**< Combined CONFIG|DATA overlay (0:AWAIT). */                                  // | || [O.4.3] SRC_CFD ||
} omnicode_lmk_addr_source_t;                                                                                        // | || [O.4.3] END_SRC ||
#define OMNI_LMK_ADDRESSES_SRC_CONFIG_DATA OMNI_LMK_ADDR_SRC_CONFIG_DATA                                             // | || [O.4.3] ALS_CFD ||
typedef enum omnicode_lmk_addr_status {                                                                              // | || [O.4.3] EN_ST   ||
  OMNI_LMK_ADDR_PROCEED = 1,   /**< +1:PROCEED: Spans, linker & RAM containment verified. */                         // | || [+1] PROCEED    ||
  OMNI_LMK_ADDR_AWAIT = 0,     /**< 0:AWAIT: Fallback/config hold or narrowed mode (0x044C). */                      // | || [0] AWAIT       ||
  OMNI_LMK_ADDR_ROLLBACK = -1, /**< -1:ROLLBACK: Align/overlap/mmap/linker/cfg (0x0449..4B). */                      // | || [-1] ROLLBACK   ||
  OMNI_LMK_ADDR_HALT = -2      /**< NULL:HALT (-2): Zero-page, W+X, void rev or lock (47..48). */                    // | || [NULL] HALT     ||
} omnicode_lmk_addr_status_t;                                                                                        // | || [O.4.3] END_ST  ||
typedef enum omnicode_lmk_addr_cpi_signal {                                                                          // | || [O.4.3] EN_CPI  ||
  OMNI_LMK_ADDR_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed address-map & linker ground. */                          // | || [+1] CPI_CLEAR  ||
  OMNI_LMK_ADDR_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on config or narrow mode. */                            // | || [0] CPI_CATCH   ||
  OMNI_LMK_ADDR_CPI_THROW = -1, /**< -1:THROW: Kinetic throw on overlap, align or RAM skew. */                       // | || [-1] CPI_THROW  ||
  OMNI_LMK_ADDR_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed breaker on zero-page/W^X. */                        // | || [NULL] CPI_TRIP ||
} omnicode_lmk_addr_cpi_signal_t;                                                                                    // | || [O.4.3] END_CPI ||
/** @brief Portable 24B physical landmark span POD (8B align, 0 implicit pad on 32b & 64b). */                       // | || [O.4.3] DOC_SPN ||
typedef struct omnicode_landmark_span {                                                                              // | || [O.4.3] STR_SPN ||
  omnicode_phys_addr_t base_phys; /**< Physical base address (>= 0x1000, bytes 0..7). */                             // | || [POD] SP_BASE   ||
  uint64_t byte_len;              /**< Non-zero byte span length (bytes 8..15). */                                   // | || [POD] SP_LEN    ||
  uint32_t align_bytes;           /**< Power-of-two alignment stride (bytes 16..19). */                              // | || [POD] SP_ALN    ||
  uint8_t region_code;            /**< Canonical region code 0..5 (byte 20). */                                      // | || [POD] SP_REG    ||
  uint8_t perm_mask;              /**< Strict W^X permission mask <= 0x05 (byte 21). */                              // | || [POD] SP_PRM    ||
  uint8_t cache_class;            /**< Memory cacheability class 0..4 (byte 22). */                                  // | || [POD] SP_CSH    ||
  uint8_t flags;                  /**< Span flags (bit 0 = active, byte 23). */                                      // | || [POD] SP_FLG    ||
} omnicode_landmark_span_t;                                                                                        // ==| || [POD] END_SPN   ||
/** @brief Portable 96B kernel linker-section map POD (4x24B W^X spans: text/rodata/data/bss). */                    // | || [O.4.3] DOC_LNK ||
typedef struct omnicode_linker_sections {                                                                            // | || [O.4.3] STR_LNK ||
  omnicode_landmark_span_t text_rx;   /**< Executable .text section (RX = 0x05, bytes 0..23). */                     // | || [POD] LK_TXT    ||
  omnicode_landmark_span_t rodata_r;  /**< Read-only .rodata section (R = 0x01, bytes 24..47). */                    // | || [POD] LK_ROD    ||
  omnicode_landmark_span_t data_rw;   /**< Mutable .data section (RW = 0x03, bytes 48..71). */                       // | || [POD] LK_DAT    ||
  omnicode_landmark_span_t bss_rw;    /**< Zero-init .bss section (RW = 0x03, bytes 72..95). */                      // | || [POD] LK_BSS    ||
} omnicode_linker_sections_t;                                                                                      // ==| || [POD] END_LNK   ||
/** @brief Portable 24B E820 / UEFI / FDT physical memory map entry POD (8B align, 0 pad). */                        // | || [O.4.3] DOC_MMP ||
typedef struct omnicode_mem_map_entry {                                                                              // | || [O.4.3] STR_MMP ||
  omnicode_phys_addr_t base_phys; /**< Physical entry base address (bytes 0..7). */                                  // | || [POD] MM_BASE   ||
  uint64_t byte_len;              /**< Non-zero entry byte length (bytes 8..15). */                                  // | || [POD] MM_LEN    ||
  uint32_t mem_kind;              /**< omnicode_lmk_mem_kind_t 0..5 (bytes 16..19). */                               // | || [POD] MM_KND    ||
  uint32_t attr_flags;            /**< Firmware memory attribute flags (bytes 20..23). */                            // | || [POD] MM_FLG    ||
} omnicode_mem_map_entry_t;                                                                                        // ==| || [POD] END_MMP   ||
/** @brief Stack-only 8B POD Leaf 1 landmarks/addresses policy card (2B align, 0 pad). */                            // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_lmk_addr_cfg {                                                                               // | || [O.4.3] STR_CFG ||
  uint16_t interface_rev;       /**< Interface rev pinned to 5 (bytes 0..1). */                                      // | || [POD] CF_REV    ||
  uint8_t mode_mask;            /**< Active 4-lane mode mask 0x08..0x0F (byte 2). */                                 // | || [POD] CF_MOD    ||
  uint8_t strict_wx;            /**< Reject W+X spans fail-closed [0..1] (byte 3). */                                // | || [POD] CF_WX     ||
  uint8_t require_512b_sector;  /**< Require 512B sector multiple length [0..1] (byte 4). */                         // | || [POD] CF_512    ||
  uint8_t max_map_entries;      /**< Bounded E820/UEFI map ceiling [1..32] (byte 5). */                              // | || [POD] CF_MAP    ||
  uint16_t pad16;               /**< Zero pad word (must stay 0, bytes 6..7). */                                     // | || [POD] CF_P16    ||
} omnicode_lmk_addr_cfg_t;                                                                                         // ==| || [POD] END_CFG   ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 1 posture & 0x03 baton. */                                   // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_lmk_addr_flight_card {                                                                       // | || [O.4.3] STR_FC  ||
  uint32_t interface_rev;  /**< Interface rev (Rev 5, bytes 0..3). */                                                // | || [FC] INTF_REV   ||
  uint16_t last_err;       /**< Diagnostic error code (0 or 0x0447..0x044C, bytes 4..5). */                          // | || [FC] LAST_ERR   ||
  uint8_t max_map_entries; /**< Resolved E820/UEFI map ceiling [1..32] (byte 6). */                                  // | || [FC] MAX_MAP    ||
  uint8_t strict_wx;       /**< Active strict_wx valve (byte 7). */                                                  // | || [FC] STR_WX     ||
  uint8_t mode_mask;       /**< Resolved 4-lane mode mask (0x08..0x0F, byte 8). */                                   // | || [FC] MODE_MASK  ||
  uint8_t upstream_mask;   /**< Verified Leaf 0 baton mask (0x01, byte 9). */                                        // | || [FC] UPS_MASK   ||
  uint8_t source;          /**< Provenance tag (0..3, byte 10). */                                                   // | || [FC] SOURCE     ||
  uint8_t commit_ok;       /**< Commit latch (1=pass/rest, 0=refused, byte 11). */                                   // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;      /**< Block 4 A.1 caliper & upstream verdict (byte 12). */                                 // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;    /**< Block 4 A.2 fault-inversion verdict (byte 13). */                                    // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;       /**< Block 4 A.3 live 4-Signal Quad verdict (byte 14). */                                 // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;      /**< Block 4 A.4 emergence verdict (byte 15). */                                          // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;        /**< Macro CPI- ground clarity (+1/0/-1/-2, byte 16). */                                  // | || [FC] MACRO_CPI  ||
  int8_t micro_si;         /**< Micro -SI control state (+1/0/-1/-2, byte 17). */                                    // | || [FC] MICRO_SI   ||
  int8_t final_t4;         /**< Composite gate meet(macro, micro) (byte 18). */                                      // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;      /**< Cumulative Floor 4C baton (0x03 or 0, byte 19). */                                   // | || [FC] BATON_MSK  ||
} omnicode_lmk_addr_flight_card_t;                                                                                 // ==| || [FC] END_FC     ||
OMNI_NODISCARD static inline omnicode_lmk_addr_cfg_t                                                                 // | || [O.4.3] FN_DCF1 ||
omni_lmk_addr_default_cfg(void) OMNI_NOEXCEPT {                                                                      // | || [O.4.3] FN_DCF2 ||
  omnicode_lmk_addr_cfg_t c;                                                                                         // | || [O.4.3] DCF_V   ||
  c.interface_rev = (uint16_t)OMNI_LMK_ADDRESSES_INTERFACE_REV;                                                      // | || [O.4.3] DCF_RV  ||
  c.mode_mask = (uint8_t)OMNI_LMK_ADDRESSES_DEF_MODE_MASK;                                                           // | || [O.4.3] DCF_MD  ||
  c.strict_wx = (uint8_t)OMNI_LMK_ADDRESSES_STRICT_WX;                                                               // | || [O.4.3] DCF_WX  ||
  c.require_512b_sector = (uint8_t)OMNI_LMK_ADDRESSES_REQUIRE_512B_SECTOR;                                           // | || [O.4.3] DCF_512 ||
  c.max_map_entries = (uint8_t)OMNI_LMK_ADDRESSES_MAX_MAP_ENTRIES;                                                   // | || [O.4.3] DCF_MP  ||
  c.pad16 = 0U;                                                                                                      // | || [O.4.3] DCF_P16 ||
  return c;                                                                                                        // ==| || [O.4.3] DCF_RET ||
}                                                                                                                    // | || [O.4.3] END_DCF ||
OMNI_NODISCARD static inline omnicode_lmk_addr_cfg_t                                                                 // | || [O.4.3] FN_FCF1 ||
omni_lmk_addr_fallback_cfg(void) OMNI_NOEXCEPT {                                                                     // | || [O.4.3] FN_FCF2 ||
  omnicode_lmk_addr_cfg_t c;                                                                                         // | || [O.4.3] FCF_V   ||
  c.interface_rev = (uint16_t)OMNI_LMK_ADDRESSES_INTERFACE_REV;                                                      // | || [O.4.3] FCF_RV  ||
  c.mode_mask = (uint8_t)OMNI_LMK_ADDR_MODE_ALL;                                                                     // | || [O.4.3] FCF_MD  ||
  c.strict_wx = 1U;                                                                                                  // | || [O.4.3] FCF_WX  ||
  c.require_512b_sector = 1U;                                                                                        // | || [O.4.3] FCF_512 ||
  c.max_map_entries = (uint8_t)OMNI_LMK_MEM_MAP_MAX_SLOTS;                                                           // | || [O.4.3] FCF_MP  ||
  c.pad16 = 0U;                                                                                                      // | || [O.4.3] FCF_P16 ||
  return c;                                                                                                        // ==| || [O.4.3] FCF_RET ||
}                                                                                                                    // | || [O.4.3] END_FCF ||
#define OMNI_LMK_ADDR_DEFAULT_CFG omni_lmk_addr_default_cfg()                                                        // | || [O.4.3] DEF_CF  ||
#define OMNI_LMK_ADDR_FALLBACK_CFG omni_lmk_addr_fallback_cfg()                                                      // | || [O.4.3] FLB_CF  ||
OMNI_NODISCARD static inline bool omni_lmk_addr_source_is_valid(                                                     // | || [O.4.3] FN_SV   ||
    omnicode_lmk_addr_source_t src) OMNI_NOEXCEPT {                                                                  // | || [O.4.3] ARG_SV  ||
  return (unsigned int)src <= (unsigned int)OMNI_LMK_ADDR_SRC_CONFIG_DATA;                                         // ==| || [O.4.3] SV_RET  ||
}                                                                                                                    // | || [O.4.3] END_SV  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Guards every physical address box so none touch page zero, overlap each other, mix     : || [O.5] HUMAN     ||
// ||   :   code and data linker sections, or wander outside real usable RAM reported by firmware.                      : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Zero-heap Leaf 1 enforcing 24B span geometry, Zero-Page <0x1000 HALT    : || [O.5] ENGINE    ||
// ||   :   (0x0448), 96B linker W^X order & 32-slot E820/UEFI/FDT usable-RAM containment over Leaf 0 (0x01 -> 0x03).   : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Leaf 0 intake, Zero-Page trap & 24B/96B/24B/8B/20B PODs locked cleanly; yielding custody to Block 3 Body.     : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Spans, Linker, E820/UEFI Map & Policy     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] 24B Spans & Table | [B.2] 96B Linker & RAM Map | [B.3] T4 Policy | [B.4] WHY        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header            : Pure header-only 24B span, 96B linker & 32-slot E820/UEFI RAM map ABI.         | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Spans       : Zero-page <0x1000 & W^X trap (0x0448), 512B/align & 6-region pairwise disjoint.| || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Linker/Map  : 96B W^X linker section order + 32-slot E820/UEFI map & usable-RAM containment. | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   T4 Policy   : Meet-lattice, CPI<->SI map, 0x0447..0x044C cfg validator & 1x resolver core.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY    : Everyday + Systems summary & @body_contract (subsystems=3, no_leak=true).      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] 24B Landmark Span & 6-Region Non-Overlap Validators | Z=0 SPANS ]-----------------------------+ || [B.1] SPANS     ||
// || | DOC: WHAT - Validates single 24B spans (zero-page/W^X -> HALT 0x0448; align/512B -> 0x0449) & 6-span tables.    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents null-page dereference traps, W+X escalation & physical aliasing between kernel regions.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Checks zero-page & W^X first (fail-closed HALT), then alignment, 512B multiple & pairwise overlap.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Single-Span & Multi-Span Pairwise Non-Overlap Validators ]----------------------------------------- | || [B.1.1] SPAN_FN ||
/** @brief Validate one 24B physical span (zero-page/W+X -> HALT 0x0448; align/512B -> 0x0449). */                   // | || [B.1.1] DOC_SPV ||
OMNI_NODISCARD static inline enum omnicode_lmk_addr_status omni_lmk_span_validate(                                   // | || [B.1.1] FN_SPV1 ||
    const omnicode_landmark_span_t *span, bool require_512b_sector,                                                  // | || [B.1.1] FN_SPV2 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_SPV3 ||
  uint64_t end_phys = 0ULL;                                                                                          // | || [B.1.1] SP_END  ||
  uint16_t terr = 0U;                                                                                                // | || [B.1.1] SP_TER  ||
  enum omnicode_lmk_types_status wst;                                                                                // | || [B.1.1] SP_WST  ||
  if (span == OMNI_NULL) {                                                                                           // | || [B.1.1] SP_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_ADDR_ERR_CFG_CORRIDOR; }                               // | || [B.1.1] SP_NE   ||
    return OMNI_LMK_ADDR_ROLLBACK;                                                                                   // | || [B.1.1] SP_NR   ||
  }                                                                                                                  // | || [B.1.1] SP_ENL  ||
  wst = omni_lmk_wx_perm_check(span->perm_mask, &terr);                                                              // | || [B.1.1] SP_WXC  ||
  if ((span->base_phys < (uint64_t)OMNI_LMK_ZERO_PAGE_GUARD_BYTES)                                                   // | || [B.1.1] SP_HLT  ||
      || (wst == OMNI_LMK_TYPES_HALT)) {                                                                             // | || [B.1.1] SP_HLT2 ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_ADDR_ERR_WX_OR_ZERO_PAGE; }                            // | || [B.1.1] SP_HE   ||
    return OMNI_LMK_ADDR_HALT;                                                                                       // | || [B.1.1] SP_HR   ||
  }                                                                                                                  // | || [B.1.1] SP_EHL  ||
  if ((wst != OMNI_LMK_TYPES_PROCEED) || !omni_lmk_region_code_is_valid(span->region_code)                           // | || [B.1.1] SP_B1   ||
      || !omni_lmk_cache_class_is_valid(span->cache_class) || !omni_is_pow2_u32(span->align_bytes)                   // | || [B.1.1] SP_B2   ||
      || !omni_is_aligned_u64(span->base_phys, (uint64_t)span->align_bytes)                                          // | || [B.1.1] SP_B3   ||
      || (omni_lmk_range_end_checked(span->base_phys, span->byte_len, &end_phys, &terr)                              // | || [B.1.1] SP_B4   ||
          != OMNI_LMK_TYPES_PROCEED)                                                                                 // | || [B.1.1] SP_B4B  ||
      || (require_512b_sector                                                                                        // | || [B.1.1] SP_B5   ||
          && ((span->byte_len % (uint64_t)OMNI_LMK_SECTOR_ALIGN_BYTES) != 0ULL))) {                                  // | || [B.1.1] SP_B5B  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_ADDR_ERR_SPAN_OVERLAP_ALIGN; }                         // | || [B.1.1] SP_BE   ||
    return OMNI_LMK_ADDR_ROLLBACK;                                                                                   // | || [B.1.1] SP_BR   ||
  }                                                                                                                  // | || [B.1.1] SP_EB   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] SP_E0   ||
  return OMNI_LMK_ADDR_PROCEED;                                                                                    // ==| || [B.1.1] SP_OK   ||
}                                                                                                                    // | || [B.1.1] END_SPV ||
/** @brief Validate a table of spans (1..6) for individual validity & pairwise non-overlap. */                       // | || [B.1.1] DOC_STV ||
OMNI_NODISCARD static inline enum omnicode_lmk_addr_status omni_lmk_spans_table_validate(                            // | || [B.1.1] FN_STV1 ||
    const omnicode_landmark_span_t *spans, size_t count, bool require_512b_sector,                                   // | || [B.1.1] FN_STV2 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_STV3 ||
  size_t i = 0U;                                                                                                     // | || [B.1.1] ST_I    ||
  size_t j = 0U;                                                                                                     // | || [B.1.1] ST_J    ||
  if ((spans == OMNI_NULL) || (count == 0U) || (count > (size_t)OMNI_LMK_REGION_KIND_COUNT)) {                       // | || [B.1.1] ST_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_ADDR_ERR_CFG_CORRIDOR; }                               // | || [B.1.1] ST_NE   ||
    return OMNI_LMK_ADDR_ROLLBACK;                                                                                   // | || [B.1.1] ST_NR   ||
  }                                                                                                                  // | || [B.1.1] ST_ENL  ||
  for (i = 0U; i < count; ++i) {                                                                                     // | || [B.1.1] ST_LP1  ||
    const enum omnicode_lmk_addr_status st =                                                                         // | || [B.1.1] ST_VL   ||
        omni_lmk_span_validate(&spans[i], require_512b_sector, out_err);                                             // | || [B.1.1] ST_VL2  ||
    if (st != OMNI_LMK_ADDR_PROCEED) { return st; }                                                                  // | || [B.1.1] ST_VLR  ||
  }                                                                                                                  // | || [B.1.1] ST_EL1  ||
  for (i = 0U; i < count; ++i) {                                                                                     // | || [B.1.1] ST_LP2  ||
    for (j = i + 1U; j < count; ++j) {                                                                               // | || [B.1.1] ST_LP3  ||
      if (omni_lmk_ranges_overlap(spans[i].base_phys, spans[i].byte_len,                                             // | || [B.1.1] ST_OV   ||
                                  spans[j].base_phys, spans[j].byte_len)) {                                          // | || [B.1.1] ST_OV2  ||
        if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_ADDR_ERR_SPAN_OVERLAP_ALIGN; }                     // | || [B.1.1] ST_OE   ||
        return OMNI_LMK_ADDR_ROLLBACK;                                                                               // | || [B.1.1] ST_OR   ||
      }                                                                                                              // | || [B.1.1] ST_EOV  ||
    }                                                                                                                // | || [B.1.1] ST_EL3  ||
  }                                                                                                                  // | || [B.1.1] ST_EL2  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] ST_E0   ||
  return OMNI_LMK_ADDR_PROCEED;                                                                                    // ==| || [B.1.1] ST_OK   ||
}                                                                                                                    // | || [B.1.1] END_STV ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> 96B Linker Section Order & 32-Slot E820/UEFI Usable-RAM Verifier | Z=0 LINK_MMAP ]----------+ || [B.2] LINK_MMAP ||
// || | DOC: WHAT - Validates 96B kernel linker sections (W^X & disjoint) & 32-slot E820/UEFI usable-RAM containment.   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms kernel text/rodata/data/bss stay W^X isolated and every RAM span lives inside real DRAM.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 checks 96B linker POD; B.2.2 validates bounded E820/UEFI map & checks span containment.       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: 96-Byte Linker Sections Validator (text RX, rodata R, data RW, bss RW) ]--------------------------- | || [B.2.1] LINKER  ||
/** @brief Validate 96B linker sections (RX/R/RW/RW permissions, zero-page & pairwise disjoint). */                  // | || [B.2.1] DOC_LKV ||
OMNI_NODISCARD static inline enum omnicode_lmk_addr_status omni_lmk_linker_sections_validate(                        // | || [B.2.1] FN_LKV1 ||
    const omnicode_linker_sections_t *sec, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                          // | || [B.2.1] FN_LKV2 ||
  omnicode_landmark_span_t arr[OMNI_LMK_LINKER_SPAN_COUNT];                                                          // | || [B.2.1] LK_AR   ||
  enum omnicode_lmk_addr_status st;                                                                                  // | || [B.2.1] LK_ST   ||
  if (sec == OMNI_NULL) {                                                                                            // | || [B.2.1] LK_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_ADDR_ERR_CFG_CORRIDOR; }                               // | || [B.2.1] LK_NE   ||
    return OMNI_LMK_ADDR_ROLLBACK;                                                                                   // | || [B.2.1] LK_NR   ||
  }                                                                                                                  // | || [B.2.1] LK_ENL  ||
  arr[0] = sec->text_rx;                                                                                             // | || [B.2.1] LK_A0   ||
  arr[1] = sec->rodata_r;                                                                                            // | || [B.2.1] LK_A1   ||
  arr[OMNI_LMK_LINKER_IDX_DATA] = sec->data_rw;                                                                      // | || [B.2.1] LK_A2   ||
  arr[OMNI_LMK_LINKER_IDX_BSS] = sec->bss_rw;                                                                        // | || [B.2.1] LK_A3   ||
  st = omni_lmk_spans_table_validate(arr, (size_t)OMNI_LMK_LINKER_SPAN_COUNT, false, out_err);                       // | || [B.2.1] LK_VL   ||
  if (st == OMNI_LMK_ADDR_HALT) { return OMNI_LMK_ADDR_HALT; }                                                       // | || [B.2.1] LK_HL   ||
  if ((st != OMNI_LMK_ADDR_PROCEED) || (sec->text_rx.perm_mask != (uint8_t)OMNI_LMK_PERM_RX)                         // | || [B.2.1] LK_P1   ||
      || (sec->rodata_r.perm_mask != (uint8_t)OMNI_LMK_PERM_R)                                                       // | || [B.2.1] LK_P2   ||
      || (sec->data_rw.perm_mask != (uint8_t)OMNI_LMK_PERM_RW)                                                       // | || [B.2.1] LK_P3   ||
      || (sec->bss_rw.perm_mask != (uint8_t)OMNI_LMK_PERM_RW)) {                                                     // | || [B.2.1] LK_P4   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_ADDR_ERR_MMAP_OR_LINKER; }                             // | || [B.2.1] LK_PE   ||
    return OMNI_LMK_ADDR_ROLLBACK;                                                                                   // | || [B.2.1] LK_PR   ||
  }                                                                                                                  // | || [B.2.1] LK_EP   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] LK_E0   ||
  return OMNI_LMK_ADDR_PROCEED;                                                                                    // ==| || [B.2.1] LK_OK   ||
}                                                                                                                    // | || [B.2.1] END_LKV ||
// || | ---[ B.2.2: Bounded 32-Slot E820/UEFI/FDT Map Validator & Usable-RAM Containment ]----------------------------  | || [B.2.2] MMAP    ||
/** @brief Validate bounded E820/UEFI/FDT memory map (<= max_slots <= 32, sorted disjoint). */                       // | || [B.2.2] DOC_MMV ||
OMNI_NODISCARD static inline enum omnicode_lmk_addr_status omni_lmk_mem_map_validate(                                // | || [B.2.2] FN_MMV1 ||
    const omnicode_mem_map_entry_t *entries, size_t count, size_t max_slots,                                         // | || [B.2.2] FN_MMV2 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.2] FN_MMV3 ||
  size_t i = 0U;                                                                                                     // | || [B.2.2] MM_I    ||
  uint64_t prev_end = 0ULL;                                                                                          // | || [B.2.2] MM_PRV  ||
  if ((entries == OMNI_NULL) || (count == 0U) || (max_slots == 0U)                                                   // | || [B.2.2] MM_B1   ||
      || (max_slots > (size_t)OMNI_LMK_MEM_MAP_MAX_SLOTS) || (count > max_slots)) {                                  // | || [B.2.2] MM_B2   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_ADDR_ERR_MMAP_OR_LINKER; }                             // | || [B.2.2] MM_BE   ||
    return OMNI_LMK_ADDR_ROLLBACK;                                                                                   // | || [B.2.2] MM_BR   ||
  }                                                                                                                  // | || [B.2.2] MM_EB   ||
  for (i = 0U; i < count; ++i) {                                                                                     // | || [B.2.2] MM_LP   ||
    uint64_t cur_end = 0ULL;                                                                                         // | || [B.2.2] MM_END  ||
    uint16_t terr = 0U;                                                                                              // | || [B.2.2] MM_TER  ||
    if ((entries[i].mem_kind >= (uint32_t)OMNI_LMK_MEM_KIND_COUNT)                                                   // | || [B.2.2] MM_C1   ||
        || (omni_lmk_range_end_checked(entries[i].base_phys, entries[i].byte_len, &cur_end, &terr)                   // | || [B.2.2] MM_C2   ||
            != OMNI_LMK_TYPES_PROCEED)                                                                               // | || [B.2.2] MM_C3   ||
        || ((i > 0U) && (entries[i].base_phys < prev_end))) {                                                        // | || [B.2.2] MM_C4   ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_ADDR_ERR_MMAP_OR_LINKER; }                           // | || [B.2.2] MM_CE   ||
      return OMNI_LMK_ADDR_ROLLBACK;                                                                                 // | || [B.2.2] MM_CR   ||
    }                                                                                                                // | || [B.2.2] MM_EC   ||
    prev_end = cur_end;                                                                                              // | || [B.2.2] MM_UPD  ||
  }                                                                                                                  // | || [B.2.2] MM_ELP  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.2] MM_E0   ||
  return OMNI_LMK_ADDR_PROCEED;                                                                                    // ==| || [B.2.2] MM_OK   ||
}                                                                                                                    // | || [B.2.2] END_MMV ||
/** @brief Verify span is strictly contained inside one USABLE_RAM or PERSIST_FLIGHT entry. */                       // | || [B.2.2] DOC_RAM ||
OMNI_NODISCARD static inline enum omnicode_lmk_addr_status omni_lmk_span_within_usable_ram(                          // | || [B.2.2] FN_RAM1 ||
    const omnicode_landmark_span_t *span, const omnicode_mem_map_entry_t *entries, size_t count,                     // | || [B.2.2] FN_RAM2 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.2] FN_RAM3 ||
  uint64_t span_end = 0ULL;                                                                                          // | || [B.2.2] RM_SE   ||
  uint16_t terr = 0U;                                                                                                // | || [B.2.2] RM_TER  ||
  size_t i = 0U;                                                                                                     // | || [B.2.2] RM_I    ||
  enum omnicode_lmk_addr_status st = omni_lmk_span_validate(span, false, out_err);                                   // | || [B.2.2] RM_SV   ||
  if (st != OMNI_LMK_ADDR_PROCEED) { return st; }                                                                    // | || [B.2.2] RM_SVR  ||
  st = omni_lmk_mem_map_validate(entries, count, (size_t)OMNI_LMK_MEM_MAP_MAX_SLOTS, out_err);                       // | || [B.2.2] RM_MV   ||
  if (st != OMNI_LMK_ADDR_PROCEED) { return st; }                                                                    // | || [B.2.2] RM_MVR  ||
  if (omni_lmk_range_end_checked(span->base_phys, span->byte_len, &span_end, &terr)                                  // | || [B.2.2] RM_EN   ||
      != OMNI_LMK_TYPES_PROCEED) {                                                                                   // | || [B.2.2] RM_EN2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_ADDR_ERR_SPAN_OVERLAP_ALIGN; }                         // | || [B.2.2] RM_EE   ||
    return OMNI_LMK_ADDR_ROLLBACK;                                                                                   // | || [B.2.2] RM_ER   ||
  }                                                                                                                  // | || [B.2.2] RM_EEN  ||
  for (i = 0U; i < count; ++i) {                                                                                     // | || [B.2.2] RM_LP   ||
    const bool usable = (entries[i].mem_kind == (uint32_t)OMNI_LMK_MEM_USABLE_RAM)                                   // | || [B.2.2] RM_U1   ||
        || ((span->region_code == (uint8_t)OMNI_LMK_FLIGHT_RING)                                                     // | || [B.2.2] RM_U2   ||
            && (entries[i].mem_kind == (uint32_t)OMNI_LMK_MEM_PERSIST_FLIGHT));                                      // | || [B.2.2] RM_U3   ||
    if (usable) {                                                                                                    // | || [B.2.2] RM_IF   ||
      uint64_t ent_end = 0ULL;                                                                                       // | || [B.2.2] RM_E2   ||
      if ((omni_lmk_range_end_checked(entries[i].base_phys, entries[i].byte_len, &ent_end, &terr)                    // | || [B.2.2] RM_C1   ||
           == OMNI_LMK_TYPES_PROCEED)                                                                                // | || [B.2.2] RM_C2   ||
          && (span->base_phys >= entries[i].base_phys) && (span_end <= ent_end)) {                                   // | || [B.2.2] RM_C3   ||
        if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                 // | || [B.2.2] RM_OK0  ||
        return OMNI_LMK_ADDR_PROCEED;                                                                                // | || [B.2.2] RM_OKR  ||
      }                                                                                                              // | || [B.2.2] RM_EC   ||
    }                                                                                                                // | || [B.2.2] RM_EIF  ||
  }                                                                                                                  // | || [B.2.2] RM_ELP  ||
  if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_ADDR_ERR_MMAP_OR_LINKER; }                               // | || [B.2.2] RM_FE   ||
  return OMNI_LMK_ADDR_ROLLBACK;                                                                                   // ==| || [B.2.2] RM_FR   ||
}                                                                                                                    // | || [B.2.2] END_RAM ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Twin-Rail Meet Lattice, Policy Validator & 1x Config Resolver | Z=0 POLICY ]------------------+ || [B.3] POLICY    ||
// || | DOC: WHAT - Exposes T4 meet-lattice, CPI<->SI maps, validate_cfg() (0x0447..4C) & 1x resolve_cfg_err_().        | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK > AWAIT > PROCEED lattice with zero mutation on faulted caller sinks.      | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 maps CPI<->SI; B.3.2 validates 8B policy PODs & resolves compiled/caller overlays cleanly.    | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: T4 Meet-Semilattice & CPI- <-> -SI Transducers ]--------------------------------------------------- | || [B.3.1] LATTICE ||
OMNI_NODISCARD static inline enum omnicode_lmk_addr_status omni_lmk_addr_t4_meet(                                    // | || [B.3.1] FN_MT   ||
    enum omnicode_lmk_addr_status a, enum omnicode_lmk_addr_status b) OMNI_NOEXCEPT {                                // | || [B.3.1] ARG_MT  ||
  return OMNI_CATCH_OR(a < b, a, b);                                                                               // ==| || [B.3.1] MT_RET  ||
}                                                                                                                    // | || [B.3.1] END_MT  ||
OMNI_NODISCARD static inline enum omnicode_lmk_addr_cpi_signal omni_lmk_addr_si_to_cpi(                              // | || [B.3.1] FN_S2C  ||
    enum omnicode_lmk_addr_status st) OMNI_NOEXCEPT {                                                                // | || [B.3.1] ARG_S2C ||
  OMNI_CLEAR_IF(st == OMNI_LMK_ADDR_PROCEED, OMNI_LMK_ADDR_CPI_CLEAR);                                               // | || [B.3.1] S2C_P   ||
  if (st == OMNI_LMK_ADDR_AWAIT) { return OMNI_LMK_ADDR_CPI_CATCH; }                                                 // | || [B.3.1] S2C_A   ||
  OMNI_THROW_IF(st == OMNI_LMK_ADDR_ROLLBACK, OMNI_LMK_ADDR_CPI_THROW);                                              // | || [B.3.1] S2C_R   ||
  return OMNI_LMK_ADDR_CPI_TRIP;                                                                                   // ==| || [B.3.1] S2C_H   ||
}                                                                                                                    // | || [B.3.1] END_S2C ||
OMNI_NODISCARD static inline enum omnicode_lmk_addr_status omni_lmk_addr_cpi_to_si(                                  // | || [B.3.1] FN_C2S  ||
    enum omnicode_lmk_addr_cpi_signal sig) OMNI_NOEXCEPT {                                                           // | || [B.3.1] ARG_C2S ||
  OMNI_CLEAR_IF(sig == OMNI_LMK_ADDR_CPI_CLEAR, OMNI_LMK_ADDR_PROCEED);                                              // | || [B.3.1] C2S_P   ||
  if (sig == OMNI_LMK_ADDR_CPI_CATCH) { return OMNI_LMK_ADDR_AWAIT; }                                                // | || [B.3.1] C2S_A   ||
  OMNI_THROW_IF(sig == OMNI_LMK_ADDR_CPI_THROW, OMNI_LMK_ADDR_ROLLBACK);                                             // | || [B.3.1] C2S_R   ||
  return OMNI_LMK_ADDR_HALT;                                                                                       // ==| || [B.3.1] C2S_H   ||
}                                                                                                                    // | || [B.3.1] END_C2S ||
OMNI_NODISCARD static inline enum omnicode_lmk_addr_cpi_signal omni_lmk_addr_macro_from_ground(                      // | || [B.3.1] FN_MFG  ||
    enum omnicode_lmk_addr_status gnd) OMNI_NOEXCEPT {                                                               // | || [B.3.1] ARG_MFG ||
  if ((gnd == OMNI_LMK_ADDR_PROCEED) && (OMNI_LMK_ADDRESSES_CFG_INJECTED > 0)) {                                     // | || [B.3.1] MFG_IJ  ||
    return OMNI_LMK_ADDR_CPI_CATCH;                                                                                  // | || [B.3.1] MFG_CT  ||
  }                                                                                                                  // | || [B.3.1] MFG_EIJ ||
  return omni_lmk_addr_si_to_cpi(gnd);                                                                             // ==| || [B.3.1] MFG_RET ||
}                                                                                                                    // | || [B.3.1] END_MFG ||
// || | ---[ B.3.2: 8-Byte Policy Validator & Single-Pass Config Resolver (0x0447..0x044C) ]--------------------------  | || [B.3.2] RESOLVE ||
OMNI_NODISCARD static inline enum omnicode_lmk_addr_status omni_lmk_addr_validate_cfg(                               // | || [B.3.2] FN_VC1  ||
    const omnicode_lmk_addr_cfg_t *cfg, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                             // | || [B.3.2] FN_VC2  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.3.2] VC_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_ADDR_ERR_CFG_CORRIDOR; }                               // | || [B.3.2] VC_NE   ||
    return OMNI_LMK_ADDR_ROLLBACK;                                                                                   // | || [B.3.2] VC_NR   ||
  }                                                                                                                  // | || [B.3.2] VC_ENL  ||
  if ((cfg->interface_rev == OMNI_LMK_ADDR_VOID_REV0)                                                                // | || [B.3.2] VC_VR1  ||
      || (cfg->interface_rev == OMNI_LMK_ADDR_VOID_REV16)                                                            // | || [B.3.2] VC_VR1B ||
      || (cfg->mode_mask == (uint8_t)OMNI_SENTINEL_NULL)) {                                                          // | || [B.3.2] VC_VR2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_ADDR_ERR_VOID_REV; }                                   // | || [B.3.2] VC_VE   ||
    return OMNI_LMK_ADDR_HALT;                                                                                       // | || [B.3.2] VC_VH   ||
  }                                                                                                                  // | || [B.3.2] VC_EVR  ||
  if ((cfg->mode_mask & (uint8_t)OMNI_LMK_ADDR_MODE_WX_LOCK) == 0U) {                                                // | || [B.3.2] VC_LK   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_ADDR_ERR_WX_OR_ZERO_PAGE; }                            // | || [B.3.2] VC_LE   ||
    return OMNI_LMK_ADDR_HALT;                                                                                       // | || [B.3.2] VC_LH   ||
  }                                                                                                                  // | || [B.3.2] VC_ELK  ||
  if ((cfg->interface_rev != (uint16_t)OMNI_LMK_ADDRESSES_INTERFACE_REV)                                             // | || [B.3.2] VC_B1   ||
      || (cfg->mode_mask > (uint8_t)OMNI_LMK_ADDR_MODE_ALL) || (cfg->strict_wx > 1U)                                 // | || [B.3.2] VC_B2   ||
      || (cfg->require_512b_sector > 1U)                                                                             // | || [B.3.2] VC_B3   ||
      || (cfg->max_map_entries < (uint8_t)OMNI_LMK_MEM_MAP_MIN_SLOTS)                                                // | || [B.3.2] VC_B3B  ||
      || (cfg->max_map_entries > (uint8_t)OMNI_LMK_MEM_MAP_MAX_SLOTS) || (cfg->pad16 != 0U)) {                       // | || [B.3.2] VC_B4   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_ADDR_ERR_CFG_CORRIDOR; }                               // | || [B.3.2] VC_BE   ||
    return OMNI_LMK_ADDR_ROLLBACK;                                                                                   // | || [B.3.2] VC_BR   ||
  }                                                                                                                  // | || [B.3.2] VC_EB   ||
  if ((cfg->mode_mask != (uint8_t)OMNI_LMK_ADDR_MODE_ALL) || (cfg->strict_wx == 0U)) {                               // | || [B.3.2] VC_NW   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_ADDR_ERR_AWAIT_HOLD; }                                 // | || [B.3.2] VC_NWE  ||
    return OMNI_LMK_ADDR_AWAIT;                                                                                      // | || [B.3.2] VC_NWA  ||
  }                                                                                                                  // | || [B.3.2] VC_ENW  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.3.2] VC_E0   ||
  return OMNI_LMK_ADDR_PROCEED;                                                                                    // ==| || [B.3.2] VC_OK   ||
}                                                                                                                    // | || [B.3.2] END_VC  ||
OMNI_NODISCARD static inline enum omnicode_lmk_addr_status omni_lmk_addr_resolve_cfg_err_(                           // | || [B.3.2] FN_RE1  ||
    const omnicode_lmk_addr_cfg_t *raw_cfg, omnicode_lmk_addr_source_t caller_src,                                   // | || [B.3.2] FN_RE2  ||
    omnicode_lmk_addr_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [B.3.2] FN_RE3  ||
    omnicode_lmk_addr_source_t *OMNI_RESTRICT out_src,                                                               // | || [B.3.2] FN_RE4  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.3.2] FN_RE5  ||
  const omnicode_lmk_addr_cfg_t def_cfg = omni_lmk_addr_default_cfg();                                               // | || [B.3.2] RE_DEF  ||
  const omnicode_lmk_addr_cfg_t *cand = (raw_cfg != OMNI_NULL) ? raw_cfg : &def_cfg;                                 // | || [B.3.2] RE_CND  ||
  uint16_t verr = 0U;                                                                                                // | || [B.3.2] RE_VER  ||
  const enum omnicode_lmk_addr_status vst = omni_lmk_addr_validate_cfg(cand, &verr);                                 // | || [B.3.2] RE_VST  ||
  omnicode_lmk_addr_source_t src;                                                                                    // | || [B.3.2] RE_SRC  ||
  enum omnicode_lmk_addr_status st = vst;                                                                            // | || [B.3.2] RE_ST   ||
  if (vst == OMNI_LMK_ADDR_HALT) {                                                                                   // | || [B.3.2] RE_HLT  ||
    if (out_err != OMNI_NULL) { *out_err = verr; }                                                                   // | || [B.3.2] RE_HE   ||
    return OMNI_LMK_ADDR_HALT;                                                                                       // | || [B.3.2] RE_HR   ||
  }                                                                                                                  // | || [B.3.2] RE_EHL  ||
  if ((out_cfg == OMNI_NULL) || !omni_lmk_addr_source_is_valid(caller_src)) {                                        // | || [B.3.2] RE_NS   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_ADDR_ERR_CFG_CORRIDOR; }                               // | || [B.3.2] RE_NSE  ||
    return OMNI_LMK_ADDR_ROLLBACK;                                                                                   // | || [B.3.2] RE_NSR  ||
  }                                                                                                                  // | || [B.3.2] RE_ENS  ||
  if (vst == OMNI_LMK_ADDR_ROLLBACK) {                                                                               // | || [B.3.2] RE_RB   ||
    if (out_err != OMNI_NULL) { *out_err = verr; }                                                                   // | || [B.3.2] RE_RBE  ||
    return OMNI_LMK_ADDR_ROLLBACK;                                                                                   // | || [B.3.2] RE_RBR  ||
  }                                                                                                                  // | || [B.3.2] RE_ERB  ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.3.2] RE_FB   ||
    src = (OMNI_LMK_ADDRESSES_CFG_INJECTED > 0)                                                                      // | || [B.3.2] RE_FBS  ||
        ? OMNI_LMK_ADDR_SRC_CONFIG : OMNI_LMK_ADDR_SRC_FALLBACK;                                                     // | || [B.3.2] RE_FBS2 ||
    st = OMNI_LMK_ADDR_AWAIT;                                                                                        // | || [B.3.2] RE_FBA  ||
    verr = (uint16_t)OMNI_LMK_ADDR_ERR_AWAIT_HOLD;                                                                   // | || [B.3.2] RE_FBE  ||
  } else {                                                                                                           // | || [B.3.2] RE_EL   ||
    src = (caller_src == OMNI_LMK_ADDR_SRC_FALLBACK) ? OMNI_LMK_ADDR_SRC_DATA : caller_src;                          // | || [B.3.2] RE_DTS  ||
    if (src != OMNI_LMK_ADDR_SRC_DATA) {                                                                             // | || [B.3.2] RE_CF   ||
      st = OMNI_LMK_ADDR_AWAIT;                                                                                      // | || [B.3.2] RE_CFA  ||
      verr = (uint16_t)OMNI_LMK_ADDR_ERR_AWAIT_HOLD;                                                                 // | || [B.3.2] RE_CFE  ||
    }                                                                                                                // | || [B.3.2] RE_ECF  ||
  }                                                                                                                  // | || [B.3.2] RE_EFB  ||
  *out_cfg = *cand;                                                                                                  // | || [B.3.2] RE_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [B.3.2] RE_WSR  ||
  if (out_err != OMNI_NULL) { *out_err = verr; }                                                                     // | || [B.3.2] RE_WER  ||
  return st;                                                                                                       // ==| || [B.3.2] RE_RET  ||
}                                                                                                                    // | || [B.3.2] END_RE  ||
OMNI_NODISCARD static inline enum omnicode_lmk_addr_status omni_lmk_addr_resolve_cfg_from(                           // | || [B.3.2] FN_RF1  ||
    const omnicode_lmk_addr_cfg_t *raw_cfg, omnicode_lmk_addr_source_t caller_src,                                   // | || [B.3.2] FN_RF2  ||
    omnicode_lmk_addr_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [B.3.2] FN_RF3  ||
    omnicode_lmk_addr_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                               // | || [B.3.2] FN_RF4  ||
  return omni_lmk_addr_resolve_cfg_err_(                                                                             // | || [B.3.2] RF_RET  ||
      raw_cfg, caller_src, out_cfg, out_src, (uint16_t *)OMNI_NULL);                                               // ==| || [B.3.2] RF_RET2 ||
}                                                                                                                    // | || [B.3.2] END_RF  ||
OMNI_NODISCARD static inline enum omnicode_lmk_addr_status omni_lmk_addr_resolve_cfg(                                // | || [B.3.2] FN_RS1  ||
    const omnicode_lmk_addr_cfg_t *raw_cfg, omnicode_lmk_addr_cfg_t *OMNI_RESTRICT out_cfg,                          // | || [B.3.2] FN_RS2  ||
    omnicode_lmk_addr_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                               // | || [B.3.2] FN_RS3  ||
  return omni_lmk_addr_resolve_cfg_from(raw_cfg, OMNI_LMK_ADDR_SRC_DATA, out_cfg, out_src);                        // ==| || [B.3.2] RS_RET  ||
}                                                                                                                    // | || [B.3.2] END_RS  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Checks every physical memory region, kernel linker section, and firmware RAM map slot  : || [B.4] HUMAN     ||
// ||   :   so nothing intrudes on page zero, overlaps a neighbor, or lands outside usable memory.                      : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Zero-heap Leaf 1 enforcing 24B spans, Zero-Page/W^X NULL:HALT (0x0448), : || [B.4] ENGINE    ||
// ||   :   96B linker order & 32-slot E820/UEFI usable-RAM containment cleanly over Leaf 0; yielding to Block 4.       : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true          : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 1 4x4 Bench       | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: Landmarks Addr 4x4 Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ]----------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 10 static calipers (24B/96B/24B/8B/20B PODs, Rev 5, 32 slots, 0x03) + sec1.   | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : Zero-page <0x1000 & W+X HALT (0x0448), overlap/align (49), RAM map & cfg.     | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Live 4-Signal Quad resolver gate enforcing HALT > ROLLBACK dominance.         | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward 0x03 baton, 6-region disjoint table & usable-RAM containment + DAR.   | || [A.0] ITEM_4    ||
// || | - [A.5..A.6] [PROOF] O(1) upstream Leaf 0 sealed joint, Proof Sheet (VALID+SOUND) & @audit_contract sanctuary.  | || [A.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers & Live Gate) | Z=0 VERIFY ]--------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 10 compile-time POD/slot/baton calipers and runtime sec1_always_pass() across Leaf 1.         | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero ABI padding drift or E820 ceiling skew survives compilation on 32b or 64b hosts.               | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Static asserts pin 24B/96B/24B/8B/20B PODs & O.3 pins; sec1 checks O(1) OMNI_LMK_TYPES_SEALED.      | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all 10 calipers & seals ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT upstream breach.  | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Section 1 Runtime Verification Gate ]---------------------------------------- | || [A.1.1] VERIFY  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_landmark_span_t) == 24U, lmk_addr_span_24b, "24B");                               // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_linker_sections_t) == 96U, lmk_addr_lnk_96b, "96B");                              // | || [A.1.1] SA_02   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_mem_map_entry_t) == 24U, lmk_addr_mmap_24b, "24B");                               // | || [A.1.1] SA_03   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_lmk_addr_cfg_t) == 8U, lmk_addr_cfg_8b, "8B");                                    // | || [A.1.1] SA_04   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_lmk_addr_flight_card_t) == 20U, lmk_addr_fc_20b, "20B");                          // | || [A.1.1] SA_05   ||
OMNI_STATIC_ASSERT(OMNI_LMK_ADDRESSES_INTERFACE_REV == 5U, lmk_addr_rev5, "rev5");                                   // | || [A.1.1] SA_06   ||
OMNI_STATIC_ASSERT(OMNI_LMK_MEM_MAP_MAX_SLOTS == 32U, lmk_addr_map32, "map32");                                      // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(OMNI_LMK_ADDR_BATON_BIT == 0x02U, lmk_addr_b02, "0x02");                                          // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_LMK_ADDR_CUMULATIVE_MASK == 0x03U, lmk_addr_c03, "0x03");                                    // | || [A.1.1] SA_09   ||
OMNI_TRIPWIRE(OMNI_LMK_TYPES_SEALED == 1U, lmk_addr_up_types, "lmk_types_sealed");                                   // | || [A.1.1] SA_10   ||
OMNI_NODISCARD static inline enum omnicode_lmk_addr_status                                                           // | || [A.1.1] FN_S1   ||
omni_lmk_addr_sec1_always_pass(bool require_proceed) OMNI_NOEXCEPT {                                                 // | || [A.1.1] ARG_S1  ||
  const bool ok = (OMNI_LMK_ADDRESSES_INTERFACE_REV == OMNI_U_CONST(5))                                              // | || [A.1.1] S1_OK1  ||
      && (OMNI_LMK_MEM_MAP_MAX_SLOTS == OMNI_U_CONST(32))                                                            // | || [A.1.1] S1_OK2  ||
      && ((uint32_t)OMNI_LMK_TYPES_SEALED != 0U);                                                                    // | || [A.1.1] S1_OK3  ||
  OMNI_TRIPWIRE_GATE(ok, OMNI_LMK_ADDR_HALT);                                                                        // | || [A.1.1] S1_TRP  ||
  return require_proceed ? OMNI_LMK_ADDR_PROCEED : OMNI_LMK_ADDR_AWAIT;                                            // ==| || [A.1.1] S1_RET  ||
}                                                                                                                    // | || [A.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Zero-Page, W^X, Overlap & Linker Traps) | Z=0 VALIDATE ]------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies Zero-Page <0x1000 & W+X HALT (0x0448), overlap (49), linker/mmap (4A) & cfg traps.         | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves zero-page guard and W^X walls fail closed without mutating caller sinks.                     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Exercises span_validate, spans_table_validate, linker_sections_validate & validate_cfg.             | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED zero-page/W^X/overlap/cfg ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT guard breach.   | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Live Zero-Page Trap, W^X, Overlap & Negative Fault Inversion Bench ]------------------------------- | || [A.2.1] VALID   ||
OMNI_NODISCARD static inline enum omnicode_lmk_addr_status                                                           // | || [A.2.1] FN_S20  ||
omni_lmk_addr_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                  // | || [A.2.1] FN_S2   ||
  omnicode_landmark_span_t zpg = {                                                                                   // | || [A.2.1] V_ZPG1  ||
      0x0000ULL, 4096ULL, 4096U, (uint8_t)OMNI_LMK_ROM_VAULT,                                                        // | || [A.2.1] V_ZPG1B ||
      (uint8_t)OMNI_LMK_PERM_R, (uint8_t)OMNI_LMK_CACHE_RO_IMMUTABLE, 1U};                                           // | || [A.2.1] V_ZPG2  ||
  omnicode_landmark_span_t pair[2];                                                                                  // | || [A.2.1] V_PR    ||
  omnicode_lmk_addr_cfg_t bad = omni_lmk_addr_fallback_cfg();                                                        // | || [A.2.1] V_BD    ||
  uint16_t err = 0U;                                                                                                 // | || [A.2.1] V_ER    ||
  bool ok = (omni_lmk_span_validate(&zpg, true, &err) == OMNI_LMK_ADDR_HALT)                                         // | || [A.2.1] T_ZP1   ||
      && (err == (uint16_t)OMNI_LMK_ADDR_ERR_WX_OR_ZERO_PAGE);                                                       // | || [A.2.1] T_ZP2   ||
  zpg.base_phys = 0x20000ULL;                                                                                        // | || [A.2.1] T_WX0   ||
  zpg.perm_mask = (uint8_t)OMNI_LMK_PERM_WX_FORBIDDEN;                                                               // | || [A.2.1] T_WX1   ||
  ok = ok && (omni_lmk_span_validate(&zpg, true, &err) == OMNI_LMK_ADDR_HALT)                                        // | || [A.2.1] T_WX2   ||
      && (err == (uint16_t)OMNI_LMK_ADDR_ERR_WX_OR_ZERO_PAGE);                                                       // | || [A.2.1] T_WX3   ||
  pair[0].base_phys = 0x20000ULL;                                                                                    // | || [A.2.1] P0_B    ||
  pair[0].byte_len = 0x10000ULL;                                                                                     // | || [A.2.1] P0_L    ||
  pair[0].align_bytes = 512U;                                                                                        // | || [A.2.1] P0_A    ||
  pair[0].region_code = (uint8_t)OMNI_LMK_ROM_VAULT;                                                                 // | || [A.2.1] P0_R    ||
  pair[0].perm_mask = (uint8_t)OMNI_LMK_PERM_R;                                                                      // | || [A.2.1] P0_P    ||
  pair[0].cache_class = (uint8_t)OMNI_LMK_CACHE_RO_IMMUTABLE;                                                        // | || [A.2.1] P0_C    ||
  pair[0].flags = 1U;                                                                                                // | || [A.2.1] P0_F    ||
  pair[1] = pair[0];                                                                                                 // | || [A.2.1] P1_CP   ||
  pair[1].base_phys = 0x28000ULL;                                                                                    // | || [A.2.1] P1_B    ||
  ok = ok && (omni_lmk_spans_table_validate(pair, 2U, true, &err) == OMNI_LMK_ADDR_ROLLBACK)                         // | || [A.2.1] T_OV1   ||
      && (err == (uint16_t)OMNI_LMK_ADDR_ERR_SPAN_OVERLAP_ALIGN);                                                    // | || [A.2.1] T_OV2   ||
  bad.interface_rev = OMNI_LMK_ADDR_VOID_REV0;                                                                       // | || [A.2.1] C_V0    ||
  ok = ok && (omni_lmk_addr_validate_cfg(&bad, &err) == OMNI_LMK_ADDR_HALT)                                          // | || [A.2.1] C_V0A   ||
      && (err == (uint16_t)OMNI_LMK_ADDR_ERR_VOID_REV);                                                              // | || [A.2.1] C_V0B   ||
  bad = omni_lmk_addr_fallback_cfg();                                                                                // | || [A.2.1] C_LK0   ||
  bad.mode_mask = OMNI_LMK_ADDR_POISON_NO_LOCK;                                                                      // | || [A.2.1] C_LK1   ||
  ok = ok && (omni_lmk_addr_validate_cfg(&bad, &err) == OMNI_LMK_ADDR_HALT)                                          // | || [A.2.1] C_LK2   ||
      && (err == (uint16_t)OMNI_LMK_ADDR_ERR_WX_OR_ZERO_PAGE);                                                       // | || [A.2.1] C_LK3   ||
  bad = omni_lmk_addr_fallback_cfg();                                                                                // | || [A.2.1] C_AW0   ||
  bad.mode_mask = OMNI_LMK_ADDR_NARROWED_MODE;                                                                       // | || [A.2.1] C_AW1   ||
  ok = ok && (omni_lmk_addr_validate_cfg(&bad, &err) == OMNI_LMK_ADDR_AWAIT)                                         // | || [A.2.1] C_AW2   ||
      && (err == (uint16_t)OMNI_LMK_ADDR_ERR_AWAIT_HOLD);                                                            // | || [A.2.1] C_AW3   ||
  return ok ? OMNI_LMK_ADDR_PROCEED : OMNI_LMK_ADDR_HALT;                                                          // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Triad Gate & Zero-Mutation Resolver | Z=0 TRIAD ]----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs live 4-Signal Quad resolver gate over caller policy card without mutating faulted sinks.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK dominance cleanly before Block 5 builds the 20B Flight Card.               | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Section 2 soundness + 1x resolve_cfg_err_() before committing caller out_res/out_src.     | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED valid cfg | 0:AWAIT fallback/narrow | -1:ROLLBACK OOB | NULL:HALT void or lock breach.      | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Internal Single-Pass Triad Gate Core & Public Triad Gate ]----------------------------------------- | || [A.3.1] TRIAD   ||
OMNI_NODISCARD static inline enum omnicode_lmk_addr_status omni_lmk_addr_triad_gate_core_(                           // | || [A.3.1] FN_TGC1 ||
    const omnicode_lmk_addr_cfg_t *cfg, omnicode_lmk_addr_source_t caller_src, bool sec2_ok,                         // | || [A.3.1] FN_TGC2 ||
    omnicode_lmk_addr_cfg_t *OMNI_RESTRICT out_res,                                                                  // | || [A.3.1] FN_TGC3 ||
    omnicode_lmk_addr_source_t *OMNI_RESTRICT out_src,                                                               // | || [A.3.1] FN_TGC4 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [A.3.1] FN_TGC5 ||
  omnicode_lmk_addr_cfg_t tmp_cfg = omni_lmk_addr_default_cfg();                                                     // | || [A.3.1] TG_CF   ||
  omnicode_lmk_addr_source_t tmp_src = OMNI_LMK_ADDR_SRC_FALLBACK;                                                   // | || [A.3.1] TG_SR   ||
  uint16_t rerr = 0U;                                                                                                // | || [A.3.1] TG_ER   ||
  enum omnicode_lmk_addr_status rst;                                                                                 // | || [A.3.1] TG_ST   ||
  if (!sec2_ok) {                                                                                                    // | || [A.3.1] TG_TRP  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_ADDR_ERR_WX_OR_ZERO_PAGE; }                            // | || [A.3.1] TG_TRE  ||
    return OMNI_LMK_ADDR_HALT;                                                                                       // | || [A.3.1] TG_TRH  ||
  }                                                                                                                  // | || [A.3.1] TG_ETR  ||
  rst = omni_lmk_addr_resolve_cfg_err_(cfg, caller_src, &tmp_cfg, &tmp_src, &rerr);                                  // | || [A.3.1] TG_RES  ||
  if (out_err != OMNI_NULL) { *out_err = rerr; }                                                                     // | || [A.3.1] TG_WER  ||
  OMNI_TRIPWIRE_GATE(rst != OMNI_LMK_ADDR_HALT, OMNI_LMK_ADDR_HALT);                                                 // | || [A.3.1] TG_HLT  ||
  OMNI_THROW_IF(rst == OMNI_LMK_ADDR_ROLLBACK, OMNI_LMK_ADDR_ROLLBACK);                                              // | || [A.3.1] TG_RBK  ||
  if (out_res != OMNI_NULL) { *out_res = tmp_cfg; }                                                                  // | || [A.3.1] TG_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = tmp_src; }                                                                  // | || [A.3.1] TG_WSR  ||
  OMNI_CLEAR_IF(rst == OMNI_LMK_ADDR_PROCEED, OMNI_LMK_ADDR_PROCEED);                                                // | || [A.3.1] TG_CLR  ||
  return OMNI_CATCH_OR(rst == OMNI_LMK_ADDR_AWAIT, OMNI_LMK_ADDR_AWAIT, OMNI_LMK_ADDR_HALT);                       // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
OMNI_NODISCARD static inline enum omnicode_lmk_addr_status omni_lmk_addr_triad_gate(                                 // | || [A.3.1] FN_TG   ||
    const omnicode_lmk_addr_cfg_t *cfg) OMNI_NOEXCEPT {                                                              // | || [A.3.1] ARG_TG  ||
  return omni_lmk_addr_triad_gate_core_(                                                                             // | || [A.3.1] TG_DL1  ||
      cfg, OMNI_LMK_ADDR_SRC_DATA, omni_lmk_addr_sec2_never_fail() == OMNI_LMK_ADDR_PROCEED,                         // | || [A.3.1] TG_DL2  ||
      (omnicode_lmk_addr_cfg_t *)OMNI_NULL, (omnicode_lmk_addr_source_t *)OMNI_NULL,                                 // | || [A.3.1] TG_DL3  ||
      (uint16_t *)OMNI_NULL);                                                                                      // ==| || [A.3.1] TG_DL4  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
OMNI_NODISCARD static inline enum omnicode_lmk_addr_status omni_lmk_addr_sec3_assertions(                            // | || [A.3.1] FN_S3A  ||
    const omnicode_lmk_addr_cfg_t *cfg) OMNI_NOEXCEPT {                                                              // | || [A.3.1] ARG_S3A ||
  return omni_lmk_addr_triad_gate(cfg);                                                                            // ==| || [A.3.1] S3A_RET ||
}                                                                                                                    // | || [A.3.1] END_S3A ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR Map | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies 0x03 baton, 96B linker order & usable-RAM containment for firmware.h + DAR_MAP.            | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 1 cleanly checks Stage-2 arena containment before firmware/GOP apertures mount.       | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 probes 0x03 baton + Stage-2 RAM containment; A.4.2 maps Signal Quad & DAR 0x0447..0x044C.     | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED baton 0x03 & RAM map ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT emergence err.       | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Forward Baton, Linker & Usable-RAM Containment Probe ]-------------------------------- | || [A.4.1] EDGE    ||
OMNI_NODISCARD static inline enum omnicode_lmk_addr_status                                                           // | || [A.4.1] FN_EDG0 ||
omni_lmk_addr_edge_probe(void) OMNI_NOEXCEPT {                                                                       // | || [A.4.1] FN_EDG  ||
  omnicode_mem_map_entry_t mmap[2];                                                                                  // | || [A.4.1] E_MM    ||
  omnicode_landmark_span_t arena;                                                                                    // | || [A.4.1] E_ARN   ||
  uint16_t err = 0U;                                                                                                 // | || [A.4.1] E_ER    ||
  bool ok = ((uint32_t)OMNI_LMK_ADDR_BATON_BIT == 0x02U)                                                             // | || [A.4.1] E_OK1   ||
      && ((uint32_t)OMNI_LMK_ADDR_CUMULATIVE_MASK == 0x03U);                                                         // | || [A.4.1] E_OK2   ||
  mmap[0].base_phys = 0x00100000ULL;                                                                                 // | || [A.4.1] M0_B    ||
  mmap[0].byte_len = 0x00800000ULL;                                                                                  // | || [A.4.1] M0_L    ||
  mmap[0].mem_kind = (uint32_t)OMNI_LMK_MEM_USABLE_RAM;                                                              // | || [A.4.1] M0_K    ||
  mmap[0].attr_flags = 1U;                                                                                           // | || [A.4.1] M0_F    ||
  mmap[1].base_phys = 0x00900000ULL;                                                                                 // | || [A.4.1] M1_B    ||
  mmap[1].byte_len = 0x00010000ULL;                                                                                  // | || [A.4.1] M1_L    ||
  mmap[1].mem_kind = (uint32_t)OMNI_LMK_MEM_PERSIST_FLIGHT;                                                          // | || [A.4.1] M1_K    ||
  mmap[1].attr_flags = 1U;                                                                                           // | || [A.4.1] M1_F    ||
  arena.base_phys = (uint64_t)OMNI_LMK_PHYS_STAGE2_ARENA;                                                            // | || [A.4.1] AR_B    ||
  arena.byte_len = (uint64_t)OMNI_LMK_STAGE2_ARENA_PAGE_CEIL;                                                        // | || [A.4.1] AR_L    ||
  arena.align_bytes = (uint32_t)OMNI_LMK_PAGE_ALIGN_BYTES;                                                           // | || [A.4.1] AR_A    ||
  arena.region_code = (uint8_t)OMNI_LMK_STACK_ARENA;                                                                 // | || [A.4.1] AR_R    ||
  arena.perm_mask = (uint8_t)OMNI_LMK_PERM_RW;                                                                       // | || [A.4.1] AR_P    ||
  arena.cache_class = (uint8_t)OMNI_LMK_CACHE_WB;                                                                    // | || [A.4.1] AR_C    ||
  arena.flags = 1U;                                                                                                  // | || [A.4.1] AR_F    ||
  ok = ok && (omni_lmk_span_within_usable_ram(&arena, mmap, 2U, &err)                                                // | || [A.4.1] E_OK3   ||
              == OMNI_LMK_ADDR_PROCEED) && (err == 0U);                                                              // | || [A.4.1] E_OK3B  ||
  arena.base_phys = 0x01000000ULL;                                                                                   // | || [A.4.1] AR_OOB  ||
  ok = ok && (omni_lmk_span_within_usable_ram(&arena, mmap, 2U, &err) == OMNI_LMK_ADDR_ROLLBACK)                     // | || [A.4.1] E_OK4   ||
      && (err == (uint16_t)OMNI_LMK_ADDR_ERR_MMAP_OR_LINKER);                                                        // | || [A.4.1] E_OK5   ||
  return ok ? OMNI_LMK_ADDR_PROCEED : OMNI_LMK_ADDR_HALT;                                                          // ==| || [A.4.1] E_RET   ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 0x0447..0x044C) ]----------------------- | || [A.4.2] DAR_MAP ||
// || | SIGNAL_QUAD: +1:CLEAR -> 6 spans, linker & RAM map clean | 0:CATCH -> fallback/narrow mode (0x044C)             | || [A.4.2] QUAD_1  ||
// || | SIGNAL_QUAD: -1:THROW -> align/overlap/RAM/cfg (49..4B) | NULL:TRIP -> zero-page/W^X/void/lock (0x0447..48)     | || [A.4.2] QUAD_2  ||
// || | DAR_MAP 1: sec=A.1 | target=addresses.h:O.3 | res=R20 | code=T0.F4C.ADDRESSES.WX_OR_ZERO_PAGE_BREACH | 0xF3     | || [A.4.2] DAR_A1  ||
// || | DAR_MAP 2: sec=A.2 | target=addresses.h:B.1 | res=R10 | code=T0.F4C.ADDRESSES.SPAN_OVERLAP_OR_ALIGN | 0xF9      | || [A.4.2] DAR_A2  ||
// || | DAR_MAP 3: sec=A.3 | target=addresses.h:B.3 | res=R15 | code=T0.F4C.ADDRESSES.CFG_CORRIDOR | 0xF4               | || [A.4.2] DAR_A3  ||
// || | DAR_MAP 4: sec=A.4 | target=firmware.h      | res=R5  | code=T0.F4C.ADDRESSES.MEM_MAP_OR_SECTION_SKEW | 0xFB    | || [A.4.2] DAR_A4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - O(1) Sealed Joints, Macro Clarity & Proof Sheet | Z=0 PROOF_SHEET ]----------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes O(1) Leaf 0 sealed joint, Macro CPI- clarity & VALID+SOUND proof sheet summary.         | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Zero cross-ladder runtime re-climbs: checks OMNI_LMK_TYPES_SEALED in O(1).                          | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Meets A.1..A.4 verdicts cleanly ahead of Block 5 Flight Card synthesis.                             | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: O(1) Upstream Sealed-Joint Helper, Macro Clarity & Self-Audit ]------------------------------------ | || [A.5.1] PROOF   ||
OMNI_NODISCARD static inline bool omni_lmk_addr_upstreams_ready_(void) OMNI_NOEXCEPT {                               // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_LMK_TYPES_SEALED != 0U);                                                                  // ==| || [A.5.1] UPR_RET ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
OMNI_NODISCARD static inline enum omnicode_lmk_addr_cpi_signal                                                       // | || [A.5.1] RET_MAC ||
omni_lmk_addr_macro_clarity(void) OMNI_NOEXCEPT {                                                                    // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_lmk_addr_upstreams_ready_();                                                               // | || [A.5.1] MAC_UP  ||
  enum omnicode_lmk_addr_status s24;                                                                                 // | || [A.5.1] MAC_24  ||
  enum omnicode_lmk_addr_status s_gnd;                                                                               // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_LMK_ADDR_CPI_TRIP);                                                                 // | || [A.5.1] MAC_TRP ||
  s24 = omni_lmk_addr_t4_meet(omni_lmk_addr_sec2_never_fail(), omni_lmk_addr_edge_probe());                          // | || [A.5.1] MAC_C1  ||
  s_gnd = omni_lmk_addr_t4_meet(omni_lmk_addr_sec1_always_pass(true), s24);                                          // | || [A.5.1] MAC_CGN ||
  return omni_lmk_addr_macro_from_ground(s_gnd);                                                                   // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
OMNI_NODISCARD static inline enum omnicode_lmk_addr_status omni_lmk_addr_audit_verdict(                              // | || [A.5.1] FN_VRD  ||
    const omnicode_lmk_addr_cfg_t *cfg) OMNI_NOEXCEPT {                                                              // | || [A.5.1] ARG_VRD ||
  const bool up_ok = omni_lmk_addr_upstreams_ready_();                                                               // | || [A.5.1] VRD_UP  ||
  const enum omnicode_lmk_addr_status s1 = OMNI_CATCH_OR(                                                            // | || [A.5.1] RUN_S1A ||
      up_ok, omni_lmk_addr_sec1_always_pass(true), OMNI_LMK_ADDR_HALT);                                              // | || [A.5.1] RUN_S1B ||
  const enum omnicode_lmk_addr_status s2 = omni_lmk_addr_sec2_never_fail();                                          // | || [A.5.1] RUN_S2  ||
  const enum omnicode_lmk_addr_status s3 = omni_lmk_addr_triad_gate_core_(                                           // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_LMK_ADDR_SRC_DATA, s2 == OMNI_LMK_ADDR_PROCEED,                                                      // | || [A.5.1] RUN_S3B ||
      (omnicode_lmk_addr_cfg_t *)OMNI_NULL, (omnicode_lmk_addr_source_t *)OMNI_NULL,                                 // | || [A.5.1] RUN_S3C ||
      (uint16_t *)OMNI_NULL);                                                                                        // | || [A.5.1] RUN_S3D ||
  const enum omnicode_lmk_addr_status s4 = omni_lmk_addr_edge_probe();                                               // | || [A.5.1] RUN_S4  ||
  const enum omnicode_lmk_addr_status gnd =                                                                          // | || [A.5.1] VRD_G1  ||
      omni_lmk_addr_t4_meet(s1, omni_lmk_addr_t4_meet(s2, s4));                                                      // | || [A.5.1] VRD_G2  ||
  const enum omnicode_lmk_addr_cpi_signal mc = OMNI_CATCH_OR(                                                        // | || [A.5.1] VRD_M1  ||
      up_ok, omni_lmk_addr_macro_from_ground(gnd), OMNI_LMK_ADDR_CPI_TRIP);                                          // | || [A.5.1] VRD_M2  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] VRD_R1  ||
      up_ok, omni_lmk_addr_t4_meet(omni_lmk_addr_cpi_to_si(mc), s3), OMNI_LMK_ADDR_HALT);                          // ==| || [A.5.1] VRD_RET ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
OMNI_NODISCARD static inline bool omni_lmk_addr_self_audit(void) OMNI_NOEXCEPT {                                     // | || [A.5.1] FN_SA   ||
  return omni_lmk_addr_upstreams_ready_()                                                                            // | || [A.5.1] SA_1    ||
      && (omni_lmk_addr_sec1_always_pass(true) >= OMNI_LMK_ADDR_AWAIT)                                               // | || [A.5.1] SA_2    ||
      && (omni_lmk_addr_sec2_never_fail() == OMNI_LMK_ADDR_PROCEED)                                                  // | || [A.5.1] SA_3    ||
      && (omni_lmk_addr_edge_probe() == OMNI_LMK_ADDR_PROCEED);                                                    // ==| || [A.5.1] SA_4    ||
}                                                                                                                    // | || [A.5.1] END_SA  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves the zero-page trap, non-overlap checks, linker order & RAM containment hold     : || [A.6] HUMAN     ||
// ||   :   firm before firmware tables, SMP CPUs, or boot handoff capsules trust physical addresses.                   : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 1 4x4 bench pinning 9 static calipers, 1 OMNI_TRIPWIRE,       : || [A.6] ENGINE    ||
// ||   :   Zero-Page/W^X NULL:HALT (0x0448), 96B linker & 32-slot E820/UEFI RAM verification over Leaf 0.              : || [A.6] ENGINE+   ||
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
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 1 closing port (0x03 baton -> firmware.h).   | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Execution & 20B Flight Card | Z=0 EXECUTION ]----------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Flight Card, runs Block 4 proofs once & exports omni_lmk_addr_is_ready().           | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x03 passes forward only after Zero-Page, W^X, linker & RAM containment clear.        | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, enforces HALT-over-Null-Sink dominance & emits 20B Flight Card.         | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis & Readiness Probe ]------------------------------------------------- | || [C.1.1] EXEC    ||
OMNI_NODISCARD static inline enum omnicode_lmk_addr_status omni_lmk_addr_flight_card_resolved_(                      // | || [C.1.1] FN_FCR1 ||
    const omnicode_lmk_addr_cfg_t *cfg, omnicode_lmk_addr_source_t caller_src,                                       // | || [C.1.1] FN_FCR2 ||
    omnicode_lmk_addr_cfg_t *OMNI_RESTRICT out_res,                                                                  // | || [C.1.1] FN_FCR3 ||
    omnicode_lmk_addr_source_t *OMNI_RESTRICT out_src,                                                               // | || [C.1.1] FN_FCR4 ||
    omnicode_lmk_addr_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_FCR5 ||
  omnicode_lmk_addr_cfg_t res_cfg = omni_lmk_addr_default_cfg();                                                     // | || [C.1.1] RES_CF  ||
  omnicode_lmk_addr_source_t res_src = OMNI_LMK_ADDR_SRC_FALLBACK;                                                   // | || [C.1.1] RES_SR  ||
  uint16_t triad_err = 0U;                                                                                           // | || [C.1.1] TRD_ER  ||
  const bool up_ok = omni_lmk_addr_upstreams_ready_();                                                               // | || [C.1.1] UP_OK   ||
  const enum omnicode_lmk_addr_status s1 = OMNI_CATCH_OR(                                                            // | || [C.1.1] RUN_S1A ||
      up_ok, omni_lmk_addr_sec1_always_pass(true), OMNI_LMK_ADDR_HALT);                                              // | || [C.1.1] RUN_S1B ||
  const enum omnicode_lmk_addr_status s2 = omni_lmk_addr_sec2_never_fail();                                          // | || [C.1.1] RUN_S2  ||
  const enum omnicode_lmk_addr_status s3 = omni_lmk_addr_triad_gate_core_(                                           // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_LMK_ADDR_PROCEED, &res_cfg, &res_src, &triad_err);                                 // | || [C.1.1] RUN_S3B ||
  const enum omnicode_lmk_addr_status s4 = omni_lmk_addr_edge_probe();                                               // | || [C.1.1] RUN_S4  ||
  const enum omnicode_lmk_addr_status s_g =                                                                          // | || [C.1.1] RUN_MG1 ||
      omni_lmk_addr_t4_meet(s1, omni_lmk_addr_t4_meet(s2, s4));                                                      // | || [C.1.1] RUN_MG2 ||
  const enum omnicode_lmk_addr_cpi_signal mc = OMNI_CATCH_OR(                                                        // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_lmk_addr_macro_from_ground(s_g), OMNI_LMK_ADDR_CPI_TRIP);                                          // | || [C.1.1] RUN_MC2 ||
  const enum omnicode_lmk_addr_status final_st = OMNI_CATCH_OR(                                                      // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_lmk_addr_t4_meet(omni_lmk_addr_cpi_to_si(mc), s3), OMNI_LMK_ADDR_HALT);                            // | || [C.1.1] TWIN_M2 ||
  uint16_t card_err = 0U;                                                                                            // | || [C.1.1] VAR_ER  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  if (out_card == OMNI_NULL) { return omni_lmk_addr_t4_meet(final_st, OMNI_LMK_ADDR_ROLLBACK); }                     // | || [C.1.1] NUL_IF  ||
  if (up_ok && (final_st >= OMNI_LMK_ADDR_AWAIT)) {                                                                  // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_LMK_ADDR_CUMULATIVE_MASK;                                                             // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  if (!up_ok) { card_err = (uint16_t)OMNI_LMK_ADDR_ERR_WX_OR_ZERO_PAGE; }                                            // | || [C.1.1] ER_UP   ||
  else if (final_st == OMNI_LMK_ADDR_PROCEED) { card_err = 0U; }                                                     // | || [C.1.1] ER_OK   ||
  else if (triad_err != 0U) { card_err = triad_err; }                                                                // | || [C.1.1] ER_TD   ||
  else if (final_st == OMNI_LMK_ADDR_AWAIT) { card_err = (uint16_t)OMNI_LMK_ADDR_ERR_AWAIT_HOLD; }                   // | || [C.1.1] ER_AW   ||
  else { card_err = (uint16_t)OMNI_LMK_ADDR_ERR_WX_OR_ZERO_PAGE; }                                                   // | || [C.1.1] ER_EL   ||
  out_card->interface_rev = (uint32_t)OMNI_LMK_ADDRESSES_INTERFACE_REV;                                              // | || [C.1.1] ST_REV  ||
  out_card->last_err = card_err;                                                                                     // | || [C.1.1] ST_ERR  ||
  out_card->max_map_entries = res_cfg.max_map_entries;                                                               // | || [C.1.1] ST_MAP  ||
  out_card->strict_wx = res_cfg.strict_wx;                                                                           // | || [C.1.1] ST_WX   ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->upstream_mask = (uint8_t)OMNI_LMK_ADDR_UPSTREAM_MASK;                                                    // | || [C.1.1] ST_UPS  ||
  out_card->source = (uint8_t)res_src;                                                                               // | || [C.1.1] ST_SRC  ||
  out_card->commit_ok = commit_ok;                                                                                   // | || [C.1.1] ST_CMT  ||
  out_card->sec1_verify = (int8_t)s1;                                                                                // | || [C.1.1] ST_S1   ||
  out_card->sec2_validate = (int8_t)s2;                                                                              // | || [C.1.1] ST_S2   ||
  out_card->sec3_triad = (int8_t)s3;                                                                                 // | || [C.1.1] ST_S3   ||
  out_card->sec4_emerge = (int8_t)s4;                                                                                // | || [C.1.1] ST_S4   ||
  out_card->macro_cpi = (int8_t)mc;                                                                                  // | || [C.1.1] ST_MAC  ||
  out_card->micro_si = (int8_t)s3;                                                                                   // | || [C.1.1] ST_MIC  ||
  out_card->final_t4 = (int8_t)final_st;                                                                             // | || [C.1.1] ST_FIN  ||
  out_card->baton_mask = baton_mask;                                                                                 // | || [C.1.1] ST_BTN  ||
  return final_st;                                                                                                 // ==| || [C.1.1] FC_RET  ||
}                                                                                                                    // | || [C.1.1] END_FCR ||
OMNI_NODISCARD static inline enum omnicode_lmk_addr_status omni_lmk_addr_flight_card_from(                           // | || [C.1.1] FN_FC1  ||
    const omnicode_lmk_addr_cfg_t *cfg, omnicode_lmk_addr_source_t caller_src,                                       // | || [C.1.1] FN_FC2  ||
    omnicode_lmk_addr_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_FC3  ||
  return omni_lmk_addr_flight_card_resolved_(                                                                        // | || [C.1.1] FCF_D0  ||
      cfg, caller_src, (omnicode_lmk_addr_cfg_t *)OMNI_NULL,                                                         // | || [C.1.1] FCF_D1  ||
      (omnicode_lmk_addr_source_t *)OMNI_NULL, out_card);                                                          // ==| || [C.1.1] FCF_D2  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
OMNI_NODISCARD static inline enum omnicode_lmk_addr_status omni_lmk_addr_flight_card(                                // | || [C.1.1] FN_FCW1 ||
    const omnicode_lmk_addr_cfg_t *cfg,                                                                              // | || [C.1.1] FN_FCW2 ||
    omnicode_lmk_addr_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_FCW3 ||
  return omni_lmk_addr_flight_card_from(cfg, OMNI_LMK_ADDR_SRC_DATA, out_card);                                    // ==| || [C.1.1] FCW_RET ||
}                                                                                                                    // | || [C.1.1] END_FCW ||
OMNI_NODISCARD static inline enum omnicode_lmk_addr_status omni_lmk_addr_execute_from(                               // | || [C.1.1] FN_EXF1 ||
    const omnicode_lmk_addr_cfg_t *cfg, omnicode_lmk_addr_source_t caller_src,                                       // | || [C.1.1] FN_EXF2 ||
    omnicode_lmk_addr_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [C.1.1] FN_EXF3 ||
    omnicode_lmk_addr_source_t *OMNI_RESTRICT out_src,                                                               // | || [C.1.1] FN_EXF4 ||
    omnicode_lmk_addr_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_EXF5 ||
  omnicode_lmk_addr_flight_card_t card = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0, 0, 0, 0, 0, 0, 0, 0U};                  // | || [C.1.1] EX_CRD  ||
  omnicode_lmk_addr_cfg_t res_cfg = omni_lmk_addr_default_cfg();                                                     // | || [C.1.1] EX_RCF  ||
  omnicode_lmk_addr_source_t res_src = OMNI_LMK_ADDR_SRC_FALLBACK;                                                   // | || [C.1.1] EX_RSR  ||
  const enum omnicode_lmk_addr_status card_st =                                                                      // | || [C.1.1] EX_BL1  ||
      omni_lmk_addr_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                               // | || [C.1.1] EX_BL2  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.final_t4 == (int8_t)OMNI_LMK_ADDR_HALT);                                             // | || [C.1.1] EX_WHL  ||
    const enum omnicode_lmk_addr_status final_st =                                                                   // | || [C.1.1] EX_NR1  ||
        omni_lmk_addr_t4_meet(card_st, OMNI_LMK_ADDR_ROLLBACK);                                                      // | || [C.1.1] EX_NR2  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_LMK_ADDR_HALT, OMNI_LMK_ADDR_ROLLBACK);                     // | || [C.1.1] EX_NM1  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    if (!was_halt) { card.last_err = (uint16_t)OMNI_LMK_ADDR_ERR_CFG_CORRIDOR; }                                     // | || [C.1.1] EX_NER  ||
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
OMNI_NODISCARD static inline enum omnicode_lmk_addr_status omni_lmk_addr_execute(                                    // | || [C.1.1] FN_EX1  ||
    const omnicode_lmk_addr_cfg_t *cfg, omnicode_lmk_addr_cfg_t *OMNI_RESTRICT out_cfg,                              // | || [C.1.1] FN_EX2  ||
    omnicode_lmk_addr_source_t *OMNI_RESTRICT out_src,                                                               // | || [C.1.1] FN_EX3  ||
    omnicode_lmk_addr_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_EX4  ||
  return omni_lmk_addr_execute_from(cfg, OMNI_LMK_ADDR_SRC_DATA, out_cfg, out_src, out_card);                      // ==| || [C.1.1] EX_DL   ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
OMNI_NODISCARD static inline bool omni_lmk_addr_is_ready(void) OMNI_NOEXCEPT {                                       // | || [C.1.1] FN_RDY  ||
  const omnicode_lmk_addr_cfg_t act_cfg = omni_lmk_addr_default_cfg();                                               // | || [C.1.1] RDY_CF  ||
  omnicode_lmk_addr_flight_card_t card = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0, 0, 0, 0, 0, 0, 0, 0U};                  // | || [C.1.1] RDY_CD  ||
  const enum omnicode_lmk_addr_status st = omni_lmk_addr_flight_card(&act_cfg, &card);                               // | || [C.1.1] RDY_G1  ||
  return (st >= OMNI_LMK_ADDR_AWAIT) && (card.commit_ok != 0U)                                                       // | || [C.1.1] RDY_OK1 ||
      && (card.baton_mask == (uint8_t)OMNI_LMK_ADDR_CUMULATIVE_MASK);                                              // ==| || [C.1.1] RDY_OK2 ||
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
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> spans, linker & RAM map ok; baton 0x03 )               | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback/injected config or narrow mode 044C )  | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> overlap/align/linker/RAM/cfg 0x0449..4B )  | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> zero-page <0x1000, W^X breach, void rev or lock 0447..48 ) | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 1 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives firmware.h..landmarks.h & ASM TUs verifiable Floor 4C Leaf 1 identity & clean C++ closure.    | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[firmware.h..handoff.h, landmarks.h, track_2]        | || [C.3.1] PC_BAT  ||
#define OMNI_LMK_ADDRESSES_HEADER_ID "omnicode.track0.bedrock.landmarks.addresses.h"                                 // | || [C.3.1] SEAL_ID ||
#define OMNI_LMK_ADDRESSES_SEALED OMNI_U_CONST(1)                                                                  // ==| || [C.3.1] SEALED  ||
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
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving every memory span stays clear of page zero,        : || [C.5] HUMAN     ||
// ||   :   disjoint from neighbors, and inside real usable RAM before passing baton 0x03 upward to firmware.h.         : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating over O(1) Leaf 0 sealed joint,      : || [C.5] ENGINE    ||
// ||   :   exporting OMNI_LMK_ADDRESSES_HEADER_ID/SEALED and closing extern "C" cleanly ahead of firmware.h.           : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; spans, linker & RAM containment ok, baton 0x03 out.          : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback/injected config rests cleanly (044C).  : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; align/overlap/linker/RAM/cfg fault (0x0449..0x044B).  : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; zero-page <0x1000, W^X breach, void rev or lock (0x0447..0448).  : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Esther 9:13 (open:WEB) [C52.214[+0++0]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "Then Esther said, "If it pleases the king, let it be granted to the Jews who are in Shushan to do          : || [C.5] THIRD_TXT ||
// ||   :    tomorrow also according to this day's decree, and let Haman's ten sons be hanged on the gallows.""         : || [C.5] THIRD_TX+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_LANDMARKS_ADDRESSES_H */
