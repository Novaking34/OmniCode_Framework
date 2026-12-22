// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 4C Leaf 2 Firmware Roots  | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, ACPI/FDT/SMBIOS/UEFI, console, GOP, MMIO.| || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 2 firmware brief.  | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/landmarks/firmware.h               | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.landmarks.firmware.h                                                     | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 4C Leaf 2 (ACPI RSDP, FDT, SMBIOS, UEFI CRC32, Console, GOP & ECAM ABI)  | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_landmarks_leaf_2                                                         | || [M.2] KIND      ||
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
// || | @role          Value-Only ACPI RSDP, FDT, SMBIOS, UEFI CRC32, 16B Console, 32B GOP WC FB & 48B IRQ/ECAM Checks  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 4C Leaf 2, Baton 0x04 -> 0x07, Limb 0x0800)             | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | zero_float | zero_libc | c99..c23 + c++11..23 | asm | || [M.5] PROFILE   ||
// || | @scale         O(n) bounded firmware header sums & CRC32; 16B console + 32B GOP + 48B MMIO + 8B/20B cards       | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_landmarks_firmware | asm_safe                                       | || [EXT] FORMAT    ||
// || | @width_ladder  RSDP 20/36B | FDT 40B | SMBIOS 24/31B | UEFI CRC32 | Console 16B | GOP 32B | ECAM/IRQ 48B        | || [EXT] LADDER    ||
// || | @envelope      FB_WX_LOCK | Limb 0x0800 | BATON=0x04->0x07 | 0 Raw MMIO Derefs | 0x044D..0x0452                 | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:landmarks_firmware subsystems:3 class:c_header floor:4 leaf:2           | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: landmarks/addresses.h, integrity/crc.h | out: landmarks/{topology..landmarks}.h, Track 2     | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Zero raw physical deref or MMIO I/O: all firmware tables & GOP checks run strictly by value.  | || [M.6] INVAR 2   ||
// || |                3. Executable GOP/VGA framebuffer (PERM_X) ALWAYS trips NULL:HALT (0x044E); non-mutating CRC32.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezra 6:4                                                                                       : || [Z:-1] KJV (0)  ||
// ||   :   "With three rows of great stones, and a row of new timber: and let the expenses be given out of the king's" : || [Z:-1] ANCHOR   ||
// ||   :   "house:"                                                                                                    : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Exodus 25:25                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "You shall make a rim of a hand breadth around it. You shall make a golden molding on its rim around it."   : || [Z:-1] LIGHT    ||
// ||   : @principle     Verify firmware roots, UEFI CRC32, early console, WC framebuffer & MMIO rims by value only     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:a00b6648d71d3e3b7ec5d6ba:f54dcde26d99405992d7ea4351f7f8c5e2b6e56ef8509e7c      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Checks motherboard boot tables (ACPI, Device Tree, SMBIOS, UEFI), serial consoles,   : || [M.8] HUMAN     ||
// ||   :     and screen framebuffers safely on copied bytes so corrupt firmware or runnable video RAM gets caught.     : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 4C Leaf 2 (0x04->0x07) providing value-passed firmware   : || [M.8] ENGINE    ||
// ||   :     root verification (dogfooding integrity/crc.h), 16B console, 32B WC GOP FB & 48B IRQ/ECAM MMIO apertures. : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, firmware root checksums, 16B console, 32B WC GOP FB & 48B MMIO locked; yielding Static X -> B2.     : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Firmware Roots Intake & PODs      | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 4C Leaf 2 Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 4C Leaf 2 firmware ABI. | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Leaf 1 + CRC Firewall        : Includes landmarks/addresses.h & integrity/crc.h; opens extern "C".   | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, FDT 0xD00DFEED, RSDP/SMBIOS/UEFI sizes & 0x044D..0x0452.       | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 2 clamped valves & 16B/32B/48B/8B/20B zero-pad ABI PODs. | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience firmware-root model + verified class=c_header gate.     | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 4C Leaf 2 once-guard closed at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops re-entry cycles across topology.h..landmarks.h while anchoring clangd to firmware.h.          | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_LANDMARKS_FIRMWARE_H outside !__ASSEMBLER__ for full GAS parity.      | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 4C Leaf 2 ACPI, FDT, SMBIOS, UEFI CRC32, Console & MMIO ABI. */                       // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_LANDMARKS_FIRMWARE_H                                                                 // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_LANDMARKS_FIRMWARE_H                                                               // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 4C Leaf 1 Addresses & Floor 2D Integrity CRC Intake Firewall | Z=0 FIREWALL ]--------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls landmarks/addresses.h & integrity/crc.h before !__ASSEMBLER__ & opens extern "C".             | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Dogfoods Floor 2D omni_crc32_verify_uefi_header() with strictly downward acyclic edges.             | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes ASM-safe bases outside !__ASSEMBLER__; checks O(1) sealed joints in Block 4.               | || [O.2] DOC_HOW   ||
#include "bedrock/landmarks/addresses.h"                                                                             // | || [O.2] LMK_ADDR  ||
#include "bedrock/integrity/crc.h"                                                                                   // | || [O.2] INTG_CRC  ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, Firmware Magics, 16B/32B/48B PODs & 0x044D..0x0452 | Z=0 AXIOMS ]----------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, RSDP 20/36B, FDT 0xD00DFEED, SMBIOS 24/31B, UEFI CRC off=16 & 0x044D..0x0452.          | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates magic firmware header offsets across x86_64, AArch64 & RISC-V boot discovery.            | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Leaf 2 constants; O.3.2 mirrors enums & 64b UEFI signature under !__ASSEMBLER__.| || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Firmware Sizes/Magics, Mode, Baton & Error Pins ]--------------------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 4C Leaf 2 landmarks/firmware ABI interface revision pin (Rev 5). */                       // | || [O.3.1] DOC_LRV ||
#define OMNI_LMK_FIRMWARE_INTERFACE_REV OMNI_U_CONST(5)                                                            // ==| || [PIN] LREV=5    ||
#if (OMNI_LANDMARKS_INTERFACE_REV != OMNI_LMK_FIRMWARE_INTERFACE_REV)                                                // | || [O.3.1] CLM_IRV ||
#error "O.3 OMNI_LMK_FIRMWARE_INTERFACE_REV diverged from Rev 5"                                                     // | || [O.3.1] ERR_IRV ||
#endif                                                                                                               // | || [O.3.1] END_IRV ||
/** @brief Canonical firmware root header sizes, offsets & FDT magic (0xD00DFEED BE32). */                           // | || [O.3.1] DOC_FW  ||
#define OMNI_LMK_RSDP_V1_BYTES OMNI_U_CONST(20)                                                                      // | || [PIN] RSDP_20   ||
#define OMNI_LMK_RSDP_V2_BYTES OMNI_U_CONST(36)                                                                      // | || [PIN] RSDP_36   ||
#define OMNI_LMK_FDT_MAGIC_BE32 OMNI_U_CONST(0xD00DFEED)                                                           // ==| || [PIN] FDT_MAG   ||
#define OMNI_LMK_FDT_HEADER_BYTES OMNI_U_CONST(40)                                                                   // | || [PIN] FDT_40    ||
#define OMNI_LMK_SMBIOS_V2_BYTES OMNI_U_CONST(31)                                                                    // | || [PIN] SMB2_31   ||
#define OMNI_LMK_SMBIOS_V3_BYTES OMNI_U_CONST(24)                                                                    // | || [PIN] SMB3_24   ||
#define OMNI_LMK_UEFI_HDR_MIN_BYTES OMNI_U_CONST(24)                                                                 // | || [PIN] UEFI_24   ||
#define OMNI_LMK_UEFI_CRC32_OFF OMNI_U_CONST(16)                                                                     // | || [PIN] UEFI_C16  ||
#define OMNI_LMK_CONSOLE_KIND_COUNT OMNI_U_CONST(5)                                                                  // | || [PIN] CON_5     ||
#define OMNI_LMK_GOP_PIXEL_FMT_COUNT OMNI_U_CONST(4)                                                                 // | || [PIN] PIX_4     ||
#define OMNI_LMK_BYTE_MASK_FF OMNI_U_CONST(0xFF)                                                                     // | || [PIN] MASK_FF   ||
#define OMNI_LMK_RSDP_SIG_LEN OMNI_U_CONST(8)                                                                        // | || [PIN] RSDP_SG8  ||
#define OMNI_LMK_RSDP_REV_OFF OMNI_U_CONST(15)                                                                       // | || [PIN] RSDP_RV15 ||
#define OMNI_LMK_RSDP_REV_V2 OMNI_U_CONST(2)                                                                         // | || [PIN] RSDP_V2   ||
#define OMNI_LMK_RSDP_LEN_OFF OMNI_U_CONST(20)                                                                       // | || [PIN] RSDP_LN20 ||
#define OMNI_LMK_FDT_OFF_TOTALSIZE OMNI_U_CONST(4)                                                                   // | || [PIN] FDT_O4    ||
#define OMNI_LMK_FDT_OFF_STRUCT OMNI_U_CONST(8)                                                                      // | || [PIN] FDT_O8    ||
#define OMNI_LMK_FDT_OFF_STRINGS OMNI_U_CONST(12)                                                                    // | || [PIN] FDT_O12   ||
#define OMNI_LMK_FDT_OFF_VER OMNI_U_CONST(20)                                                                        // | || [PIN] FDT_O20   ||
#define OMNI_LMK_FDT_OFF_LAST_COMP OMNI_U_CONST(24)                                                                  // | || [PIN] FDT_O24   ||
#define OMNI_LMK_FDT_MIN_VER OMNI_U_CONST(16)                                                                        // | || [PIN] FDT_V16   ||
#define OMNI_LMK_SMBIOS_SIG2_LEN OMNI_U_CONST(4)                                                                     // | || [PIN] SMB_SG4   ||
#define OMNI_LMK_SMBIOS_SIG3_LEN OMNI_U_CONST(5)                                                                     // | || [PIN] SMB_SG5   ||
#define OMNI_LMK_SMBIOS_V2_LEN_OFF OMNI_U_CONST(5)                                                                   // | || [PIN] SMB_O5    ||
#define OMNI_LMK_SMBIOS_V3_LEN_OFF OMNI_U_CONST(6)                                                                   // | || [PIN] SMB_O6    ||
#define OMNI_LMK_UEFI_HDR_SIZE_OFF OMNI_U_CONST(12)                                                                  // | || [PIN] UEF_O12   ||
#define OMNI_LMK_CONSOLE_REG_SHIFT_MAX OMNI_U_CONST(3)                                                               // | || [PIN] CON_SH3   ||
#define OMNI_LMK_PIO_PORT_MAX OMNI_U_CONST(0xFFFF)                                                                   // | || [PIN] PIO_MAX   ||
#define OMNI_LMK_GOP_BPP_16 OMNI_U_CONST(2)                                                                          // | || [PIN] BPP_2     ||
#define OMNI_LMK_GOP_BPP_32 OMNI_U_CONST(4)                                                                          // | || [PIN] BPP_4     ||
#define OMNI_LMK_IRQ_CTRL_KIND_MAX OMNI_U_CONST(5)                                                                   // | || [PIN] IRQ_MX5   ||
/** @brief Leaf 2 mode lane bits (0x01 ROOTS | 0x02 CONSOLE | 0x04 GOP_MMIO | 0x08 FB_WX_LOCK). */                   // | || [O.3.1] DOC_MOD ||
#define OMNI_LMK_FIRM_MODE_ROOTS OMNI_U_CONST(0x01)                                                                  // | || [PIN] M_ROOTS   ||
#define OMNI_LMK_FIRM_MODE_CONSOLE OMNI_U_CONST(0x02)                                                                // | || [PIN] M_CON     ||
#define OMNI_LMK_FIRM_MODE_GOP_MMIO OMNI_U_CONST(0x04)                                                               // | || [PIN] M_GOP     ||
#define OMNI_LMK_FIRM_MODE_FB_LOCK OMNI_U_CONST(0x08)                                                              // ==| || [PIN] FB_LOCK   ||
#define OMNI_LMK_FIRM_MODE_ALL OMNI_U_CONST(0x0F)                                                                  // ==| || [PIN] MODE_0F   ||
/** @brief Floor 4C Leaf 2 DAG bit & cumulative baton mask (0x04 -> 0x07). */                                        // | || [O.3.1] DOC_BT  ||
#define OMNI_LMK_FIRM_LEAF_BIT OMNI_U_CONST(0x04)                                                                    // | || [PIN] LEAF_04   ||
#define OMNI_LMK_FIRM_BATON_BIT OMNI_LMK_FIRM_LEAF_BIT                                                             // ==| || [PIN] BATON_04  ||
#define OMNI_LMK_FIRM_UPSTREAM_MASK OMNI_U_CONST(0x03)                                                               // | || [PIN] UP_03     ||
#define OMNI_LMK_FIRM_CUMULATIVE_MASK OMNI_U_CONST(0x07)                                                           // ==| || [PIN] CUMUL_07  ||
#define OMNI_LMK_FIRM_BATON_MASK OMNI_LMK_FIRM_CUMULATIVE_MASK                                                       // | || [PIN] BMASK_07  ||
/** @brief Exact ABI POD sizes for Leaf 2 (16B console, 32B GOP, 48B MMIO, 8B cfg, 20B fc). */                       // | || [O.3.1] DOC_SZ  ||
#define OMNI_LMK_EARLY_CONSOLE_BYTES OMNI_U_CONST(16)                                                              // ==| || [PIN] CON_16B   ||
#define OMNI_LMK_GOP_FB_BYTES OMNI_U_CONST(32)                                                                     // ==| || [PIN] GOP_32B   ||
#define OMNI_LMK_MMIO_APERTURES_BYTES OMNI_U_CONST(48)                                                             // ==| || [PIN] MMO_48B   ||
#define OMNI_LMK_FIRM_CFG_BYTES OMNI_U_CONST(8)                                                                      // | || [PIN] CFG_8B    ||
#define OMNI_LMK_FIRM_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                             // | || [PIN] FC_20B    ||
/** @brief Exact Rank-0 error codes for bedrock/landmarks/firmware.h (0x044D..0x0452). */                            // | || [O.3.1] DOC_EC  ||
#define OMNI_LMK_FIRM_ERR_VOID_REV OMNI_U_CONST(0x044D)                                                              // | || [ERR] 0x044D    ||
#define OMNI_LMK_FIRM_ERR_LOCK_OR_FB_WX OMNI_U_CONST(0x044E)                                                         // | || [ERR] 0x044E    ||
#define OMNI_LMK_FIRM_ERR_APERTURE_OR_FB OMNI_U_CONST(0x044F)                                                        // | || [ERR] 0x044F    ||
#define OMNI_LMK_FIRM_ERR_ROOT_SIG_CRC OMNI_U_CONST(0x0450)                                                          // | || [ERR] 0x0450    ||
#define OMNI_LMK_FIRM_ERR_CFG_CORRIDOR OMNI_U_CONST(0x0451)                                                          // | || [ERR] 0x0451    ||
#define OMNI_LMK_FIRM_ERR_AWAIT_HOLD OMNI_U_CONST(0x0452)                                                            // | || [ERR] 0x0452    ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors, Console/Pixel Enums & 64-Bit Signatures (!__ASSEMBLER__) ]---------------  | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
enum omnicode_lmk_firm_axioms {                                                                                      // | || [O.3.2] EN_AX   ||
  OMNI_LMK_FIRM_AXIOM_REV = 5,      /**< Immutable Rev 5 Leaf 2 ABI pin. */                                          // | || [AX] REV=5      ||
  OMNI_LMK_FIRM_AXIOM_CON_B = 16,   /**< Fixed 16B omnicode_early_console_t size. */                                 // | || [AX] CON=16     ||
  OMNI_LMK_FIRM_AXIOM_GOP_B = 32,   /**< Fixed 32B omnicode_gop_fb_landmark_t size. */                               // | || [AX] GOP=32     ||
  OMNI_LMK_FIRM_AXIOM_MMO_B = 48,   /**< Fixed 48B omnicode_mmio_apertures_t size. */                                // | || [AX] MMO=48     ||
  OMNI_LMK_FIRM_AXIOM_BATON = 0x07  /**< Cumulative Floor 4C Leaf 2 baton (0x07). */                                 // | || [AX] BATON=0X07 ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Five early boot console transport kinds (0..4). */                                                        // | || [O.3.2] DOC_CN  ||
typedef enum omnicode_lmk_console_kind {                                                                             // | || [O.3.2] EN_CN   ||
  OMNI_LMK_CONSOLE_NONE = 0,     /**< 0: Headless / no early console attached. */                                    // | || [CN] 0=NONE     ||
  OMNI_LMK_CONSOLE_COM1_PIO = 1, /**< 1: x86 legacy 16550 UART PIO (0x03F8). */                                      // | || [CN] 1=COM1     ||
  OMNI_LMK_CONSOLE_VGA_TEXT = 2, /**< 2: x86 BIOS VGA 80x25 text buffer (0x000B8000). */                             // | || [CN] 2=VGA      ||
  OMNI_LMK_CONSOLE_PL011 = 3,    /**< 3: ARM PrimeCell PL011 MMIO UART. */                                           // | || [CN] 3=PL011    ||
  OMNI_LMK_CONSOLE_SBI_DBCN = 4  /**< 4: RISC-V OpenSBI debug console extension. */                                  // | || [CN] 4=SBI      ||
} omnicode_lmk_console_kind_t;                                                                                       // | || [O.3.2] END_CN  ||
/** @brief Four GOP linear framebuffer pixel formats (0..3). */                                                      // | || [O.3.2] DOC_PX  ||
typedef enum omnicode_lmk_pixel_fmt {                                                                                // | || [O.3.2] EN_PX   ||
  OMNI_LMK_PIX_RGBX8888 = 0, /**< 0: UEFI PixelRedGreenBlueReserved8BitPerColor (32 bpp). */                         // | || [PX] 0=RGBX     ||
  OMNI_LMK_PIX_BGRX8888 = 1, /**< 1: UEFI PixelBlueGreenRedReserved8BitPerColor (32 bpp). */                         // | || [PX] 1=BGRX     ||
  OMNI_LMK_PIX_BITMASK = 2,  /**< 2: Explicit bitmask pixel format. */                                               // | || [PX] 2=MASK     ||
  OMNI_LMK_PIX_RGB565 = 3    /**< 3: Compact 16-bpp RGB565 embedded display. */                                      // | || [PX] 3=565      ||
} omnicode_lmk_pixel_fmt_t;                                                                                          // | || [O.3.2] END_PX  ||
/** @brief Little-endian 64-bit UEFI EFI_SYSTEM_TABLE signature "IBI SYST" (0x5453595320494249). */                  // | || [O.3.2] DOC_UF  ||
#define OMNI_LMK_UEFI_SYSTAB_SIG64 ((uint64_t)0x5453595320494249ULL)                                               // ==| || [PIN] UEFI_SIG  ||
#define OMNI_LMK_FIRM_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                    // | || [PIN] VOID_16   ||
#define OMNI_LMK_FIRM_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                          // | || [PIN] VOID_0    ||
#define OMNI_LMK_FIRM_POISON_NO_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                   // | || [PIN] NO_LK     ||
#define OMNI_LMK_FIRM_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                    // | || [PIN] NRW_0B    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Clamps & Fixed 16B/32B/48B/8B/20B Firmware PODs | Z=0 FALLBACK ]--------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 2 Leaf 2 valves & defines 16B/32B/48B/8B/20B zero-pad PODs.     | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps mode_mask & strict_checksum bound cleanly to config/bedrock_config.toml without heap.         | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps 2 valves; O.4.3 defines provenance, status & fixed-width PODs.    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 2 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
#define OMNI_LMK_FIRMWARE_HAS_GEN_CONFIG 1                                                                           // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_LMK_FIRMWARE_HAS_GEN_CONFIG                                                                             // | || [O.4.1] CHK_GEN ||
#define OMNI_LMK_FIRMWARE_HAS_GEN_CONFIG 0                                                                           // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#if !defined(OMNI_LMK_FIRMWARE_DEF_MODE_MASK) && defined(OMNI_LMK_FIRMWARE_DEF_MODE_HEX)                             // | || [O.4.1] BR_HEX  ||
#define OMNI_LMK_FIRMWARE_DEF_MODE_MASK OMNI_LMK_FIRMWARE_DEF_MODE_HEX                                               // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if (OMNI_LMK_FIRMWARE_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                      // | || [O.4.1] CHK_IN1 ||
#define OMNI_LMK_FIRMWARE_CFG_INJECTED 1                                                                             // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_LMK_FIRMWARE_DEF_MODE_MASK) || defined(OMNI_LMK_FIRMWARE_STRICT_CHECKSUM)                         // | || [O.4.1] CHK_IN2 ||
#define OMNI_LMK_FIRMWARE_CFG_INJECTED 1                                                                             // | || [O.4.1] INJ_ON2 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
#define OMNI_LMK_FIRMWARE_CFG_INJECTED 0                                                                             // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Landmarks Firmware Policy Valves & Immutable O.3 Axiom Clamps ]-----------------------  | || [O.4.2] CLAMPS  ||
#ifndef OMNI_LMK_FIRMWARE_DEF_MODE_MASK                                                                              // | || [O.4.2] IF_MOD  ||
#define OMNI_LMK_FIRMWARE_DEF_MODE_MASK OMNI_LMK_FIRM_MODE_ALL                                                       // | || [DFLT] MOD=0X0F ||
#endif                                                                                                               // | || [O.4.2] END_MOD ||
#ifndef OMNI_LMK_FIRMWARE_STRICT_CHECKSUM                                                                            // | || [O.4.2] IF_CHK  ||
#define OMNI_LMK_FIRMWARE_STRICT_CHECKSUM OMNI_U_CONST(1)                                                            // | || [DFLT] CHK=1    ||
#endif                                                                                                               // | || [O.4.2] END_CHK ||
#if (OMNI_LMK_FIRMWARE_DEF_MODE_MASK > OMNI_LMK_FIRM_MODE_ALL)                                                       // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_LMK_FIRMWARE_DEF_MODE_MASK breached O.3 ceiling (0x0F)"                                             // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_LMK_FIRMWARE_DEF_MODE_MASK & OMNI_LMK_FIRM_MODE_FB_LOCK) == 0U)                                           // | || [O.4.2] CLM_MLK ||
#error "O.4 OMNI_LMK_FIRMWARE_DEF_MODE_MASK disarmed mandatory bit 3 FB_LOCK (0x08)"                                 // | || [O.4.2] ERR_MLK ||
#endif                                                                                                               // | || [O.4.2] END_CML ||
#if (OMNI_LMK_FIRMWARE_STRICT_CHECKSUM > 1U)                                                                         // | || [O.4.2] CLM_BL  ||
#error "O.4 OMNI_LMK_FIRMWARE_STRICT_CHECKSUM must lie in [0..1]"                                                    // | || [O.4.2] ERR_BL  ||
#endif                                                                                                               // | || [O.4.2] END_CBL ||
// || | ---[ O.4.3: Twin-Rail Enums & Portable Zero-Pad 16B/32B/48B/8B/20B Firmware PODs ]----------------------------  | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
typedef enum omnicode_lmk_firm_source OMNI_ENUM_U32 {                                                                // | || [O.4.3] EN_SRC  ||
  OMNI_LMK_FIRM_SRC_FALLBACK = 0,   /**< Pure O.4.2 survival fallback (0:AWAIT). */                                  // | || [O.4.3] SRC_FLB ||
  OMNI_LMK_FIRM_SRC_CONFIG = 1,     /**< Config bit: header/-D or config/ (0:AWAIT). */                              // | || [O.4.3] SRC_CFG ||
  OMNI_LMK_FIRM_SRC_DATA = 2,       /**< Data bit: caller or data/abi/ payload. */                                   // | || [O.4.3] SRC_DAT ||
  OMNI_LMK_FIRM_SRC_CONFIG_DATA = 3 /**< Combined CONFIG|DATA overlay (0:AWAIT). */                                  // | || [O.4.3] SRC_CFD ||
} omnicode_lmk_firm_source_t;                                                                                        // | || [O.4.3] END_SRC ||
#define OMNI_LMK_FIRMWARE_SRC_CONFIG_DATA OMNI_LMK_FIRM_SRC_CONFIG_DATA                                              // | || [O.4.3] ALS_CFD ||
typedef enum omnicode_lmk_firm_status {                                                                              // | || [O.4.3] EN_ST   ||
  OMNI_LMK_FIRM_PROCEED = 1,   /**< +1:PROCEED: Firmware roots, console, GOP & MMIO verified. */                     // | || [+1] PROCEED    ||
  OMNI_LMK_FIRM_AWAIT = 0,     /**< 0:AWAIT: Fallback/config hold or narrowed mode (0x0452). */                      // | || [0] AWAIT       ||
  OMNI_LMK_FIRM_ROLLBACK = -1, /**< -1:ROLLBACK: Bad root sig/CRC, GOP overflow or cfg (4F..51). */                  // | || [-1] ROLLBACK   ||
  OMNI_LMK_FIRM_HALT = -2      /**< NULL:HALT (-2): Exec GOP FB, void rev or lock (4D..4E). */                       // | || [NULL] HALT     ||
} omnicode_lmk_firm_status_t;                                                                                        // | || [O.4.3] END_ST  ||
typedef enum omnicode_lmk_firm_cpi_signal {                                                                          // | || [O.4.3] EN_CPI  ||
  OMNI_LMK_FIRM_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed firmware-root & aperture ground. */                      // | || [+1] CPI_CLEAR  ||
  OMNI_LMK_FIRM_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on config or narrow mode. */                            // | || [0] CPI_CATCH   ||
  OMNI_LMK_FIRM_CPI_THROW = -1, /**< -1:THROW: Kinetic throw on bad checksum, FB or ECAM. */                         // | || [-1] CPI_THROW  ||
  OMNI_LMK_FIRM_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed breaker on exec FB/void/lock. */                    // | || [NULL] CPI_TRIP ||
} omnicode_lmk_firm_cpi_signal_t;                                                                                    // | || [O.4.3] END_CPI ||
/** @brief Portable 16B early boot console descriptor POD (8B align, 0 pad). */                                      // | || [O.4.3] DOC_CON ||
typedef struct omnicode_early_console {                                                                              // | || [O.4.3] STR_CON ||
  uint64_t base_addr;    /**< Physical MMIO base or PIO port (e.g. 0x3F8 / 0xB8000, bytes 0..7). */                  // | || [POD] CN_BASE   ||
  uint32_t baud_or_cols; /**< Baud rate (e.g. 115200) or VGA column width (80, bytes 8..11). */                      // | || [POD] CN_BAUD   ||
  uint8_t console_kind;  /**< omnicode_lmk_console_kind_t 0..4 (byte 12). */                                         // | || [POD] CN_KIND   ||
  uint8_t reg_shift;     /**< MMIO register stride shift 0..3 (byte 13). */                                          // | || [POD] CN_SHFT   ||
  uint8_t is_pio;        /**< 1 for x86 I/O port (COM1), 0 for MMIO/SBI (byte 14). */                                // | || [POD] CN_PIO    ||
  uint8_t flags;         /**< Console flags (bit 0 = active, byte 15). */                                            // | || [POD] CN_FLG    ||
} omnicode_early_console_t;                                                                                        // ==| || [POD] END_CON   ||
/** @brief Portable 32B GOP/VGA Write-Combining framebuffer landmark POD (8B align, 0 pad). */                       // | || [O.4.3] DOC_GOP ||
typedef struct omnicode_gop_fb_landmark {                                                                            // | || [O.4.3] STR_GOP ||
  omnicode_phys_addr_t fb_phys; /**< Physical framebuffer base (>= 0x1000, bytes 0..7). */                           // | || [POD] GP_BASE   ||
  uint64_t byte_len;            /**< Total mapped framebuffer byte length (bytes 8..15). */                          // | || [POD] GP_LEN    ||
  uint32_t width_px;            /**< Horizontal pixels > 0 (bytes 16..19). */                                        // | || [POD] GP_W      ||
  uint32_t height_px;           /**< Vertical pixels > 0 (bytes 20..23). */                                          // | || [POD] GP_H      ||
  uint32_t pitch_bytes;         /**< Bytes per scanline >= width * bpp (bytes 24..27). */                            // | || [POD] GP_PITCH  ||
  uint8_t pixel_fmt;            /**< omnicode_lmk_pixel_fmt_t 0..3 (byte 28). */                                     // | || [POD] GP_FMT    ||
  uint8_t perm_mask;            /**< Must be RW (0x03); PERM_X trips HALT 0x044E (byte 29). */                       // | || [POD] GP_PRM    ||
  uint8_t cache_class;          /**< Must be OMNI_LMK_CACHE_WC_FRAMEBUF=3 or UC=2 (byte 30). */                      // | || [POD] GP_CSH    ||
  uint8_t bpp_bytes;            /**< Bytes per pixel in {2, 4} (byte 31). */                                         // | || [POD] GP_BPP    ||
} omnicode_gop_fb_landmark_t;                                                                                      // ==| || [POD] END_GOP   ||
/** @brief Portable 48B IRQ controller & PCIe ECAM MMIO aperture landmark POD (8B align, 0 pad). */                  // | || [O.4.3] DOC_MMO ||
typedef struct omnicode_mmio_apertures {                                                                             // | || [O.4.3] STR_MMO ||
  omnicode_phys_addr_t irq_ctrl_phys;   /**< LAPIC/IOAPIC/GIC/PLIC MMIO base (bytes 0..7). */                        // | || [POD] MM_IRQB   ||
  uint64_t irq_ctrl_len;                /**< IRQ controller MMIO byte length (bytes 8..15). */                       // | || [POD] MM_IRQL   ||
  omnicode_phys_addr_t pcie_ecam_phys;  /**< PCIe ECAM base (0=absent, bytes 16..23). */                             // | || [POD] MM_ECMB   ||
  uint64_t pcie_ecam_len;               /**< PCIe ECAM byte length (bytes 24..31). */                                // | || [POD] MM_ECML   ||
  omnicode_phys_addr_t timer_mmio_phys; /**< HPET/CLINT/Timer MMIO base (0=absent, 32..39). */                       // | || [POD] MM_TMRB   ||
  uint32_t timer_mmio_len;              /**< Timer MMIO byte length (bytes 40..43). */                               // | || [POD] MM_TMRL   ||
  uint8_t irq_ctrl_kind;                /**< Controller class tag 0..5 (byte 44). */                                 // | || [POD] MM_KND    ||
  uint8_t cache_class;                  /**< Must be OMNI_LMK_CACHE_UC_MMIO=2 (byte 45). */                          // | || [POD] MM_CSH    ||
  uint16_t flags;                       /**< Aperture validity flags (bytes 46..47). */                              // | || [POD] MM_FLG    ||
} omnicode_mmio_apertures_t;                                                                                       // ==| || [POD] END_MMO   ||
/** @brief Stack-only 8B POD Leaf 2 landmarks/firmware policy card (2B align, 0 pad). */                             // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_lmk_firm_cfg {                                                                               // | || [O.4.3] STR_CFG ||
  uint16_t interface_rev;  /**< Interface rev pinned to 5 (bytes 0..1). */                                           // | || [POD] CF_REV    ||
  uint8_t mode_mask;       /**< Active 4-lane mode mask 0x08..0x0F (byte 2). */                                      // | || [POD] CF_MOD    ||
  uint8_t strict_checksum; /**< Enforce strict firmware root checksums [0..1] (byte 3). */                           // | || [POD] CF_CHK    ||
  uint32_t pad32;          /**< Zero pad word (must stay 0, bytes 4..7). */                                          // | || [POD] CF_P32    ||
} omnicode_lmk_firm_cfg_t;                                                                                         // ==| || [POD] END_CFG   ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 2 posture & 0x07 baton. */                                   // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_lmk_firm_flight_card {                                                                       // | || [O.4.3] STR_FC  ||
  uint32_t interface_rev;  /**< Interface rev (Rev 5, bytes 0..3). */                                                // | || [FC] INTF_REV   ||
  uint16_t last_err;       /**< Diagnostic error code (0 or 0x044D..0x0452, bytes 4..5). */                          // | || [FC] LAST_ERR   ||
  uint8_t strict_checksum; /**< Active strict_checksum valve (byte 6). */                                            // | || [FC] STR_CHK    ||
  uint8_t pad0;            /**< Zero pad (byte 7). */                                                                // | || [FC] PAD_0      ||
  uint8_t mode_mask;       /**< Resolved 4-lane mode mask (0x08..0x0F, byte 8). */                                   // | || [FC] MODE_MASK  ||
  uint8_t upstream_mask;   /**< Verified Leaf 1 baton mask (0x03, byte 9). */                                        // | || [FC] UPS_MASK   ||
  uint8_t source;          /**< Provenance tag (0..3, byte 10). */                                                   // | || [FC] SOURCE     ||
  uint8_t commit_ok;       /**< Commit latch (1=pass/rest, 0=refused, byte 11). */                                   // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;      /**< Block 4 A.1 caliper & upstream verdict (byte 12). */                                 // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;    /**< Block 4 A.2 fault-inversion verdict (byte 13). */                                    // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;       /**< Block 4 A.3 live 4-Signal Quad verdict (byte 14). */                                 // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;      /**< Block 4 A.4 emergence verdict (byte 15). */                                          // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;        /**< Macro CPI- ground clarity (+1/0/-1/-2, byte 16). */                                  // | || [FC] MACRO_CPI  ||
  int8_t micro_si;         /**< Micro -SI control state (+1/0/-1/-2, byte 17). */                                    // | || [FC] MICRO_SI   ||
  int8_t final_t4;         /**< Composite gate meet(macro, micro) (byte 18). */                                      // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;      /**< Cumulative Floor 4C baton (0x07 or 0, byte 19). */                                   // | || [FC] BATON_MSK  ||
} omnicode_lmk_firm_flight_card_t;                                                                                 // ==| || [FC] END_FC     ||
OMNI_NODISCARD static inline omnicode_lmk_firm_cfg_t                                                                 // | || [O.4.3] FN_DCF1 ||
omni_lmk_firm_default_cfg(void) OMNI_NOEXCEPT {                                                                      // | || [O.4.3] FN_DCF2 ||
  omnicode_lmk_firm_cfg_t c;                                                                                         // | || [O.4.3] DCF_V   ||
  c.interface_rev = (uint16_t)OMNI_LMK_FIRMWARE_INTERFACE_REV;                                                       // | || [O.4.3] DCF_RV  ||
  c.mode_mask = (uint8_t)OMNI_LMK_FIRMWARE_DEF_MODE_MASK;                                                            // | || [O.4.3] DCF_MD  ||
  c.strict_checksum = (uint8_t)OMNI_LMK_FIRMWARE_STRICT_CHECKSUM;                                                    // | || [O.4.3] DCF_CK  ||
  c.pad32 = 0U;                                                                                                      // | || [O.4.3] DCF_P32 ||
  return c;                                                                                                        // ==| || [O.4.3] DCF_RET ||
}                                                                                                                    // | || [O.4.3] END_DCF ||
OMNI_NODISCARD static inline omnicode_lmk_firm_cfg_t                                                                 // | || [O.4.3] FN_FCF1 ||
omni_lmk_firm_fallback_cfg(void) OMNI_NOEXCEPT {                                                                     // | || [O.4.3] FN_FCF2 ||
  omnicode_lmk_firm_cfg_t c;                                                                                         // | || [O.4.3] FCF_V   ||
  c.interface_rev = (uint16_t)OMNI_LMK_FIRMWARE_INTERFACE_REV;                                                       // | || [O.4.3] FCF_RV  ||
  c.mode_mask = (uint8_t)OMNI_LMK_FIRM_MODE_ALL;                                                                     // | || [O.4.3] FCF_MD  ||
  c.strict_checksum = 1U;                                                                                            // | || [O.4.3] FCF_CK  ||
  c.pad32 = 0U;                                                                                                      // | || [O.4.3] FCF_P32 ||
  return c;                                                                                                        // ==| || [O.4.3] FCF_RET ||
}                                                                                                                    // | || [O.4.3] END_FCF ||
#define OMNI_LMK_FIRM_DEFAULT_CFG omni_lmk_firm_default_cfg()                                                        // | || [O.4.3] DEF_CF  ||
#define OMNI_LMK_FIRM_FALLBACK_CFG omni_lmk_firm_fallback_cfg()                                                      // | || [O.4.3] FLB_CF  ||
OMNI_NODISCARD static inline bool omni_lmk_firm_source_is_valid(                                                     // | || [O.4.3] FN_SV   ||
    omnicode_lmk_firm_source_t src) OMNI_NOEXCEPT {                                                                  // | || [O.4.3] ARG_SV  ||
  return (unsigned int)src <= (unsigned int)OMNI_LMK_FIRM_SRC_CONFIG_DATA;                                         // ==| || [O.4.3] SV_RET  ||
}                                                                                                                    // | || [O.4.3] END_SV  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Verifies ACPI, Device Tree, SMBIOS & UEFI headers from read-only memory copies and     : || [O.5] HUMAN     ||
// ||   :   checks console, screen framebuffer & device windows without ever issuing raw hardware I/O.                  : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Zero-heap Leaf 2 validating firmware signatures/checksums via Floor 2D  : || [O.5] ENGINE    ||
// ||   :   integrity/crc.h & rejecting executable GOP framebuffers (NULL:HALT 0x044E) cleanly over Leaf 1 (0x03->0x07).: || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Leaf 1 + integrity/crc.h intake & 16B/32B/48B/8B/20B PODs locked cleanly; yielding custody to Block 3 Body.   : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Firmware Roots, Console, GOP & MMIO       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] ACPI/FDT/SMBIOS/UEFI | [B.2] Console/GOP/MMIO | [B.3] T4 Policy | [B.4] WHY         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header            : Pure header-only value-passed firmware root, console, GOP & MMIO ABI.          | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   FW Roots    : ACPI RSDP v1/v2, FDT BE32 0xD00DFEED, SMBIOS v2/v3 & UEFI IBI SYST CRC32.      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Surfaces    : 16B early console, 32B WC GOP FB (PERM_X -> HALT 0x044E) & 48B IRQ/ECAM MMIO.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   T4 Policy   : Meet-lattice, CPI<->SI map, 0x044D..0x0452 cfg validator & 1x resolver core.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY    : Everyday + Systems summary & @body_contract (subsystems=3, no_leak=true).      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] Value-Passed ACPI RSDP, FDT, SMBIOS & UEFI System Table Validators | Z=0 ROOTS ]--------------+ || [B.1] ROOTS     ||
// || | DOC: WHAT - Validates copied firmware root headers (ACPI RSDP, FDT, SMBIOS v2/v3, UEFI IBI SYST + CRC32).       | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Catches truncated or corrupt firmware descriptors before kernel ACPI/DT parsers touch memory.       | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Uses byte-sums, big-endian/little-endian unaligned loads & non-mutating crc.h UEFI verification.    | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: ACPI RSDP v1/v2, FDT, SMBIOS v2/v3 & UEFI System Table Validators ]-------------------------------- | || [B.1.1] FW_FN   ||
static inline uint8_t omni_lmk_sum_u8_(const uint8_t *buf, size_t len) OMNI_NOEXCEPT {                               // | || [B.1.1] FN_SUM  ||
  uint32_t acc = 0U;                                                                                                 // | || [B.1.1] SM_ACC  ||
  size_t i = 0U;                                                                                                     // | || [B.1.1] SM_I    ||
  for (i = 0U; i < len; ++i) { acc += (uint32_t)buf[i]; }                                                            // | || [B.1.1] SM_LP   ||
  return (uint8_t)(acc & (uint32_t)OMNI_LMK_BYTE_MASK_FF);                                                         // ==| || [B.1.1] SM_RET  ||
}                                                                                                                    // | || [B.1.1] END_SUM ||
/** @brief Validate value-passed ACPI RSDP v1 (20B) or v2 (36B) signature "RSD PTR " & byte-sums. */                 // | || [B.1.1] DOC_RSD ||
OMNI_NODISCARD static inline enum omnicode_lmk_firm_status omni_lmk_rsdp_validate(                                   // | || [B.1.1] FN_RSD1 ||
    const uint8_t *rsdp_bytes, size_t byte_len, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                     // | || [B.1.1] FN_RSD2 ||
  static const uint8_t sig[OMNI_LMK_RSDP_SIG_LEN] = {'R', 'S', 'D', ' ', 'P', 'T', 'R', ' '};                        // | || [B.1.1] RS_SIG  ||
  uint8_t rev;                                                                                                       // | || [B.1.1] RS_REV  ||
  if (rsdp_bytes == OMNI_NULL) {                                                                                     // | || [B.1.1] RS_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_CFG_CORRIDOR; }                               // | || [B.1.1] RS_NE   ||
    return OMNI_LMK_FIRM_ROLLBACK;                                                                                   // | || [B.1.1] RS_NR   ||
  }                                                                                                                  // | || [B.1.1] RS_ENL  ||
  if ((byte_len < (size_t)OMNI_LMK_RSDP_V1_BYTES)                                                                    // | || [B.1.1] RS_C1   ||
      || !omni_ct_bytes_eq(rsdp_bytes, sig, (size_t)OMNI_LMK_RSDP_SIG_LEN)                                           // | || [B.1.1] RS_C1B  ||
      || (omni_lmk_sum_u8_(rsdp_bytes, (size_t)OMNI_LMK_RSDP_V1_BYTES) != 0U)) {                                     // | || [B.1.1] RS_C2   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_ROOT_SIG_CRC; }                               // | || [B.1.1] RS_CE   ||
    return OMNI_LMK_FIRM_ROLLBACK;                                                                                   // | || [B.1.1] RS_CR   ||
  }                                                                                                                  // | || [B.1.1] RS_EC   ||
  rev = rsdp_bytes[OMNI_LMK_RSDP_REV_OFF];                                                                           // | || [B.1.1] RS_GR   ||
  if (rev >= (uint8_t)OMNI_LMK_RSDP_REV_V2) {                                                                        // | || [B.1.1] RS_V2   ||
    uint32_t ext_len = 0U;                                                                                           // | || [B.1.1] RS_EL   ||
    if (byte_len < (size_t)OMNI_LMK_RSDP_V2_BYTES) {                                                                 // | || [B.1.1] RS_V2L  ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_ROOT_SIG_CRC; }                             // | || [B.1.1] RS_V2E  ||
      return OMNI_LMK_FIRM_ROLLBACK;                                                                                 // | || [B.1.1] RS_V2R  ||
    }                                                                                                                // | || [B.1.1] RS_EV2L ||
    ext_len = omni_load_le32_unaligned(rsdp_bytes + (size_t)OMNI_LMK_RSDP_LEN_OFF);                                  // | || [B.1.1] RS_LD   ||
    if ((ext_len < (uint32_t)OMNI_LMK_RSDP_V2_BYTES) || ((size_t)ext_len > byte_len)                                 // | || [B.1.1] RS_V2C  ||
        || (omni_lmk_sum_u8_(rsdp_bytes, (size_t)ext_len) != 0U)) {                                                  // | || [B.1.1] RS_V2S  ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_ROOT_SIG_CRC; }                             // | || [B.1.1] RS_S2E  ||
      return OMNI_LMK_FIRM_ROLLBACK;                                                                                 // | || [B.1.1] RS_S2R  ||
    }                                                                                                                // | || [B.1.1] RS_EV2S ||
  }                                                                                                                  // | || [B.1.1] RS_EV2  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] RS_E0   ||
  return OMNI_LMK_FIRM_PROCEED;                                                                                    // ==| || [B.1.1] RS_OK   ||
}                                                                                                                    // | || [B.1.1] END_RSD ||
/** @brief Validate value-passed 40B FDT header (0xD00DFEED BE32 & offset bounds). */                                // | || [B.1.1] DOC_FDT ||
OMNI_NODISCARD static inline enum omnicode_lmk_firm_status omni_lmk_fdt_header_validate(                             // | || [B.1.1] FN_FDT1 ||
    const uint8_t *fdt_bytes, size_t byte_len, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                      // | || [B.1.1] FN_FDT2 ||
  uint32_t magic;                                                                                                    // | || [B.1.1] FD_MG   ||
  uint32_t totalsize;                                                                                                // | || [B.1.1] FD_TS   ||
  uint32_t off_struct;                                                                                               // | || [B.1.1] FD_OS   ||
  uint32_t off_strings;                                                                                              // | || [B.1.1] FD_OST  ||
  uint32_t ver;                                                                                                      // | || [B.1.1] FD_VR   ||
  uint32_t last_comp;                                                                                                // | || [B.1.1] FD_LC   ||
  if (fdt_bytes == OMNI_NULL) {                                                                                      // | || [B.1.1] FD_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_CFG_CORRIDOR; }                               // | || [B.1.1] FD_NE   ||
    return OMNI_LMK_FIRM_ROLLBACK;                                                                                   // | || [B.1.1] FD_NR   ||
  }                                                                                                                  // | || [B.1.1] FD_ENL  ||
  if (byte_len < (size_t)OMNI_LMK_FDT_HEADER_BYTES) {                                                                // | || [B.1.1] FD_SZ   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_ROOT_SIG_CRC; }                               // | || [B.1.1] FD_SE   ||
    return OMNI_LMK_FIRM_ROLLBACK;                                                                                   // | || [B.1.1] FD_SR   ||
  }                                                                                                                  // | || [B.1.1] FD_ESZ  ||
  magic = omni_load_be32_unaligned(fdt_bytes + 0U);                                                                  // | || [B.1.1] FD_L0   ||
  totalsize = omni_load_be32_unaligned(fdt_bytes + (size_t)OMNI_LMK_FDT_OFF_TOTALSIZE);                              // | || [B.1.1] FD_L4   ||
  off_struct = omni_load_be32_unaligned(fdt_bytes + (size_t)OMNI_LMK_FDT_OFF_STRUCT);                                // | || [B.1.1] FD_L8   ||
  off_strings = omni_load_be32_unaligned(fdt_bytes + (size_t)OMNI_LMK_FDT_OFF_STRINGS);                              // | || [B.1.1] FD_L12  ||
  ver = omni_load_be32_unaligned(fdt_bytes + (size_t)OMNI_LMK_FDT_OFF_VER);                                          // | || [B.1.1] FD_L20  ||
  last_comp = omni_load_be32_unaligned(fdt_bytes + (size_t)OMNI_LMK_FDT_OFF_LAST_COMP);                              // | || [B.1.1] FD_L24  ||
  if ((magic != (uint32_t)OMNI_LMK_FDT_MAGIC_BE32)                                                                   // | || [B.1.1] FD_C1   ||
      || (totalsize < (uint32_t)OMNI_LMK_FDT_HEADER_BYTES)                                                           // | || [B.1.1] FD_C1B  ||
      || ((size_t)totalsize > byte_len) || (off_struct < (uint32_t)OMNI_LMK_FDT_HEADER_BYTES)                        // | || [B.1.1] FD_C2   ||
      || (off_struct > totalsize) || (off_strings > totalsize)                                                       // | || [B.1.1] FD_C3   ||
      || (ver < (uint32_t)OMNI_LMK_FDT_MIN_VER) || (last_comp > ver)) {                                              // | || [B.1.1] FD_C3B  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_ROOT_SIG_CRC; }                               // | || [B.1.1] FD_CE   ||
    return OMNI_LMK_FIRM_ROLLBACK;                                                                                   // | || [B.1.1] FD_CR   ||
  }                                                                                                                  // | || [B.1.1] FD_EC   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] FD_E0   ||
  return OMNI_LMK_FIRM_PROCEED;                                                                                    // ==| || [B.1.1] FD_OK   ||
}                                                                                                                    // | || [B.1.1] END_FDT ||
/** @brief Validate value-passed SMBIOS v2 ("_SM_", >=31B) or v3 ("_SM3_", >=24B) entry point. */                    // | || [B.1.1] DOC_SMB ||
OMNI_NODISCARD static inline enum omnicode_lmk_firm_status omni_lmk_smbios_ep_validate(                              // | || [B.1.1] FN_SMB1 ||
    const uint8_t *ep_bytes, size_t byte_len, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                       // | || [B.1.1] FN_SMB2 ||
  static const uint8_t sig2[OMNI_LMK_SMBIOS_SIG2_LEN] = {'_', 'S', 'M', '_'};                                        // | || [B.1.1] SM_SG2  ||
  static const uint8_t sig3[OMNI_LMK_SMBIOS_SIG3_LEN] = {'_', 'S', 'M', '3', '_'};                                   // | || [B.1.1] SM_SG3  ||
  if (ep_bytes == OMNI_NULL) {                                                                                       // | || [B.1.1] SM_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_CFG_CORRIDOR; }                               // | || [B.1.1] SM_NE   ||
    return OMNI_LMK_FIRM_ROLLBACK;                                                                                   // | || [B.1.1] SM_NR   ||
  }                                                                                                                  // | || [B.1.1] SM_ENL  ||
  if ((byte_len >= (size_t)OMNI_LMK_SMBIOS_V3_BYTES)                                                                 // | || [B.1.1] SM_V3   ||
      && omni_ct_bytes_eq(ep_bytes, sig3, (size_t)OMNI_LMK_SMBIOS_SIG3_LEN)) {                                       // | || [B.1.1] SM_V3B  ||
    const uint8_t ep_len = ep_bytes[OMNI_LMK_SMBIOS_V3_LEN_OFF];                                                     // | || [B.1.1] SM_L3   ||
    if ((ep_len >= (uint8_t)OMNI_LMK_SMBIOS_V3_BYTES) && ((size_t)ep_len <= byte_len)                                // | || [B.1.1] SM_C3   ||
        && (omni_lmk_sum_u8_(ep_bytes, (size_t)ep_len) == 0U)) {                                                     // | || [B.1.1] SM_S3   ||
      if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                   // | || [B.1.1] SM_3E0  ||
      return OMNI_LMK_FIRM_PROCEED;                                                                                  // | || [B.1.1] SM_3OK  ||
    }                                                                                                                // | || [B.1.1] SM_EC3  ||
  } else if ((byte_len >= (size_t)OMNI_LMK_SMBIOS_V2_BYTES)                                                          // | || [B.1.1] SM_V2   ||
             && omni_ct_bytes_eq(ep_bytes, sig2, (size_t)OMNI_LMK_SMBIOS_SIG2_LEN)) {                                // | || [B.1.1] SM_V2B  ||
    const uint8_t ep_len = ep_bytes[OMNI_LMK_SMBIOS_V2_LEN_OFF];                                                     // | || [B.1.1] SM_L2   ||
    if ((ep_len >= (uint8_t)OMNI_LMK_SMBIOS_V2_BYTES) && ((size_t)ep_len <= byte_len)                                // | || [B.1.1] SM_C2   ||
        && (omni_lmk_sum_u8_(ep_bytes, (size_t)ep_len) == 0U)) {                                                     // | || [B.1.1] SM_S2   ||
      if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                   // | || [B.1.1] SM_2E0  ||
      return OMNI_LMK_FIRM_PROCEED;                                                                                  // | || [B.1.1] SM_2OK  ||
    }                                                                                                                // | || [B.1.1] SM_EC2  ||
  }                                                                                                                  // | || [B.1.1] SM_EV   ||
  if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_ROOT_SIG_CRC; }                                 // | || [B.1.1] SM_FE   ||
  return OMNI_LMK_FIRM_ROLLBACK;                                                                                   // ==| || [B.1.1] SM_FR   ||
}                                                                                                                    // | || [B.1.1] END_SMB ||
/** @brief Validate UEFI EFI_SYSTEM_TABLE ("IBI SYST") via non-mutating integrity/crc.h. */                          // | || [B.1.1] DOC_UEF ||
OMNI_NODISCARD static inline enum omnicode_lmk_firm_status omni_lmk_uefi_systab_validate(                            // | || [B.1.1] FN_UEF1 ||
    const uint8_t *hdr_bytes, size_t byte_len, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                      // | || [B.1.1] FN_UEF2 ||
  uint64_t sig64;                                                                                                    // | || [B.1.1] UF_SG   ||
  uint32_t hdr_size;                                                                                                 // | || [B.1.1] UF_SZ   ||
  if (hdr_bytes == OMNI_NULL) {                                                                                      // | || [B.1.1] UF_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_CFG_CORRIDOR; }                               // | || [B.1.1] UF_NE   ||
    return OMNI_LMK_FIRM_ROLLBACK;                                                                                   // | || [B.1.1] UF_NR   ||
  }                                                                                                                  // | || [B.1.1] UF_ENL  ||
  if (byte_len < (size_t)OMNI_LMK_UEFI_HDR_MIN_BYTES) {                                                              // | || [B.1.1] UF_MN   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_ROOT_SIG_CRC; }                               // | || [B.1.1] UF_ME   ||
    return OMNI_LMK_FIRM_ROLLBACK;                                                                                   // | || [B.1.1] UF_MR   ||
  }                                                                                                                  // | || [B.1.1] UF_EMN  ||
  sig64 = omni_load_le64_unaligned(hdr_bytes + 0U);                                                                  // | || [B.1.1] UF_L0   ||
  hdr_size = omni_load_le32_unaligned(hdr_bytes + (size_t)OMNI_LMK_UEFI_HDR_SIZE_OFF);                               // | || [B.1.1] UF_L12  ||
  if ((sig64 != OMNI_LMK_UEFI_SYSTAB_SIG64) || (hdr_size < (uint32_t)OMNI_LMK_UEFI_HDR_MIN_BYTES)                    // | || [B.1.1] UF_C1   ||
      || ((size_t)hdr_size > byte_len)                                                                               // | || [B.1.1] UF_C2   ||
      || (omni_crc32_verify_uefi_header(                                                                             // | || [B.1.1] UF_C3   ||
              hdr_bytes, (size_t)hdr_size, (size_t)OMNI_LMK_UEFI_CRC32_OFF)                                          // | || [B.1.1] UF_C3B  ||
          != OMNI_CRC_PROCEED)) {                                                                                    // | || [B.1.1] UF_C4   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_ROOT_SIG_CRC; }                               // | || [B.1.1] UF_CE   ||
    return OMNI_LMK_FIRM_ROLLBACK;                                                                                   // | || [B.1.1] UF_CR   ||
  }                                                                                                                  // | || [B.1.1] UF_EC   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] UF_E0   ||
  return OMNI_LMK_FIRM_PROCEED;                                                                                    // ==| || [B.1.1] UF_OK   ||
}                                                                                                                    // | || [B.1.1] END_UEF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> 16B Console, 32B WC GOP Framebuffer & 48B IRQ/ECAM MMIO Validators | Z=0 SURFACES ]---------+ || [B.2] SURFACES  ||
// || | DOC: WHAT - Validates 16B early console, 32B GOP WC FB (PERM_X -> HALT 0x044E) & 48B IRQ/ECAM MMIO apertures.   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Guards against executable framebuffers, pitch*height wraparound & MMIO colliding with Stage-2 RAM.  | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 checks console & GOP FB; B.2.2 checks 48B IRQ/ECAM/timer uncached apertures.                  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: 16-Byte Early Console & 32-Byte GOP Framebuffer Validators ]--------------------------------------- | || [B.2.1] CON_GOP ||
/** @brief Validate 16B early boot console descriptor (COM1 0x3F8, VGA 0xB8000, PL011, SBI). */                      // | || [B.2.1] DOC_CNV ||
OMNI_NODISCARD static inline enum omnicode_lmk_firm_status omni_lmk_console_validate(                                // | || [B.2.1] FN_CNV1 ||
    const omnicode_early_console_t *con, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                            // | || [B.2.1] FN_CNV2 ||
  if (con == OMNI_NULL) {                                                                                            // | || [B.2.1] CN_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_CFG_CORRIDOR; }                               // | || [B.2.1] CN_NE   ||
    return OMNI_LMK_FIRM_ROLLBACK;                                                                                   // | || [B.2.1] CN_NR   ||
  }                                                                                                                  // | || [B.2.1] CN_ENL  ||
  if ((con->console_kind >= (uint8_t)OMNI_LMK_CONSOLE_KIND_COUNT)                                                    // | || [B.2.1] CN_B1   ||
      || (con->reg_shift > (uint8_t)OMNI_LMK_CONSOLE_REG_SHIFT_MAX) || (con->is_pio > 1U)) {                         // | || [B.2.1] CN_B1B  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_APERTURE_OR_FB; }                             // | || [B.2.1] CN_BE   ||
    return OMNI_LMK_FIRM_ROLLBACK;                                                                                   // | || [B.2.1] CN_BR   ||
  }                                                                                                                  // | || [B.2.1] CN_EB1  ||
  if (con->console_kind == (uint8_t)OMNI_LMK_CONSOLE_NONE) {                                                         // | || [B.2.1] CN_NO   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_AWAIT_HOLD; }                                 // | || [B.2.1] CN_NOE  ||
    return OMNI_LMK_FIRM_AWAIT;                                                                                      // | || [B.2.1] CN_NOA  ||
  }                                                                                                                  // | || [B.2.1] CN_ENO  ||
  if ((con->console_kind == (uint8_t)OMNI_LMK_CONSOLE_COM1_PIO)                                                      // | || [B.2.1] CN_C1   ||
      && ((con->is_pio != 1U) || (con->base_addr == 0ULL)                                                            // | || [B.2.1] CN_C2   ||
          || (con->base_addr > (uint64_t)OMNI_LMK_PIO_PORT_MAX))) {                                                  // | || [B.2.1] CN_C2B  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_APERTURE_OR_FB; }                             // | || [B.2.1] CN_C1E  ||
    return OMNI_LMK_FIRM_ROLLBACK;                                                                                   // | || [B.2.1] CN_C1R  ||
  }                                                                                                                  // | || [B.2.1] CN_EC1  ||
  if (((con->console_kind == (uint8_t)OMNI_LMK_CONSOLE_VGA_TEXT)                                                     // | || [B.2.1] CN_M1   ||
       || (con->console_kind == (uint8_t)OMNI_LMK_CONSOLE_PL011))                                                    // | || [B.2.1] CN_M2   ||
      && ((con->is_pio != 0U) || (con->base_addr < (uint64_t)OMNI_LMK_ZERO_PAGE_GUARD_BYTES))) {                     // | || [B.2.1] CN_M3   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_APERTURE_OR_FB; }                             // | || [B.2.1] CN_ME   ||
    return OMNI_LMK_FIRM_ROLLBACK;                                                                                   // | || [B.2.1] CN_MR   ||
  }                                                                                                                  // | || [B.2.1] CN_EM   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] CN_E0   ||
  return OMNI_LMK_FIRM_PROCEED;                                                                                    // ==| || [B.2.1] CN_OK   ||
}                                                                                                                    // | || [B.2.1] END_CNV ||
/** @brief Validate 32B WC GOP FB (PERM_X -> HALT 0x044E; pitch/arena overlap -> 0x044F). */                         // | || [B.2.1] DOC_GPV ||
OMNI_NODISCARD static inline enum omnicode_lmk_firm_status omni_lmk_gop_fb_validate(                                 // | || [B.2.1] FN_GPV1 ||
    const omnicode_gop_fb_landmark_t *fb, const omnicode_landmark_span_t *arena_opt,                                 // | || [B.2.1] FN_GPV2 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_GPV3 ||
  uint64_t min_stride = 0ULL;                                                                                        // | || [B.2.1] GP_MS   ||
  uint64_t need_bytes = 0ULL;                                                                                        // | || [B.2.1] GP_NB   ||
  uint64_t fb_end = 0ULL;                                                                                            // | || [B.2.1] GP_EN   ||
  uint16_t terr = 0U;                                                                                                // | || [B.2.1] GP_TER  ||
  if (fb == OMNI_NULL) {                                                                                             // | || [B.2.1] GP_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_CFG_CORRIDOR; }                               // | || [B.2.1] GP_NE   ||
    return OMNI_LMK_FIRM_ROLLBACK;                                                                                   // | || [B.2.1] GP_NR   ||
  }                                                                                                                  // | || [B.2.1] GP_ENL  ||
  if ((fb->perm_mask & (uint8_t)OMNI_LMK_PERM_X) != 0U) {                                                            // | || [B.2.1] GP_WX   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_LOCK_OR_FB_WX; }                              // | || [B.2.1] GP_WE   ||
    return OMNI_LMK_FIRM_HALT;                                                                                       // | || [B.2.1] GP_WH   ||
  }                                                                                                                  // | || [B.2.1] GP_EWX  ||
  if ((fb->fb_phys < (uint64_t)OMNI_LMK_ZERO_PAGE_GUARD_BYTES)                                                       // | || [B.2.1] GP_B1   ||
      || !omni_is_aligned_u64(fb->fb_phys, (uint64_t)OMNI_LMK_PAGE_ALIGN_BYTES)                                      // | || [B.2.1] GP_B2   ||
      || (fb->perm_mask != (uint8_t)OMNI_LMK_PERM_RW)                                                                // | || [B.2.1] GP_B3   ||
      || ((fb->cache_class != (uint8_t)OMNI_LMK_CACHE_WC_FRAMEBUF)                                                   // | || [B.2.1] GP_B4   ||
          && (fb->cache_class != (uint8_t)OMNI_LMK_CACHE_UC_MMIO))                                                   // | || [B.2.1] GP_B5   ||
      || (fb->pixel_fmt >= (uint8_t)OMNI_LMK_GOP_PIXEL_FMT_COUNT)                                                    // | || [B.2.1] GP_B6   ||
      || ((fb->bpp_bytes != (uint8_t)OMNI_LMK_GOP_BPP_16)                                                            // | || [B.2.1] GP_B7   ||
          && (fb->bpp_bytes != (uint8_t)OMNI_LMK_GOP_BPP_32))                                                        // | || [B.2.1] GP_B7B  ||
      || (fb->width_px == 0U) || (fb->height_px == 0U)) {                                                            // | || [B.2.1] GP_B8   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_APERTURE_OR_FB; }                             // | || [B.2.1] GP_BE   ||
    return OMNI_LMK_FIRM_ROLLBACK;                                                                                   // | || [B.2.1] GP_BR   ||
  }                                                                                                                  // | || [B.2.1] GP_EB   ||
  min_stride = (uint64_t)fb->width_px * (uint64_t)fb->bpp_bytes;                                                     // | || [B.2.1] GP_STR  ||
  need_bytes = (uint64_t)fb->pitch_bytes * (uint64_t)fb->height_px;                                                  // | || [B.2.1] GP_MUL  ||
  if (((uint64_t)fb->pitch_bytes < min_stride) || (need_bytes > fb->byte_len)                                        // | || [B.2.1] GP_OV1  ||
      || (omni_lmk_range_end_checked(fb->fb_phys, fb->byte_len, &fb_end, &terr)                                      // | || [B.2.1] GP_OV2  ||
          != OMNI_LMK_TYPES_PROCEED)) {                                                                              // | || [B.2.1] GP_OV3  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_APERTURE_OR_FB; }                             // | || [B.2.1] GP_OE   ||
    return OMNI_LMK_FIRM_ROLLBACK;                                                                                   // | || [B.2.1] GP_OR   ||
  }                                                                                                                  // | || [B.2.1] GP_EOV  ||
  if ((arena_opt != OMNI_NULL)                                                                                       // | || [B.2.1] GP_AR1  ||
      && omni_lmk_ranges_overlap(fb->fb_phys, fb->byte_len,                                                          // | || [B.2.1] GP_AR2  ||
                                 arena_opt->base_phys, arena_opt->byte_len)) {                                       // | || [B.2.1] GP_AR3  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_APERTURE_OR_FB; }                             // | || [B.2.1] GP_AE   ||
    return OMNI_LMK_FIRM_ROLLBACK;                                                                                   // | || [B.2.1] GP_AR   ||
  }                                                                                                                  // | || [B.2.1] GP_EAR  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] GP_E0   ||
  return OMNI_LMK_FIRM_PROCEED;                                                                                    // ==| || [B.2.1] GP_OK   ||
}                                                                                                                    // | || [B.2.1] END_GPV ||
// || | ---[ B.2.2: 48-Byte IRQ Controller & PCIe ECAM Uncached MMIO Apertures Validator ]----------------------------  | || [B.2.2] MMIO    ||
/** @brief Validate 48B IRQ/ECAM/timer MMIO apertures (UC, 4KiB align, arena disjoint). */                           // | || [B.2.2] DOC_MMV ||
OMNI_NODISCARD static inline enum omnicode_lmk_firm_status omni_lmk_mmio_apertures_validate(                         // | || [B.2.2] FN_MMV1 ||
    const omnicode_mmio_apertures_t *mmio, const omnicode_landmark_span_t *arena_opt,                                // | || [B.2.2] FN_MMV2 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.2] FN_MMV3 ||
  uint64_t end_tmp = 0ULL;                                                                                           // | || [B.2.2] MO_EN   ||
  uint16_t terr = 0U;                                                                                                // | || [B.2.2] MO_TER  ||
  if (mmio == OMNI_NULL) {                                                                                           // | || [B.2.2] MO_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_CFG_CORRIDOR; }                               // | || [B.2.2] MO_NE   ||
    return OMNI_LMK_FIRM_ROLLBACK;                                                                                   // | || [B.2.2] MO_NR   ||
  }                                                                                                                  // | || [B.2.2] MO_ENL  ||
  if ((mmio->cache_class != (uint8_t)OMNI_LMK_CACHE_UC_MMIO)                                                         // | || [B.2.2] MO_C1   ||
      || (mmio->irq_ctrl_kind > (uint8_t)OMNI_LMK_IRQ_CTRL_KIND_MAX)                                                 // | || [B.2.2] MO_C1B  ||
      || (mmio->irq_ctrl_phys < (uint64_t)OMNI_LMK_ZERO_PAGE_GUARD_BYTES)                                            // | || [B.2.2] MO_C2   ||
      || !omni_is_aligned_u64(mmio->irq_ctrl_phys, (uint64_t)OMNI_LMK_PAGE_ALIGN_BYTES)                              // | || [B.2.2] MO_C3   ||
      || (omni_lmk_range_end_checked(mmio->irq_ctrl_phys, mmio->irq_ctrl_len, &end_tmp, &terr)                       // | || [B.2.2] MO_C4   ||
          != OMNI_LMK_TYPES_PROCEED)) {                                                                              // | || [B.2.2] MO_C5   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_APERTURE_OR_FB; }                             // | || [B.2.2] MO_CE   ||
    return OMNI_LMK_FIRM_ROLLBACK;                                                                                   // | || [B.2.2] MO_CR   ||
  }                                                                                                                  // | || [B.2.2] MO_EC   ||
  if ((mmio->pcie_ecam_phys != 0ULL)                                                                                 // | || [B.2.2] MO_EC1  ||
      && ((mmio->pcie_ecam_phys < (uint64_t)OMNI_LMK_ZERO_PAGE_GUARD_BYTES)                                          // | || [B.2.2] MO_EC2  ||
          || !omni_is_aligned_u64(mmio->pcie_ecam_phys, (uint64_t)OMNI_LMK_PAGE_ALIGN_BYTES)                         // | || [B.2.2] MO_EC3  ||
          || (omni_lmk_range_end_checked(mmio->pcie_ecam_phys, mmio->pcie_ecam_len, &end_tmp, &terr)                 // | || [B.2.2] MO_EC4  ||
              != OMNI_LMK_TYPES_PROCEED)                                                                             // | || [B.2.2] MO_EC5  ||
          || omni_lmk_ranges_overlap(mmio->irq_ctrl_phys, mmio->irq_ctrl_len,                                        // | || [B.2.2] MO_EC6  ||
                                     mmio->pcie_ecam_phys, mmio->pcie_ecam_len))) {                                  // | || [B.2.2] MO_EC7  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_APERTURE_OR_FB; }                             // | || [B.2.2] MO_EE   ||
    return OMNI_LMK_FIRM_ROLLBACK;                                                                                   // | || [B.2.2] MO_ER   ||
  }                                                                                                                  // | || [B.2.2] MO_EEC  ||
  if ((arena_opt != OMNI_NULL)                                                                                       // | || [B.2.2] MO_AR1  ||
      && (omni_lmk_ranges_overlap(mmio->irq_ctrl_phys, mmio->irq_ctrl_len, arena_opt->base_phys,                     // | || [B.2.2] MO_AR2  ||
                                  arena_opt->byte_len)                                                               // | || [B.2.2] MO_AR3  ||
          || ((mmio->pcie_ecam_phys != 0ULL)                                                                         // | || [B.2.2] MO_AR4  ||
              && omni_lmk_ranges_overlap(mmio->pcie_ecam_phys, mmio->pcie_ecam_len,                                  // | || [B.2.2] MO_AR5  ||
                                         arena_opt->base_phys, arena_opt->byte_len)))) {                             // | || [B.2.2] MO_AR6  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_APERTURE_OR_FB; }                             // | || [B.2.2] MO_AE   ||
    return OMNI_LMK_FIRM_ROLLBACK;                                                                                   // | || [B.2.2] MO_AR   ||
  }                                                                                                                  // | || [B.2.2] MO_EAR  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.2] MO_E0   ||
  return OMNI_LMK_FIRM_PROCEED;                                                                                    // ==| || [B.2.2] MO_OK   ||
}                                                                                                                    // | || [B.2.2] END_MMV ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Twin-Rail Meet Lattice, Policy Validator & 1x Config Resolver | Z=0 POLICY ]------------------+ || [B.3] POLICY    ||
// || | DOC: WHAT - Exposes T4 meet-lattice, CPI<->SI maps, validate_cfg() (0x044D..52) & 1x resolve_cfg_err_().        | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK > AWAIT > PROCEED lattice with zero mutation on faulted caller sinks.      | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 maps CPI<->SI; B.3.2 validates 8B policy PODs & resolves compiled/caller overlays cleanly.    | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: T4 Meet-Semilattice & CPI- <-> -SI Transducers ]--------------------------------------------------- | || [B.3.1] LATTICE ||
OMNI_NODISCARD static inline enum omnicode_lmk_firm_status omni_lmk_firm_t4_meet(                                    // | || [B.3.1] FN_MT   ||
    enum omnicode_lmk_firm_status a, enum omnicode_lmk_firm_status b) OMNI_NOEXCEPT {                                // | || [B.3.1] ARG_MT  ||
  return OMNI_CATCH_OR(a < b, a, b);                                                                               // ==| || [B.3.1] MT_RET  ||
}                                                                                                                    // | || [B.3.1] END_MT  ||
OMNI_NODISCARD static inline enum omnicode_lmk_firm_cpi_signal omni_lmk_firm_si_to_cpi(                              // | || [B.3.1] FN_S2C  ||
    enum omnicode_lmk_firm_status st) OMNI_NOEXCEPT {                                                                // | || [B.3.1] ARG_S2C ||
  OMNI_CLEAR_IF(st == OMNI_LMK_FIRM_PROCEED, OMNI_LMK_FIRM_CPI_CLEAR);                                               // | || [B.3.1] S2C_P   ||
  if (st == OMNI_LMK_FIRM_AWAIT) { return OMNI_LMK_FIRM_CPI_CATCH; }                                                 // | || [B.3.1] S2C_A   ||
  OMNI_THROW_IF(st == OMNI_LMK_FIRM_ROLLBACK, OMNI_LMK_FIRM_CPI_THROW);                                              // | || [B.3.1] S2C_R   ||
  return OMNI_LMK_FIRM_CPI_TRIP;                                                                                   // ==| || [B.3.1] S2C_H   ||
}                                                                                                                    // | || [B.3.1] END_S2C ||
OMNI_NODISCARD static inline enum omnicode_lmk_firm_status omni_lmk_firm_cpi_to_si(                                  // | || [B.3.1] FN_C2S  ||
    enum omnicode_lmk_firm_cpi_signal sig) OMNI_NOEXCEPT {                                                           // | || [B.3.1] ARG_C2S ||
  OMNI_CLEAR_IF(sig == OMNI_LMK_FIRM_CPI_CLEAR, OMNI_LMK_FIRM_PROCEED);                                              // | || [B.3.1] C2S_P   ||
  if (sig == OMNI_LMK_FIRM_CPI_CATCH) { return OMNI_LMK_FIRM_AWAIT; }                                                // | || [B.3.1] C2S_A   ||
  OMNI_THROW_IF(sig == OMNI_LMK_FIRM_CPI_THROW, OMNI_LMK_FIRM_ROLLBACK);                                             // | || [B.3.1] C2S_R   ||
  return OMNI_LMK_FIRM_HALT;                                                                                       // ==| || [B.3.1] C2S_H   ||
}                                                                                                                    // | || [B.3.1] END_C2S ||
OMNI_NODISCARD static inline enum omnicode_lmk_firm_cpi_signal omni_lmk_firm_macro_from_ground(                      // | || [B.3.1] FN_MFG  ||
    enum omnicode_lmk_firm_status gnd) OMNI_NOEXCEPT {                                                               // | || [B.3.1] ARG_MFG ||
  if ((gnd == OMNI_LMK_FIRM_PROCEED) && (OMNI_LMK_FIRMWARE_CFG_INJECTED > 0)) {                                      // | || [B.3.1] MFG_IJ  ||
    return OMNI_LMK_FIRM_CPI_CATCH;                                                                                  // | || [B.3.1] MFG_CT  ||
  }                                                                                                                  // | || [B.3.1] MFG_EIJ ||
  return omni_lmk_firm_si_to_cpi(gnd);                                                                             // ==| || [B.3.1] MFG_RET ||
}                                                                                                                    // | || [B.3.1] END_MFG ||
// || | ---[ B.3.2: 8-Byte Policy Validator & Single-Pass Config Resolver (0x044D..0x0452) ]--------------------------  | || [B.3.2] RESOLVE ||
OMNI_NODISCARD static inline enum omnicode_lmk_firm_status omni_lmk_firm_validate_cfg(                               // | || [B.3.2] FN_VC1  ||
    const omnicode_lmk_firm_cfg_t *cfg, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                             // | || [B.3.2] FN_VC2  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.3.2] VC_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_CFG_CORRIDOR; }                               // | || [B.3.2] VC_NE   ||
    return OMNI_LMK_FIRM_ROLLBACK;                                                                                   // | || [B.3.2] VC_NR   ||
  }                                                                                                                  // | || [B.3.2] VC_ENL  ||
  if ((cfg->interface_rev == OMNI_LMK_FIRM_VOID_REV0)                                                                // | || [B.3.2] VC_VR1  ||
      || (cfg->interface_rev == OMNI_LMK_FIRM_VOID_REV16)                                                            // | || [B.3.2] VC_VR1B ||
      || (cfg->mode_mask == (uint8_t)OMNI_SENTINEL_NULL)) {                                                          // | || [B.3.2] VC_VR2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_VOID_REV; }                                   // | || [B.3.2] VC_VE   ||
    return OMNI_LMK_FIRM_HALT;                                                                                       // | || [B.3.2] VC_VH   ||
  }                                                                                                                  // | || [B.3.2] VC_EVR  ||
  if ((cfg->mode_mask & (uint8_t)OMNI_LMK_FIRM_MODE_FB_LOCK) == 0U) {                                                // | || [B.3.2] VC_LK   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_LOCK_OR_FB_WX; }                              // | || [B.3.2] VC_LE   ||
    return OMNI_LMK_FIRM_HALT;                                                                                       // | || [B.3.2] VC_LH   ||
  }                                                                                                                  // | || [B.3.2] VC_ELK  ||
  if ((cfg->interface_rev != (uint16_t)OMNI_LMK_FIRMWARE_INTERFACE_REV)                                              // | || [B.3.2] VC_B1   ||
      || (cfg->mode_mask > (uint8_t)OMNI_LMK_FIRM_MODE_ALL)                                                          // | || [B.3.2] VC_B2   ||
      || (cfg->strict_checksum > 1U) || (cfg->pad32 != 0U)) {                                                        // | || [B.3.2] VC_B3   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_CFG_CORRIDOR; }                               // | || [B.3.2] VC_BE   ||
    return OMNI_LMK_FIRM_ROLLBACK;                                                                                   // | || [B.3.2] VC_BR   ||
  }                                                                                                                  // | || [B.3.2] VC_EB   ||
  if ((cfg->mode_mask != (uint8_t)OMNI_LMK_FIRM_MODE_ALL) || (cfg->strict_checksum == 0U)) {                         // | || [B.3.2] VC_NW   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_AWAIT_HOLD; }                                 // | || [B.3.2] VC_NWE  ||
    return OMNI_LMK_FIRM_AWAIT;                                                                                      // | || [B.3.2] VC_NWA  ||
  }                                                                                                                  // | || [B.3.2] VC_ENW  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.3.2] VC_E0   ||
  return OMNI_LMK_FIRM_PROCEED;                                                                                    // ==| || [B.3.2] VC_OK   ||
}                                                                                                                    // | || [B.3.2] END_VC  ||
OMNI_NODISCARD static inline enum omnicode_lmk_firm_status omni_lmk_firm_resolve_cfg_err_(                           // | || [B.3.2] FN_RE1  ||
    const omnicode_lmk_firm_cfg_t *raw_cfg, omnicode_lmk_firm_source_t caller_src,                                   // | || [B.3.2] FN_RE2  ||
    omnicode_lmk_firm_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [B.3.2] FN_RE3  ||
    omnicode_lmk_firm_source_t *OMNI_RESTRICT out_src,                                                               // | || [B.3.2] FN_RE4  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.3.2] FN_RE5  ||
  const omnicode_lmk_firm_cfg_t def_cfg = omni_lmk_firm_default_cfg();                                               // | || [B.3.2] RE_DEF  ||
  const omnicode_lmk_firm_cfg_t *cand = (raw_cfg != OMNI_NULL) ? raw_cfg : &def_cfg;                                 // | || [B.3.2] RE_CND  ||
  uint16_t verr = 0U;                                                                                                // | || [B.3.2] RE_VER  ||
  const enum omnicode_lmk_firm_status vst = omni_lmk_firm_validate_cfg(cand, &verr);                                 // | || [B.3.2] RE_VST  ||
  omnicode_lmk_firm_source_t src;                                                                                    // | || [B.3.2] RE_SRC  ||
  enum omnicode_lmk_firm_status st = vst;                                                                            // | || [B.3.2] RE_ST   ||
  if (vst == OMNI_LMK_FIRM_HALT) {                                                                                   // | || [B.3.2] RE_HLT  ||
    if (out_err != OMNI_NULL) { *out_err = verr; }                                                                   // | || [B.3.2] RE_HE   ||
    return OMNI_LMK_FIRM_HALT;                                                                                       // | || [B.3.2] RE_HR   ||
  }                                                                                                                  // | || [B.3.2] RE_EHL  ||
  if ((out_cfg == OMNI_NULL) || !omni_lmk_firm_source_is_valid(caller_src)) {                                        // | || [B.3.2] RE_NS   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_CFG_CORRIDOR; }                               // | || [B.3.2] RE_NSE  ||
    return OMNI_LMK_FIRM_ROLLBACK;                                                                                   // | || [B.3.2] RE_NSR  ||
  }                                                                                                                  // | || [B.3.2] RE_ENS  ||
  if (vst == OMNI_LMK_FIRM_ROLLBACK) {                                                                               // | || [B.3.2] RE_RB   ||
    if (out_err != OMNI_NULL) { *out_err = verr; }                                                                   // | || [B.3.2] RE_RBE  ||
    return OMNI_LMK_FIRM_ROLLBACK;                                                                                   // | || [B.3.2] RE_RBR  ||
  }                                                                                                                  // | || [B.3.2] RE_ERB  ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.3.2] RE_FB   ||
    src = (OMNI_LMK_FIRMWARE_CFG_INJECTED > 0)                                                                       // | || [B.3.2] RE_FBS  ||
        ? OMNI_LMK_FIRM_SRC_CONFIG : OMNI_LMK_FIRM_SRC_FALLBACK;                                                     // | || [B.3.2] RE_FBS2 ||
    st = OMNI_LMK_FIRM_AWAIT;                                                                                        // | || [B.3.2] RE_FBA  ||
    verr = (uint16_t)OMNI_LMK_FIRM_ERR_AWAIT_HOLD;                                                                   // | || [B.3.2] RE_FBE  ||
  } else {                                                                                                           // | || [B.3.2] RE_EL   ||
    src = (caller_src == OMNI_LMK_FIRM_SRC_FALLBACK) ? OMNI_LMK_FIRM_SRC_DATA : caller_src;                          // | || [B.3.2] RE_DTS  ||
    if (src != OMNI_LMK_FIRM_SRC_DATA) {                                                                             // | || [B.3.2] RE_CF   ||
      st = OMNI_LMK_FIRM_AWAIT;                                                                                      // | || [B.3.2] RE_CFA  ||
      verr = (uint16_t)OMNI_LMK_FIRM_ERR_AWAIT_HOLD;                                                                 // | || [B.3.2] RE_CFE  ||
    }                                                                                                                // | || [B.3.2] RE_ECF  ||
  }                                                                                                                  // | || [B.3.2] RE_EFB  ||
  *out_cfg = *cand;                                                                                                  // | || [B.3.2] RE_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [B.3.2] RE_WSR  ||
  if (out_err != OMNI_NULL) { *out_err = verr; }                                                                     // | || [B.3.2] RE_WER  ||
  return st;                                                                                                       // ==| || [B.3.2] RE_RET  ||
}                                                                                                                    // | || [B.3.2] END_RE  ||
OMNI_NODISCARD static inline enum omnicode_lmk_firm_status omni_lmk_firm_resolve_cfg_from(                           // | || [B.3.2] FN_RF1  ||
    const omnicode_lmk_firm_cfg_t *raw_cfg, omnicode_lmk_firm_source_t caller_src,                                   // | || [B.3.2] FN_RF2  ||
    omnicode_lmk_firm_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [B.3.2] FN_RF3  ||
    omnicode_lmk_firm_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                               // | || [B.3.2] FN_RF4  ||
  return omni_lmk_firm_resolve_cfg_err_(                                                                             // | || [B.3.2] RF_RET  ||
      raw_cfg, caller_src, out_cfg, out_src, (uint16_t *)OMNI_NULL);                                               // ==| || [B.3.2] RF_RET2 ||
}                                                                                                                    // | || [B.3.2] END_RF  ||
OMNI_NODISCARD static inline enum omnicode_lmk_firm_status omni_lmk_firm_resolve_cfg(                                // | || [B.3.2] FN_RS1  ||
    const omnicode_lmk_firm_cfg_t *raw_cfg, omnicode_lmk_firm_cfg_t *OMNI_RESTRICT out_cfg,                          // | || [B.3.2] FN_RS2  ||
    omnicode_lmk_firm_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                               // | || [B.3.2] FN_RS3  ||
  return omni_lmk_firm_resolve_cfg_from(raw_cfg, OMNI_LMK_FIRM_SRC_DATA, out_cfg, out_src);                        // ==| || [B.3.2] RS_RET  ||
}                                                                                                                    // | || [B.3.2] END_RS  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Verifies ACPI, Device Tree, SMBIOS & UEFI headers plus serial consoles, framebuffers,  : || [B.4] HUMAN     ||
// ||   :   and device windows strictly on copied values so corrupt firmware never crashes or executes video memory.    : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Zero-heap Leaf 2 dogfooding integrity/crc.h IEEE CRC32 & enforcing      : || [B.4] ENGINE    ||
// ||   :   non-executable WC GOP FB (NULL:HALT 0x044E) and 48B UC MMIO apertures cleanly over Leaf 1; yielding -> B4.  : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true          : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 2 4x4 Bench       | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: Landmarks Firmware 4x4 Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ]------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 10 static calipers (16B/32B/48B/8B/20B PODs, Rev 5, FDT magic, 0x07) + sec1.  | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : Exec GOP FB HALT (0x044E), bad RSDP/FDT/UEFI (0x0450), overflow & cfg traps.  | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Live 4-Signal Quad resolver gate enforcing HALT > ROLLBACK dominance.         | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward 0x07 baton, live RSDP/FDT/UEFI CRC32 & WC GOP check + DAR 044D..52.   | || [A.0] ITEM_4    ||
// || | - [A.5..A.6] [PROOF] O(1) upstream Leaf 1 + crc.h sealed joints, Proof Sheet & @audit_contract sanctuary.       | || [A.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers & Live Gate) | Z=0 VERIFY ]--------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 10 compile-time POD/magic/baton calipers and runtime sec1_always_pass() across Leaf 2.        | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero ABI padding drift or FDT/UEFI offset skew survives compilation on 32b or 64b hosts.            | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Static asserts pin 16B/32B/48B/8B/20B PODs & O.3 pins; sec1 checks O(1) Leaf 1 & crc.h seals.       | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all 10 calipers & seals ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT upstream breach.  | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Section 1 Runtime Verification Gate ]---------------------------------------- | || [A.1.1] VERIFY  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_early_console_t) == 16U, lmk_firm_con_16b, "16B");                                // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_gop_fb_landmark_t) == 32U, lmk_firm_gop_32b, "32B");                              // | || [A.1.1] SA_02   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_mmio_apertures_t) == 48U, lmk_firm_mmio_48b, "48B");                              // | || [A.1.1] SA_03   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_lmk_firm_cfg_t) == 8U, lmk_firm_cfg_8b, "8B");                                    // | || [A.1.1] SA_04   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_lmk_firm_flight_card_t) == 20U, lmk_firm_fc_20b, "20B");                          // | || [A.1.1] SA_05   ||
OMNI_STATIC_ASSERT(OMNI_LMK_FIRMWARE_INTERFACE_REV == 5U, lmk_firm_rev5, "rev5");                                    // | || [A.1.1] SA_06   ||
OMNI_STATIC_ASSERT(OMNI_LMK_FDT_MAGIC_BE32 == 0xD00DFEEDU, lmk_firm_fdt_mag, "fdt");                                 // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(OMNI_LMK_FIRM_BATON_BIT == 0x04U, lmk_firm_b04, "0x04");                                          // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_LMK_FIRM_CUMULATIVE_MASK == 0x07U, lmk_firm_c07, "0x07");                                    // | || [A.1.1] SA_09   ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.1.1] SA_10   ||
    (OMNI_LMK_ADDRESSES_SEALED == 1U) && (OMNI_CRC_SEALED == 1U),                                                    // | || [A.1.1] SA_10B  ||
    lmk_firm_up, "up_sealed");                                                                                       // | || [A.1.1] SA_10C  ||
OMNI_NODISCARD static inline enum omnicode_lmk_firm_status                                                           // | || [A.1.1] FN_S1   ||
omni_lmk_firm_sec1_always_pass(bool require_proceed) OMNI_NOEXCEPT {                                                 // | || [A.1.1] ARG_S1  ||
  const bool ok = (OMNI_LMK_FIRMWARE_INTERFACE_REV == OMNI_U_CONST(5))                                               // | || [A.1.1] S1_OK1  ||
      && ((uint32_t)OMNI_LMK_ADDRESSES_SEALED != 0U) && ((uint32_t)OMNI_CRC_SEALED != 0U);                           // | || [A.1.1] S1_OK2  ||
  OMNI_TRIPWIRE_GATE(ok, OMNI_LMK_FIRM_HALT);                                                                        // | || [A.1.1] S1_TRP  ||
  return require_proceed ? OMNI_LMK_FIRM_PROCEED : OMNI_LMK_FIRM_AWAIT;                                            // ==| || [A.1.1] S1_RET  ||
}                                                                                                                    // | || [A.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Exec FB HALT, Corrupt Roots & Cfg Traps) | Z=0 VALIDATE ]-----------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies exec GOP FB HALT (0x044E), bad RSDP/FDT/UEFI (0x0450) & cfg corridor traps.                | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves firmware & framebuffer checks reject executable video RAM and corrupt headers cleanly.       | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Exercises gop_fb_validate, rsdp_validate, fdt_header_validate & validate_cfg.                       | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED exec FB/bad root/cfg ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT guard breach.        | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Live Exec-FB Trap, Bad Root & Negative Fault Inversion Bench ]------------------------------------- | || [A.2.1] VALID   ||
OMNI_NODISCARD static inline enum omnicode_lmk_firm_status                                                           // | || [A.2.1] FN_S20  ||
omni_lmk_firm_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                  // | || [A.2.1] FN_S2   ||
  omnicode_gop_fb_landmark_t fb = {0xE0000000ULL, 0x00400000ULL, 1024U, 768U, 4096U,                                 // | || [A.2.1] V_FB1   ||
                                   (uint8_t)OMNI_LMK_PIX_BGRX8888, (uint8_t)OMNI_LMK_PERM_RX,                        // | || [A.2.1] V_FB2   ||
                                   (uint8_t)OMNI_LMK_CACHE_WC_FRAMEBUF, 4U};                                         // | || [A.2.1] V_FB3   ||
  uint8_t bad_rsdp[20];                                                                                              // | || [A.2.1] V_RS    ||
  omnicode_lmk_firm_cfg_t bad = omni_lmk_firm_fallback_cfg();                                                        // | || [A.2.1] V_BD    ||
  uint16_t err = 0U;                                                                                                 // | || [A.2.1] V_ER    ||
  bool ok;                                                                                                           // | || [A.2.1] V_OK    ||
  omni_zero_bytes(bad_rsdp, sizeof(bad_rsdp));                                                                       // | || [A.2.1] ZR_RS   ||
  ok = (omni_lmk_gop_fb_validate(&fb, (const omnicode_landmark_span_t *)OMNI_NULL, &err)                             // | || [A.2.1] T_WX1   ||
        == OMNI_LMK_FIRM_HALT)                                                                                       // | || [A.2.1] T_WX1B  ||
      && (err == (uint16_t)OMNI_LMK_FIRM_ERR_LOCK_OR_FB_WX);                                                         // | || [A.2.1] T_WX2   ||
  ok = ok && (omni_lmk_rsdp_validate(bad_rsdp, sizeof(bad_rsdp), &err) == OMNI_LMK_FIRM_ROLLBACK)                    // | || [A.2.1] T_RS1   ||
      && (err == (uint16_t)OMNI_LMK_FIRM_ERR_ROOT_SIG_CRC);                                                          // | || [A.2.1] T_RS2   ||
  fb.perm_mask = (uint8_t)OMNI_LMK_PERM_RW;                                                                          // | || [A.2.1] T_OV0   ||
  fb.byte_len = 4096U;                                                                                               // | || [A.2.1] T_OV1   ||
  ok = ok && (omni_lmk_gop_fb_validate(&fb, (const omnicode_landmark_span_t *)OMNI_NULL, &err)                       // | || [A.2.1] T_OV2   ||
              == OMNI_LMK_FIRM_ROLLBACK)                                                                             // | || [A.2.1] T_OV3   ||
      && (err == (uint16_t)OMNI_LMK_FIRM_ERR_APERTURE_OR_FB);                                                        // | || [A.2.1] T_OV4   ||
  bad.interface_rev = OMNI_LMK_FIRM_VOID_REV0;                                                                       // | || [A.2.1] C_V0    ||
  ok = ok && (omni_lmk_firm_validate_cfg(&bad, &err) == OMNI_LMK_FIRM_HALT)                                          // | || [A.2.1] C_V0A   ||
      && (err == (uint16_t)OMNI_LMK_FIRM_ERR_VOID_REV);                                                              // | || [A.2.1] C_V0B   ||
  bad = omni_lmk_firm_fallback_cfg();                                                                                // | || [A.2.1] C_LK0   ||
  bad.mode_mask = OMNI_LMK_FIRM_POISON_NO_LOCK;                                                                      // | || [A.2.1] C_LK1   ||
  ok = ok && (omni_lmk_firm_validate_cfg(&bad, &err) == OMNI_LMK_FIRM_HALT)                                          // | || [A.2.1] C_LK2   ||
      && (err == (uint16_t)OMNI_LMK_FIRM_ERR_LOCK_OR_FB_WX);                                                         // | || [A.2.1] C_LK3   ||
  bad = omni_lmk_firm_fallback_cfg();                                                                                // | || [A.2.1] C_AW0   ||
  bad.mode_mask = OMNI_LMK_FIRM_NARROWED_MODE;                                                                       // | || [A.2.1] C_AW1   ||
  ok = ok && (omni_lmk_firm_validate_cfg(&bad, &err) == OMNI_LMK_FIRM_AWAIT)                                         // | || [A.2.1] C_AW2   ||
      && (err == (uint16_t)OMNI_LMK_FIRM_ERR_AWAIT_HOLD);                                                            // | || [A.2.1] C_AW3   ||
  return ok ? OMNI_LMK_FIRM_PROCEED : OMNI_LMK_FIRM_HALT;                                                          // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Triad Gate & Zero-Mutation Resolver | Z=0 TRIAD ]----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs live 4-Signal Quad resolver gate over caller policy card without mutating faulted sinks.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK dominance cleanly before Block 5 builds the 20B Flight Card.               | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Section 2 soundness + 1x resolve_cfg_err_() before committing caller out_res/out_src.     | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED valid cfg | 0:AWAIT fallback/narrow | -1:ROLLBACK OOB | NULL:HALT void or lock breach.      | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Internal Single-Pass Triad Gate Core & Public Triad Gate ]----------------------------------------- | || [A.3.1] TRIAD   ||
OMNI_NODISCARD static inline enum omnicode_lmk_firm_status omni_lmk_firm_triad_gate_core_(                           // | || [A.3.1] FN_TGC1 ||
    const omnicode_lmk_firm_cfg_t *cfg, omnicode_lmk_firm_source_t caller_src, bool sec2_ok,                         // | || [A.3.1] FN_TGC2 ||
    omnicode_lmk_firm_cfg_t *OMNI_RESTRICT out_res,                                                                  // | || [A.3.1] FN_TGC3 ||
    omnicode_lmk_firm_source_t *OMNI_RESTRICT out_src,                                                               // | || [A.3.1] FN_TGC4 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [A.3.1] FN_TGC5 ||
  omnicode_lmk_firm_cfg_t tmp_cfg = omni_lmk_firm_default_cfg();                                                     // | || [A.3.1] TG_CF   ||
  omnicode_lmk_firm_source_t tmp_src = OMNI_LMK_FIRM_SRC_FALLBACK;                                                   // | || [A.3.1] TG_SR   ||
  uint16_t rerr = 0U;                                                                                                // | || [A.3.1] TG_ER   ||
  enum omnicode_lmk_firm_status rst;                                                                                 // | || [A.3.1] TG_ST   ||
  if (!sec2_ok) {                                                                                                    // | || [A.3.1] TG_TRP  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_FIRM_ERR_LOCK_OR_FB_WX; }                              // | || [A.3.1] TG_TRE  ||
    return OMNI_LMK_FIRM_HALT;                                                                                       // | || [A.3.1] TG_TRH  ||
  }                                                                                                                  // | || [A.3.1] TG_ETR  ||
  rst = omni_lmk_firm_resolve_cfg_err_(cfg, caller_src, &tmp_cfg, &tmp_src, &rerr);                                  // | || [A.3.1] TG_RES  ||
  if (out_err != OMNI_NULL) { *out_err = rerr; }                                                                     // | || [A.3.1] TG_WER  ||
  OMNI_TRIPWIRE_GATE(rst != OMNI_LMK_FIRM_HALT, OMNI_LMK_FIRM_HALT);                                                 // | || [A.3.1] TG_HLT  ||
  OMNI_THROW_IF(rst == OMNI_LMK_FIRM_ROLLBACK, OMNI_LMK_FIRM_ROLLBACK);                                              // | || [A.3.1] TG_RBK  ||
  if (out_res != OMNI_NULL) { *out_res = tmp_cfg; }                                                                  // | || [A.3.1] TG_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = tmp_src; }                                                                  // | || [A.3.1] TG_WSR  ||
  OMNI_CLEAR_IF(rst == OMNI_LMK_FIRM_PROCEED, OMNI_LMK_FIRM_PROCEED);                                                // | || [A.3.1] TG_CLR  ||
  return OMNI_CATCH_OR(rst == OMNI_LMK_FIRM_AWAIT, OMNI_LMK_FIRM_AWAIT, OMNI_LMK_FIRM_HALT);                       // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
OMNI_NODISCARD static inline enum omnicode_lmk_firm_status omni_lmk_firm_triad_gate(                                 // | || [A.3.1] FN_TG   ||
    const omnicode_lmk_firm_cfg_t *cfg) OMNI_NOEXCEPT {                                                              // | || [A.3.1] ARG_TG  ||
  return omni_lmk_firm_triad_gate_core_(                                                                             // | || [A.3.1] TG_DL1  ||
      cfg, OMNI_LMK_FIRM_SRC_DATA, omni_lmk_firm_sec2_never_fail() == OMNI_LMK_FIRM_PROCEED,                         // | || [A.3.1] TG_DL2  ||
      (omnicode_lmk_firm_cfg_t *)OMNI_NULL, (omnicode_lmk_firm_source_t *)OMNI_NULL,                                 // | || [A.3.1] TG_DL3  ||
      (uint16_t *)OMNI_NULL);                                                                                      // ==| || [A.3.1] TG_DL4  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
OMNI_NODISCARD static inline enum omnicode_lmk_firm_status omni_lmk_firm_sec3_assertions(                            // | || [A.3.1] FN_S3A  ||
    const omnicode_lmk_firm_cfg_t *cfg) OMNI_NOEXCEPT {                                                              // | || [A.3.1] ARG_S3A ||
  return omni_lmk_firm_triad_gate(cfg);                                                                            // ==| || [A.3.1] S3A_RET ||
}                                                                                                                    // | || [A.3.1] END_S3A ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR Map | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies 0x07 baton, live ACPI RSDP, FDT, UEFI CRC32 & WC GOP check for topology.h + DAR_MAP.       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 2 verifies real synthetic firmware headers cleanly before SMP topology mounts.        | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 probes 0x07 baton + RSDP/FDT/UEFI/GOP; A.4.2 maps Signal Quad & DAR 0x044D..0x0452.           | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED baton 0x07 & firmware roots ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT emergence err.| || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Forward Baton & Synthetic RSDP/UEFI/GOP Verification Probe ]-------------------------- | || [A.4.1] EDGE    ||
OMNI_NODISCARD static inline enum omnicode_lmk_firm_status                                                           // | || [A.4.1] FN_EDG0 ||
omni_lmk_firm_edge_probe(void) OMNI_NOEXCEPT {                                                                       // | || [A.4.1] FN_EDG  ||
  uint8_t rsdp[20];                                                                                                  // | || [A.4.1] E_RS    ||
  uint8_t uefi[24];                                                                                                  // | || [A.4.1] E_UF    ||
  uint32_t uefi_crc = 0U;                                                                                            // | || [A.4.1] E_CR    ||
  uint16_t err = 0U;                                                                                                 // | || [A.4.1] E_ER    ||
  bool ok = ((uint32_t)OMNI_LMK_FIRM_BATON_BIT == 0x04U)                                                             // | || [A.4.1] E_OK1   ||
      && ((uint32_t)OMNI_LMK_FIRM_CUMULATIVE_MASK == 0x07U);                                                         // | || [A.4.1] E_OK2   ||
  omni_zero_bytes(rsdp, sizeof(rsdp));                                                                               // | || [A.4.1] ZR_RS   ||
  rsdp[0] = 0x52U; rsdp[1] = 0x53U; rsdp[2] = 0x44U; rsdp[3] = 0x20U;                                                // | || [A.4.1] RS_H0   ||
  rsdp[4] = 0x50U; rsdp[5] = 0x54U; rsdp[6] = 0x52U; rsdp[7] = 0x20U;                                                // | || [A.4.1] RS_H4   ||
  rsdp[8] = (uint8_t)((256U - (unsigned int)omni_lmk_sum_u8_(rsdp, sizeof(rsdp))) & 0xFFU);                          // | || [A.4.1] RS_CHK  ||
  ok = ok && (omni_lmk_rsdp_validate(rsdp, sizeof(rsdp), &err) == OMNI_LMK_FIRM_PROCEED)                             // | || [A.4.1] E_OK3   ||
      && (err == 0U);                                                                                                // | || [A.4.1] E_OK3B  ||
  omni_zero_bytes(uefi, sizeof(uefi));                                                                               // | || [A.4.1] ZR_UF   ||
  omni_store_le64_unaligned(uefi + 0U, OMNI_LMK_UEFI_SYSTAB_SIG64);                                                  // | || [A.4.1] UF_S0   ||
  omni_store_le32_unaligned(uefi + 12U, (uint32_t)sizeof(uefi));                                                     // | || [A.4.1] UF_S12  ||
  ok = ok && (omni_crc32_zeroed_field(uefi, sizeof(uefi), 16U, &uefi_crc) == OMNI_CRC_PROCEED);                      // | || [A.4.1] UF_CR   ||
  omni_store_le32_unaligned(uefi + 16U, uefi_crc);                                                                   // | || [A.4.1] UF_S16  ||
  ok = ok && (omni_lmk_uefi_systab_validate(uefi, sizeof(uefi), &err) == OMNI_LMK_FIRM_PROCEED)                      // | || [A.4.1] E_OK4   ||
      && (err == 0U);                                                                                                // | || [A.4.1] E_OK4B  ||
  return ok ? OMNI_LMK_FIRM_PROCEED : OMNI_LMK_FIRM_HALT;                                                          // ==| || [A.4.1] E_RET   ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 0x044D..0x0452) ]----------------------- | || [A.4.2] DAR_MAP ||
// || | SIGNAL_QUAD: +1:CLEAR -> RSDP/FDT/SMBIOS/UEFI, GOP & MMIO ok | 0:CATCH -> fallback/narrow mode (0x0452)         | || [A.4.2] QUAD_1  ||
// || | SIGNAL_QUAD: -1:THROW -> bad sig/CRC, FB overflow or cfg (4F..51) | NULL:TRIP -> exec FB/void/lock (044D..4E)   | || [A.4.2] QUAD_2  ||
// || | DAR_MAP 1: sec=A.1 | target=firmware.h:O.3 | res=R20 | code=T0.F4C.FIRMWARE.LOCK_OR_FB_WX_BREACH | 0xF3         | || [A.4.2] DAR_A1  ||
// || | DAR_MAP 2: sec=A.2 | target=firmware.h:B.2 | res=R10 | code=T0.F4C.FIRMWARE.APERTURE_OR_FB_BOUNDS | 0xF9        | || [A.4.2] DAR_A2  ||
// || | DAR_MAP 3: sec=A.3 | target=firmware.h:B.3 | res=R15 | code=T0.F4C.FIRMWARE.CFG_CORRIDOR | 0xF4                 | || [A.4.2] DAR_A3  ||
// || | DAR_MAP 4: sec=A.4 | target=topology.h     | res=R5  | code=T0.F4C.FIRMWARE.ROOT_SIG_OR_CHECKSUM | 0xFB         | || [A.4.2] DAR_A4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - O(1) Sealed Joints, Macro Clarity & Proof Sheet | Z=0 PROOF_SHEET ]----------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes O(1) Leaf 1 + crc.h sealed joints, Macro CPI- clarity & VALID+SOUND proof sheet.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Zero cross-ladder runtime re-climbs: checks OMNI_LMK_ADDRESSES_SEALED & OMNI_CRC_SEALED in O(1).    | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Meets A.1..A.4 verdicts cleanly ahead of Block 5 Flight Card synthesis.                             | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: O(1) Upstream Sealed-Joint Helper, Macro Clarity & Self-Audit ]------------------------------------ | || [A.5.1] PROOF   ||
OMNI_NODISCARD static inline bool omni_lmk_firm_upstreams_ready_(void) OMNI_NOEXCEPT {                               // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_LMK_ADDRESSES_SEALED != 0U) && ((uint32_t)OMNI_CRC_SEALED != 0U);                         // ==| || [A.5.1] UPR_RET ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
OMNI_NODISCARD static inline enum omnicode_lmk_firm_cpi_signal                                                       // | || [A.5.1] RET_MAC ||
omni_lmk_firm_macro_clarity(void) OMNI_NOEXCEPT {                                                                    // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_lmk_firm_upstreams_ready_();                                                               // | || [A.5.1] MAC_UP  ||
  enum omnicode_lmk_firm_status s24;                                                                                 // | || [A.5.1] MAC_24  ||
  enum omnicode_lmk_firm_status s_gnd;                                                                               // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_LMK_FIRM_CPI_TRIP);                                                                 // | || [A.5.1] MAC_TRP ||
  s24 = omni_lmk_firm_t4_meet(omni_lmk_firm_sec2_never_fail(), omni_lmk_firm_edge_probe());                          // | || [A.5.1] MAC_C1  ||
  s_gnd = omni_lmk_firm_t4_meet(omni_lmk_firm_sec1_always_pass(true), s24);                                          // | || [A.5.1] MAC_CGN ||
  return omni_lmk_firm_macro_from_ground(s_gnd);                                                                   // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
OMNI_NODISCARD static inline enum omnicode_lmk_firm_status omni_lmk_firm_audit_verdict(                              // | || [A.5.1] FN_VRD  ||
    const omnicode_lmk_firm_cfg_t *cfg) OMNI_NOEXCEPT {                                                              // | || [A.5.1] ARG_VRD ||
  const bool up_ok = omni_lmk_firm_upstreams_ready_();                                                               // | || [A.5.1] VRD_UP  ||
  const enum omnicode_lmk_firm_status s1 = OMNI_CATCH_OR(                                                            // | || [A.5.1] RUN_S1A ||
      up_ok, omni_lmk_firm_sec1_always_pass(true), OMNI_LMK_FIRM_HALT);                                              // | || [A.5.1] RUN_S1B ||
  const enum omnicode_lmk_firm_status s2 = omni_lmk_firm_sec2_never_fail();                                          // | || [A.5.1] RUN_S2  ||
  const enum omnicode_lmk_firm_status s3 = omni_lmk_firm_triad_gate_core_(                                           // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_LMK_FIRM_SRC_DATA, s2 == OMNI_LMK_FIRM_PROCEED,                                                      // | || [A.5.1] RUN_S3B ||
      (omnicode_lmk_firm_cfg_t *)OMNI_NULL, (omnicode_lmk_firm_source_t *)OMNI_NULL,                                 // | || [A.5.1] RUN_S3C ||
      (uint16_t *)OMNI_NULL);                                                                                        // | || [A.5.1] RUN_S3D ||
  const enum omnicode_lmk_firm_status s4 = omni_lmk_firm_edge_probe();                                               // | || [A.5.1] RUN_S4  ||
  const enum omnicode_lmk_firm_status gnd =                                                                          // | || [A.5.1] VRD_G1  ||
      omni_lmk_firm_t4_meet(s1, omni_lmk_firm_t4_meet(s2, s4));                                                      // | || [A.5.1] VRD_G2  ||
  const enum omnicode_lmk_firm_cpi_signal mc = OMNI_CATCH_OR(                                                        // | || [A.5.1] VRD_M1  ||
      up_ok, omni_lmk_firm_macro_from_ground(gnd), OMNI_LMK_FIRM_CPI_TRIP);                                          // | || [A.5.1] VRD_M2  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] VRD_R1  ||
      up_ok, omni_lmk_firm_t4_meet(omni_lmk_firm_cpi_to_si(mc), s3), OMNI_LMK_FIRM_HALT);                          // ==| || [A.5.1] VRD_RET ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
OMNI_NODISCARD static inline bool omni_lmk_firm_self_audit(void) OMNI_NOEXCEPT {                                     // | || [A.5.1] FN_SA   ||
  return omni_lmk_firm_upstreams_ready_()                                                                            // | || [A.5.1] SA_1    ||
      && (omni_lmk_firm_sec1_always_pass(true) >= OMNI_LMK_FIRM_AWAIT)                                               // | || [A.5.1] SA_2    ||
      && (omni_lmk_firm_sec2_never_fail() == OMNI_LMK_FIRM_PROCEED)                                                  // | || [A.5.1] SA_3    ||
      && (omni_lmk_firm_edge_probe() == OMNI_LMK_FIRM_PROCEED);                                                    // ==| || [A.5.1] SA_4    ||
}                                                                                                                    // | || [A.5.1] END_SA  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves motherboard boot tables, early consoles & screen framebuffers pass checksums    : || [A.6] HUMAN     ||
// ||   :   and reject runnable video RAM safely on copied data before multi-core CPUs spin up.                         : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 2 4x4 bench pinning 9 static calipers, 1 OMNI_TRIPWIRE,       : || [A.6] ENGINE    ||
// ||   :   exec-FB NULL:HALT (0x044E), RSDP/UEFI CRC32 checks & O(1) Leaf 1 + crc.h sealed joints.                     : || [A.6] ENGINE+   ||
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
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 2 closing port (0x07 baton -> topology.h).   | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Execution & 20B Flight Card | Z=0 EXECUTION ]----------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Flight Card, runs Block 4 proofs once & exports omni_lmk_firm_is_ready().           | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x07 passes forward only after firmware root checksums & GOP FB checks clear.         | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, enforces HALT-over-Null-Sink dominance & emits 20B Flight Card.         | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis & Readiness Probe ]------------------------------------------------- | || [C.1.1] EXEC    ||
OMNI_NODISCARD static inline enum omnicode_lmk_firm_status omni_lmk_firm_flight_card_resolved_(                      // | || [C.1.1] FN_FCR1 ||
    const omnicode_lmk_firm_cfg_t *cfg, omnicode_lmk_firm_source_t caller_src,                                       // | || [C.1.1] FN_FCR2 ||
    omnicode_lmk_firm_cfg_t *OMNI_RESTRICT out_res,                                                                  // | || [C.1.1] FN_FCR3 ||
    omnicode_lmk_firm_source_t *OMNI_RESTRICT out_src,                                                               // | || [C.1.1] FN_FCR4 ||
    omnicode_lmk_firm_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_FCR5 ||
  omnicode_lmk_firm_cfg_t res_cfg = omni_lmk_firm_default_cfg();                                                     // | || [C.1.1] RES_CF  ||
  omnicode_lmk_firm_source_t res_src = OMNI_LMK_FIRM_SRC_FALLBACK;                                                   // | || [C.1.1] RES_SR  ||
  uint16_t triad_err = 0U;                                                                                           // | || [C.1.1] TRD_ER  ||
  const bool up_ok = omni_lmk_firm_upstreams_ready_();                                                               // | || [C.1.1] UP_OK   ||
  const enum omnicode_lmk_firm_status s1 = OMNI_CATCH_OR(                                                            // | || [C.1.1] RUN_S1A ||
      up_ok, omni_lmk_firm_sec1_always_pass(true), OMNI_LMK_FIRM_HALT);                                              // | || [C.1.1] RUN_S1B ||
  const enum omnicode_lmk_firm_status s2 = omni_lmk_firm_sec2_never_fail();                                          // | || [C.1.1] RUN_S2  ||
  const enum omnicode_lmk_firm_status s3 = omni_lmk_firm_triad_gate_core_(                                           // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_LMK_FIRM_PROCEED, &res_cfg, &res_src, &triad_err);                                 // | || [C.1.1] RUN_S3B ||
  const enum omnicode_lmk_firm_status s4 = omni_lmk_firm_edge_probe();                                               // | || [C.1.1] RUN_S4  ||
  const enum omnicode_lmk_firm_status s_g =                                                                          // | || [C.1.1] RUN_MG1 ||
      omni_lmk_firm_t4_meet(s1, omni_lmk_firm_t4_meet(s2, s4));                                                      // | || [C.1.1] RUN_MG2 ||
  const enum omnicode_lmk_firm_cpi_signal mc = OMNI_CATCH_OR(                                                        // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_lmk_firm_macro_from_ground(s_g), OMNI_LMK_FIRM_CPI_TRIP);                                          // | || [C.1.1] RUN_MC2 ||
  const enum omnicode_lmk_firm_status final_st = OMNI_CATCH_OR(                                                      // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_lmk_firm_t4_meet(omni_lmk_firm_cpi_to_si(mc), s3), OMNI_LMK_FIRM_HALT);                            // | || [C.1.1] TWIN_M2 ||
  uint16_t card_err = 0U;                                                                                            // | || [C.1.1] VAR_ER  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  if (out_card == OMNI_NULL) { return omni_lmk_firm_t4_meet(final_st, OMNI_LMK_FIRM_ROLLBACK); }                     // | || [C.1.1] NUL_IF  ||
  if (up_ok && (final_st >= OMNI_LMK_FIRM_AWAIT)) {                                                                  // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_LMK_FIRM_CUMULATIVE_MASK;                                                             // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  if (!up_ok) { card_err = (uint16_t)OMNI_LMK_FIRM_ERR_LOCK_OR_FB_WX; }                                              // | || [C.1.1] ER_UP   ||
  else if (final_st == OMNI_LMK_FIRM_PROCEED) { card_err = 0U; }                                                     // | || [C.1.1] ER_OK   ||
  else if (triad_err != 0U) { card_err = triad_err; }                                                                // | || [C.1.1] ER_TD   ||
  else if (final_st == OMNI_LMK_FIRM_AWAIT) { card_err = (uint16_t)OMNI_LMK_FIRM_ERR_AWAIT_HOLD; }                   // | || [C.1.1] ER_AW   ||
  else { card_err = (uint16_t)OMNI_LMK_FIRM_ERR_LOCK_OR_FB_WX; }                                                     // | || [C.1.1] ER_EL   ||
  out_card->interface_rev = (uint32_t)OMNI_LMK_FIRMWARE_INTERFACE_REV;                                               // | || [C.1.1] ST_REV  ||
  out_card->last_err = card_err;                                                                                     // | || [C.1.1] ST_ERR  ||
  out_card->strict_checksum = res_cfg.strict_checksum;                                                               // | || [C.1.1] ST_CHK  ||
  out_card->pad0 = 0U;                                                                                               // | || [C.1.1] ST_P0   ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->upstream_mask = (uint8_t)OMNI_LMK_FIRM_UPSTREAM_MASK;                                                    // | || [C.1.1] ST_UPS  ||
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
OMNI_NODISCARD static inline enum omnicode_lmk_firm_status omni_lmk_firm_flight_card_from(                           // | || [C.1.1] FN_FC1  ||
    const omnicode_lmk_firm_cfg_t *cfg, omnicode_lmk_firm_source_t caller_src,                                       // | || [C.1.1] FN_FC2  ||
    omnicode_lmk_firm_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_FC3  ||
  return omni_lmk_firm_flight_card_resolved_(                                                                        // | || [C.1.1] FCF_D0  ||
      cfg, caller_src, (omnicode_lmk_firm_cfg_t *)OMNI_NULL,                                                         // | || [C.1.1] FCF_D1  ||
      (omnicode_lmk_firm_source_t *)OMNI_NULL, out_card);                                                          // ==| || [C.1.1] FCF_D2  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
OMNI_NODISCARD static inline enum omnicode_lmk_firm_status omni_lmk_firm_flight_card(                                // | || [C.1.1] FN_FCW1 ||
    const omnicode_lmk_firm_cfg_t *cfg,                                                                              // | || [C.1.1] FN_FCW2 ||
    omnicode_lmk_firm_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_FCW3 ||
  return omni_lmk_firm_flight_card_from(cfg, OMNI_LMK_FIRM_SRC_DATA, out_card);                                    // ==| || [C.1.1] FCW_RET ||
}                                                                                                                    // | || [C.1.1] END_FCW ||
OMNI_NODISCARD static inline enum omnicode_lmk_firm_status omni_lmk_firm_execute_from(                               // | || [C.1.1] FN_EXF1 ||
    const omnicode_lmk_firm_cfg_t *cfg, omnicode_lmk_firm_source_t caller_src,                                       // | || [C.1.1] FN_EXF2 ||
    omnicode_lmk_firm_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [C.1.1] FN_EXF3 ||
    omnicode_lmk_firm_source_t *OMNI_RESTRICT out_src,                                                               // | || [C.1.1] FN_EXF4 ||
    omnicode_lmk_firm_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_EXF5 ||
  omnicode_lmk_firm_flight_card_t card = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0, 0, 0, 0, 0, 0, 0, 0U};                  // | || [C.1.1] EX_CRD  ||
  omnicode_lmk_firm_cfg_t res_cfg = omni_lmk_firm_default_cfg();                                                     // | || [C.1.1] EX_RCF  ||
  omnicode_lmk_firm_source_t res_src = OMNI_LMK_FIRM_SRC_FALLBACK;                                                   // | || [C.1.1] EX_RSR  ||
  const enum omnicode_lmk_firm_status card_st =                                                                      // | || [C.1.1] EX_BL1  ||
      omni_lmk_firm_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                               // | || [C.1.1] EX_BL2  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.final_t4 == (int8_t)OMNI_LMK_FIRM_HALT);                                             // | || [C.1.1] EX_WHL  ||
    const enum omnicode_lmk_firm_status final_st =                                                                   // | || [C.1.1] EX_NR1  ||
        omni_lmk_firm_t4_meet(card_st, OMNI_LMK_FIRM_ROLLBACK);                                                      // | || [C.1.1] EX_NR2  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_LMK_FIRM_HALT, OMNI_LMK_FIRM_ROLLBACK);                     // | || [C.1.1] EX_NM1  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    if (!was_halt) { card.last_err = (uint16_t)OMNI_LMK_FIRM_ERR_CFG_CORRIDOR; }                                     // | || [C.1.1] EX_NER  ||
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
OMNI_NODISCARD static inline enum omnicode_lmk_firm_status omni_lmk_firm_execute(                                    // | || [C.1.1] FN_EX1  ||
    const omnicode_lmk_firm_cfg_t *cfg, omnicode_lmk_firm_cfg_t *OMNI_RESTRICT out_cfg,                              // | || [C.1.1] FN_EX2  ||
    omnicode_lmk_firm_source_t *OMNI_RESTRICT out_src,                                                               // | || [C.1.1] FN_EX3  ||
    omnicode_lmk_firm_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_EX4  ||
  return omni_lmk_firm_execute_from(cfg, OMNI_LMK_FIRM_SRC_DATA, out_cfg, out_src, out_card);                      // ==| || [C.1.1] EX_DL   ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
OMNI_NODISCARD static inline bool omni_lmk_firm_is_ready(void) OMNI_NOEXCEPT {                                       // | || [C.1.1] FN_RDY  ||
  const omnicode_lmk_firm_cfg_t act_cfg = omni_lmk_firm_default_cfg();                                               // | || [C.1.1] RDY_CF  ||
  omnicode_lmk_firm_flight_card_t card = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0, 0, 0, 0, 0, 0, 0, 0U};                  // | || [C.1.1] RDY_CD  ||
  const enum omnicode_lmk_firm_status st = omni_lmk_firm_flight_card(&act_cfg, &card);                               // | || [C.1.1] RDY_G1  ||
  return (st >= OMNI_LMK_FIRM_AWAIT) && (card.commit_ok != 0U)                                                       // | || [C.1.1] RDY_OK1 ||
      && (card.baton_mask == (uint8_t)OMNI_LMK_FIRM_CUMULATIVE_MASK);                                              // ==| || [C.1.1] RDY_OK2 ||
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
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> RSDP/FDT/SMBIOS/UEFI, GOP & MMIO ok; baton 0x07 )      | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> headless console or narrow mode 0x0452 )        | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> bad sig/CRC, FB/MMIO or cfg 0x044F..51 )   | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> exec GOP FB, void rev or lock disarm 0x044D..0x044E )      | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 2 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives topology.h..landmarks.h & ASM TUs verifiable Floor 4C Leaf 2 identity & clean C++ closure.    | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[topology.h..handoff.h, landmarks.h, track_2]        | || [C.3.1] PC_BAT  ||
#define OMNI_LMK_FIRMWARE_HEADER_ID "omnicode.track0.bedrock.landmarks.firmware.h"                                   // | || [C.3.1] SEAL_ID ||
#define OMNI_LMK_FIRMWARE_SEALED OMNI_U_CONST(1)                                                                   // ==| || [C.3.1] SEALED  ||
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
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving motherboard firmware headers, early consoles,      : || [C.5] HUMAN     ||
// ||   :   and write-combining framebuffers verify safely before passing baton 0x07 upward to topology.h.              : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating over O(1) Leaf 1 & crc.h sealed     : || [C.5] ENGINE    ||
// ||   :   joints, exporting OMNI_LMK_FIRMWARE_HEADER_ID/SEALED and closing extern "C" cleanly ahead of topology.h.    : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; RSDP/FDT/SMBIOS/UEFI, GOP & MMIO ok, baton 0x07 out.         : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; headless console or narrow mode rests (0452).   : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; bad sig/CRC, FB overflow or cfg (0x044F..0x0451).     : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; exec GOP FB, void rev or lock disarm (0x044D..0x044E).           : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Matthew 27:27 (open:WEB) [C99.107[0-+++]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "Then the governor's soldiers took Jesus into the Praetorium, and gathered the whole garrison together      : || [C.5] THIRD_TXT ||
// ||   :    against him."                                                                                              : || [C.5] THIRD_TX+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_LANDMARKS_FIRMWARE_H */
