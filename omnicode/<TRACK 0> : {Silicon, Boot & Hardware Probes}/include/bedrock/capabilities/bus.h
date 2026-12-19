// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 4A Leaf 2 HAL Bus         | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 64B @-7 bus, 7 surfaces, FaithNet & seam.| || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Floor 4A Leaf 2 brief.  | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/capabilities/bus.h                 | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.capabilities.bus.h                                                       | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 4A Leaf 2 (Option 4 @-7 64B HalBusDescriptor, 7 Surfaces & FaithNet)     | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_capabilities_leaf_2                                                      | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-14                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-16                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon ABI (Floor 4A Option 4 @-7 HAL Bus, 7 Surfaces & Offline FaithNet)      | || [M.4] SYSTEM    ||
// || | @role          ASM-Safe 64B HalBusDescriptor, 16 HAL Bits, 7 Surfaces, FaithNet Rung<=3 & Cornerstone Pacer     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 4A Leaf 2 Peripheral Bus Contract)      | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | c99..c23 + c++11..23 | asm_safe                     | || [M.5] PROFILE   ||
// || | @scale         O(1) 16-bit HAL partition across 7 surfaces, 8B @-7 ptr align & FaithNet/Cornerstone synthesis   | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_pod | asm_safe                                                      | || [EXT] FORMAT    ||
// || | @width_ladder  64B bus | 12B cfg | 16B surface row | 120B table | 20B Flight Card | 8B @-7 pointer alignment    | || [EXT] LADDER    ||
// || | @envelope      7 HAL surfaces (0x7F) | 16 bits (0xFFFF) | Rung 0..4 (offline<=3) | MODE=0x08..0x0F | BATON=0x07 | || [EXT] ENVELOPE  ||
// || | @tags          domain:capabilities subsystem:bus subsystems:3 class:c_header floor:4 leaf:2                     | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude, cells, codes, capabilities/{types,envelope}, elasticity_tiers | out: probe, hub     | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Zero libc/scan/readers dep; 7 disjoint HAL surfaces exhaustively partition all 16 bits.       | || [M.6] INVAR 2   ||
// || |                3. Option 4 @-7 8B align (0xF8) & offline-first FaithNet Rung<=3 (allow_global_egress=0) locked. | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezekiel 42:20                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "He measured it by the four sides: it had a wall round about, five hundred reeds long, and five hundred"    : || [Z:-1] ANCHOR   ||
// ||   :   "broad, to make a separation between the sanctuary and the profane place."                                  : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Nehemiah 7:3                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "I said to them, Don't let the gates of Jerusalem be opened until the sun be hot; and while they stand"     : || [Z:-1] LIGHT    ||
// ||   :   "[on guard], let them shut the doors, and bar you them: and appoint watches of the inhabitants of"          : || [Z:-1] LIGHT+   ||
// ||   :   "Jerusalem, everyone in his watch, and everyone [to be] over against his house."                            : || [Z:-1] LIGHT++  ||
// ||   : @principle     Measure every peripheral bus surface cleanly and bar global airlocks behind offline watches    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:0a6715d334899749232f4070:1d04fe6fc0ca7ad0abf01410f130694c1dc9a52af5ad38e0      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Acts like the machine's dashboard wiring harness, reporting which clocks, screens,   : || [M.8] HUMAN     ||
// ||   :     sound, keyboards, disks, radios, and power sensors are live while global egress stays barred by default.  : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 4A Leaf 2 (`0x04` -> `0x07`) anchoring Option 4 `@-7`    : || [M.8] ENGINE    ||
// ||   :     64B `HalBusDescriptor`, 16 HAL bits across 7 disjoint surfaces, FaithNet Rung<=3 & Cornerstone pacer PODs.: || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 64B @-7 HalBusDescriptor, 7 HAL surfaces, FaithNet offline lock & W^X locked; yielding X -> Block 2.: || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | 64B @-7 HAL Bus, 7 Surfaces & Cfg | [Z:+1] THRESH  || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 4A Leaf 2 HAL Bus Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 4A Leaf 2 HAL bus leaf. | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Floor 0..4A1 Intake & C++    : Includes prelude, cells, codes, types, envelope (0x03) & extern "C".  | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, 16 HAL bits, 7 surfaces, FaithNet rungs, pacer & POD pins.     | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 8 clamped valves, 64B bus, 12B cfg, 16B/120B tbl & 20B.  | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience dashboard harness model + verified c_header posture.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 4A Leaf 2 once-guard matched at EOF in Block 5.    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents re-entry loops across probe/capabilities while giving clangd one canonical doc root.       | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_CAPABILITIES_BUS_H outside !__ASSEMBLER__ for GAS .S parity.          | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 4A Leaf 2 @-7 64B HalBusDescriptor, 7 surfaces & FaithNet. */                         // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_CAPABILITIES_BUS_H                                                                   // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_CAPABILITIES_BUS_H                                                                 // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0..4A Leaf 1 Intake & Extern-C Baton | Z=0 FIREWALL ]--------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls prelude, cells, codes, capabilities/types, capabilities/envelope (0x03) & extern "C".         | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (Leaf 2 -> Leaf 1 & Floors 0/1/2A, zero scan/readers) keeping ASM pure.| || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes all five upstream headers before !__ASSEMBLER__ so ASM inherits OMNI_U_CONST cleanly.      | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/chassis/cells.h"                                                                                   // | || [O.2] CELLS     ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#include "bedrock/integrity/integrity.h"                                                                             // | || [O.2] INTEGRITY ||
#include "bedrock/capabilities/types.h"                                                                              // | || [O.2] CAP_TYPES ||
#include "bedrock/capabilities/envelope.h"                                                                           // | || [O.2] CAP_ENV   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, 16 HAL Bits, 7 Surfaces, FaithNet & Pacer Axioms | Z=0 AXIOMS ]------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, 64B @-7 bus, 16 HAL bits, 7 disjoint surface masks, FaithNet 0..4, pacer & POD pins.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps peripheral surface partition & offline bounds 1:1 with elasticity_tiers & capabilities.toml.  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe scalars/masks/batons; O.3.2 mirrors hoverable enums & adversarial probe tokens. | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, @-7 Bus, 16 HAL Bits, 7 Surfaces, FaithNet, Pacer & Baton Pins ]------ | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 4A Leaf 2 HAL Bus ABI interface revision pin (Rev 5). */                                  // | || [O.3.1] DOC_REV ||
#define OMNI_CAP_BUS_INTERFACE_REV OMNI_U_CONST(5)                                                                 // ==| || [PIN] REV=5     ||
#if (OMNI_CAPABILITIES_INTERFACE_REV != OMNI_CAP_BUS_INTERFACE_REV)                                                  // | || [O.3.1] CLM_RV1 ||
#error "O.3 OMNI_CAPABILITIES_INTERFACE_REV diverged from OMNI_CAP_BUS_INTERFACE_REV (5)"                            // | || [O.3.1] ERR_RV1 ||
#endif                                                                                                               // | || [O.3.1] END_RV1 ||
#if (OMNI_CAP_ENVELOPE_INTERFACE_REV != OMNI_CAP_BUS_INTERFACE_REV)                                                  // | || [O.3.1] CLM_RV2 ||
#error "O.3 OMNI_CAP_ENVELOPE_INTERFACE_REV diverged from OMNI_CAP_BUS_INTERFACE_REV (5)"                            // | || [O.3.1] ERR_RV2 ||
#endif                                                                                                               // | || [O.3.1] END_RV2 ||
/** @brief Exact ABI byte size of 1-cacheline Option 4 @-7 omnicode_hal_bus_descriptor_t (64 B). */                  // | || [O.3.1] DOC_DB  ||
#define OMNI_HAL_BUS_DESC_BYTES OMNI_U_CONST(64)                                                                   // ==| || [PIN] BUS_64B   ||
/** @brief Mandatory Option 4 @-7 pointer alignment stride in bytes (8 B). */                                        // | || [O.3.1] DOC_ALN ||
#define OMNI_HAL_BUS_PTR_ALIGN_BYTES OMNI_U_CONST(8)                                                               // ==| || [PIN] ALN_8B    ||
/** @brief Option 4 signed CSR slot index holding the HalBusDescriptor pointer (@-7 them/bus). */                    // | || [O.3.1] DOC_SLT ||
#define OMNI_HAL_BUS_CSR_SLOT (-7)                                                                                 // ==| || [PIN] CSR_M7    ||
/** @brief Total bounded HAL peripheral surfaces anchored by elasticity_tiers.toml (7). */                           // | || [O.3.1] DOC_SC  ||
#define OMNI_HAL_SURFACE_COUNT OMNI_U_CONST(7)                                                                     // ==| || [PIN] SURFS=7   ||
/** @brief Full 7-bit presence mask covering all 7 HAL surfaces (0x7F). */                                           // | || [O.3.1] DOC_SMK ||
#define OMNI_HAL_SURFACE_MASK_ALL OMNI_U_CONST(0x7F)                                                                 // | || [PIN] SMASK_7F  ||
/** @brief Total active HAL readiness capability bits defined in Rev 5 (16 bits). */                                 // | || [O.3.1] DOC_BC  ||
#define OMNI_HAL_CAP_BIT_COUNT OMNI_U_CONST(16)                                                                    // ==| || [PIN] BITS=16   ||
/** @brief Active low 16-bit HAL readiness mask (bits 0..15 valid; bits 16..63 reserved 0). */                       // | || [O.3.1] DOC_V16 ||
#define OMNI_HAL_CAP_VALID_MASK16 OMNI_U_CONST(0xFFFF)                                                             // ==| || [PIN] MASK_FFFF ||
/** @brief Extended HAL bit 0 (0x01): Bus-master DMA controller ready for zero-copy rings. */                        // | || [O.3.1] DOC_E00 ||
#define OMNI_HAL_EXT_DMA OMNI_U_CONST(0x01)                                                                          // | || [PIN] EXT_DMA   ||
/** @brief Extended HAL bit 1 (0x02): Hardware IOMMU / DMAR translation guard active. */                             // | || [O.3.1] DOC_E01 ||
#define OMNI_HAL_EXT_IOMMU OMNI_U_CONST(0x02)                                                                        // | || [PIN] EXT_IOMMU ||
/** @brief Extended HAL bit 2 (0x04): Battery-backed RTC wallclock epoch source readable. */                         // | || [O.3.1] DOC_E02 ||
#define OMNI_HAL_EXT_RTC_WALLCLOCK OMNI_U_CONST(0x04)                                                                // | || [PIN] EXT_RTC   ||
/** @brief Extended HAL bit 3 (0x08): Running cleanly as a paravirtualized hypervisor guest. */                      // | || [O.3.1] DOC_E03 ||
#define OMNI_HAL_EXT_HV_GUEST OMNI_U_CONST(0x08)                                                                     // | || [PIN] EXT_HV    ||
/** @brief Extended HAL bit 4 (0x10): PCIe ECAM configuration aperture discovered and mapped. */                     // | || [O.3.1] DOC_E04 ||
#define OMNI_HAL_EXT_PCIE_ECAM OMNI_U_CONST(0x10)                                                                    // | || [PIN] EXT_PCIE  ||
/** @brief Extended HAL bit 5 (0x20): VirtIO modern transport ring capability detected. */                           // | || [O.3.1] DOC_E05 ||
#define OMNI_HAL_EXT_VIRTIO OMNI_U_CONST(0x20)                                                                       // | || [PIN] EXT_VIRT  ||
/** @brief Extended HAL bit 6 (0x40): Hardware TPM 2.0 / CSPRNG attestation seed ready. */                           // | || [O.3.1] DOC_E06 ||
#define OMNI_HAL_EXT_TPM_RNG OMNI_U_CONST(0x40)                                                                      // | || [PIN] EXT_TPM   ||
/** @brief Extended HAL bit 7 (0x80): NVMe SMART / flash wear-level telemetry readable. */                           // | || [O.3.1] DOC_E07 ||
#define OMNI_HAL_EXT_NVME_WEAR OMNI_U_CONST(0x80)                                                                    // | || [PIN] EXT_NVME  ||
/** @brief Total active extended HAL capability bits in ext_ready_mask64 (8 bits). */                                // | || [O.3.1] DOC_EBC ||
#define OMNI_HAL_EXT_BIT_COUNT OMNI_U_CONST(8)                                                                       // | || [PIN] EXT_CNT8  ||
/** @brief Valid low 8-bit extended HAL mask (bits 0..7 active; bits 8..63 reserved 0). */                           // | || [O.3.1] DOC_EMK ||
#define OMNI_HAL_EXT_KNOWN_MASK64 OMNI_U_CONST(0xFF)                                                               // ==| || [PIN] EXT_FF    ||
/** @brief Surface 0 index: clock_entropy (monotonic clock, HW entropy & KVM/VT-x virt). */                          // | || [O.3.1] DOC_S0  ||
#define OMNI_HAL_SURF_CLOCK_ENTROPY OMNI_U_CONST(0)                                                                  // | || [PIN] SURF_0    ||
/** @brief Surface 1 index: display (linear FB, GPU accel & AI compute VRAM). */                                     // | || [O.3.1] DOC_S1  ||
#define OMNI_HAL_SURF_DISPLAY OMNI_U_CONST(1)                                                                        // | || [PIN] SURF_1    ||
/** @brief Surface 2 index: audio (9600 Hz AFSK Rung 1 & 48 kHz+ full-duplex PCM). */                                // | || [O.3.1] DOC_S2  ||
#define OMNI_HAL_SURF_AUDIO OMNI_U_CONST(2)                                                                          // | || [PIN] SURF_2    ||
/** @brief Surface 3 index: input (7-bit ASCII TTY & zero-heap HID ring). */                                         // | || [O.3.1] DOC_S3  ||
#define OMNI_HAL_SURF_INPUT OMNI_U_CONST(3)                                                                          // | || [PIN] SURF_3    ||
/** @brief Surface 4 index: storage (512B sector invariant & NVMe direct streaming). */                              // | || [O.3.1] DOC_S4  ||
#define OMNI_HAL_SURF_STORAGE OMNI_U_CONST(4)                                                                        // | || [PIN] SURF_4    ||
/** @brief Surface 5 index: comms (RFC 1055 UART SLIP & Zero-Brick LAN/Wi-Fi). */                                    // | || [O.3.1] DOC_S5  ||
#define OMNI_HAL_SURF_COMMS OMNI_U_CONST(5)                                                                          // | || [PIN] SURF_5    ||
/** @brief Surface 6 index: power_thermal (live thermal telemetry & Host-in-Waiting). */                             // | || [O.3.1] DOC_S6  ||
#define OMNI_HAL_SURF_POWER_THERMAL OMNI_U_CONST(6)                                                                  // | || [PIN] SURF_6    ||
/** @brief Bit 0 (0x0001): Non-decreasing monotonic tick source is live (clock_entropy). */                          // | || [O.3.1] DOC_C00 ||
#define OMNI_HAL_CAP_CLOCK_MONOTONIC OMNI_U_CONST(0x0001)                                                            // | || [PIN] CAP_B00   ||
/** @brief Bit 1 (0x0002): Hardware RNG / RDSEED entropy source is available (clock_entropy). */                     // | || [O.3.1] DOC_C01 ||
#define OMNI_HAL_CAP_ENTROPY_HW OMNI_U_CONST(0x0002)                                                                 // | || [PIN] CAP_B01   ||
/** @brief Bit 2 (0x0004): VGA/UEFI GOP or software raster FB is writable (display). */                              // | || [O.3.1] DOC_C02 ||
#define OMNI_HAL_CAP_DISPLAY_LINEAR_FB OMNI_U_CONST(0x0004)                                                          // | || [PIN] CAP_B02   ||
/** @brief Bit 3 (0x0008): Compositor/GPU acceleration meets display floor (display). */                             // | || [O.3.1] DOC_C03 ||
#define OMNI_HAL_CAP_DISPLAY_GPU_ACCEL OMNI_U_CONST(0x0008)                                                          // | || [PIN] CAP_B03   ||
/** @brief Bit 4 (0x0010): 9600 Hz mono PCM meets FaithNet Rung 1 floor (audio). */                                  // | || [O.3.1] DOC_C04 ||
#define OMNI_HAL_CAP_AUDIO_AFSK_9600 OMNI_U_CONST(0x0010)                                                            // | || [PIN] CAP_B04   ||
/** @brief Bit 5 (0x0020): Full-duplex 48 kHz+ TX/RX PCM audio is active (audio). */                                 // | || [O.3.1] DOC_C05 ||
#define OMNI_HAL_CAP_AUDIO_FULL_DUPLEX_48K OMNI_U_CONST(0x0020)                                                      // | || [PIN] CAP_B05   ||
/** @brief Bit 6 (0x0040): 7-bit ASCII keyboard or COM1/stdin input is ready (input). */                             // | || [O.3.1] DOC_C06 ||
#define OMNI_HAL_CAP_INPUT_ASCII_TTY OMNI_U_CONST(0x0040)                                                            // | || [PIN] CAP_B06   ||
/** @brief Bit 7 (0x0080): Zero-heap pointer/gamepad/USB HID ring is active (input). */                              // | || [O.3.1] DOC_C07 ||
#define OMNI_HAL_CAP_INPUT_HID_RING OMNI_U_CONST(0x0080)                                                             // | || [PIN] CAP_B07   ||
/** @brief Bit 8 (0x0100): 512-byte sector or .rodata ROM reads succeed (storage). */                                // | || [O.3.1] DOC_C08 ||
#define OMNI_HAL_CAP_STORAGE_SECTOR_512 OMNI_U_CONST(0x0100)                                                         // | || [PIN] CAP_B08   ||
/** @brief Bit 9 (0x0200): NVMe/block storage telemetry & streaming work (storage). */                               // | || [O.3.1] DOC_C09 ||
#define OMNI_HAL_CAP_STORAGE_NVME_DIRECT OMNI_U_CONST(0x0200)                                                        // | || [PIN] CAP_B09   ||
/** @brief Bit 10 (0x0400): RFC 1055 SLIP serial (COM1/tty*) or IPC works (comms). */                                // | || [O.3.1] DOC_C10 ||
#define OMNI_HAL_CAP_COMMS_UART_SLIP OMNI_U_CONST(0x0400)                                                            // | || [PIN] CAP_B10   ||
/** @brief Bit 11 (0x0800): Read-only LAN/Wi-Fi probe validates STA+AP safety (comms). */                            // | || [O.3.1] DOC_C11 ||
#define OMNI_HAL_CAP_COMMS_WIFI_ZEROBRICK OMNI_U_CONST(0x0800)                                                       // | || [PIN] CAP_B11   ||
/** @brief Bit 12 (0x1000): /sys/class/power_supply or thermal sysfs reads (power_thermal). */                       // | || [O.3.1] DOC_C12 ||
#define OMNI_HAL_CAP_POWER_LIVE_TELEMETRY OMNI_U_CONST(0x1000)                                                       // | || [PIN] CAP_B12   ||
/** @brief Bit 13 (0x2000): VT-x / KVM hardware virt accelerates QEMU verify (clock_entropy). */                     // | || [O.3.1] DOC_C13 ||
#define OMNI_HAL_CAP_VIRT_HW_ACCEL OMNI_U_CONST(0x2000)                                                              // | || [PIN] CAP_B13   ||
/** @brief Bit 14 (0x4000): Discrete/AI compute VRAM exceeds 350 MiB display floor (display). */                     // | || [O.3.1] DOC_C14 ||
#define OMNI_HAL_CAP_AI_GPU_COMPUTE OMNI_U_CONST(0x4000)                                                             // | || [PIN] CAP_B14   ||
/** @brief Bit 15 (0x8000): Running hosted atop Linux/Windows/macOS cleanly (power_thermal). */                      // | || [O.3.1] DOC_C15 ||
#define OMNI_HAL_CAP_HOST_IN_WAITING OMNI_U_CONST(0x8000)                                                            // | || [PIN] CAP_B15   ||
/** @brief Surface 0 cap partition mask: bits 0, 1, 13 (0x2003). */                                                  // | || [O.3.1] DOC_M00 ||
#define OMNI_HAL_SURF_MASK_CLOCK_ENTROPY OMNI_U_CONST(0x2003)                                                        // | || [PIN] SM_CLK    ||
/** @brief Surface 1 cap partition mask: bits 2, 3, 14 (0x400C). */                                                  // | || [O.3.1] DOC_M01 ||
#define OMNI_HAL_SURF_MASK_DISPLAY OMNI_U_CONST(0x400C)                                                              // | || [PIN] SM_DSP    ||
/** @brief Surface 2 cap partition mask: bits 4, 5 (0x0030). */                                                      // | || [O.3.1] DOC_M02 ||
#define OMNI_HAL_SURF_MASK_AUDIO OMNI_U_CONST(0x0030)                                                                // | || [PIN] SM_AUD    ||
/** @brief Surface 3 cap partition mask: bits 6, 7 (0x00C0). */                                                      // | || [O.3.1] DOC_M03 ||
#define OMNI_HAL_SURF_MASK_INPUT OMNI_U_CONST(0x00C0)                                                                // | || [PIN] SM_INP    ||
/** @brief Surface 4 cap partition mask: bits 8, 9 (0x0300). */                                                      // | || [O.3.1] DOC_M04 ||
#define OMNI_HAL_SURF_MASK_STORAGE OMNI_U_CONST(0x0300)                                                              // | || [PIN] SM_STO    ||
/** @brief Surface 5 cap partition mask: bits 10, 11 (0x0C00). */                                                    // | || [O.3.1] DOC_M05 ||
#define OMNI_HAL_SURF_MASK_COMMS OMNI_U_CONST(0x0C00)                                                                // | || [PIN] SM_COM    ||
/** @brief Surface 6 cap partition mask: bits 12, 15 (0x9000). */                                                    // | || [O.3.1] DOC_M06 ||
#define OMNI_HAL_SURF_MASK_POWER_THERMAL OMNI_U_CONST(0x9000)                                                        // | || [PIN] SM_PWR    ||
/** @brief FaithNet Rung 0: NONE (no transport carrier active). */                                                   // | || [O.3.1] DOC_R0  ||
#define OMNI_FAITHNET_RUNG_NONE OMNI_U_CONST(0)                                                                      // | || [PIN] RUNG_0    ||
/** @brief FaithNet Rung 1: FLOOR (UART SLIP or 9600 Hz AFSK audio carrier). */                                      // | || [O.3.1] DOC_R1  ||
#define OMNI_FAITHNET_RUNG_FLOOR OMNI_U_CONST(1)                                                                     // | || [PIN] RUNG_1    ||
/** @brief FaithNet Rung 2: HOST (memory/IPC hosted bridge carrier). */                                              // | || [O.3.1] DOC_R2  ||
#define OMNI_FAITHNET_RUNG_HOST OMNI_U_CONST(2)                                                                      // | || [PIN] RUNG_2    ||
/** @brief FaithNet Rung 3: LOCAL (offline-first LAN/Zero-Brick Wi-Fi ceiling). */                                   // | || [O.3.1] DOC_R3  ||
#define OMNI_FAITHNET_RUNG_LOCAL OMNI_U_CONST(3)                                                                     // | || [PIN] RUNG_3    ||
/** @brief FaithNet Rung 4: GLOBAL (TCP airlock; requires explicit allow_global_egress=1). */                        // | || [O.3.1] DOC_R4  ||
#define OMNI_FAITHNET_RUNG_GLOBAL OMNI_U_CONST(4)                                                                    // | || [PIN] RUNG_4    ||
/** @brief Lower config clamp rail for tunable offline FaithNet rung ceiling (1 = FLOOR). */                         // | || [O.3.1] DOC_OL  ||
#define OMNI_FAITHNET_OFFLINE_RUNG_MIN OMNI_FAITHNET_RUNG_FLOOR                                                      // | || [PIN] OFF_MIN1  ||
/** @brief Upper config clamp rail for tunable offline FaithNet rung ceiling (3 = LOCAL). */                         // | || [O.3.1] DOC_OH  ||
#define OMNI_FAITHNET_OFFLINE_RUNG_MAX OMNI_FAITHNET_RUNG_LOCAL                                                      // | || [PIN] OFF_MAX3  ||
/** @brief Canonical Track 0 / FaithNet Floppy Sector stride via cells.h (512 B). */                                 // | || [O.3.1] DOC_512 ||
#define OMNI_HAL_SECTOR_BYTES_512 OMNI_SECTOR_SIZE_BYTES                                                           // ==| || [PIN] SEC_512   ||
/** @brief Cornerstone pacer minimum legal delta clamp in milliseconds (16 ms). */                                   // | || [O.3.1] DOC_DLO ||
#define OMNI_CAP_BUS_PACER_DELTA_MIN_MS OMNI_U_CONST(16)                                                             // | || [PIN] DLT_16    ||
/** @brief Cornerstone pacer default spiral-of-death delta clamp in milliseconds (100 ms). */                        // | || [O.3.1] DOC_DDF ||
#define OMNI_CAP_BUS_PACER_DELTA_DEFAULT_MS OMNI_U_CONST(100)                                                        // | || [PIN] DLT_100   ||
/** @brief Cornerstone pacer maximum legal delta clamp in milliseconds (1000 ms). */                                 // | || [O.3.1] DOC_DHI ||
#define OMNI_CAP_BUS_PACER_DELTA_MAX_MS OMNI_U_CONST(1000)                                                           // | || [PIN] DLT_1000  ||
/** @brief Cornerstone pacer minimum fixed substeps per frame (1). */                                                // | || [O.3.1] DOC_SLO ||
#define OMNI_CAP_BUS_PACER_SUBSTEPS_MIN OMNI_U_CONST(1)                                                              // | || [PIN] SUB_1     ||
/** @brief Cornerstone pacer default fixed substeps per frame (3). */                                                // | || [O.3.1] DOC_SDF ||
#define OMNI_CAP_BUS_PACER_SUBSTEPS_DEFAULT OMNI_U_CONST(3)                                                          // | || [PIN] SUB_3     ||
/** @brief Cornerstone pacer maximum fixed substeps per frame (16). */                                               // | || [O.3.1] DOC_SHI ||
#define OMNI_CAP_BUS_PACER_SUBSTEPS_MAX OMNI_U_CONST(16)                                                             // | || [PIN] SUB_16    ||
/** @brief Viewport minimum legal columns matching axiom_clamps (80). */                                             // | || [O.3.1] DOC_CLN ||
#define OMNI_CAP_BUS_VIEW_COLS_MIN OMNI_U_CONST(80)                                                                  // | || [PIN] VCOL_80   ||
/** @brief Viewport ideal Sovereign Option A columns matching axiom_clamps (143). */                                 // | || [O.3.1] DOC_CLI ||
#define OMNI_CAP_BUS_VIEW_COLS_IDEAL OMNI_U_CONST(143)                                                               // | || [PIN] VCOL_143  ||
/** @brief Viewport maximum legal columns matching axiom_clamps (512). */                                            // | || [O.3.1] DOC_CLX ||
#define OMNI_CAP_BUS_VIEW_COLS_MAX OMNI_U_CONST(512)                                                                 // | || [PIN] VCOL_512  ||
/** @brief Viewport minimum legal rows matching axiom_clamps (24). */                                                // | || [O.3.1] DOC_RWN ||
#define OMNI_CAP_BUS_VIEW_ROWS_MIN OMNI_U_CONST(24)                                                                  // | || [PIN] VROW_24   ||
/** @brief Viewport ideal console rows matching axiom_clamps (40). */                                                // | || [O.3.1] DOC_RWI ||
#define OMNI_CAP_BUS_VIEW_ROWS_IDEAL OMNI_U_CONST(40)                                                                // | || [PIN] VROW_40   ||
/** @brief Viewport maximum legal rows matching axiom_clamps (200). */                                               // | || [O.3.1] DOC_RWX ||
#define OMNI_CAP_BUS_VIEW_ROWS_MAX OMNI_U_CONST(200)                                                                 // | || [PIN] VROW_200  ||
/** @brief HalBusDescriptor guard flag bit 0: Option 4 @-7 8-byte pointer alignment armed (0x01). */                 // | || [O.3.1] DOC_G0  ||
#define OMNI_HAL_BUS_GUARD_ALIGNED_8B OMNI_U_CONST(0x01)                                                             // | || [PIN] GRD_ALN8  ||
/** @brief HalBusDescriptor guard flag bit 1: offline-first FaithNet airlock locked (0x02). */                       // | || [O.3.1] DOC_G1  ||
#define OMNI_HAL_BUS_GUARD_OFFLINE_LOCKED OMNI_U_CONST(0x02)                                                         // | || [PIN] GRD_OFFL  ||
/** @brief HalBusDescriptor guard flag bit 2: Zero-Brick RAM/VRAM reserves active (0x04). */                         // | || [O.3.1] DOC_G2  ||
#define OMNI_HAL_BUS_GUARD_ZERO_BRICK OMNI_U_CONST(0x04)                                                             // | || [PIN] GRD_ZBRK  ||
/** @brief HalBusDescriptor guard flag bit 3: unconditional MIN survival fallback armed (0x08). */                   // | || [O.3.1] DOC_G3  ||
#define OMNI_HAL_BUS_GUARD_MIN_FALLBACK OMNI_U_CONST(0x08)                                                           // | || [PIN] GRD_MINF  ||
/** @brief Valid mask covering all 4 HalBusDescriptor guard flags (0x0F). */                                         // | || [O.3.1] DOC_GM  ||
#define OMNI_HAL_BUS_GUARD_VALID_MASK OMNI_U_CONST(0x0F)                                                             // | || [PIN] GRD_0F    ||
/** @brief Mode lane bit 0: 7-surface HAL partition & tier classification active (0x01). */                          // | || [O.3.1] DOC_M0  ||
#define OMNI_CAP_BUS_MODE_SURFACES OMNI_U_CONST(0x01)                                                                // | || [PIN] MODE_SRF  ||
/** @brief Mode lane bit 1: FaithNet Rung 0..4 offline-first egress gate active (0x02). */                           // | || [O.3.1] DOC_M1  ||
#define OMNI_CAP_BUS_MODE_FAITHNET OMNI_U_CONST(0x02)                                                                // | || [PIN] MODE_FTH  ||
/** @brief Mode lane bit 2: Cornerstone fixed-step pacer & viewport clamps active (0x04). */                         // | || [O.3.1] DOC_M2  ||
#define OMNI_CAP_BUS_MODE_PACER OMNI_U_CONST(0x04)                                                                   // | || [PIN] MODE_PCR  ||
/** @brief Mode lane bit 3: mandatory fail-closed @-7 ptr, reserved-bit & egress lock (0x08). */                     // | || [O.3.1] DOC_M3  ||
#define OMNI_CAP_BUS_MODE_BUS_LOCK OMNI_U_CONST(0x08)                                                              // ==| || [PIN] BUS_LOCK  ||
/** @brief Full 4-lane Floor 4A Leaf 2 HAL Bus mode mask (0x0F). */                                                  // | || [O.3.1] DOC_MAL ||
#define OMNI_CAP_BUS_MODE_ALL OMNI_U_CONST(0x0F)                                                                     // | || [PIN] MODE_0F   ||
/** @brief Total operational lanes governed by OMNI_CAP_BUS_MODE_ALL (4). */                                         // | || [O.3.1] DOC_MCT ||
#define OMNI_CAP_BUS_MODE_COUNT OMNI_U_CONST(4)                                                                      // | || [PIN] MODES=4   ||
/** @brief Required upstream Floor 0 prelude.h full Twin-Wing active mask (0xFF). */                                 // | || [O.3.1] DOC_UP0 ||
#define OMNI_CAP_BUS_UPSTREAM_PRELUDE_MASK OMNI_U_CONST(0xFF)                                                        // | || [PIN] UP_PRE_FF ||
/** @brief Required upstream Floor 1 chassis/cells.h baton bit (0x04). */                                            // | || [O.3.1] DOC_UP1 ||
#define OMNI_CAP_BUS_UPSTREAM_CELLS_BIT OMNI_U_CONST(0x04)                                                           // | || [PIN] UP_CEL_04 ||
/** @brief Required upstream Floor 2A sentinels/codes.h baton bit (0x01). */                                         // | || [O.3.1] DOC_UP2 ||
#define OMNI_CAP_BUS_UPSTREAM_CODES_BIT OMNI_U_CONST(0x01)                                                           // | || [PIN] UP_CDS_01 ||
/** @brief Required upstream Floor 4A Leaf 1 capabilities/envelope.h cumulative mask (0x03). */                      // | || [O.3.1] DOC_UP4 ||
#define OMNI_CAP_BUS_UPSTREAM_ENVELOPE_MASK OMNI_CAP_MASK_ENVELOPE                                                   // | || [PIN] UP_ENV_03 ||
/** @brief Floor 4A Leaf 2 own DAG bit (0x04 = capabilities/bus.h). */                                               // | || [O.3.1] DOC_LBT ||
#define OMNI_CAP_BUS_LEAF_BIT OMNI_CAP_BIT_BUS                                                                       // | || [PIN] LEAF_04   ||
/** @brief Floor 4A Leaf 2 baton bit handed forward to probe/capabilities (0x04). */                                 // | || [O.3.1] DOC_BTB ||
#define OMNI_CAP_BUS_BATON_BIT OMNI_CAP_BUS_LEAF_BIT                                                               // ==| || [PIN] BATON_04  ||
/** @brief Cumulative Floor 4A mask through Leaf 2: types + envelope + bus (0x07). */                                // | || [O.3.1] DOC_CMK ||
#define OMNI_CAP_BUS_CUMULATIVE_MASK OMNI_CAP_MASK_BUS                                                               // | || [PIN] CUMUL_07  ||
/** @brief Uniform 4-macro baton alias matching cumulative mask (0x07). */                                           // | || [O.3.1] DOC_BMK ||
#define OMNI_CAP_BUS_BATON_MASK OMNI_CAP_BUS_CUMULATIVE_MASK                                                       // ==| || [PIN] BMASK_07  ||
/** @brief Exact ABI byte size of Leaf 2 omnicode_cap_bus_cfg_t POD (12 B). */                                       // | || [O.3.1] DOC_CFB ||
#define OMNI_CAP_BUS_CFG_BYTES OMNI_U_CONST(12)                                                                      // | || [PIN] CFG_12B   ||
/** @brief Exact ABI byte size of Floor 5 hydration omnicode_hal_surface_row_t POD (16 B). */                        // | || [O.3.1] DOC_SRB ||
#define OMNI_CAP_BUS_ROW_BYTES OMNI_U_CONST(16)                                                                      // | || [PIN] ROW_16B   ||
/** @brief Exact ABI byte size of Floor 5 hydration omnicode_cap_bus_table_t POD (120 B). */                         // | || [O.3.1] DOC_STB ||
#define OMNI_CAP_BUS_TABLE_BYTES OMNI_U_CONST(120)                                                                   // | || [PIN] TBL_120B  ||
/** @brief Exact ABI byte size of Leaf 2 omnicode_cap_bus_flight_card_t POD (20 B). */                               // | || [O.3.1] DOC_FCB ||
#define OMNI_CAP_BUS_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                              // | || [PIN] FC_20B    ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors, Surface/Rung Enums & Adversarial Fault Probes (!__ASSEMBLER__) ]---------  | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 4A Leaf 2 axioms for IDE tooling. */                             // | || [O.3.2] DOC_AX  ||
enum omnicode_cap_bus_axioms {                                                                                       // | || [O.3.2] EN_AX   ||
  OMNI_CAP_BUS_AXIOM_REV = 5,            /**< Immutable Rev 5 Leaf 2 ABI version pin. */                             // | || [AX] REV=5      ||
  OMNI_CAP_BUS_AXIOM_DESC_BYTES = 64,    /**< Fixed 64-byte HalBusDescriptor POD size. */                            // | || [AX] DESC=64    ||
  OMNI_CAP_BUS_AXIOM_SURFACES = 7,       /**< Seven disjoint HAL peripheral surfaces. */                             // | || [AX] SURFS=7    ||
  OMNI_CAP_BUS_AXIOM_CAP_BITS = 16,      /**< Sixteen active low HAL readiness bits. */                              // | || [AX] BITS=16    ||
  OMNI_CAP_BUS_AXIOM_CFG_BYTES = 12,     /**< Fixed 12-byte Leaf 2 policy card POD size. */                          // | || [AX] CFG=12     ||
  OMNI_CAP_BUS_AXIOM_FC_BYTES = 20,      /**< Fixed 20-byte Leaf 2 Flight Card POD size. */                          // | || [AX] FC=20      ||
  OMNI_CAP_BUS_AXIOM_BATON_MASK = 0x07   /**< Cumulative Floor 4A baton through Leaf 2. */                           // | || [AX] BATON=0X07 ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Hoverable enum of all 7 disjoint HAL peripheral surfaces matching elasticity_tiers. */                    // | || [O.3.2] DOC_SF  ||
typedef enum omnicode_hal_surface_id {                                                                               // | || [O.3.2] EN_SF   ||
  OMNI_HAL_SURFACE_CLOCK_ENTROPY = 0, /**< Surface 0: monotonic clock, HW entropy & KVM virt. */                     // | || [SF] S0_CLK     ||
  OMNI_HAL_SURFACE_DISPLAY = 1,       /**< Surface 1: linear FB, GPU accel & AI compute VRAM. */                     // | || [SF] S1_DSP     ||
  OMNI_HAL_SURFACE_AUDIO = 2,         /**< Surface 2: 9600 Hz AFSK & 48 kHz+ full-duplex PCM. */                     // | || [SF] S2_AUD     ||
  OMNI_HAL_SURFACE_INPUT = 3,         /**< Surface 3: 7-bit ASCII TTY & zero-heap HID ring. */                       // | || [SF] S3_INP     ||
  OMNI_HAL_SURFACE_STORAGE = 4,       /**< Surface 4: 512B sector invariant & NVMe direct. */                        // | || [SF] S4_STO     ||
  OMNI_HAL_SURFACE_COMMS = 5,         /**< Surface 5: UART SLIP & Zero-Brick LAN/Wi-Fi. */                           // | || [SF] S5_COM     ||
  OMNI_HAL_SURFACE_POWER_THERMAL = 6  /**< Surface 6: live thermal telemetry & Host-in-Waiting. */                   // | || [SF] S6_PWR     ||
} omnicode_hal_surface_id_t;                                                                                         // | || [O.3.2] END_SF  ||
/** @brief Hoverable enum of all 5 FaithNet transport rungs matching FaithNet/data/types.go. */                      // | || [O.3.2] DOC_RN  ||
typedef enum omnicode_faithnet_rung {                                                                                // | || [O.3.2] EN_RN   ||
  OMNI_FNP_RUNG_NONE = 0,   /**< Rung 0: No carrier active. */                                                       // | || [RN] R0_NONE    ||
  OMNI_FNP_RUNG_FLOOR = 1,  /**< Rung 1: UART SLIP or 9600 Hz AFSK audio carrier. */                                 // | || [RN] R1_FLOOR   ||
  OMNI_FNP_RUNG_HOST = 2,   /**< Rung 2: Memory/IPC hosted bridge carrier. */                                        // | || [RN] R2_HOST    ||
  OMNI_FNP_RUNG_LOCAL = 3,  /**< Rung 3: Offline-first LAN/Zero-Brick Wi-Fi ceiling. */                              // | || [RN] R3_LOCAL   ||
  OMNI_FNP_RUNG_GLOBAL = 4  /**< Rung 4: TCP global airlock (requires allow_global_egress=1). */                     // | || [RN] R4_GLOBAL  ||
} omnicode_faithnet_rung_t;                                                                                          // | || [O.3.2] END_RN  ||
/** @brief Named zero/one typed constants avoiding bare numeric literals in Block 3. */                              // | || [O.3.2] DOC_Z   ||
#define OMNI_CAP_BUS_ZERO_U8 ((uint8_t)OMNI_U_CONST(0))                                                              // | || [PIN] Z0_U8     ||
#define OMNI_CAP_BUS_ONE_U8 ((uint8_t)OMNI_U_CONST(1))                                                               // | || [PIN] O1_U8     ||
#define OMNI_CAP_BUS_ZERO_U16 ((uint16_t)OMNI_U_CONST(0))                                                            // | || [PIN] Z0_U16    ||
#define OMNI_CAP_BUS_ZERO_U32 ((uint32_t)OMNI_U_CONST(0))                                                            // | || [PIN] Z0_U32    ||
#define OMNI_CAP_BUS_ZERO_U64 ((uint64_t)0U)                                                                         // | || [PIN] Z0_U64    ||
#define OMNI_CAP_BUS_INVALID_U8 ((uint8_t)OMNI_U_CONST(0xFF))                                                        // | || [PIN] INV_U8    ||
/** @brief Adversarial fault-injection probe constants exercising every Leaf 2 DAR branch. */                        // | || [O.3.2] DOC_PRB ||
#define OMNI_CAP_BUS_VOID_U16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                       // | || [PIN] VOID_U16  ||
#define OMNI_CAP_BUS_STALE_REV4 ((uint16_t)OMNI_U_CONST(4))                                                          // | || [PIN] STALE_RV4 ||
#define OMNI_CAP_BUS_POISON_NO_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                    // | || [PIN] NO_LOCK   ||
#define OMNI_CAP_BUS_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                     // | || [PIN] NARROW_0B ||
#define OMNI_CAP_BUS_POISON_HIGH_MODE ((uint8_t)OMNI_U_CONST(0x1F))                                                  // | || [PIN] HIGH_MODE ||
#define OMNI_CAP_BUS_BAD_BOOL ((uint8_t)OMNI_U_CONST(2))                                                             // | || [PIN] BAD_BOOL  ||
#define OMNI_CAP_BUS_BAD_RUNG_LO ((uint8_t)OMNI_U_CONST(0))                                                          // | || [PIN] BAD_RLO   ||
#define OMNI_CAP_BUS_BAD_RUNG_HI ((uint8_t)OMNI_U_CONST(4))                                                          // | || [PIN] BAD_RHI   ||
#define OMNI_CAP_BUS_BAD_SURF ((uint8_t)OMNI_U_CONST(7))                                                             // | || [PIN] BAD_SRF   ||
#define OMNI_CAP_BUS_BAD_DELTA_LO ((uint16_t)OMNI_U_CONST(8))                                                        // | || [PIN] BAD_DLO   ||
#define OMNI_CAP_BUS_BAD_DELTA_HI ((uint16_t)OMNI_U_CONST(2000))                                                     // | || [PIN] BAD_DHI   ||
#define OMNI_CAP_BUS_BAD_SUBSTEPS_HI ((uint8_t)OMNI_U_CONST(32))                                                     // | || [PIN] BAD_SUB   ||
#define OMNI_CAP_BUS_POISON_UPPER_MASK64 ((uint64_t)0x00010000ULL)                                                   // | || [PIN] BAD_UP64  ||
#define OMNI_CAP_BUS_POISON_EXT_MASK64 ((uint64_t)0x0100ULL)                                                         // | || [PIN] BAD_EX64  ||
#define OMNI_CAP_BUS_PROBE_ADDR_ALIGNED ((uint64_t)0x00001000ULL)                                                    // | || [PIN] ADDR_OK   ||
#define OMNI_CAP_BUS_PROBE_ADDR_MISALIGNED ((uint64_t)0x00001004ULL)                                                 // | || [PIN] ADDR_BAD  ||
#define OMNI_CAP_BUS_PROBE_BAD_SLOT ((int8_t)(-8))                                                                   // | || [PIN] SLOT_BAD  ||
#define OMNI_CAP_BUS_PROBE_MIN_MASK64 ((uint64_t)0x00008555ULL)                                                      // | || [PIN] MASK_MIN  ||
#define OMNI_CAP_BUS_PROBE_IDEAL_MASK64 ((uint64_t)0x00009FFFULL)                                                    // | || [PIN] MASK_IDL  ||
#define OMNI_CAP_BUS_PROBE_FULL_MASK64 ((uint64_t)0x0000FFFFULL)                                                     // | || [PIN] MASK_ALL  ||
#define OMNI_CAP_BUS_CANARY_REV ((uint16_t)OMNI_U_CONST(0xBEEF))                                                     // | || [PIN] CANARY_16 ||
#define OMNI_CAP_BUS_CANARY_U8 ((uint8_t)OMNI_U_CONST(0x5A))                                                         // | || [PIN] CANARY_8  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, 8 Clamped Policy Valves, 64B Bus, 12B Cfg, 16B/120B Tbl & 20B FC | Z=0 FALLBACK ]---------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 8 bus valves & pins 64B/12B/16B/120B/20B zero-padding PODs.     | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps offline-first FaithNet & Cornerstone pacer tunable inside O.3 rails with locked POD layouts.  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps 8 Floor 4A valves; O.4.3 defines statuses & all five PODs.        | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 2 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_CAP_BUS_HAS_GEN_CONFIG 1                                                                                // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_CAP_BUS_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_CAP_BUS_HAS_GEN_CONFIG 0                                                                                // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 4A Leaf 2 O.4.1 intake seam. */                             // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_CAP_BUS_HAS_GEN_CONFIG                                                      // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if (OMNI_CAP_BUS_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                           // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_CAP_BUS_CFG_INJECTED 1                                                                                  // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_CAP_BUS_DEF_MODE_MASK) || defined(OMNI_CAP_BUS_ENFORCE_OFFLINE_EGRESS)                            // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or ENFORCE_OFFLINE_EGRESS was set. */                    // | || [O.4.1] DOC_IN2 ||
#define OMNI_CAP_BUS_CFG_INJECTED 1                                                                                  // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_CAP_BUS_ALLOW_GLOBAL_EGRESS) || defined(OMNI_CAP_BUS_OFFLINE_MAX_RUNG)                            // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D ALLOW_GLOBAL_EGRESS or OFFLINE_MAX_RUNG was set. */                    // | || [O.4.1] DOC_IN3 ||
#define OMNI_CAP_BUS_CFG_INJECTED 1                                                                                  // | || [O.4.1] INJ_ON3 ||
#elif defined(OMNI_CAP_BUS_STRICT_RESERVED_ZERO) || defined(OMNI_CAP_BUS_STRICT_PTR_ALIGN)                           // | || [O.4.1] CHK_IN4 ||
/** @brief Compile-time provenance: 1 when -D STRICT_RESERVED_ZERO or STRICT_PTR_ALIGN was set. */                   // | || [O.4.1] DOC_IN4 ||
#define OMNI_CAP_BUS_CFG_INJECTED 1                                                                                  // | || [O.4.1] INJ_ON4 ||
#elif defined(OMNI_CAP_BUS_PACER_MAX_DELTA_MS) || defined(OMNI_CAP_BUS_PACER_MAX_SUBSTEPS)                           // | || [O.4.1] CHK_IN5 ||
/** @brief Compile-time provenance: 1 when -D PACER_MAX_DELTA_MS or PACER_MAX_SUBSTEPS was set. */                   // | || [O.4.1] DOC_IN5 ||
#define OMNI_CAP_BUS_CFG_INJECTED 1                                                                                  // | || [O.4.1] INJ_ON5 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 bus fallback applies. */                               // | || [O.4.1] DOC_IN0 ||
#define OMNI_CAP_BUS_CFG_INJECTED 0                                                                                  // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Bus Policy Valves (8) & Immutable O.3 Axiom Clamps ]----------------------------------  | || [O.4.2] CLAMPS  ||
#ifndef OMNI_CAP_BUS_DEF_MODE_MASK                                                                                   // | || [O.4.2] IF_MOD  ||
/** @brief Quarantined default Leaf 2 mode mask (default 0x0F; bit 3 BUS_LOCK mandatory). */                         // | || [O.4.2] DOC_MOD ||
#define OMNI_CAP_BUS_DEF_MODE_MASK OMNI_CAP_BUS_MODE_ALL                                                             // | || [DFLT] MOD=0X0F ||
#endif /* OMNI_CAP_BUS_DEF_MODE_MASK */                                                                              // | || [O.4.2] END_MOD ||
#ifndef OMNI_CAP_BUS_ENFORCE_OFFLINE_EGRESS                                                                          // | || [O.4.2] IF_OFF  ||
/** @brief Enforce offline-first FaithNet Rung<=3 ceiling by default (default 1, [0..1]). */                         // | || [O.4.2] DOC_OFF ||
#define OMNI_CAP_BUS_ENFORCE_OFFLINE_EGRESS OMNI_U_CONST(1)                                                          // | || [DFLT] OFF=1    ||
#endif /* OMNI_CAP_BUS_ENFORCE_OFFLINE_EGRESS */                                                                     // | || [O.4.2] END_OFF ||
#ifndef OMNI_CAP_BUS_ALLOW_GLOBAL_EGRESS                                                                             // | || [O.4.2] IF_GLB  ||
/** @brief Explicit Rung-4 TCP airlock switch (default 0 = barred, [0..1]). */                                       // | || [O.4.2] DOC_GLB ||
#define OMNI_CAP_BUS_ALLOW_GLOBAL_EGRESS OMNI_U_CONST(0)                                                             // | || [DFLT] GLB=0    ||
#endif /* OMNI_CAP_BUS_ALLOW_GLOBAL_EGRESS */                                                                        // | || [O.4.2] END_GLB ||
#ifndef OMNI_CAP_BUS_OFFLINE_MAX_RUNG                                                                                // | || [O.4.2] IF_RNG  ||
/** @brief Offline-first maximum FaithNet transport rung (default 3 = LOCAL, [1..3]). */                             // | || [O.4.2] DOC_RNG ||
#define OMNI_CAP_BUS_OFFLINE_MAX_RUNG OMNI_FAITHNET_RUNG_LOCAL                                                       // | || [DFLT] RNG=3    ||
#endif /* OMNI_CAP_BUS_OFFLINE_MAX_RUNG */                                                                           // | || [O.4.2] END_RNG ||
#ifndef OMNI_CAP_BUS_STRICT_RESERVED_ZERO                                                                            // | || [O.4.2] IF_RSV  ||
/** @brief Reject non-zero reserved bits 16..63 or ext_ready_mask64 != 0 (default 1, [0..1]). */                     // | || [O.4.2] DOC_RSV ||
#define OMNI_CAP_BUS_STRICT_RESERVED_ZERO OMNI_U_CONST(1)                                                            // | || [DFLT] RSV=1    ||
#endif /* OMNI_CAP_BUS_STRICT_RESERVED_ZERO */                                                                       // | || [O.4.2] END_RSV ||
#ifndef OMNI_CAP_BUS_STRICT_PTR_ALIGN                                                                                // | || [O.4.2] IF_ALN  ||
/** @brief Enforce Option 4 @-7 8-byte bus pointer alignment TRAP_BUS 0xF8 (default 1, [0..1]). */                   // | || [O.4.2] DOC_ALN ||
#define OMNI_CAP_BUS_STRICT_PTR_ALIGN OMNI_U_CONST(1)                                                                // | || [DFLT] ALN=1    ||
#endif /* OMNI_CAP_BUS_STRICT_PTR_ALIGN */                                                                           // | || [O.4.2] END_ALN ||
#ifndef OMNI_CAP_BUS_PACER_MAX_DELTA_MS                                                                              // | || [O.4.2] IF_DLT  ||
/** @brief Cornerstone pacer spiral-of-death delta clamp in ms (default 100, [16..1000]). */                         // | || [O.4.2] DOC_DLT ||
#define OMNI_CAP_BUS_PACER_MAX_DELTA_MS OMNI_CAP_BUS_PACER_DELTA_DEFAULT_MS                                          // | || [DFLT] DLT=100  ||
#endif /* OMNI_CAP_BUS_PACER_MAX_DELTA_MS */                                                                         // | || [O.4.2] END_DLT ||
#ifndef OMNI_CAP_BUS_PACER_MAX_SUBSTEPS                                                                              // | || [O.4.2] IF_SUB  ||
/** @brief Cornerstone pacer max fixed substeps per frame (default 3, [1..16]). */                                   // | || [O.4.2] DOC_SUB ||
#define OMNI_CAP_BUS_PACER_MAX_SUBSTEPS OMNI_CAP_BUS_PACER_SUBSTEPS_DEFAULT                                          // | || [DFLT] SUB=3    ||
#endif /* OMNI_CAP_BUS_PACER_MAX_SUBSTEPS */                                                                         // | || [O.4.2] END_SUB ||
#if (((OMNI_CAP_BUS_DEF_MODE_MASK) & OMNI_CAP_BUS_MODE_BUS_LOCK) == OMNI_U_CONST(0))                                 // | || [O.4.2] CLM_BLK ||
#error "O.4 OMNI_CAP_BUS_DEF_MODE_MASK must keep bit 3 (0x08 BUS_LOCK) armed"                                        // | || [O.4.2] ERR_BLK ||
#endif                                                                                                               // | || [O.4.2] END_CBK ||
#if ((OMNI_CAP_BUS_DEF_MODE_MASK) > OMNI_CAP_BUS_MODE_ALL)                                                           // | || [O.4.2] CLM_MMX ||
#error "O.4 OMNI_CAP_BUS_DEF_MODE_MASK exceeded O.3 4-bit ceiling (0x0F)"                                            // | || [O.4.2] ERR_MMX ||
#endif                                                                                                               // | || [O.4.2] END_CMX ||
#if ((OMNI_CAP_BUS_ENFORCE_OFFLINE_EGRESS) > OMNI_U_CONST(1))                                                        // | || [O.4.2] CLM_OFF ||
#error "O.4 OMNI_CAP_BUS_ENFORCE_OFFLINE_EGRESS must lie in [0..1]"                                                  // | || [O.4.2] ERR_OFF ||
#endif                                                                                                               // | || [O.4.2] END_COF ||
#if ((OMNI_CAP_BUS_ALLOW_GLOBAL_EGRESS) > OMNI_U_CONST(1))                                                           // | || [O.4.2] CLM_GLB ||
#error "O.4 OMNI_CAP_BUS_ALLOW_GLOBAL_EGRESS must lie in [0..1]"                                                     // | || [O.4.2] ERR_GLB ||
#endif                                                                                                               // | || [O.4.2] END_CGB ||
#if ((OMNI_CAP_BUS_ENFORCE_OFFLINE_EGRESS) == OMNI_U_CONST(1))                                                       // | || [O.4.2] CLM_EG1 ||
#if ((OMNI_CAP_BUS_ALLOW_GLOBAL_EGRESS) == OMNI_U_CONST(1))                                                          // | || [O.4.2] CLM_EG2 ||
#error "O.4 OMNI_CAP_BUS_ENFORCE_OFFLINE_EGRESS=1 conflicts with OMNI_CAP_BUS_ALLOW_GLOBAL_EGRESS=1"                 // | || [O.4.2] ERR_EGC ||
#endif                                                                                                               // | || [O.4.2] END_CE2 ||
#endif                                                                                                               // | || [O.4.2] END_CE1 ||
#if ((OMNI_CAP_BUS_OFFLINE_MAX_RUNG) < OMNI_FAITHNET_OFFLINE_RUNG_MIN)                                               // | || [O.4.2] CLM_RNL ||
#error "O.4 OMNI_CAP_BUS_OFFLINE_MAX_RUNG fell below O.3 floor (1 = FLOOR)"                                          // | || [O.4.2] ERR_RNL ||
#endif                                                                                                               // | || [O.4.2] END_CRL ||
#if ((OMNI_CAP_BUS_OFFLINE_MAX_RUNG) > OMNI_FAITHNET_OFFLINE_RUNG_MAX)                                               // | || [O.4.2] CLM_RNH ||
#error "O.4 OMNI_CAP_BUS_OFFLINE_MAX_RUNG exceeded O.3 offline ceiling (3 = LOCAL)"                                  // | || [O.4.2] ERR_RNH ||
#endif                                                                                                               // | || [O.4.2] END_CRH ||
#if ((OMNI_CAP_BUS_STRICT_RESERVED_ZERO) > OMNI_U_CONST(1))                                                          // | || [O.4.2] CLM_RSV ||
#error "O.4 OMNI_CAP_BUS_STRICT_RESERVED_ZERO must lie in [0..1]"                                                    // | || [O.4.2] ERR_RSV ||
#endif                                                                                                               // | || [O.4.2] END_CRS ||
#if ((OMNI_CAP_BUS_STRICT_PTR_ALIGN) > OMNI_U_CONST(1))                                                              // | || [O.4.2] CLM_ALN ||
#error "O.4 OMNI_CAP_BUS_STRICT_PTR_ALIGN must lie in [0..1]"                                                        // | || [O.4.2] ERR_ALN ||
#endif                                                                                                               // | || [O.4.2] END_CAL ||
#if ((OMNI_CAP_BUS_PACER_MAX_DELTA_MS) < OMNI_CAP_BUS_PACER_DELTA_MIN_MS)                                            // | || [O.4.2] CLM_DLL ||
#error "O.4 OMNI_CAP_BUS_PACER_MAX_DELTA_MS fell below O.3 floor (16 ms)"                                            // | || [O.4.2] ERR_DLL ||
#endif                                                                                                               // | || [O.4.2] END_CDL ||
#if ((OMNI_CAP_BUS_PACER_MAX_DELTA_MS) > OMNI_CAP_BUS_PACER_DELTA_MAX_MS)                                            // | || [O.4.2] CLM_DLH ||
#error "O.4 OMNI_CAP_BUS_PACER_MAX_DELTA_MS exceeded O.3 ceiling (1000 ms)"                                          // | || [O.4.2] ERR_DLH ||
#endif                                                                                                               // | || [O.4.2] END_CDH ||
#if ((OMNI_CAP_BUS_PACER_MAX_SUBSTEPS) < OMNI_CAP_BUS_PACER_SUBSTEPS_MIN)                                            // | || [O.4.2] CLM_SBL ||
#error "O.4 OMNI_CAP_BUS_PACER_MAX_SUBSTEPS fell below O.3 floor (1)"                                                // | || [O.4.2] ERR_SBL ||
#endif                                                                                                               // | || [O.4.2] END_CSL ||
#if ((OMNI_CAP_BUS_PACER_MAX_SUBSTEPS) > OMNI_CAP_BUS_PACER_SUBSTEPS_MAX)                                            // | || [O.4.2] CLM_SBH ||
#error "O.4 OMNI_CAP_BUS_PACER_MAX_SUBSTEPS exceeded O.3 ceiling (16)"                                               // | || [O.4.2] ERR_SBH ||
#endif                                                                                                               // | || [O.4.2] END_CSH ||
// || | ---[ O.4.3: Quad-State Enums, 64B HalBusDescriptor, 16B/120B Table, 12B Cfg & 20B Flight Card (!ASM) ]--------  | || [O.4.3] ONTOLOGY||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Two-bit orthogonal provenance mask (0=FALLBACK, 1=CONFIG, 2=DATA, 3=CONFIG|DATA). */                      // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_cap_bus_source {                                                                               // | || [O.4.3] SRC_ENM ||
  OMNI_CAP_BUS_SRC_FALLBACK = 0,   /**< 0b00: Pure Block 2 O.4.2 fallback (0:AWAIT). */                              // | || [O.4.3] SRC_FLB ||
  OMNI_CAP_BUS_SRC_CONFIG = 1,     /**< 0b01: Compile-time config via O.4.1 or -D. */                                // | || [O.4.3] SRC_CFG ||
  OMNI_CAP_BUS_SRC_DATA = 2,       /**< 0b10: Verified data/ or caller Leaf 2 policy. */                             // | || [O.4.3] SRC_DAT ||
  OMNI_CAP_BUS_SRC_CONFIG_DATA = 3 /**< 0b11: Combined config (1) | data (2) mask. */                                // | || [O.4.3] SRC_CDT ||
} omnicode_cap_bus_source_t;                                                                                         // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI control status for Leaf 2 HAL Bus resolution & gates (+1..-2). */                          // | || [O.4.3] DOC_T4S ||
typedef enum omnicode_cap_bus_status {                                                                               // | || [O.4.3] ST_ENUM ||
  OMNI_CAP_BUS_PROCEED = 1,   /**< Nominal +1:PROCEED: 0x0F mode, 64B bus & surfaces ok. */                          // | || [+1] PROCEED    ||
  OMNI_CAP_BUS_AWAIT = 0,     /**< Balanced 0:AWAIT: fallback, narrow, degraded or Rung<=3. */                       // | || [0] AWAIT       ||
  OMNI_CAP_BUS_ROLLBACK = -1, /**< Reject -1:ROLLBACK: stale rev, OOB mask/pacer or null sink. */                    // | || [-1] ROLLBACK   ||
  OMNI_CAP_BUS_HALT = -2      /**< Fail-closed NULL:HALT (-2): BUS_LOCK off or egress breach. */                     // | || [NULL] HALT     ||
} omnicode_cap_bus_status_t;                                                                                         // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_cap_bus_cpi_signal {                                                                           // | || [O.4.3] CPI_ENM ||
  OMNI_CAP_BUS_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed Leaf 1 (0x03) & bus rails. */                             // | || [+1] CPI_CLEAR  ||
  OMNI_CAP_BUS_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on injected override or degrade. */                      // | || [0] CPI_CATCH   ||
  OMNI_CAP_BUS_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary signal on @-7/mask/pacer skew. */                     // | || [-1] CPI_THROW  ||
  OMNI_CAP_BUS_CPI_TRIP = -2   /**< NULL:TRIP (-2): Breaker on void/BUS_LOCK/egress breach. */                       // | || [NULL] CPI_TRIP ||
} omnicode_cap_bus_cpi_signal_t;                                                                                     // | || [O.4.3] CPI_END ||
/** @brief Stack-only 64B @-7 HalBusDescriptor POD (single cacheline, 8B align, #[repr(C)]). */                      // | || [O.4.3] DOC_BUS ||
typedef struct omnicode_hal_bus_descriptor {                                                                         // | || [O.4.3] BUS_STR ||
  uint64_t ready_mask64;                         /**< Low 16 HAL bits; bits 16..63==0 (0..7). */                     // | || [POD] RDY_MK64  ||
  uint64_t ext_ready_mask64;                     /**< Expansion 64+ mask == 0 in Rev 5 (8..15). */                   // | || [POD] EXT_MK64  ||
  uint32_t interface_rev;                        /**< Rev 5 ABI pin (bytes 16..19). */                               // | || [POD] INTF_REV  ||
  uint32_t audio_hz;                             /**< PCM rate 9600/48000/192000/0 (20..23). */                      // | || [POD] AUD_HZ    ||
  uint32_t usable_ram_mib;                       /**< Zero-Brick usable RAM MiB (24..27). */                         // | || [POD] USBL_RAM  ||
  uint32_t usable_vram_mib;                      /**< Zero-Brick usable VRAM MiB (28..31). */                        // | || [POD] USBL_VRM  ||
  uint32_t sector_bytes;                         /**< 512B Floppy Sector stride or 0 (32..35). */                    // | || [POD] SEC_BYT   ||
  uint16_t clock_hz;                             /**< Tick cadence 1/60/240/0 Hz (36..37). */                        // | || [POD] CLK_HZ    ||
  uint16_t max_delta_clamp_ms;                   /**< Cornerstone pacer [16..1000] (38..39). */                      // | || [POD] DLT_CLMP  ||
  uint16_t view_cols;                            /**< Active console cols [80..512] (40..41). */                     // | || [POD] VIEW_COL  ||
  uint16_t view_rows;                            /**< Active console rows [24..200] (42..43). */                     // | || [POD] VIEW_ROW  ||
  uint8_t surface_tiers[OMNI_HAL_SURFACE_COUNT]; /**< Per-surface tier 0/1/2/255 (44..50). */                        // | || [POD] SRF_TIER  ||
  uint8_t active_tier;                           /**< Composite envelope tier 0/1/2/255 (51). */                     // | || [POD] ACT_TIER  ||
  uint8_t surface_mask;                          /**< 7-bit presence mask 0x00..0x7F (52). */                        // | || [POD] SRF_MASK  ||
  uint8_t faithnet_max_rung;                     /**< FaithNet max rung 0..4 (offline<=3, 53). */                    // | || [POD] FNP_RUNG  ||
  uint8_t allow_global_egress;                   /**< 0=offline barred, 1=airlock open (54). */                      // | || [POD] GLB_EGR   ||
  uint8_t max_substeps;                           /**< Cornerstone max substeps [1..16] (55). */                     // | || [POD] MAX_SUBS  ||
  uint8_t thermal_headroom_pct;                   /**< Observed headroom [0..100] (56). */                           // | || [POD] THRM_PCT  ||
  int8_t csr_bus_slot;                            /**< Option 4 @-7 them/bus CSR slot (-7, 57). */                   // | || [POD] CSR_SLT   ||
  uint8_t source;                                 /**< 2-bit provenance 0..3 (58). */                                // | || [POD] SOURCE    ||
  uint8_t guard_flags;                            /**< 4-bit guard_flags 0x00..0x0F (59). */                         // | || [POD] GRD_FLG   ||
  uint8_t reserved_pad[4];                        /**< Mandatory explicit zero pad (60..63). */                      // | || [POD] RSV_PAD   ||
} omnicode_hal_bus_descriptor_t;                                                                                   // ==| || [POD] END_BUS   ||
/** @brief Stack-only 16B POD describing one HAL surface row for Floor 5 reader hydration. */                        // | || [O.4.3] DOC_SRW ||
typedef struct omnicode_hal_surface_row {                                                                            // | || [O.4.3] SRW_STR ||
  uint16_t cap_mask16;     /**< Disjoint surface bitmask subset of 0xFFFF (bytes 0..1). */                           // | || [POD] RW_MASK   ||
  uint16_t min_cap_bit;    /**< Survival MIN floor bit for this surface (bytes 2..3). */                             // | || [POD] RW_MINB   ||
  uint16_t ideal_cap_bit;  /**< Balanced IDEAL upgrade bit for this surface (bytes 4..5). */                         // | || [POD] RW_IDLB   ||
  uint8_t surface_id;      /**< Surface index 0..6 (byte 6). */                                                      // | || [POD] RW_SID    ||
  uint8_t required_min;    /**< 1=mandatory at MIN survival boot, 0=optional (byte 7). */                            // | || [POD] RW_REQ    ||
  uint8_t max_rung;        /**< Max FaithNet rung served by this surface 0..4 (byte 8). */                           // | || [POD] RW_RUNG   ||
  uint8_t reserved_pad[7]; /**< Mandatory explicit zero pad locked == 0 (bytes 9..15). */                            // | || [POD] RW_PAD    ||
} omnicode_hal_surface_row_t;                                                                                      // ==| || [POD] END_SRW   ||
/** @brief Stack-only 120B POD holding all 7 hydrated HAL surface rows (zero heap). */                               // | || [O.4.3] DOC_STB ||
typedef struct omnicode_cap_bus_table {                                                                              // | || [O.4.3] STB_STR ||
  uint32_t interface_rev;                                /**< Rev 5 ABI pin (bytes 0..3). */                         // | || [POD] BT_REV    ||
  uint8_t row_count;                                     /**< Row count == 7 (byte 4). */                            // | || [POD] BT_CNT    ||
  uint8_t source;                                        /**< 2-bit provenance 0..3 (byte 5). */                     // | || [POD] BT_SRC    ||
  uint8_t reserved_pad[2];                               /**< Explicit zero pad (bytes 6..7). */                     // | || [POD] BT_PAD    ||
  omnicode_hal_surface_row_t rows[OMNI_HAL_SURFACE_COUNT]; /**< 7x16B rows (bytes 8..119). */                        // | || [POD] BT_ARR    ||
} omnicode_cap_bus_table_t;                                                                                        // ==| || [POD] END_STB   ||
/** @brief Stack-only 12B POD Leaf 2 policy card carrying 8 clamped valves (#[repr(C)]). */                          // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_cap_bus_cfg {                                                                                // | || [O.4.3] CFG_STR ||
  uint16_t interface_rev;          /**< Interface rev matching OMNI_CAP_BUS_INTERFACE_REV (0..1). */                 // | || [POD] REV       ||
  uint8_t mode_mask;               /**< Active Leaf 2 mode mask in [0x08..0x0F] (byte 2). */                         // | || [POD] MODE_MSK  ||
  uint8_t enforce_offline_egress;  /**< Enforce offline-first Rung<=3 [0..1] (byte 3). */                            // | || [POD] ENF_OFF   ||
  uint8_t allow_global_egress;     /**< Allow Rung-4 TCP airlock [0..1] (byte 4). */                                 // | || [POD] ALW_GLB   ||
  uint8_t offline_max_rung;        /**< Offline FaithNet rung ceiling [1..3] (byte 5). */                            // | || [POD] OFF_RNG   ||
  uint8_t strict_reserved_zero;    /**< Reject upper/ext bits != 0 [0..1] (byte 6). */                               // | || [POD] STR_RSV   ||
  uint8_t strict_ptr_align;        /**< Enforce @-7 8B align 0xF8 [0..1] (byte 7). */                                // | || [POD] STR_ALN   ||
  uint16_t pacer_max_delta_ms;     /**< Cornerstone delta clamp [16..1000] (bytes 8..9). */                          // | || [POD] PCR_DLT   ||
  uint8_t pacer_max_substeps;      /**< Cornerstone max substeps [1..16] (byte 10). */                               // | || [POD] PCR_SUB   ||
  uint8_t reserved_pad;            /**< Explicit zero pad locked == 0 (byte 11). */                                  // | || [POD] CFG_PAD   ||
} omnicode_cap_bus_cfg_t;                                                                                          // ==| || [POD] END_CFG   ||
/** @brief Stack-only 20B POD Flight Card carrying 64B bus pins, T4 rails & 0x07 baton. */                           // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_cap_bus_flight_card {                                                                        // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev;     /**< Rev matching OMNI_CAP_BUS_INTERFACE_REV (bytes 0..3). */                          // | || [FC] INTF_REV   ||
  uint16_t valid_cap_mask16;  /**< Exhaustive 16-bit HAL mask == 0xFFFF (bytes 4..5). */                             // | || [FC] MASK_FFFF  ||
  uint8_t surface_count;      /**< Disjoint HAL surface count == 7 (byte 6). */                                      // | || [FC] SURFS_7    ||
  uint8_t desc_bytes;         /**< Fixed HalBusDescriptor POD size == 64 (byte 7). */                                // | || [FC] DESC_64    ||
  uint8_t mode_mask;          /**< Resolved Leaf 2 mode mask in [0x08..0x0F] (byte 8). */                            // | || [FC] MODE_MSK   ||
  uint8_t upstream_mask;      /**< Active upstream Floor 4A Leaf 1 mask 0x03 (byte 9). */                            // | || [FC] UP_MASK    ||
  uint8_t source;             /**< Provenance bus_source_t (0..3, byte 10). */                                       // | || [FC] SOURCE     ||
  uint8_t commit_ok;          /**< Closing commit latch (1=pass_on/rest, 0=locked, byte 11). */                      // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;         /**< Block 4 A.1 static/partition caliber verdict (byte 12). */                        // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;       /**< Block 4 A.2 fault-inversion & @-7 guard verdict (byte 13). */                     // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;          /**< Block 4 A.3 4-Signal Quad triad_gate (byte 14). */                                // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;         /**< Block 4 A.4 synthesis/FaithNet/table emergence (byte 15). */                      // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;           /**< Macro CPI- ground clarity (+1/0/-1/-2, byte 16). */                               // | || [FC] MACRO_CPI  ||
  int8_t micro_si;            /**< Micro -SI execution control state (+1/0/-1/-2, byte 17). */                       // | || [FC] MICRO_SI   ||
  int8_t final_t4;            /**< Composite meet(macro_cpi, micro_si) (byte 18). */                                 // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;         /**< Floor 4A baton (0x07 on commit_ok=1, else 0, byte 19). */                         // | || [FC] BATON_MSK  ||
} omnicode_cap_bus_flight_card_t;                                                                                  // ==| || [FC] END_FC     ||
/** @brief Internal narrowing-safe aliases for single-line default 12B policy card initializer. */                   // | || [O.4.3] DOC_SH  ||
#define OMNI_CB_R ((uint16_t)OMNI_CAP_BUS_AXIOM_REV)                                                                 // | || [O.4.3] SH_REV  ||
#define OMNI_CB_M ((uint8_t)OMNI_CAP_BUS_DEF_MODE_MASK)                                                              // | || [O.4.3] SH_MOD  ||
#define OMNI_CB_O ((uint8_t)OMNI_CAP_BUS_ENFORCE_OFFLINE_EGRESS)                                                     // | || [O.4.3] SH_OFF  ||
#define OMNI_CB_G ((uint8_t)OMNI_CAP_BUS_ALLOW_GLOBAL_EGRESS)                                                        // | || [O.4.3] SH_GLB  ||
#define OMNI_CB_N ((uint8_t)OMNI_CAP_BUS_OFFLINE_MAX_RUNG)                                                           // | || [O.4.3] SH_RNG  ||
#define OMNI_CB_Z ((uint8_t)OMNI_CAP_BUS_STRICT_RESERVED_ZERO)                                                       // | || [O.4.3] SH_RSV  ||
#define OMNI_CB_A ((uint8_t)OMNI_CAP_BUS_STRICT_PTR_ALIGN)                                                           // | || [O.4.3] SH_ALN  ||
#define OMNI_CB_D ((uint16_t)OMNI_CAP_BUS_PACER_MAX_DELTA_MS)                                                        // | || [O.4.3] SH_DLT  ||
#define OMNI_CB_S ((uint8_t)OMNI_CAP_BUS_PACER_MAX_SUBSTEPS)                                                         // | || [O.4.3] SH_SUB  ||
#define OMNI_CB_P OMNI_CAP_BUS_ZERO_U8                                                                               // | || [O.4.3] SH_PAD  ||
#define OMNI_CB_DHEAD OMNI_CB_R, OMNI_CB_M, OMNI_CB_O, OMNI_CB_G, OMNI_CB_N                                          // | || [O.4.3] SH_DHD  ||
#define OMNI_CB_DTAIL OMNI_CB_Z, OMNI_CB_A, OMNI_CB_D, OMNI_CB_S, OMNI_CB_P                                          // | || [O.4.3] SH_DTL  ||
/** @brief Compiled active 12B policy card built from O.3 rev & all 8 O.4.2 bus valves. */                           // | || [O.4.3] DOC_INI ||
#define OMNI_CAP_BUS_DEFAULT_CFG {OMNI_CB_DHEAD, OMNI_CB_DTAIL}                                                      // | || [O.4.3] DFLT_CF ||
/** @brief Internal baseline aliases for pure O.3 un-overridden fallback 12B policy card. */                         // | || [O.4.3] DOC_FB  ||
#define OMNI_CB_FM ((uint8_t)OMNI_CAP_BUS_MODE_ALL)                                                                  // | || [O.4.3] FB_MOD  ||
#define OMNI_CB_FO OMNI_CAP_BUS_ONE_U8                                                                               // | || [O.4.3] FB_OFF  ||
#define OMNI_CB_FG OMNI_CAP_BUS_ZERO_U8                                                                              // | || [O.4.3] FB_GLB  ||
#define OMNI_CB_FN ((uint8_t)OMNI_FAITHNET_RUNG_LOCAL)                                                               // | || [O.4.3] FB_RNG  ||
#define OMNI_CB_FZ OMNI_CAP_BUS_ONE_U8                                                                               // | || [O.4.3] FB_RSV  ||
#define OMNI_CB_FA OMNI_CAP_BUS_ONE_U8                                                                               // | || [O.4.3] FB_ALN  ||
#define OMNI_CB_FD ((uint16_t)OMNI_CAP_BUS_PACER_DELTA_DEFAULT_MS)                                                   // | || [O.4.3] FB_DLT  ||
#define OMNI_CB_FS ((uint8_t)OMNI_CAP_BUS_PACER_SUBSTEPS_DEFAULT)                                                    // | || [O.4.3] FB_SUB  ||
#define OMNI_CB_FHEAD OMNI_CB_R, OMNI_CB_FM, OMNI_CB_FO, OMNI_CB_FG, OMNI_CB_FN                                      // | || [O.4.3] FB_FHD  ||
#define OMNI_CB_FTAIL OMNI_CB_FZ, OMNI_CB_FA, OMNI_CB_FD, OMNI_CB_FS, OMNI_CB_P                                      // | || [O.4.3] FB_FTL  ||
/** @brief Pure baseline survival fallback 12B policy card pinned directly to O.3 ideal rails. */                    // | || [O.4.3] DOC_FBC ||
#define OMNI_CAP_BUS_FALLBACK_CFG {OMNI_CB_FHEAD, OMNI_CB_FTAIL}                                                     // | || [O.4.3] FLBK_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Maps all 16 peripheral probes onto 7 clear dashboard gauges (clock, display, audio,    : || [O.5] HUMAN     ||
// ||   :   input, storage, comms, power), keeps internet egress barred by default, and locks frame pacing cleanly.     : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Completes Static Hemisphere X for Floor 4A Leaf 2 (`0x04` -> `0x07`)    : || [O.5] ENGINE    ||
// ||   :   over prelude/cells/codes/types/envelope: 64B @-7 bus POD, 16b/7-surf partition, 8 valves & 120B table.      : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : 64B @-7 bus POD, 16 HAL bits, 7 surfaces, FaithNet Rung<=3 & 8 clamped valves locked; yielding -> BODY.       : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | 64B @-7 HAL Bus, 7 Surfaces & FaithNet   | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] @-7 & Surfaces | [B.2] Policy/DAR | [B.3] Synthesis/Table | [B.4] WHY & Contract    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Operational Leaf 2 Cogs (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-+ || [B.0] ORG_CHART ||
// || | - [B.1] [Square]   @-7 Guard & Surfaces   : 8B ptr guard (0xF8), 16b/7-surf partition, tiers & FaithNet rungs.  | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> Policy, Meet & DAR     : t4_meet, default/fallback_cfg, 2-bit provenance, resolve & DAR map. | || [B.0] COG_2     ||
// || | - [B.3] {Circle}   Synthesis & Hydration  : clear, coherent, ct_eq, 64B bus synthesize & 120B table hydration.  | || [B.0] COG_3     ||
// || | - [B.4] {Circle}   Dual WHY & Contract    : Z=-1 stewardship summary & 6-key @body_contract (subsystems=3).     | || [B.0] COG_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Option 4 @-7 Ptr Alignment, 7-Surface Partition & FaithNet Rungs | Z=0 COGS ]-----------------+ || [B.1] CATALOG   ||
// || | DOC: WHAT - Validates @-7 8B alignment, partitions 16 HAL bits into 7 surfaces & bounds FaithNet rungs 0..4.    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees O(1) exhaustive surface lookup & zero accidental Rung-4 global egress during boot.       | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 exposes ptr/mask/surface lookups; B.1.2 derives per-surface tiers & offline FaithNet rungs.   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Option 4 @-7 Alignment, Clean Mask Predicates & 7-Surface Exhaustive Partition ]------------------- | || [B.1.1] SURFS   ||
/** @brief Return true iff Option 4 @-7 HalBusDescriptor address is non-null and 8B-aligned. */                      // | || [B.1.1] DOC_ALN ||
OMNI_NODISCARD static inline bool omni_cap_bus_ptr_is_aligned(uint64_t bus_addr) OMNI_NOEXCEPT {                     // | || [B.1.1] FN_ALN  ||
  const uint64_t align_mask = (uint64_t)OMNI_HAL_BUS_PTR_ALIGN_BYTES - (uint64_t)1U;                                 // | || [B.1.1] ALN_MK  ||
  return (bus_addr != OMNI_CAP_BUS_ZERO_U64) && ((bus_addr & align_mask) == OMNI_CAP_BUS_ZERO_U64);                // ==| || [B.1.1] ALN_RET ||
}                                                                                                                    // | || [B.1.1] END_ALN ||
/** @brief Return true iff low mask bits 16..63 == 0 and ext mask bits 8..63 == 0 (Rev 5 clean). */                  // | || [B.1.1] DOC_CLN ||
OMNI_NODISCARD static inline bool omni_cap_bus_mask64_is_clean(                                                      // | || [B.1.1] FN_CLN1 ||
    uint64_t ready_mask64, uint64_t ext_ready_mask64                                                                 // | || [B.1.1] FN_CLN2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.1] FN_CLN3 ||
  return ((ready_mask64 & ~((uint64_t)OMNI_HAL_CAP_VALID_MASK16)) == OMNI_CAP_BUS_ZERO_U64)                          // | || [B.1.1] CLN_LO  ||
      && ((ext_ready_mask64 & ~((uint64_t)OMNI_HAL_EXT_KNOWN_MASK64)) == OMNI_CAP_BUS_ZERO_U64);                   // ==| || [B.1.1] CLN_RET ||
}                                                                                                                    // | || [B.1.1] END_CLN ||
/** @brief Return true iff bus is non-null and carries every requested OMNI_HAL_EXT_* flag bit. */                   // | || [B.1.1] DOC_EXT ||
OMNI_NODISCARD static inline bool omni_hal_bus_has_ext_cap(                                                          // | || [B.1.1] FN_EXT1 ||
    const omnicode_hal_bus_descriptor_t *bus, uint64_t ext_mask                                                      // | || [B.1.1] FN_EXT2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.1] FN_EXT3 ||
  if ((bus == OMNI_NULL) || (ext_mask == OMNI_CAP_BUS_ZERO_U64)) {                                                   // | || [B.1.1] EX_NUL  ||
    return false;                                                                                                    // | || [B.1.1] EX_RF   ||
  }                                                                                                                  // | || [B.1.1] EX_ENL  ||
  return (bus->ext_ready_mask64 & ext_mask) == ext_mask;                                                           // ==| || [B.1.1] EX_RET  ||
}                                                                                                                    // | || [B.1.1] END_EXT ||
/** @brief Return true iff surface_id lies within the 7 HAL peripheral surfaces [0..6]. */                           // | || [B.1.1] DOC_SV  ||
OMNI_NODISCARD static inline bool omni_cap_bus_surface_is_valid(uint8_t surface_id) OMNI_NOEXCEPT {                  // | || [B.1.1] FN_SV   ||
  return surface_id < (uint8_t)OMNI_HAL_SURFACE_COUNT;                                                             // ==| || [B.1.1] SV_RET  ||
}                                                                                                                    // | || [B.1.1] END_SV  ||
/** @brief Return disjoint 16-bit cap partition mask for surface_id 0..6 (or 0 on OOB). */                           // | || [B.1.1] DOC_SM  ||
OMNI_NODISCARD static inline uint16_t                                                                                // | || [B.1.1] RET_SM  ||
omni_cap_bus_surface_cap_mask16(uint8_t surface_id) OMNI_NOEXCEPT {                                                  // | || [B.1.1] FN_SM   ||
  if (surface_id == (uint8_t)OMNI_HAL_SURF_CLOCK_ENTROPY) {                                                          // | || [B.1.1] SM_0    ||
    return (uint16_t)OMNI_HAL_SURF_MASK_CLOCK_ENTROPY;                                                               // | || [B.1.1] SM_R0   ||
  }                                                                                                                  // | || [B.1.1] SM_E0   ||
  if (surface_id == (uint8_t)OMNI_HAL_SURF_DISPLAY) {                                                                // | || [B.1.1] SM_1    ||
    return (uint16_t)OMNI_HAL_SURF_MASK_DISPLAY;                                                                     // | || [B.1.1] SM_R1   ||
  }                                                                                                                  // | || [B.1.1] SM_E1   ||
  if (surface_id == (uint8_t)OMNI_HAL_SURF_AUDIO) {                                                                  // | || [B.1.1] SM_2    ||
    return (uint16_t)OMNI_HAL_SURF_MASK_AUDIO;                                                                       // | || [B.1.1] SM_R2   ||
  }                                                                                                                  // | || [B.1.1] SM_E2   ||
  if (surface_id == (uint8_t)OMNI_HAL_SURF_INPUT) {                                                                  // | || [B.1.1] SM_3    ||
    return (uint16_t)OMNI_HAL_SURF_MASK_INPUT;                                                                       // | || [B.1.1] SM_R3   ||
  }                                                                                                                  // | || [B.1.1] SM_E3   ||
  if (surface_id == (uint8_t)OMNI_HAL_SURF_STORAGE) {                                                                // | || [B.1.1] SM_4    ||
    return (uint16_t)OMNI_HAL_SURF_MASK_STORAGE;                                                                     // | || [B.1.1] SM_R4   ||
  }                                                                                                                  // | || [B.1.1] SM_E4   ||
  if (surface_id == (uint8_t)OMNI_HAL_SURF_COMMS) {                                                                  // | || [B.1.1] SM_5    ||
    return (uint16_t)OMNI_HAL_SURF_MASK_COMMS;                                                                       // | || [B.1.1] SM_R5   ||
  }                                                                                                                  // | || [B.1.1] SM_E5   ||
  if (surface_id == (uint8_t)OMNI_HAL_SURF_POWER_THERMAL) {                                                          // | || [B.1.1] SM_6    ||
    return (uint16_t)OMNI_HAL_SURF_MASK_POWER_THERMAL;                                                               // | || [B.1.1] SM_R6   ||
  }                                                                                                                  // | || [B.1.1] SM_E6   ||
  return OMNI_CAP_BUS_ZERO_U16;                                                                                    // ==| || [B.1.1] SM_RET  ||
}                                                                                                                    // | || [B.1.1] END_SM  ||
/** @brief Return owning HAL surface id [0..6] for bit index [0..15] (or 0xFF on OOB). */                            // | || [B.1.1] DOC_SB  ||
OMNI_NODISCARD static inline uint8_t omni_cap_bus_surface_for_bit(uint8_t bit_idx) OMNI_NOEXCEPT {                   // | || [B.1.1] FN_SB   ||
  uint16_t bit_mask;                                                                                                 // | || [B.1.1] SB_BM   ||
  uint8_t sid;                                                                                                       // | || [B.1.1] SB_SID  ||
  if (bit_idx >= (uint8_t)OMNI_HAL_CAP_BIT_COUNT) {                                                                  // | || [B.1.1] SB_OOB  ||
    return OMNI_CAP_BUS_INVALID_U8;                                                                                  // | || [B.1.1] SB_RFF  ||
  }                                                                                                                  // | || [B.1.1] SB_EOB  ||
  bit_mask = (uint16_t)((uint16_t)1U << bit_idx);                                                                    // | || [B.1.1] SB_SHF  ||
  for (sid = OMNI_CAP_BUS_ZERO_U8; sid < (uint8_t)OMNI_HAL_SURFACE_COUNT; ++sid) {                                   // | || [B.1.1] SB_LP   ||
    if ((omni_cap_bus_surface_cap_mask16(sid) & bit_mask) != OMNI_CAP_BUS_ZERO_U16) {                                // | || [B.1.1] SB_HIT  ||
      return sid;                                                                                                    // | || [B.1.1] SB_RS   ||
    }                                                                                                                // | || [B.1.1] SB_EH   ||
  }                                                                                                                  // | || [B.1.1] SB_ELP  ||
  return OMNI_CAP_BUS_INVALID_U8;                                                                                  // ==| || [B.1.1] SB_RET  ||
}                                                                                                                    // | || [B.1.1] END_SB  ||
/** @brief Return true iff at least one capability bit belonging to surface_id is live. */                           // | || [B.1.1] DOC_SR  ||
OMNI_NODISCARD static inline bool omni_cap_bus_surface_is_ready(                                                     // | || [B.1.1] FN_SR1  ||
    uint64_t ready_mask64, uint8_t surface_id                                                                        // | || [B.1.1] FN_SR2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.1] FN_SR3  ||
  const uint16_t smask = omni_cap_bus_surface_cap_mask16(surface_id);                                                // | || [B.1.1] SR_MSK  ||
  return (smask != OMNI_CAP_BUS_ZERO_U16)                                                                            // | || [B.1.1] SR_NZ   ||
      && ((ready_mask64 & (uint64_t)smask) != OMNI_CAP_BUS_ZERO_U64);                                              // ==| || [B.1.1] SR_RET  ||
}                                                                                                                    // | || [B.1.1] END_SR  ||
/** @brief Compute 7-bit HAL surface presence mask [0x00..0x7F] from ready_mask64. */                                // | || [B.1.1] DOC_SMK ||
OMNI_NODISCARD static inline uint8_t                                                                                 // | || [B.1.1] RET_SMK ||
omni_cap_bus_surface_mask(uint64_t ready_mask64) OMNI_NOEXCEPT {                                                     // | || [B.1.1] FN_SMK  ||
  uint8_t mask = OMNI_CAP_BUS_ZERO_U8;                                                                               // | || [B.1.1] MK_ACC  ||
  uint8_t sid;                                                                                                       // | || [B.1.1] MK_SID  ||
  for (sid = OMNI_CAP_BUS_ZERO_U8; sid < (uint8_t)OMNI_HAL_SURFACE_COUNT; ++sid) {                                   // | || [B.1.1] MK_LP   ||
    if (omni_cap_bus_surface_is_ready(ready_mask64, sid)) {                                                          // | || [B.1.1] MK_HIT  ||
      mask = (uint8_t)(mask | (uint8_t)((uint8_t)1U << sid));                                                        // | || [B.1.1] MK_OR   ||
    }                                                                                                                // | || [B.1.1] MK_EH   ||
  }                                                                                                                  // | || [B.1.1] MK_ELP  ||
  return mask;                                                                                                     // ==| || [B.1.1] MK_RET  ||
}                                                                                                                    // | || [B.1.1] END_SMK ||
// || | ---[ B.1.2: Per-Surface Tier Derivation (Capped by Envelope) & FaithNet Rung Classification ]-----------------  | || [B.1.2] TIERS   ||
/** @brief Derive active tier [0/1/2] (or 0xFF absent) for one HAL surface capped by env_tier. */                    // | || [B.1.2] DOC_ST  ||
OMNI_NODISCARD static inline uint8_t omni_cap_bus_surface_tier_for_mask(                                             // | || [B.1.2] FN_ST1  ||
    uint64_t ready_mask64, uint8_t surface_id, uint8_t env_tier                                                      // | || [B.1.2] FN_ST2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_ST3  ||
  uint16_t sb;                                                                                                       // | || [B.1.2] ST_SB   ||
  uint8_t tier = (uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN;                                                                 // | || [B.1.2] ST_TR   ||
  if (!omni_cap_bus_surface_is_valid(surface_id) || !omni_cap_envelope_tier_is_active(env_tier)) {                   // | || [B.1.2] ST_OOB  ||
    return (uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL;                                                                 // | || [B.1.2] ST_RFF  ||
  }                                                                                                                  // | || [B.1.2] ST_EOB  ||
  sb = (uint16_t)(ready_mask64 & (uint64_t)omni_cap_bus_surface_cap_mask16(surface_id));                             // | || [B.1.2] ST_MSK  ||
  if (sb == OMNI_CAP_BUS_ZERO_U16) {                                                                                 // | || [B.1.2] ST_ABS  ||
    return (uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL;                                                                 // | || [B.1.2] ST_RA   ||
  }                                                                                                                  // | || [B.1.2] ST_EAB  ||
  if (surface_id == (uint8_t)OMNI_HAL_SURF_CLOCK_ENTROPY) {                                                          // | || [B.1.2] ST_S0   ||
    if ((sb & (uint16_t)OMNI_HAL_CAP_VIRT_HW_ACCEL) != OMNI_CAP_BUS_ZERO_U16) {                                      // | || [B.1.2] S0_MX   ||
      tier = (uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX;                                                                  // | || [B.1.2] S0_T2   ||
    } else if ((sb & (uint16_t)OMNI_HAL_CAP_ENTROPY_HW) != OMNI_CAP_BUS_ZERO_U16) {                                  // | || [B.1.2] S0_ID   ||
      tier = (uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL;                                                                   // | || [B.1.2] S0_T1   ||
    }                                                                                                                // | || [B.1.2] S0_END  ||
  } else if (surface_id == (uint8_t)OMNI_HAL_SURF_DISPLAY) {                                                         // | || [B.1.2] ST_S1   ||
    if ((sb & (uint16_t)OMNI_HAL_CAP_AI_GPU_COMPUTE) != OMNI_CAP_BUS_ZERO_U16) {                                     // | || [B.1.2] S1_MX   ||
      tier = (uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX;                                                                  // | || [B.1.2] S1_T2   ||
    } else if ((sb & (uint16_t)OMNI_HAL_CAP_DISPLAY_GPU_ACCEL) != OMNI_CAP_BUS_ZERO_U16) {                           // | || [B.1.2] S1_ID   ||
      tier = (uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL;                                                                   // | || [B.1.2] S1_T1   ||
    }                                                                                                                // | || [B.1.2] S1_END  ||
  } else if (surface_id == (uint8_t)OMNI_HAL_SURF_AUDIO) {                                                           // | || [B.1.2] ST_S2   ||
    if ((sb & (uint16_t)OMNI_HAL_CAP_AUDIO_FULL_DUPLEX_48K) != OMNI_CAP_BUS_ZERO_U16) {                              // | || [B.1.2] S2_ID   ||
      tier = (uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX;                                                                  // | || [B.1.2] S2_T2   ||
    }                                                                                                                // | || [B.1.2] S2_END  ||
  } else if (surface_id == (uint8_t)OMNI_HAL_SURF_INPUT) {                                                           // | || [B.1.2] ST_S3   ||
    if ((sb & (uint16_t)OMNI_HAL_CAP_INPUT_HID_RING) != OMNI_CAP_BUS_ZERO_U16) {                                     // | || [B.1.2] S3_ID   ||
      tier = (uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX;                                                                  // | || [B.1.2] S3_T2   ||
    }                                                                                                                // | || [B.1.2] S3_END  ||
  } else if (surface_id == (uint8_t)OMNI_HAL_SURF_STORAGE) {                                                         // | || [B.1.2] ST_S4   ||
    if ((sb & (uint16_t)OMNI_HAL_CAP_STORAGE_NVME_DIRECT) != OMNI_CAP_BUS_ZERO_U16) {                                // | || [B.1.2] S4_ID   ||
      tier = (uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX;                                                                  // | || [B.1.2] S4_T2   ||
    }                                                                                                                // | || [B.1.2] S4_END  ||
  } else if (surface_id == (uint8_t)OMNI_HAL_SURF_COMMS) {                                                           // | || [B.1.2] ST_S5   ||
    if ((sb & (uint16_t)OMNI_HAL_CAP_COMMS_WIFI_ZEROBRICK) != OMNI_CAP_BUS_ZERO_U16) {                               // | || [B.1.2] S5_ID   ||
      tier = (uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX;                                                                  // | || [B.1.2] S5_T2   ||
    }                                                                                                                // | || [B.1.2] S5_END  ||
  } else if ((sb & (uint16_t)OMNI_HAL_CAP_POWER_LIVE_TELEMETRY) != OMNI_CAP_BUS_ZERO_U16) {                          // | || [B.1.2] ST_S6   ||
    tier = (uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX;                                                                    // | || [B.1.2] S6_T2   ||
  }                                                                                                                  // | || [B.1.2] ST_ELSE ||
  return (tier > env_tier) ? env_tier : tier;                                                                      // ==| || [B.1.2] ST_RET  ||
}                                                                                                                    // | || [B.1.2] END_ST  ||
/** @brief Return true iff FaithNet rung lies within canonical rungs [0..4]. */                                      // | || [B.1.2] DOC_RV  ||
OMNI_NODISCARD static inline bool omni_cap_bus_rung_is_valid(uint8_t rung) OMNI_NOEXCEPT {                           // | || [B.1.2] FN_RV   ||
  return rung <= (uint8_t)OMNI_FAITHNET_RUNG_GLOBAL;                                                               // ==| || [B.1.2] RV_RET  ||
}                                                                                                                    // | || [B.1.2] END_RV  ||
/** @brief Return true iff Cornerstone pacer delta [16..1000] & substeps [1..16] lie inside O.3. */                  // | || [B.1.2] DOC_PV  ||
OMNI_NODISCARD static inline bool omni_cap_bus_pacer_is_valid(                                                       // | || [B.1.2] FN_PV1  ||
    uint16_t max_delta_ms, uint8_t max_substeps                                                                      // | || [B.1.2] FN_PV2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_PV3  ||
  return (max_delta_ms >= (uint16_t)OMNI_CAP_BUS_PACER_DELTA_MIN_MS)                                                 // | || [B.1.2] PV_DL1  ||
      && (max_delta_ms <= (uint16_t)OMNI_CAP_BUS_PACER_DELTA_MAX_MS)                                                 // | || [B.1.2] PV_DL2  ||
      && (max_substeps >= (uint8_t)OMNI_CAP_BUS_PACER_SUBSTEPS_MIN)                                                  // | || [B.1.2] PV_SB1  ||
      && (max_substeps <= (uint8_t)OMNI_CAP_BUS_PACER_SUBSTEPS_MAX);                                               // ==| || [B.1.2] PV_RET  ||
}                                                                                                                    // | || [B.1.2] END_PV  ||
/** @brief Return true iff viewport columns [80..512] & rows [24..200] lie inside O.3 rails. */                      // | || [B.1.2] DOC_VV  ||
OMNI_NODISCARD static inline bool omni_cap_bus_view_is_valid(                                                        // | || [B.1.2] FN_VV1  ||
    uint16_t view_cols, uint16_t view_rows                                                                           // | || [B.1.2] FN_VV2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_VV3  ||
  return (view_cols >= (uint16_t)OMNI_CAP_BUS_VIEW_COLS_MIN)                                                         // | || [B.1.2] VV_C1   ||
      && (view_cols <= (uint16_t)OMNI_CAP_BUS_VIEW_COLS_MAX)                                                         // | || [B.1.2] VV_C2   ||
      && (view_rows >= (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_MIN)                                                         // | || [B.1.2] VV_R1   ||
      && (view_rows <= (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_MAX);                                                      // ==| || [B.1.2] VV_RET  ||
}                                                                                                                    // | || [B.1.2] END_VV  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> T4 Meet-Lattice, 2-Bit Provenance, Policy Resolver & DAR Sentinels | Z=0 POLICY ]-----------+ || [B.2] POLICY    ||
// || | DOC: WHAT - Joins T4 verdicts, resolves 8 bus valves with 2-bit provenance & maps DAR sentinels (0xF8/0xF3).    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces Null-Sink-Dominance, BUS_LOCK, offline-first Rung<=3 & zero-mutation on bad policy cards.  | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 runs t4_meet/validate/resolve_cfg_from; B.2.2 runs ptr_sentinel, rung_from_mask & fault map.  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: T4 Meet, Active/Fallback Cards, 2-Bit Provenance & Null-Sink-Dominant Policy Resolver ]-----------  | || [B.2.1] RESOLVE ||
/** @brief Combine two Leaf 2 -SI control verdicts under T4 severity meet-lattice. */                                // | || [B.2.1] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_cap_bus_status omni_cap_bus_t4_meet(                                      // | || [B.2.1] FN_MT1  ||
    enum omnicode_cap_bus_status a, enum omnicode_cap_bus_status b                                                   // | || [B.2.1] FN_MT2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_MT3  ||
  return ((int)a <= (int)b) ? a : b;                                                                               // ==| || [B.2.1] MT_RET  ||
}                                                                                                                    // | || [B.2.1] END_MT  ||
/** @brief Return the compiled active 12B Leaf 2 policy card (O.4.1/O.4.2 valves). */                                // | || [B.2.1] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_cap_bus_cfg_t omni_cap_bus_default_cfg(void) OMNI_NOEXCEPT {                   // | || [B.2.1] FN_DCF  ||
  const omnicode_cap_bus_cfg_t cfg = OMNI_CAP_BUS_DEFAULT_CFG;                                                       // | || [B.2.1] DCF_INI ||
  return cfg;                                                                                                      // ==| || [B.2.1] DCF_RET ||
}                                                                                                                    // | || [B.2.1] END_DCF ||
/** @brief Return the immutable pure-O.3 survival fallback 12B Leaf 2 policy card. */                                // | || [B.2.1] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_cap_bus_cfg_t omni_cap_bus_fallback_cfg(void) OMNI_NOEXCEPT {                  // | || [B.2.1] FN_FCF  ||
  const omnicode_cap_bus_cfg_t cfg = OMNI_CAP_BUS_FALLBACK_CFG;                                                      // | || [B.2.1] FCF_INI ||
  return cfg;                                                                                                      // ==| || [B.2.1] FCF_RET ||
}                                                                                                                    // | || [B.2.1] END_FCF ||
/** @brief Validate a 12B Leaf 2 policy card against O.3 rails (HALT/ROLLBACK/AWAIT/PROCEED). */                     // | || [B.2.1] DOC_VLC ||
OMNI_NODISCARD static inline enum omnicode_cap_bus_status omni_cap_bus_validate_cfg(                                 // | || [B.2.1] FN_VLC1 ||
    const omnicode_cap_bus_cfg_t *cfg                                                                                // | || [B.2.1] FN_VLC2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_VLC3 ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.2.1] VL_NUL  ||
    return OMNI_CAP_BUS_ROLLBACK;                                                                                    // | || [B.2.1] VL_RNL  ||
  }                                                                                                                  // | || [B.2.1] VL_ENL  ||
  if ((cfg->interface_rev == OMNI_CAP_BUS_ZERO_U16)                                                                  // | || [B.2.1] VL_VD1  ||
      || (cfg->interface_rev == OMNI_CAP_BUS_VOID_U16)) {                                                            // | || [B.2.1] VL_VD2  ||
    return OMNI_CAP_BUS_HALT;                                                                                        // | || [B.2.1] VL_RVD  ||
  }                                                                                                                  // | || [B.2.1] VL_EVD  ||
  if ((cfg->mode_mask & (uint8_t)OMNI_CAP_BUS_MODE_BUS_LOCK) == OMNI_CAP_BUS_ZERO_U8) {                              // | || [B.2.1] VL_LCK  ||
    return OMNI_CAP_BUS_HALT;                                                                                        // | || [B.2.1] VL_RLK  ||
  }                                                                                                                  // | || [B.2.1] VL_ELK  ||
  if ((cfg->enforce_offline_egress == OMNI_CAP_BUS_ONE_U8)                                                           // | || [B.2.1] VL_EG1  ||
      && (cfg->allow_global_egress == OMNI_CAP_BUS_ONE_U8)) {                                                        // | || [B.2.1] VL_EG2  ||
    return OMNI_CAP_BUS_HALT;                                                                                        // | || [B.2.1] VL_REG  ||
  }                                                                                                                  // | || [B.2.1] VL_EEG  ||
  if ((cfg->interface_rev != (uint16_t)OMNI_CAP_BUS_INTERFACE_REV)                                                   // | || [B.2.1] VL_RV   ||
      || (cfg->mode_mask > (uint8_t)OMNI_CAP_BUS_MODE_ALL)                                                           // | || [B.2.1] VL_MMX  ||
      || (cfg->enforce_offline_egress > OMNI_CAP_BUS_ONE_U8)                                                         // | || [B.2.1] VL_OOB1 ||
      || (cfg->allow_global_egress > OMNI_CAP_BUS_ONE_U8)                                                            // | || [B.2.1] VL_OOB2 ||
      || (cfg->offline_max_rung < (uint8_t)OMNI_FAITHNET_OFFLINE_RUNG_MIN)                                           // | || [B.2.1] VL_RNL2 ||
      || (cfg->offline_max_rung > (uint8_t)OMNI_FAITHNET_OFFLINE_RUNG_MAX)                                           // | || [B.2.1] VL_RNH  ||
      || (cfg->strict_reserved_zero > OMNI_CAP_BUS_ONE_U8)                                                           // | || [B.2.1] VL_RSV  ||
      || (cfg->strict_ptr_align > OMNI_CAP_BUS_ONE_U8)                                                               // | || [B.2.1] VL_ALN  ||
      || !omni_cap_bus_pacer_is_valid(cfg->pacer_max_delta_ms, cfg->pacer_max_substeps)                              // | || [B.2.1] VL_PCR  ||
      || (cfg->reserved_pad != OMNI_CAP_BUS_ZERO_U8)) {                                                              // | || [B.2.1] VL_PAD  ||
    return OMNI_CAP_BUS_ROLLBACK;                                                                                    // | || [B.2.1] VL_RRB  ||
  }                                                                                                                  // | || [B.2.1] VL_ERB  ||
  if ((cfg->mode_mask != (uint8_t)OMNI_CAP_BUS_MODE_ALL)                                                             // | || [B.2.1] VL_AW1  ||
      || (cfg->enforce_offline_egress == OMNI_CAP_BUS_ZERO_U8)                                                       // | || [B.2.1] VL_AW2  ||
      || (cfg->strict_reserved_zero == OMNI_CAP_BUS_ZERO_U8)                                                         // | || [B.2.1] VL_AW3  ||
      || (cfg->strict_ptr_align == OMNI_CAP_BUS_ZERO_U8)) {                                                          // | || [B.2.1] VL_AW4  ||
    return OMNI_CAP_BUS_AWAIT;                                                                                       // | || [B.2.1] VL_RAW  ||
  }                                                                                                                  // | || [B.2.1] VL_EAW  ||
  return OMNI_CAP_BUS_PROCEED;                                                                                     // ==| || [B.2.1] VL_RET  ||
}                                                                                                                    // | || [B.2.1] END_VLC ||
/** @brief Return true iff src lies inside the valid 2-bit provenance range [0..3]. */                               // | || [B.2.1] DOC_SV  ||
OMNI_NODISCARD static inline bool omni_cap_bus_source_is_valid(                                                      // | || [B.2.1] FN_SV1  ||
    omnicode_cap_bus_source_t src                                                                                    // | || [B.2.1] FN_SV2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_SV3  ||
  return ((int)src >= (int)OMNI_CAP_BUS_SRC_FALLBACK)                                                                // | || [B.2.1] SV_LO   ||
      && ((int)src <= (int)OMNI_CAP_BUS_SRC_CONFIG_DATA);                                                          // ==| || [B.2.1] SV_RET  ||
}                                                                                                                    // | || [B.2.1] END_SV  ||
/** @brief Return true iff provenance tag represents pure survival fallback (0b00). */                               // | || [B.2.1] DOC_SF  ||
OMNI_NODISCARD static inline bool omni_cap_bus_source_is_fallback(                                                   // | || [B.2.1] FN_SF1  ||
    omnicode_cap_bus_source_t src                                                                                    // | || [B.2.1] FN_SF2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_SF3  ||
  return src == OMNI_CAP_BUS_SRC_FALLBACK;                                                                         // ==| || [B.2.1] SF_RET  ||
}                                                                                                                    // | || [B.2.1] END_SF  ||
/** @brief Return true iff valid provenance carries the config bit (0b01 or 0b11). */                                // | || [B.2.1] DOC_SC  ||
OMNI_NODISCARD static inline bool omni_cap_bus_source_has_config(                                                    // | || [B.2.1] FN_SC1  ||
    omnicode_cap_bus_source_t src                                                                                    // | || [B.2.1] FN_SC2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_SC3  ||
  return omni_cap_bus_source_is_valid(src)                                                                           // | || [B.2.1] SC_VLD  ||
      && ((((unsigned)src) & (unsigned)OMNI_CAP_BUS_SRC_CONFIG) != 0U);                                            // ==| || [B.2.1] SC_RET  ||
}                                                                                                                    // | || [B.2.1] END_SC  ||
/** @brief Return true iff valid provenance carries the data bit (0b10 or 0b11). */                                  // | || [B.2.1] DOC_SD  ||
OMNI_NODISCARD static inline bool omni_cap_bus_source_has_data(                                                      // | || [B.2.1] FN_SD1  ||
    omnicode_cap_bus_source_t src                                                                                    // | || [B.2.1] FN_SD2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_SD3  ||
  return omni_cap_bus_source_is_valid(src)                                                                           // | || [B.2.1] SD_VLD  ||
      && ((((unsigned)src) & (unsigned)OMNI_CAP_BUS_SRC_DATA) != 0U);                                              // ==| || [B.2.1] SD_RET  ||
}                                                                                                                    // | || [B.2.1] END_SD  ||
/** @brief Provenance-aware Null-Sink-Dominant resolver (HALT beats NULL sink or bad src). */                        // | || [B.2.1] DOC_RF  ||
OMNI_NODISCARD static inline enum omnicode_cap_bus_status omni_cap_bus_resolve_cfg_from(                             // | || [B.2.1] FN_RF1  ||
    const omnicode_cap_bus_cfg_t *cfg,                                                                               // | || [B.2.1] FN_RF2  ||
    omnicode_cap_bus_source_t caller_src,                                                                            // | || [B.2.1] FN_RF3  ||
    omnicode_cap_bus_cfg_t *OMNI_RESTRICT out_cfg,                                                                   // | || [B.2.1] FN_RF4  ||
    omnicode_cap_bus_source_t *OMNI_RESTRICT out_src                                                                 // | || [B.2.1] FN_RF5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_RF6  ||
  omnicode_cap_bus_cfg_t chosen = OMNI_CAP_BUS_DEFAULT_CFG;                                                          // | || [B.2.1] RS_DEF  ||
  omnicode_cap_bus_source_t src = (OMNI_CAP_BUS_CFG_INJECTED > 0)                                                    // | || [B.2.1] RS_SR1  ||
      ? OMNI_CAP_BUS_SRC_CONFIG : OMNI_CAP_BUS_SRC_FALLBACK;                                                         // | || [B.2.1] RS_SR2  ||
  enum omnicode_cap_bus_status st;                                                                                   // | || [B.2.1] RS_ST   ||
  if (cfg != OMNI_NULL) {                                                                                            // | || [B.2.1] RS_HAS  ||
    chosen = *cfg;                                                                                                   // | || [B.2.1] RS_CPY  ||
  }                                                                                                                  // | || [B.2.1] RS_EHAS ||
  st = omni_cap_bus_validate_cfg(&chosen);                                                                           // | || [B.2.1] RS_VAL  ||
  if (st == OMNI_CAP_BUS_HALT) {                                                                                     // | || [B.2.1] RS_HLT  ||
    return OMNI_CAP_BUS_HALT;                                                                                        // | || [B.2.1] RS_RHL  ||
  }                                                                                                                  // | || [B.2.1] RS_EHL  ||
  if ((out_cfg == OMNI_NULL) || (st == OMNI_CAP_BUS_ROLLBACK)                                                        // | || [B.2.1] RS_RB1  ||
      || !omni_cap_bus_source_is_valid(caller_src)) {                                                                // | || [B.2.1] RS_RB2  ||
    return OMNI_CAP_BUS_ROLLBACK;                                                                                    // | || [B.2.1] RS_RRB  ||
  }                                                                                                                  // | || [B.2.1] RS_ERB  ||
  if (cfg != OMNI_NULL) {                                                                                            // | || [B.2.1] RS_CS1  ||
    src = omni_cap_bus_source_is_fallback(caller_src) ? OMNI_CAP_BUS_SRC_DATA : caller_src;                          // | || [B.2.1] RS_CS2  ||
  }                                                                                                                  // | || [B.2.1] RS_ECS  ||
  *out_cfg = chosen;                                                                                                 // | || [B.2.1] RS_WCF  ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [B.2.1] RS_WS1  ||
    *out_src = src;                                                                                                  // | || [B.2.1] RS_WS2  ||
  }                                                                                                                  // | || [B.2.1] RS_WSE  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.2.1] RS_NUL  ||
    return OMNI_CAP_BUS_AWAIT;                                                                                       // | || [B.2.1] RS_RAW  ||
  }                                                                                                                  // | || [B.2.1] RS_ENL  ||
  if (omni_cap_bus_source_has_config(src)) {                                                                         // | || [B.2.1] RS_CF1  ||
    return omni_cap_bus_t4_meet(st, OMNI_CAP_BUS_AWAIT);                                                             // | || [B.2.1] RS_CF2  ||
  }                                                                                                                  // | || [B.2.1] RS_ECF  ||
  return st;                                                                                                       // ==| || [B.2.1] RS_RET  ||
}                                                                                                                    // | || [B.2.1] END_RF  ||
/** @brief Null-Sink-Dominant policy resolver delegating with SRC_DATA provenance cleanly. */                        // | || [B.2.1] DOC_RES ||
OMNI_NODISCARD static inline enum omnicode_cap_bus_status omni_cap_bus_resolve_cfg(                                  // | || [B.2.1] FN_RES1 ||
    const omnicode_cap_bus_cfg_t *cfg,                                                                               // | || [B.2.1] FN_RES2 ||
    omnicode_cap_bus_cfg_t *OMNI_RESTRICT out_cfg,                                                                   // | || [B.2.1] FN_RES3 ||
    omnicode_cap_bus_source_t *OMNI_RESTRICT out_src                                                                 // | || [B.2.1] FN_RES4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_RES5 ||
  return omni_cap_bus_resolve_cfg_from(cfg, OMNI_CAP_BUS_SRC_DATA, out_cfg, out_src);                              // ==| || [B.2.1] RS_DL   ||
}                                                                                                                    // | || [B.2.1] END_RES ||
/** @brief Non-mutating protocol status preview for caller or default Leaf 2 bus policy card. */                     // | || [B.2.1] DOC_PST ||
OMNI_NODISCARD static inline enum omnicode_cap_bus_status omni_cap_bus_protocol_status(                              // | || [B.2.1] FN_PST1 ||
    const omnicode_cap_bus_cfg_t *cfg                                                                                // | || [B.2.1] FN_PST2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_PST3 ||
  omnicode_cap_bus_cfg_t res = OMNI_CAP_BUS_DEFAULT_CFG;                                                             // | || [B.2.1] PS_CFG  ||
  omnicode_cap_bus_source_t src = OMNI_CAP_BUS_SRC_FALLBACK;                                                         // | || [B.2.1] PS_SRC  ||
  return omni_cap_bus_resolve_cfg(cfg, &res, &src);                                                                // ==| || [B.2.1] PS_RET  ||
}                                                                                                                    // | || [B.2.1] END_PST ||
// || | ---[ B.2.2: Tryte5 DAR Sentinels, Option 4 @-7 Ptr Trap (0xF8) & Offline-First FaithNet Rung Gate ]-----------  | || [B.2.2] DAR_MAP ||
/** @brief Map Leaf 2 -SI status onto Floor 2A Tryte5 sentinel code (0xF6/0xF5/0xF9/0xF3). */                        // | || [B.2.2] DOC_FSN ||
OMNI_NODISCARD static inline uint8_t omni_cap_bus_fault_sentinel(                                                    // | || [B.2.2] FN_FSN1 ||
    enum omnicode_cap_bus_status st                                                                                  // | || [B.2.2] FN_FSN2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_FSN3 ||
  if (st == OMNI_CAP_BUS_PROCEED) {                                                                                  // | || [B.2.2] FS_PRD  ||
    return (uint8_t)OMNI_SENTINEL_PROCEED;                                                                           // | || [B.2.2] FS_RF6  ||
  }                                                                                                                  // | || [B.2.2] FS_EPR  ||
  if (st == OMNI_CAP_BUS_AWAIT) {                                                                                    // | || [B.2.2] FS_AWT  ||
    return (uint8_t)OMNI_SENTINEL_AWAIT;                                                                             // | || [B.2.2] FS_RF5  ||
  }                                                                                                                  // | || [B.2.2] FS_EAW  ||
  if (st == OMNI_CAP_BUS_ROLLBACK) {                                                                                 // | || [B.2.2] FS_RBK  ||
    return (uint8_t)OMNI_TRAP_BOUNDS;                                                                                // | || [B.2.2] FS_RF9  ||
  }                                                                                                                  // | || [B.2.2] FS_ERB  ||
  return (uint8_t)OMNI_SENTINEL_HALT;                                                                              // ==| || [B.2.2] FS_RF3  ||
}                                                                                                                    // | || [B.2.2] END_FSN ||
/** @brief Validate Option 4 @-7 bus pointer & CSR slot -> 0xF6 / 0xF8 / 0xF9 / 0xF3. */                             // | || [B.2.2] DOC_PSN ||
OMNI_NODISCARD static inline uint8_t omni_cap_bus_ptr_sentinel(                                                      // | || [B.2.2] FN_PSN1 ||
    uint64_t bus_addr, int8_t csr_slot, const omnicode_cap_bus_cfg_t *cfg                                            // | || [B.2.2] FN_PSN2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_PSN3 ||
  omnicode_cap_bus_cfg_t res_cfg = OMNI_CAP_BUS_DEFAULT_CFG;                                                         // | || [B.2.2] PS_CFG  ||
  omnicode_cap_bus_source_t res_src = OMNI_CAP_BUS_SRC_FALLBACK;                                                     // | || [B.2.2] PS_SRC  ||
  const enum omnicode_cap_bus_status cfg_st = omni_cap_bus_resolve_cfg(cfg, &res_cfg, &res_src);                     // | || [B.2.2] PS_RS   ||
  if (cfg_st == OMNI_CAP_BUS_HALT) {                                                                                 // | || [B.2.2] PS_HLT  ||
    return (uint8_t)OMNI_SENTINEL_HALT;                                                                              // | || [B.2.2] PS_RF3  ||
  }                                                                                                                  // | || [B.2.2] PS_EHL  ||
  if (cfg_st == OMNI_CAP_BUS_ROLLBACK) {                                                                             // | || [B.2.2] PS_RBK  ||
    return (uint8_t)OMNI_TRAP_BOUNDS;                                                                                // | || [B.2.2] PS_RF9  ||
  }                                                                                                                  // | || [B.2.2] PS_ERB  ||
  if (csr_slot != (int8_t)OMNI_HAL_BUS_CSR_SLOT) {                                                                   // | || [B.2.2] PS_SLT  ||
    return (uint8_t)OMNI_TRAP_BUS;                                                                                   // | || [B.2.2] PS_RF8S ||
  }                                                                                                                  // | || [B.2.2] PS_ESL  ||
  if (bus_addr == OMNI_CAP_BUS_ZERO_U64) {                                                                           // | || [B.2.2] PS_NUL  ||
    return (uint8_t)OMNI_TRAP_BUS;                                                                                   // | || [B.2.2] PS_RF8N ||
  }                                                                                                                  // | || [B.2.2] PS_ENL  ||
  if ((res_cfg.strict_ptr_align != OMNI_CAP_BUS_ZERO_U8)                                                             // | || [B.2.2] PS_ALN1 ||
      && !omni_cap_bus_ptr_is_aligned(bus_addr)) {                                                                   // | || [B.2.2] PS_ALN2 ||
    return (uint8_t)OMNI_TRAP_BUS;                                                                                   // | || [B.2.2] PS_RF8A ||
  }                                                                                                                  // | || [B.2.2] PS_EAL  ||
  return (uint8_t)OMNI_SENTINEL_PROCEED;                                                                           // ==| || [B.2.2] PS_RF6  ||
}                                                                                                                    // | || [B.2.2] END_PSN ||
/** @brief Derive legal FaithNet transport rung [0..4] from HAL mask & offline policy cfg. */                        // | || [B.2.2] DOC_FRG ||
OMNI_NODISCARD static inline uint8_t omni_cap_bus_faithnet_rung_from_mask(                                           // | || [B.2.2] FN_FRG1 ||
    uint64_t ready_mask64, const omnicode_cap_bus_cfg_t *cfg                                                         // | || [B.2.2] FN_FRG2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_FRG3 ||
  omnicode_cap_bus_cfg_t res_cfg = OMNI_CAP_BUS_DEFAULT_CFG;                                                         // | || [B.2.2] FR_CFG  ||
  omnicode_cap_bus_source_t res_src = OMNI_CAP_BUS_SRC_FALLBACK;                                                     // | || [B.2.2] FR_SRC  ||
  const enum omnicode_cap_bus_status cfg_st = omni_cap_bus_resolve_cfg(cfg, &res_cfg, &res_src);                     // | || [B.2.2] FR_RS   ||
  uint8_t rung = (uint8_t)OMNI_FAITHNET_RUNG_NONE;                                                                   // | || [B.2.2] FR_RNG  ||
  if (cfg_st < OMNI_CAP_BUS_AWAIT) {                                                                                 // | || [B.2.2] FR_FLT  ||
    return (uint8_t)OMNI_FAITHNET_RUNG_NONE;                                                                         // | || [B.2.2] FR_R0   ||
  }                                                                                                                  // | || [B.2.2] FR_EFL  ||
  if ((ready_mask64 & (uint64_t)OMNI_HAL_CAP_COMMS_UART_SLIP) != OMNI_CAP_BUS_ZERO_U64                               // | || [B.2.2] FR_R1A  ||
      || ((ready_mask64 & (uint64_t)OMNI_HAL_CAP_AUDIO_AFSK_9600) != OMNI_CAP_BUS_ZERO_U64)) {                       // | || [B.2.2] FR_R1B  ||
    rung = (uint8_t)OMNI_FAITHNET_RUNG_FLOOR;                                                                        // | || [B.2.2] FR_S1   ||
  }                                                                                                                  // | || [B.2.2] FR_ER1  ||
  if ((ready_mask64 & (uint64_t)OMNI_HAL_CAP_HOST_IN_WAITING) != OMNI_CAP_BUS_ZERO_U64) {                            // | || [B.2.2] FR_R2   ||
    rung = (uint8_t)OMNI_FAITHNET_RUNG_HOST;                                                                         // | || [B.2.2] FR_S2   ||
  }                                                                                                                  // | || [B.2.2] FR_ER2  ||
  if ((ready_mask64 & (uint64_t)OMNI_HAL_CAP_COMMS_WIFI_ZEROBRICK) != OMNI_CAP_BUS_ZERO_U64) {                       // | || [B.2.2] FR_R3   ||
    rung = (uint8_t)OMNI_FAITHNET_RUNG_LOCAL;                                                                        // | || [B.2.2] FR_S3   ||
  }                                                                                                                  // | || [B.2.2] FR_ER3  ||
  if ((res_cfg.enforce_offline_egress == OMNI_CAP_BUS_ZERO_U8)                                                       // | || [B.2.2] FR_G1   ||
      && (res_cfg.allow_global_egress != OMNI_CAP_BUS_ZERO_U8)                                                       // | || [B.2.2] FR_G2   ||
      && (rung >= (uint8_t)OMNI_FAITHNET_RUNG_LOCAL)) {                                                              // | || [B.2.2] FR_G3   ||
    return (uint8_t)OMNI_FAITHNET_RUNG_GLOBAL;                                                                       // | || [B.2.2] FR_RG   ||
  }                                                                                                                  // | || [B.2.2] FR_EG   ||
  if (rung > res_cfg.offline_max_rung) {                                                                             // | || [B.2.2] FR_CLM  ||
    return res_cfg.offline_max_rung;                                                                                 // | || [B.2.2] FR_RC   ||
  }                                                                                                                  // | || [B.2.2] FR_ECL  ||
  return rung;                                                                                                     // ==| || [B.2.2] FR_RET  ||
}                                                                                                                    // | || [B.2.2] END_FRG ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} 64B HalBusDescriptor Synthesis, Coherence & 120B Table Hydration | Z=0 SYNTH ]----------------+ || [B.3] SYNTH     ||
// || | DOC: WHAT - Scrubs/validates 64B HalBusDescriptor, synthesizes live bus snapshots & hydrates 120B surface tbl.  | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces Validate-Before-Write & HALT-over-Null-Sink so faults never corrupt live caller memory.    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 runs clear/coherent/ct_eq/synthesize; B.3.2 runs 120B table fallback, verify & hydration.     | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Volatile 64B Bus Scrub, Coherence, CT-Eq & Provenance-Aware 64B Bus Synthesis ]-------------------  | || [B.3.1] BUS_OPS ||
/** @brief Volatile-scrub all 64 bytes of a HalBusDescriptor via Floor 0 bytes.h. */                                 // | || [B.3.1] DOC_CLR ||
static inline void omni_cap_bus_clear(omnicode_hal_bus_descriptor_t *bus) OMNI_NOEXCEPT {                            // | || [B.3.1] FN_CLR  ||
  if (bus == OMNI_NULL) {                                                                                            // | || [B.3.1] CL_NUL  ||
    return;                                                                                                          // | || [B.3.1] CL_RET  ||
  }                                                                                                                  // | || [B.3.1] CL_ENL  ||
  omni_memzero_fixed((void *)bus, sizeof(omnicode_hal_bus_descriptor_t));                                          // ==| || [B.3.1] CL_ZRO  ||
}                                                                                                                    // | || [B.3.1] END_CLR ||
/** @brief Return true iff 64B HalBusDescriptor obeys Rev 5, surface, FaithNet & pacer rules. */                     // | || [B.3.1] DOC_COH ||
OMNI_NODISCARD static inline bool omni_cap_bus_is_coherent(                                                          // | || [B.3.1] FN_COH1 ||
    const omnicode_hal_bus_descriptor_t *bus                                                                         // | || [B.3.1] FN_COH2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_COH3 ||
  uint8_t sid;                                                                                                       // | || [B.3.1] CH_SID  ||
  if (bus == OMNI_NULL) {                                                                                            // | || [B.3.1] CH_NUL  ||
    return false;                                                                                                    // | || [B.3.1] CH_RNL  ||
  }                                                                                                                  // | || [B.3.1] CH_ENL  ||
  if ((bus->interface_rev != (uint32_t)OMNI_CAP_BUS_INTERFACE_REV)                                                   // | || [B.3.1] CH_RV   ||
      || !omni_cap_bus_mask64_is_clean(bus->ready_mask64, bus->ext_ready_mask64)                                     // | || [B.3.1] CH_MK   ||
      || !omni_cap_envelope_tier_is_active(bus->active_tier)                                                         // | || [B.3.1] CH_TR   ||
      || (bus->surface_mask != omni_cap_bus_surface_mask(bus->ready_mask64))                                         // | || [B.3.1] CH_SM   ||
      || !omni_cap_bus_rung_is_valid(bus->faithnet_max_rung)                                                         // | || [B.3.1] CH_RN   ||
      || (bus->allow_global_egress > OMNI_CAP_BUS_ONE_U8)                                                            // | || [B.3.1] CH_EG   ||
      || ((bus->allow_global_egress == OMNI_CAP_BUS_ZERO_U8)                                                         // | || [B.3.1] CH_OFL1 ||
          && (bus->faithnet_max_rung > (uint8_t)OMNI_FAITHNET_RUNG_LOCAL))                                           // | || [B.3.1] CH_OFL2 ||
      || !omni_cap_bus_pacer_is_valid(bus->max_delta_clamp_ms, bus->max_substeps)                                    // | || [B.3.1] CH_PC   ||
      || !omni_cap_bus_view_is_valid(bus->view_cols, bus->view_rows)                                                 // | || [B.3.1] CH_VW   ||
      || (bus->thermal_headroom_pct > (uint8_t)OMNI_CAP_ENV_THERMAL_PCT_CEILING)                                     // | || [B.3.1] CH_TH   ||
      || (bus->csr_bus_slot != (int8_t)OMNI_HAL_BUS_CSR_SLOT)                                                        // | || [B.3.1] CH_CS   ||
      || !omni_cap_bus_source_is_valid((omnicode_cap_bus_source_t)bus->source)                                       // | || [B.3.1] CH_SR   ||
      || ((bus->guard_flags & ~((uint8_t)OMNI_HAL_BUS_GUARD_VALID_MASK)) != OMNI_CAP_BUS_ZERO_U8)                    // | || [B.3.1] CH_GF   ||
      || ((bus->sector_bytes != OMNI_CAP_BUS_ZERO_U32)                                                               // | || [B.3.1] CH_SC1  ||
          && (bus->sector_bytes != (uint32_t)OMNI_HAL_SECTOR_BYTES_512))                                             // | || [B.3.1] CH_SC2  ||
      || !omni_ct_is_zero(bus->reserved_pad, sizeof(bus->reserved_pad))) {                                           // | || [B.3.1] CH_PPD  ||
    return false;                                                                                                    // | || [B.3.1] CH_RF1  ||
  }                                                                                                                  // | || [B.3.1] CH_EF1  ||
  for (sid = OMNI_CAP_BUS_ZERO_U8; sid < (uint8_t)OMNI_HAL_SURFACE_COUNT; ++sid) {                                   // | || [B.3.1] CH_LP   ||
    const size_t si = omni_index_nospec((size_t)sid, (size_t)OMNI_HAL_SURFACE_COUNT);                                // | || [B.3.1] CH_SI   ||
    const uint8_t exp_t = omni_cap_bus_surface_tier_for_mask(                                                        // | || [B.3.1] CH_ET1  ||
        bus->ready_mask64, sid, bus->active_tier);                                                                   // | || [B.3.1] CH_ET2  ||
    if (bus->surface_tiers[si] != exp_t) {                                                                           // | || [B.3.1] CH_NE   ||
      return false;                                                                                                  // | || [B.3.1] CH_RNE  ||
    }                                                                                                                // | || [B.3.1] CH_ENE  ||
  }                                                                                                                  // | || [B.3.1] CH_ELP  ||
  return true;                                                                                                     // ==| || [B.3.1] CH_RET  ||
}                                                                                                                    // | || [B.3.1] END_COH ||
/** @brief Canonical LE FNV-1a-64 + CRC32C attestation over a coherent 64B HalBusDescriptor. */                      // | || [B.3.1] DOC_ATT ||
OMNI_NODISCARD static inline bool omni_cap_bus_attest(                                                               // | || [B.3.1] FN_ATT1 ||
    const omnicode_hal_bus_descriptor_t *bus,                                                                        // | || [B.3.1] FN_ATT2 ||
    uint64_t *OMNI_RESTRICT out_fnv64,                                                                               // | || [B.3.1] FN_ATT3 ||
    uint32_t *OMNI_RESTRICT out_crc32c                                                                               // | || [B.3.1] FN_ATT4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_ATT5 ||
  uint8_t wire[OMNI_HAL_BUS_DESC_BYTES];                                                                             // | || [B.3.1] AT_WR   ||
  size_t pos = (size_t)0U;                                                                                           // | || [B.3.1] AT_POS  ||
  uint8_t sid;                                                                                                       // | || [B.3.1] AT_SID  ||
  if (!omni_cap_bus_is_coherent(bus) || ((out_fnv64 == OMNI_NULL) && (out_crc32c == OMNI_NULL))) {                   // | || [B.3.1] AT_BAD  ||
    return false;                                                                                                    // | || [B.3.1] AT_RF   ||
  }                                                                                                                  // | || [B.3.1] AT_EBD  ||
  omni_zero_bytes(wire, sizeof(wire));                                                                               // | || [B.3.1] AT_ZRO  ||
  omni_store_le64_unaligned(&wire[pos], bus->ready_mask64);                                                          // | || [B.3.1] AT_W00  ||
  pos += sizeof(bus->ready_mask64);                                                                                  // | || [B.3.1] AT_P00  ||
  omni_store_le64_unaligned(&wire[pos], bus->ext_ready_mask64);                                                      // | || [B.3.1] AT_W08  ||
  pos += sizeof(bus->ext_ready_mask64);                                                                              // | || [B.3.1] AT_P08  ||
  omni_store_le32_unaligned(&wire[pos], bus->interface_rev);                                                         // | || [B.3.1] AT_W16  ||
  pos += sizeof(bus->interface_rev);                                                                                 // | || [B.3.1] AT_P16  ||
  omni_store_le32_unaligned(&wire[pos], bus->audio_hz);                                                              // | || [B.3.1] AT_W20  ||
  pos += sizeof(bus->audio_hz);                                                                                      // | || [B.3.1] AT_P20  ||
  omni_store_le32_unaligned(&wire[pos], bus->usable_ram_mib);                                                        // | || [B.3.1] AT_W24  ||
  pos += sizeof(bus->usable_ram_mib);                                                                                // | || [B.3.1] AT_P24  ||
  omni_store_le32_unaligned(&wire[pos], bus->usable_vram_mib);                                                       // | || [B.3.1] AT_W28  ||
  pos += sizeof(bus->usable_vram_mib);                                                                               // | || [B.3.1] AT_P28  ||
  omni_store_le32_unaligned(&wire[pos], bus->sector_bytes);                                                          // | || [B.3.1] AT_W32  ||
  pos += sizeof(bus->sector_bytes);                                                                                  // | || [B.3.1] AT_P32  ||
  omni_store_le16_unaligned(&wire[pos], bus->clock_hz);                                                              // | || [B.3.1] AT_W36  ||
  pos += sizeof(bus->clock_hz);                                                                                      // | || [B.3.1] AT_P36  ||
  omni_store_le16_unaligned(&wire[pos], bus->max_delta_clamp_ms);                                                    // | || [B.3.1] AT_W38  ||
  pos += sizeof(bus->max_delta_clamp_ms);                                                                            // | || [B.3.1] AT_P38  ||
  omni_store_le16_unaligned(&wire[pos], bus->view_cols);                                                             // | || [B.3.1] AT_W40  ||
  pos += sizeof(bus->view_cols);                                                                                     // | || [B.3.1] AT_P40  ||
  omni_store_le16_unaligned(&wire[pos], bus->view_rows);                                                             // | || [B.3.1] AT_W42  ||
  pos += sizeof(bus->view_rows);                                                                                     // | || [B.3.1] AT_P42  ||
  for (sid = OMNI_CAP_BUS_ZERO_U8; sid < (uint8_t)OMNI_HAL_SURFACE_COUNT; ++sid) {                                   // | || [B.3.1] AT_LP   ||
    const size_t si = omni_index_nospec((size_t)sid, (size_t)OMNI_HAL_SURFACE_COUNT);                                // | || [B.3.1] AT_SI   ||
    wire[pos] = bus->surface_tiers[si];                                                                              // | || [B.3.1] AT_W44  ||
    ++pos;                                                                                                           // | || [B.3.1] AT_P44  ||
  }                                                                                                                  // | || [B.3.1] AT_ELP  ||
  wire[pos++] = bus->active_tier;                                                                                    // | || [B.3.1] AT_W51  ||
  wire[pos++] = bus->surface_mask;                                                                                   // | || [B.3.1] AT_W52  ||
  wire[pos++] = bus->faithnet_max_rung;                                                                              // | || [B.3.1] AT_W53  ||
  wire[pos++] = bus->allow_global_egress;                                                                            // | || [B.3.1] AT_W54  ||
  wire[pos++] = bus->max_substeps;                                                                                   // | || [B.3.1] AT_W55  ||
  wire[pos++] = bus->thermal_headroom_pct;                                                                           // | || [B.3.1] AT_W56  ||
  wire[pos++] = (uint8_t)bus->csr_bus_slot;                                                                          // | || [B.3.1] AT_W57  ||
  wire[pos++] = bus->source;                                                                                         // | || [B.3.1] AT_W58  ||
  wire[pos++] = bus->guard_flags;                                                                                    // | || [B.3.1] AT_W59  ||
  if (out_fnv64 != OMNI_NULL) {                                                                                      // | || [B.3.1] AT_FN1  ||
    *out_fnv64 = omni_fnv1a64_update(omni_fnv1a64_init(), wire, sizeof(wire));                                       // | || [B.3.1] AT_FN2  ||
  }                                                                                                                  // | || [B.3.1] AT_EFN  ||
  if (out_crc32c != OMNI_NULL) {                                                                                     // | || [B.3.1] AT_CR1  ||
    *out_crc32c = omni_crc32c_update(OMNI_CAP_BUS_ZERO_U32, wire, sizeof(wire));                                     // | || [B.3.1] AT_CR2  ||
  }                                                                                                                  // | || [B.3.1] AT_ECR  ||
  return true;                                                                                                     // ==| || [B.3.1] AT_RET  ||
}                                                                                                                    // | || [B.3.1] END_ATT ||
/** @brief Constant-time 64B HalBusDescriptor equality check via Floor 0 omni_ct_bytes_eq. */                        // | || [B.3.1] DOC_CEQ ||
OMNI_NODISCARD static inline bool omni_cap_bus_ct_equal(                                                             // | || [B.3.1] FN_CEQ1 ||
    const omnicode_hal_bus_descriptor_t *a, const omnicode_hal_bus_descriptor_t *b                                   // | || [B.3.1] FN_CEQ2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_CEQ3 ||
  if ((a == OMNI_NULL) || (b == OMNI_NULL)) {                                                                        // | || [B.3.1] EQ_NUL  ||
    return false;                                                                                                    // | || [B.3.1] EQ_RF   ||
  }                                                                                                                  // | || [B.3.1] EQ_ENL  ||
  return omni_ct_bytes_eq(                                                                                           // | || [B.3.1] EQ_CT1  ||
      (const uint8_t *)(const void *)a,                                                                              // | || [B.3.1] EQ_CT2A ||
      (const uint8_t *)(const void *)b, sizeof(omnicode_hal_bus_descriptor_t));                                    // ==| || [B.3.1] EQ_CT2B ||
}                                                                                                                    // | || [B.3.1] END_CEQ ||
/** @brief Single-pass internal 64B bus synthesizer sharing pre-resolved cfg & provenance. */                        // | || [B.3.1] DOC_SYR ||
OMNI_NODISCARD static inline enum omnicode_cap_bus_status omni_cap_bus_synthesize_resolved_(                         // | || [B.3.1] FN_SYR1 ||
    uint64_t ready_mask64,                                                                                           // | || [B.3.1] FN_SYR2 ||
    uint64_t ext_ready_mask64,                                                                                       // | || [B.3.1] FN_SYR3 ||
    const omnicode_cap_envelope_t *env,                                                                              // | || [B.3.1] FN_SYR4 ||
    uint32_t usable_ram_mib,                                                                                         // | || [B.3.1] FN_SYR5 ||
    uint32_t usable_vram_mib,                                                                                        // | || [B.3.1] FN_SYR6 ||
    uint16_t view_cols,                                                                                              // | || [B.3.1] FN_SYR7 ||
    uint16_t view_rows,                                                                                              // | || [B.3.1] FN_SYR8 ||
    const omnicode_cap_bus_cfg_t *res_cfg,                                                                           // | || [B.3.1] FN_SYR9 ||
    omnicode_cap_bus_source_t res_src,                                                                               // | || [B.3.1] FN_SYRS ||
    enum omnicode_cap_bus_status cfg_st,                                                                             // | || [B.3.1] FN_SYRT ||
    omnicode_hal_bus_descriptor_t *OMNI_RESTRICT out_bus,                                                            // | || [B.3.1] FN_SYRA ||
    omnicode_cap_bus_source_t *OMNI_RESTRICT out_src                                                                 // | || [B.3.1] FN_SYRB ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_SYRC ||
  omnicode_hal_bus_descriptor_t tmp;                                                                                 // | || [B.3.1] SY_TMP  ||
  enum omnicode_cap_bus_status st = cfg_st;                                                                          // | || [B.3.1] SY_ST   ||
  uint64_t clean_mask;                                                                                               // | || [B.3.1] SY_CLM  ||
  uint8_t sid;                                                                                                       // | || [B.3.1] SY_SID  ||
  uint8_t gflags = (uint8_t)OMNI_HAL_BUS_GUARD_MIN_FALLBACK;                                                         // | || [B.3.1] SY_GF   ||
  if (cfg_st == OMNI_CAP_BUS_HALT) {                                                                                 // | || [B.3.1] SY_HLT  ||
    return OMNI_CAP_BUS_HALT;                                                                                        // | || [B.3.1] SY_RHL  ||
  }                                                                                                                  // | || [B.3.1] SY_EHL  ||
  if ((env != OMNI_NULL) && (env->tier_code == (uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL)) {                          // | || [B.3.1] SY_TFH  ||
    return OMNI_CAP_BUS_HALT;                                                                                        // | || [B.3.1] SY_RTF  ||
  }                                                                                                                  // | || [B.3.1] SY_ETF  ||
  if ((cfg_st == OMNI_CAP_BUS_ROLLBACK) || (res_cfg == OMNI_NULL) || (env == OMNI_NULL)                              // | || [B.3.1] SY_RB1  ||
      || (out_bus == OMNI_NULL) || !omni_cap_envelope_is_coherent(env)                                               // | || [B.3.1] SY_RB2A ||
      || !omni_cap_bus_view_is_valid(view_cols, view_rows)) {                                                        // | || [B.3.1] SY_RB2B ||
    return OMNI_CAP_BUS_ROLLBACK;                                                                                    // | || [B.3.1] SY_RRB  ||
  }                                                                                                                  // | || [B.3.1] SY_ERB  ||
  if (!omni_cap_bus_mask64_is_clean(ready_mask64, ext_ready_mask64)) {                                               // | || [B.3.1] SY_UP1  ||
    if (res_cfg->strict_reserved_zero != OMNI_CAP_BUS_ZERO_U8) {                                                     // | || [B.3.1] SY_UP2  ||
      return OMNI_CAP_BUS_ROLLBACK;                                                                                  // | || [B.3.1] SY_RUP  ||
    }                                                                                                                // | || [B.3.1] SY_EUP2 ||
    st = omni_cap_bus_t4_meet(st, OMNI_CAP_BUS_AWAIT);                                                               // | || [B.3.1] SY_UAW  ||
  }                                                                                                                  // | || [B.3.1] SY_EUP1 ||
  clean_mask = ready_mask64 & (uint64_t)OMNI_HAL_CAP_VALID_MASK16;                                                   // | || [B.3.1] SY_MK   ||
  omni_cap_bus_clear(&tmp);                                                                                          // | || [B.3.1] SY_ZRO  ||
  tmp.ready_mask64 = clean_mask;                                                                                     // | || [B.3.1] SY_W01  ||
  tmp.ext_ready_mask64 = ext_ready_mask64 & (uint64_t)OMNI_HAL_EXT_KNOWN_MASK64;                                     // | || [B.3.1] SY_W02  ||
  tmp.interface_rev = (uint32_t)OMNI_CAP_BUS_INTERFACE_REV;                                                          // | || [B.3.1] SY_W03  ||
  tmp.clock_hz = omni_cap_envelope_clock_hz_for_tier(env->tier_code);                                                // | || [B.3.1] SY_W04  ||
  tmp.audio_hz = omni_cap_bus_surface_is_ready(clean_mask, (uint8_t)OMNI_HAL_SURF_AUDIO)                             // | || [B.3.1] SY_W05A ||
      ? omni_cap_envelope_audio_hz_for_tier(env->tier_code) : OMNI_CAP_BUS_ZERO_U32;                                 // | || [B.3.1] SY_W05B ||
  tmp.usable_ram_mib = usable_ram_mib;                                                                               // | || [B.3.1] SY_W06  ||
  tmp.usable_vram_mib = usable_vram_mib;                                                                             // | || [B.3.1] SY_W07  ||
  tmp.sector_bytes = ((clean_mask & (uint64_t)OMNI_HAL_CAP_STORAGE_SECTOR_512)                                       // | || [B.3.1] SY_W08A ||
      != OMNI_CAP_BUS_ZERO_U64)                                                                                      // | || [B.3.1] SY_W08B ||
      ? (uint32_t)OMNI_HAL_SECTOR_BYTES_512 : OMNI_CAP_BUS_ZERO_U32;                                                 // | || [B.3.1] SY_W08C ||
  tmp.max_delta_clamp_ms = res_cfg->pacer_max_delta_ms;                                                              // | || [B.3.1] SY_W09  ||
  tmp.view_cols = view_cols;                                                                                         // | || [B.3.1] SY_W10  ||
  tmp.view_rows = view_rows;                                                                                         // | || [B.3.1] SY_W11  ||
  for (sid = OMNI_CAP_BUS_ZERO_U8; sid < (uint8_t)OMNI_HAL_SURFACE_COUNT; ++sid) {                                   // | || [B.3.1] SY_LP   ||
    tmp.surface_tiers[sid] = omni_cap_bus_surface_tier_for_mask(clean_mask, sid, env->tier_code);                    // | || [B.3.1] SY_STIR ||
  }                                                                                                                  // | || [B.3.1] SY_ELP  ||
  tmp.active_tier = env->tier_code;                                                                                  // | || [B.3.1] SY_W12  ||
  tmp.surface_mask = omni_cap_bus_surface_mask(clean_mask);                                                          // | || [B.3.1] SY_W13  ||
  tmp.faithnet_max_rung = omni_cap_bus_faithnet_rung_from_mask(clean_mask, res_cfg);                                 // | || [B.3.1] SY_W14  ||
  tmp.allow_global_egress = (res_cfg->enforce_offline_egress != OMNI_CAP_BUS_ZERO_U8)                                // | || [B.3.1] SY_W15A ||
      ? OMNI_CAP_BUS_ZERO_U8 : res_cfg->allow_global_egress;                                                         // | || [B.3.1] SY_W15B ||
  tmp.max_substeps = res_cfg->pacer_max_substeps;                                                                    // | || [B.3.1] SY_W16  ||
  tmp.thermal_headroom_pct = env->thermal_headroom_pct;                                                              // | || [B.3.1] SY_W17  ||
  tmp.csr_bus_slot = (int8_t)OMNI_HAL_BUS_CSR_SLOT;                                                                  // | || [B.3.1] SY_W18  ||
  tmp.source = (uint8_t)res_src;                                                                                     // | || [B.3.1] SY_W19  ||
  if (res_cfg->strict_ptr_align != OMNI_CAP_BUS_ZERO_U8) {                                                           // | || [B.3.1] SY_GF1  ||
    gflags = (uint8_t)(gflags | (uint8_t)OMNI_HAL_BUS_GUARD_ALIGNED_8B);                                             // | || [B.3.1] SY_GF1W ||
  }                                                                                                                  // | || [B.3.1] SY_EGF1 ||
  if (tmp.allow_global_egress == OMNI_CAP_BUS_ZERO_U8) {                                                             // | || [B.3.1] SY_GF2  ||
    gflags = (uint8_t)(gflags | (uint8_t)OMNI_HAL_BUS_GUARD_OFFLINE_LOCKED);                                         // | || [B.3.1] SY_GF2W ||
  }                                                                                                                  // | || [B.3.1] SY_EGF2 ||
  if (env->ram_reserve_mib >= (uint16_t)OMNI_CAP_ENV_RAM_HEADLESS_FLOOR_MIB) {                                       // | || [B.3.1] SY_GF3  ||
    gflags = (uint8_t)(gflags | (uint8_t)OMNI_HAL_BUS_GUARD_ZERO_BRICK);                                             // | || [B.3.1] SY_GF3W ||
  }                                                                                                                  // | || [B.3.1] SY_EGF3 ||
  tmp.guard_flags = gflags;                                                                                          // | || [B.3.1] SY_W20  ||
  *out_bus = tmp;                                                                                                    // | || [B.3.1] SY_CMT  ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [B.3.1] SY_SRW1 ||
    *out_src = res_src;                                                                                              // | || [B.3.1] SY_SRW2 ||
  }                                                                                                                  // | || [B.3.1] SY_ESRW ||
  if ((tmp.surface_mask != (uint8_t)OMNI_HAL_SURFACE_MASK_ALL)                                                       // | || [B.3.1] SY_DG1  ||
      || (env->tier_code == (uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN)) {                                                   // | || [B.3.1] SY_DG2  ||
    return omni_cap_bus_t4_meet(st, OMNI_CAP_BUS_AWAIT);                                                             // | || [B.3.1] SY_RDG  ||
  }                                                                                                                  // | || [B.3.1] SY_EDG  ||
  return st;                                                                                                       // ==| || [B.3.1] SY_RET  ||
}                                                                                                                    // | || [B.3.1] END_SYR ||
/** @brief Provenance-aware 64B bus synthesizer (Validate-Before-Write, zero fault mutation). */                     // | || [B.3.1] DOC_SYF ||
OMNI_NODISCARD static inline enum omnicode_cap_bus_status omni_cap_bus_synthesize_from(                              // | || [B.3.1] FN_SYF1 ||
    uint64_t ready_mask64,                                                                                           // | || [B.3.1] FN_SYF2 ||
    uint64_t ext_ready_mask64,                                                                                       // | || [B.3.1] FN_SYF3 ||
    const omnicode_cap_envelope_t *env,                                                                              // | || [B.3.1] FN_SYF4 ||
    uint32_t usable_ram_mib,                                                                                         // | || [B.3.1] FN_SYF5 ||
    uint32_t usable_vram_mib,                                                                                        // | || [B.3.1] FN_SYF6 ||
    uint16_t view_cols,                                                                                              // | || [B.3.1] FN_SYF7 ||
    uint16_t view_rows,                                                                                              // | || [B.3.1] FN_SYF8 ||
    const omnicode_cap_bus_cfg_t *cfg,                                                                               // | || [B.3.1] FN_SYF9 ||
    omnicode_cap_bus_source_t caller_src,                                                                            // | || [B.3.1] FN_SYFS ||
    omnicode_hal_bus_descriptor_t *OMNI_RESTRICT out_bus,                                                            // | || [B.3.1] FN_SYFA ||
    omnicode_cap_bus_source_t *OMNI_RESTRICT out_src                                                                 // | || [B.3.1] FN_SYFB ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_SYFC ||
  omnicode_cap_bus_cfg_t res_cfg = OMNI_CAP_BUS_DEFAULT_CFG;                                                         // | || [B.3.1] SY_CFG  ||
  omnicode_cap_bus_source_t res_src = OMNI_CAP_BUS_SRC_FALLBACK;                                                     // | || [B.3.1] SY_SRC  ||
  const enum omnicode_cap_bus_status cfg_st =                                                                        // | || [B.3.1] SY_RS1  ||
      omni_cap_bus_resolve_cfg_from(cfg, caller_src, &res_cfg, &res_src);                                            // | || [B.3.1] SY_RS2  ||
  return omni_cap_bus_synthesize_resolved_(                                                                          // | || [B.3.1] SY_GO1  ||
      ready_mask64, ext_ready_mask64, env, usable_ram_mib, usable_vram_mib, view_cols, view_rows,                    // | || [B.3.1] SY_GO2  ||
      &res_cfg, res_src, cfg_st, out_bus, out_src);                                                                // ==| || [B.3.1] SY_GO3  ||
}                                                                                                                    // | || [B.3.1] END_SYF ||
/** @brief Synthesize 64B HalBusDescriptor delegating with SRC_DATA provenance cleanly. */                           // | || [B.3.1] DOC_SYN ||
OMNI_NODISCARD static inline enum omnicode_cap_bus_status omni_cap_bus_synthesize(                                   // | || [B.3.1] FN_SYN1 ||
    uint64_t ready_mask64,                                                                                           // | || [B.3.1] FN_SYN2 ||
    uint64_t ext_ready_mask64,                                                                                       // | || [B.3.1] FN_SYN3 ||
    const omnicode_cap_envelope_t *env,                                                                              // | || [B.3.1] FN_SYN4 ||
    uint32_t usable_ram_mib,                                                                                         // | || [B.3.1] FN_SYN5 ||
    uint32_t usable_vram_mib,                                                                                        // | || [B.3.1] FN_SYN6 ||
    uint16_t view_cols,                                                                                              // | || [B.3.1] FN_SYN7 ||
    uint16_t view_rows,                                                                                              // | || [B.3.1] FN_SYN8 ||
    const omnicode_cap_bus_cfg_t *cfg,                                                                               // | || [B.3.1] FN_SYN9 ||
    omnicode_hal_bus_descriptor_t *OMNI_RESTRICT out_bus,                                                            // | || [B.3.1] FN_SYNA ||
    omnicode_cap_bus_source_t *OMNI_RESTRICT out_src                                                                 // | || [B.3.1] FN_SYNB ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_SYNC ||
  return omni_cap_bus_synthesize_from(                                                                               // | || [B.3.1] SYN_D1  ||
      ready_mask64, ext_ready_mask64, env, usable_ram_mib, usable_vram_mib,                                          // | || [B.3.1] SYN_D2  ||
      view_cols, view_rows, cfg, OMNI_CAP_BUS_SRC_DATA, out_bus, out_src);                                         // ==| || [B.3.1] SYN_D3  ||
}                                                                                                                    // | || [B.3.1] END_SYN ||
// || | ---[ B.3.2: Zero-Heap 120B Surface Table Fallback, Validator & Floor 5 Reader Hydration Seam ]----------------  | || [B.3.2] HYDRATE ||
/** @brief Populate pure O.3 120B 7-surface table with SRC_FALLBACK (returns 0:AWAIT honestly). */                   // | || [B.3.2] DOC_TFB ||
OMNI_NODISCARD static inline enum omnicode_cap_bus_status omni_cap_bus_table_fallback(                               // | || [B.3.2] FN_TFB1 ||
    omnicode_cap_bus_table_t *OMNI_RESTRICT out_tbl,                                                                 // | || [B.3.2] FN_TFB2 ||
    omnicode_cap_bus_source_t *OMNI_RESTRICT out_src                                                                 // | || [B.3.2] FN_TFB3 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_TFB4 ||
  static const uint16_t k_min_bits[OMNI_HAL_SURFACE_COUNT] = {                                                       // | || [B.3.2] TB_MIN  ||
      (uint16_t)OMNI_HAL_CAP_CLOCK_MONOTONIC, (uint16_t)OMNI_HAL_CAP_DISPLAY_LINEAR_FB,                              // | || [B.3.2] TB_MN1  ||
      (uint16_t)OMNI_HAL_CAP_AUDIO_AFSK_9600, (uint16_t)OMNI_HAL_CAP_INPUT_ASCII_TTY,                                // | || [B.3.2] TB_MN2  ||
      (uint16_t)OMNI_HAL_CAP_STORAGE_SECTOR_512, (uint16_t)OMNI_HAL_CAP_COMMS_UART_SLIP,                             // | || [B.3.2] TB_MN3  ||
      (uint16_t)OMNI_HAL_CAP_HOST_IN_WAITING                                                                         // | || [B.3.2] TB_MN4  ||
  };                                                                                                                 // | || [B.3.2] TB_MNE  ||
  static const uint16_t k_idl_bits[OMNI_HAL_SURFACE_COUNT] = {                                                       // | || [B.3.2] TB_IDL  ||
      (uint16_t)OMNI_HAL_CAP_ENTROPY_HW, (uint16_t)OMNI_HAL_CAP_DISPLAY_GPU_ACCEL,                                   // | || [B.3.2] TB_ID1  ||
      (uint16_t)OMNI_HAL_CAP_AUDIO_FULL_DUPLEX_48K, (uint16_t)OMNI_HAL_CAP_INPUT_HID_RING,                           // | || [B.3.2] TB_ID2  ||
      (uint16_t)OMNI_HAL_CAP_STORAGE_NVME_DIRECT, (uint16_t)OMNI_HAL_CAP_COMMS_WIFI_ZEROBRICK,                       // | || [B.3.2] TB_ID3  ||
      (uint16_t)OMNI_HAL_CAP_POWER_LIVE_TELEMETRY                                                                    // | || [B.3.2] TB_ID4  ||
  };                                                                                                                 // | || [B.3.2] TB_IDE  ||
  static const uint8_t k_rungs[OMNI_HAL_SURFACE_COUNT] = {                                                           // | || [B.3.2] TB_RNG  ||
      (uint8_t)OMNI_FAITHNET_RUNG_NONE, (uint8_t)OMNI_FAITHNET_RUNG_NONE,                                            // | || [B.3.2] TB_RN1  ||
      (uint8_t)OMNI_FAITHNET_RUNG_FLOOR, (uint8_t)OMNI_FAITHNET_RUNG_NONE,                                           // | || [B.3.2] TB_RN2  ||
      (uint8_t)OMNI_FAITHNET_RUNG_NONE, (uint8_t)OMNI_FAITHNET_RUNG_LOCAL,                                           // | || [B.3.2] TB_RN3  ||
      (uint8_t)OMNI_FAITHNET_RUNG_HOST                                                                               // | || [B.3.2] TB_RN4  ||
  };                                                                                                                 // | || [B.3.2] TB_RNE  ||
  uint8_t sid;                                                                                                       // | || [B.3.2] TB_SID  ||
  if (out_tbl == OMNI_NULL) {                                                                                        // | || [B.3.2] TB_NUL  ||
    return OMNI_CAP_BUS_ROLLBACK;                                                                                    // | || [B.3.2] TB_RNL  ||
  }                                                                                                                  // | || [B.3.2] TB_ENL  ||
  omni_memzero_fixed((void *)out_tbl, sizeof(omnicode_cap_bus_table_t));                                             // | || [B.3.2] TB_ZRO  ||
  out_tbl->interface_rev = (uint32_t)OMNI_CAP_BUS_INTERFACE_REV;                                                     // | || [B.3.2] TB_REV  ||
  out_tbl->row_count = (uint8_t)OMNI_HAL_SURFACE_COUNT;                                                              // | || [B.3.2] TB_CNT  ||
  out_tbl->source = (uint8_t)OMNI_CAP_BUS_SRC_FALLBACK;                                                              // | || [B.3.2] TB_SRC  ||
  for (sid = OMNI_CAP_BUS_ZERO_U8; sid < (uint8_t)OMNI_HAL_SURFACE_COUNT; ++sid) {                                   // | || [B.3.2] TB_LP   ||
    const size_t si = omni_index_nospec((size_t)sid, (size_t)OMNI_HAL_SURFACE_COUNT);                                // | || [B.3.2] TB_SI   ||
    out_tbl->rows[si].cap_mask16 = omni_cap_bus_surface_cap_mask16(sid);                                             // | || [B.3.2] TB_W1   ||
    out_tbl->rows[si].min_cap_bit = k_min_bits[si];                                                                  // | || [B.3.2] TB_W2   ||
    out_tbl->rows[si].ideal_cap_bit = k_idl_bits[si];                                                                // | || [B.3.2] TB_W3   ||
    out_tbl->rows[si].surface_id = sid;                                                                              // | || [B.3.2] TB_W4   ||
    out_tbl->rows[si].required_min = OMNI_CAP_BUS_ONE_U8;                                                            // | || [B.3.2] TB_W5   ||
    out_tbl->rows[si].max_rung = k_rungs[si];                                                                        // | || [B.3.2] TB_W6   ||
  }                                                                                                                  // | || [B.3.2] TB_ELP  ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [B.3.2] TB_OS1  ||
    *out_src = OMNI_CAP_BUS_SRC_FALLBACK;                                                                            // | || [B.3.2] TB_OS2  ||
  }                                                                                                                  // | || [B.3.2] TB_EOS  ||
  return OMNI_CAP_BUS_AWAIT;                                                                                       // ==| || [B.3.2] TB_RET  ||
}                                                                                                                    // | || [B.3.2] END_TFB ||
/** @brief Return true iff 120B surface table is Rev-5 valid and partitions 0xFFFF cleanly. */                       // | || [B.3.2] DOC_TV  ||
OMNI_NODISCARD static inline bool omni_cap_bus_table_is_valid(                                                       // | || [B.3.2] FN_TV1  ||
    const omnicode_cap_bus_table_t *tbl                                                                              // | || [B.3.2] FN_TV2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_TV3  ||
  uint16_t seen = OMNI_CAP_BUS_ZERO_U16;                                                                             // | || [B.3.2] TV_SN   ||
  uint8_t sid;                                                                                                       // | || [B.3.2] TV_SID  ||
  if (tbl == OMNI_NULL) {                                                                                            // | || [B.3.2] TV_NUL  ||
    return false;                                                                                                    // | || [B.3.2] TV_RNL  ||
  }                                                                                                                  // | || [B.3.2] TV_ENL  ||
  if ((tbl->interface_rev != (uint32_t)OMNI_CAP_BUS_INTERFACE_REV)                                                   // | || [B.3.2] TV_REV  ||
      || (tbl->row_count != (uint8_t)OMNI_HAL_SURFACE_COUNT)                                                         // | || [B.3.2] TV_CNT  ||
      || !omni_cap_bus_source_is_valid((omnicode_cap_bus_source_t)tbl->source)                                       // | || [B.3.2] TV_SRC  ||
      || !omni_ct_is_zero(tbl->reserved_pad, sizeof(tbl->reserved_pad))) {                                           // | || [B.3.2] TV_PD0  ||
    return false;                                                                                                    // | || [B.3.2] TV_RF1  ||
  }                                                                                                                  // | || [B.3.2] TV_EF1  ||
  for (sid = OMNI_CAP_BUS_ZERO_U8; sid < (uint8_t)OMNI_HAL_SURFACE_COUNT; ++sid) {                                   // | || [B.3.2] TV_LP   ||
    const size_t si = omni_index_nospec((size_t)sid, (size_t)OMNI_HAL_SURFACE_COUNT);                                // | || [B.3.2] TV_SI   ||
    const omnicode_hal_surface_row_t *r = &tbl->rows[si];                                                            // | || [B.3.2] TV_ROW  ||
    if ((r->surface_id != sid) || (r->cap_mask16 != omni_cap_bus_surface_cap_mask16(sid))                            // | || [B.3.2] TV_R1   ||
        || ((r->min_cap_bit & r->cap_mask16) == OMNI_CAP_BUS_ZERO_U16)                                               // | || [B.3.2] TV_R2   ||
        || ((r->ideal_cap_bit & r->cap_mask16) == OMNI_CAP_BUS_ZERO_U16)                                             // | || [B.3.2] TV_R3   ||
        || (r->required_min > OMNI_CAP_BUS_ONE_U8) || !omni_cap_bus_rung_is_valid(r->max_rung)                       // | || [B.3.2] TV_R4   ||
        || ((seen & r->cap_mask16) != OMNI_CAP_BUS_ZERO_U16)                                                         // | || [B.3.2] TV_R5   ||
        || !omni_ct_is_zero(r->reserved_pad, sizeof(r->reserved_pad))) {                                             // | || [B.3.2] TV_PPD  ||
      return false;                                                                                                  // | || [B.3.2] TV_RF2  ||
    }                                                                                                                // | || [B.3.2] TV_EF2  ||
    seen = (uint16_t)(seen | r->cap_mask16);                                                                         // | || [B.3.2] TV_OR   ||
  }                                                                                                                  // | || [B.3.2] TV_ELP  ||
  return seen == (uint16_t)OMNI_HAL_CAP_VALID_MASK16;                                                              // ==| || [B.3.2] TV_RET  ||
}                                                                                                                    // | || [B.3.2] END_TV  ||
/** @brief Canonical LE FNV-1a-64 attestation over a validated 120B 7-surface HAL bus table. */                      // | || [B.3.2] DOC_BFN ||
OMNI_NODISCARD static inline uint64_t omni_cap_bus_table_fnv1a64(                                                    // | || [B.3.2] FN_BFN1 ||
    const omnicode_cap_bus_table_t *tbl                                                                              // | || [B.3.2] FN_BFN2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_BFN3 ||
  uint64_t h;                                                                                                        // | || [B.3.2] BFN_H   ||
  uint8_t sid;                                                                                                       // | || [B.3.2] BFN_SID ||
  if (!omni_cap_bus_table_is_valid(tbl)) { return OMNI_CAP_BUS_ZERO_U64; }                                           // | || [B.3.2] BFN_BAD ||
  h = omni_fnv1a64_init();                                                                                           // | || [B.3.2] BFN_INI ||
  h = omni_fnv1a64_u32_le(h, tbl->interface_rev);                                                                    // | || [B.3.2] BFN_RV  ||
  h = omni_fnv1a64_u8(h, tbl->row_count);                                                                            // | || [B.3.2] BFN_CNT ||
  h = omni_fnv1a64_u8(h, tbl->source);                                                                               // | || [B.3.2] BFN_SRC ||
  for (sid = OMNI_CAP_BUS_ZERO_U8; sid < (uint8_t)OMNI_HAL_SURFACE_COUNT; ++sid) {                                   // | || [B.3.2] BFN_LP  ||
    const size_t si = omni_index_nospec((size_t)sid, (size_t)OMNI_HAL_SURFACE_COUNT);                                // | || [B.3.2] BFN_SI  ||
    const omnicode_hal_surface_row_t *r = &tbl->rows[si];                                                            // | || [B.3.2] BFN_ROW ||
    h = omni_fnv1a64_u16_le(h, r->cap_mask16);                                                                       // | || [B.3.2] BFN_MK  ||
    h = omni_fnv1a64_u16_le(h, r->min_cap_bit);                                                                      // | || [B.3.2] BFN_MN  ||
    h = omni_fnv1a64_u16_le(h, r->ideal_cap_bit);                                                                    // | || [B.3.2] BFN_ID  ||
    h = omni_fnv1a64_u8(h, r->surface_id);                                                                           // | || [B.3.2] BFN_SD  ||
    h = omni_fnv1a64_u8(h, r->required_min);                                                                         // | || [B.3.2] BFN_RQ  ||
    h = omni_fnv1a64_u8(h, r->max_rung);                                                                             // | || [B.3.2] BFN_RG  ||
  }                                                                                                                  // | || [B.3.2] BFN_ELP ||
  return h;                                                                                                        // ==| || [B.3.2] BFN_RET ||
}                                                                                                                    // | || [B.3.2] END_BFN ||
/** @brief Hydrate 64B HalBusDescriptor from validated 120B surface table, envelope & cfg. */                        // | || [B.3.2] DOC_IFT ||
OMNI_NODISCARD static inline enum omnicode_cap_bus_status omni_cap_bus_init_from_table(                              // | || [B.3.2] FN_IFT1 ||
    const omnicode_cap_bus_table_t *tbl,                                                                             // | || [B.3.2] FN_IFT2 ||
    const omnicode_cap_envelope_t *env,                                                                              // | || [B.3.2] FN_IFT3 ||
    uint32_t usable_ram_mib,                                                                                         // | || [B.3.2] FN_IFT4 ||
    uint32_t usable_vram_mib,                                                                                        // | || [B.3.2] FN_IFT5 ||
    uint16_t view_cols,                                                                                              // | || [B.3.2] FN_IFT6 ||
    uint16_t view_rows,                                                                                              // | || [B.3.2] FN_IFT7 ||
    const omnicode_cap_bus_cfg_t *cfg,                                                                               // | || [B.3.2] FN_IFT8 ||
    omnicode_cap_bus_source_t caller_src,                                                                            // | || [B.3.2] FN_IFT9 ||
    omnicode_hal_bus_descriptor_t *OMNI_RESTRICT out_bus,                                                            // | || [B.3.2] FN_IFTA ||
    omnicode_cap_bus_source_t *OMNI_RESTRICT out_src                                                                 // | || [B.3.2] FN_IFTB ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_IFTC ||
  omnicode_cap_bus_cfg_t chk_cfg = OMNI_CAP_BUS_DEFAULT_CFG;                                                         // | || [B.3.2] IF_CFG  ||
  omnicode_cap_bus_source_t chk_src = OMNI_CAP_BUS_SRC_FALLBACK;                                                     // | || [B.3.2] IF_SRC  ||
  const enum omnicode_cap_bus_status cfg_st =                                                                        // | || [B.3.2] IF_RS1  ||
      omni_cap_bus_resolve_cfg_from(cfg, caller_src, &chk_cfg, &chk_src);                                            // | || [B.3.2] IF_RS2  ||
  uint64_t mask64 = OMNI_CAP_BUS_ZERO_U64;                                                                           // | || [B.3.2] IF_MK   ||
  uint8_t sid;                                                                                                       // | || [B.3.2] IF_SID  ||
  omnicode_cap_bus_source_t comb_src;                                                                                // | || [B.3.2] IF_CS   ||
  enum omnicode_cap_bus_status st;                                                                                   // | || [B.3.2] IF_ST   ||
  if (cfg_st == OMNI_CAP_BUS_HALT) {                                                                                 // | || [B.3.2] IF_HLT  ||
    return OMNI_CAP_BUS_HALT;                                                                                        // | || [B.3.2] IF_RHL  ||
  }                                                                                                                  // | || [B.3.2] IF_EHL  ||
  if ((env != OMNI_NULL) && (env->tier_code == (uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL)) {                          // | || [B.3.2] IF_TFH  ||
    return OMNI_CAP_BUS_HALT;                                                                                        // | || [B.3.2] IF_RTF  ||
  }                                                                                                                  // | || [B.3.2] IF_ETF  ||
  if ((cfg_st == OMNI_CAP_BUS_ROLLBACK) || !omni_cap_bus_table_is_valid(tbl) || (env == OMNI_NULL)                   // | || [B.3.2] IF_RB1  ||
      || (out_bus == OMNI_NULL)) {                                                                                   // | || [B.3.2] IF_RB2  ||
    return OMNI_CAP_BUS_ROLLBACK;                                                                                    // | || [B.3.2] IF_RRB  ||
  }                                                                                                                  // | || [B.3.2] IF_ERB  ||
  for (sid = OMNI_CAP_BUS_ZERO_U8; sid < (uint8_t)OMNI_HAL_SURFACE_COUNT; ++sid) {                                   // | || [B.3.2] IF_LP   ||
    const size_t si = omni_index_nospec((size_t)sid, (size_t)OMNI_HAL_SURFACE_COUNT);                                // | || [B.3.2] IF_SI   ||
    const omnicode_hal_surface_row_t *r = &tbl->rows[si];                                                            // | || [B.3.2] IF_ROW  ||
    if (env->tier_code == (uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX) {                                                   // | || [B.3.2] IF_T2   ||
      mask64 |= (uint64_t)r->cap_mask16;                                                                             // | || [B.3.2] IF_M2   ||
    } else if (env->tier_code == (uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL) {                                             // | || [B.3.2] IF_T1   ||
      mask64 |= (uint64_t)(r->min_cap_bit | r->ideal_cap_bit);                                                       // | || [B.3.2] IF_M1   ||
    } else {                                                                                                         // | || [B.3.2] IF_T0   ||
      mask64 |= (uint64_t)r->min_cap_bit;                                                                            // | || [B.3.2] IF_M0   ||
    }                                                                                                                // | || [B.3.2] IF_ET   ||
  }                                                                                                                  // | || [B.3.2] IF_ELP  ||
  comb_src = (omnicode_cap_bus_source_t)(((unsigned)tbl->source) | ((unsigned)chk_src));                             // | || [B.3.2] IF_CMB  ||
  st = cfg_st;                                                                                                       // | || [B.3.2] IF_BS0  ||
  if (omni_cap_bus_source_is_fallback((omnicode_cap_bus_source_t)tbl->source)                                        // | || [B.3.2] IF_FB1  ||
      || omni_cap_bus_source_has_config(comb_src)) {                                                                 // | || [B.3.2] IF_FB2  ||
    st = omni_cap_bus_t4_meet(st, OMNI_CAP_BUS_AWAIT);                                                               // | || [B.3.2] IF_RFB  ||
  }                                                                                                                  // | || [B.3.2] IF_EFB  ||
  return omni_cap_bus_synthesize_resolved_(                                                                          // | || [B.3.2] IF_SY1  ||
      mask64, OMNI_CAP_BUS_ZERO_U64, env, usable_ram_mib, usable_vram_mib, view_cols, view_rows,                     // | || [B.3.2] IF_SY2  ||
      &chk_cfg, comb_src, st, out_bus, out_src);                                                                   // ==| || [B.3.2] IF_RET  ||
}                                                                                                                    // | || [B.3.2] END_IFT ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Turns raw hardware probe flags into one clean 64-byte dashboard card covering all 7    : || [B.4] HUMAN     ||
// ||   :   peripheral gauges, bars internet traffic until explicitly unlatched, and locks smooth fixed-step pacing.    : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Three freestanding subsystems (B.1 @-7/partition, B.2 policy/DAR, B.3   : || [B.4] ENGINE    ||
// ||   :   64B synthesize & 120B table hydration) with zero heap, Validate-Before-Write & 2-bit orthogonal provenance. : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | archetype=operational | subsystems=3 | zero_heap=true | omni_null=true        : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V&V] T4 STATE MACHINE | AUDIT --> CLOSING | Leaf 2 64B Bus & 7-Surf Bench | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: Floor 4A Leaf 2 4x4 Proof Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 INDEX ]---+ || [A.0] QA_INDEX  ||
// || | - [class]  c_header : Freestanding [CAPABILITIES] 4x4 state-machine bench (64B bus, 7 surfaces, FaithNet/Pacer).| || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   Always Pass  : 11 static asserts (64B/12B/16B/120B/20B, 0xFFFF partition, 0x07) & sec1(). | || [A.0] STEP_1    ||
// || | - [A.2]    [VALIDATE] Never Fail   : Adversarial void/BUS_LOCK/egress/ptr 0xF8/mask/pacer & canary non-mutation.| || [A.0] STEP_2    ||
// || | - [A.3]    [ASSERT]   Live Triad   : 4-Signal Quad triad_gate_core_ & public triad_gate over policy corridor.   | || [A.0] STEP_3    ||
// || | - [A.4]    [EMERGE]   1-Layer Up   : Synthesis across tiers, FaithNet Rung<=3, 120B table & DAR_MAP 0x040F..16. | || [A.0] STEP_4    ||
// || | - [A.5]    [PROOF]    Proof Sheet  : Twin-Rail transducers, O(frontier) Leaf 1 check & composite audit_verdict. | || [A.0] STEP_5    ||
// || | - [A.6]    [WHY]      WHY/Contract : Z=-1 dual WHY & honest @audit_contract (static_asserts=11, subsystems=3).  | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (10 Static Asserts & Geometry Calipers) | Z=0 ALWAYS_PASS ]-----------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Pins 64B/12B/16B/120B/20B POD sizes, exact 7-surface disjoint 0xFFFF partition & baton 0x07.        | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Catches struct padding, overlapping HAL surface bits or baton skew at compile time before runtime.  | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 fires 10 OMNI_STATIC_ASSERT pins; A.1.2 runs omni_cap_bus_sec1_always_pass(bool).             | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all 10 pins & Leaf 1 ok | 0:AWAIT -D inject | -1:ROLLBACK skew | NULL:HALT breach.          | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Ten Compile-Time Static ABI, Exhaustive Partition & Baton Asserts ]-------------------------------- | || [A.1.1] ASSERTS ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA1_OP  ||
    sizeof(omnicode_hal_bus_descriptor_t) == (size_t)OMNI_HAL_BUS_DESC_BYTES,                                        // | || [A.1.1] SA1_C1  ||
    cap_bus_desc_size_64b_pin,                                                                                       // | || [A.1.1] SA1_NM  ||
    "omnicode_hal_bus_descriptor_t must occupy exactly 64 bytes with zero padding");                                 // | || [A.1.1] SA1_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA2_OP  ||
    sizeof(omnicode_cap_bus_cfg_t) == (size_t)OMNI_CAP_BUS_CFG_BYTES,                                                // | || [A.1.1] SA2_C1  ||
    cap_bus_cfg_size_12b_pin,                                                                                        // | || [A.1.1] SA2_NM  ||
    "omnicode_cap_bus_cfg_t must occupy exactly 12 bytes with zero padding");                                        // | || [A.1.1] SA2_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA3_OP  ||
    (sizeof(omnicode_hal_surface_row_t) == (size_t)OMNI_CAP_BUS_ROW_BYTES)                                           // | || [A.1.1] SA3_C1  ||
        && (sizeof(omnicode_cap_bus_table_t) == (size_t)OMNI_CAP_BUS_TABLE_BYTES),                                   // | || [A.1.1] SA3_C2  ||
    cap_bus_hydration_table_size_pin,                                                                                // | || [A.1.1] SA3_NM  ||
    "Surface row (16B) and 7-row hydration table (120B) must pack with zero padding");                               // | || [A.1.1] SA3_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA4_OP  ||
    sizeof(omnicode_cap_bus_flight_card_t) == (size_t)OMNI_CAP_BUS_FLIGHT_CARD_BYTES,                                // | || [A.1.1] SA4_C1  ||
    cap_bus_flight_card_size_20b_pin,                                                                                // | || [A.1.1] SA4_NM  ||
    "omnicode_cap_bus_flight_card_t must occupy exactly 20 bytes with zero padding");                                // | || [A.1.1] SA4_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA5_OP  ||
    (OMNI_HAL_SURF_MASK_CLOCK_ENTROPY | OMNI_HAL_SURF_MASK_DISPLAY | OMNI_HAL_SURF_MASK_AUDIO                        // | || [A.1.1] SA5_C1  ||
     | OMNI_HAL_SURF_MASK_INPUT | OMNI_HAL_SURF_MASK_STORAGE | OMNI_HAL_SURF_MASK_COMMS                              // | || [A.1.1] SA5_C2  ||
     | OMNI_HAL_SURF_MASK_POWER_THERMAL) == OMNI_HAL_CAP_VALID_MASK16,                                               // | || [A.1.1] SA5_C3  ||
    cap_bus_7_surfaces_partition_16b_pin,                                                                            // | || [A.1.1] SA5_NM  ||
    "7 HAL surfaces must exhaustively cover all 16 capability bits (0xFFFF)");                                       // | || [A.1.1] SA5_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA6_OP  ||
    (OMNI_HAL_SURF_MASK_CLOCK_ENTROPY + OMNI_HAL_SURF_MASK_DISPLAY + OMNI_HAL_SURF_MASK_AUDIO                        // | || [A.1.1] SA6_C1  ||
     + OMNI_HAL_SURF_MASK_INPUT + OMNI_HAL_SURF_MASK_STORAGE + OMNI_HAL_SURF_MASK_COMMS                              // | || [A.1.1] SA6_C2  ||
     + OMNI_HAL_SURF_MASK_POWER_THERMAL) == OMNI_HAL_CAP_VALID_MASK16,                                               // | || [A.1.1] SA6_C3  ||
    cap_bus_7_surfaces_disjoint_pin,                                                                                 // | || [A.1.1] SA6_NM  ||
    "7 HAL surface bitmasks must be strictly pairwise disjoint");                                                    // | || [A.1.1] SA6_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA7_OP  ||
    (OMNI_CAP_BUS_BATON_MASK == OMNI_U_CONST(0x07))                                                                  // | || [A.1.1] SA7_C1  ||
        && (OMNI_CAP_BUS_BATON_BIT == OMNI_U_CONST(0x04))                                                            // | || [A.1.1] SA7_C2  ||
        && (OMNI_CAP_BUS_UPSTREAM_ENVELOPE_MASK == OMNI_U_CONST(0x03)),                                              // | || [A.1.1] SA7_C3  ||
    cap_bus_baton_ladder_0x07_pin,                                                                                   // | || [A.1.1] SA7_NM  ||
    "Leaf 2 locks baton bit 0x04 and cumulative mask 0x07 over Leaf 1 0x03");                                        // | || [A.1.1] SA7_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA8_OP  ||
    (OMNI_HAL_BUS_CSR_SLOT == (-7))                                                                                  // | || [A.1.1] SA8_C1  ||
        && (OMNI_HAL_BUS_PTR_ALIGN_BYTES == OMNI_U_CONST(8))                                                         // | || [A.1.1] SA8_C2  ||
        && (OMNI_HAL_SECTOR_BYTES_512 == OMNI_SECTOR_SIZE_BYTES)                                                     // | || [A.1.1] SA8_C3  ||
        && (OMNI_HAL_EXT_BIT_COUNT == OMNI_U_CONST(8))                                                               // | || [A.1.1] SA8_C4  ||
        && ((OMNI_HAL_EXT_DMA | OMNI_HAL_EXT_IOMMU | OMNI_HAL_EXT_RTC_WALLCLOCK                                      // | || [A.1.1] SA8_C5A ||
             | OMNI_HAL_EXT_HV_GUEST | OMNI_HAL_EXT_PCIE_ECAM | OMNI_HAL_EXT_VIRTIO                                  // | || [A.1.1] SA8_C5B ||
             | OMNI_HAL_EXT_TPM_RNG | OMNI_HAL_EXT_NVME_WEAR) == OMNI_HAL_EXT_KNOWN_MASK64),                         // | || [A.1.1] SA8_C5C ||
    cap_bus_option4_slot_align_512_pin,                                                                              // | || [A.1.1] SA8_NM  ||
    "Option 4 @-7 slot, 8B align, 512B sector & 8 ext HAL flags (0xFF) must hold");                                  // | || [A.1.1] SA8_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA9_OP  ||
    (OMNI_HAL_SURFACE_COUNT == OMNI_U_CONST(7))                                                                      // | || [A.1.1] SA9_C1  ||
        && (OMNI_HAL_SURFACE_MASK_ALL == OMNI_U_CONST(0x7F))                                                         // | || [A.1.1] SA9_C2  ||
        && (OMNI_FAITHNET_RUNG_LOCAL == OMNI_U_CONST(3))                                                             // | || [A.1.1] SA9_C3  ||
        && (OMNI_FAITHNET_RUNG_GLOBAL == OMNI_U_CONST(4)),                                                           // | || [A.1.1] SA9_C4  ||
    cap_bus_surfaces_faithnet_rungs_pin,                                                                             // | || [A.1.1] SA9_NM  ||
    "7 HAL surfaces (0x7F) and FaithNet rungs 0..4 (offline<=3) must stay pinned");                                  // | || [A.1.1] SA9_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA10_OP ||
    ((int)OMNI_CAP_BUS_HALT < (int)OMNI_CAP_BUS_ROLLBACK)                                                            // | || [A.1.1] SA10_C1 ||
        && ((int)OMNI_CAP_BUS_ROLLBACK < (int)OMNI_CAP_BUS_AWAIT)                                                    // | || [A.1.1] SA10_C2 ||
        && ((int)OMNI_CAP_BUS_AWAIT < (int)OMNI_CAP_BUS_PROCEED)                                                     // | || [A.1.1] SA10_C3 ||
        && (OMNI_TRAP_BUS == OMNI_U_CONST(0xF8))                                                                     // | || [A.1.1] SA10_C4 ||
        && (OMNI_TRAP_BOUNDS == OMNI_U_CONST(0xF9)),                                                                 // | || [A.1.1] SA10_C5 ||
    cap_bus_twin_rail_trap_lattice_pin,                                                                              // | || [A.1.1] SA10_NM ||
    "Leaf 2 T4 lattice and Tryte5 0xF8/0xF9 traps must remain monotone");                                            // | || [A.1.1] SA10_MS ||
// || | ---[ A.1.2: Runtime Section 1 Static Geometry, Partition & Baseline Calipers ]--------------------------------  | || [A.1.2] SEC1    ||
/** @brief Section 1 Always-Pass caliper proving 64B/12B/16B/120B/20B, 16-bit map & default cfg. */                  // | || [A.1.2] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_cap_bus_status omni_cap_bus_sec1_always_pass(                             // | || [A.1.2] FN_S1A  ||
    bool allow_injected_proceed                                                                                      // | || [A.1.2] FN_S1B  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.1.2] FN_S1C  ||
  const omnicode_cap_bus_cfg_t fb = omni_cap_bus_fallback_cfg();                                                     // | || [A.1.2] S1_FB   ||
  const omnicode_cap_bus_cfg_t df = omni_cap_bus_default_cfg();                                                      // | || [A.1.2] S1_DF   ||
  const uint8_t oob_sid = omni_cap_bus_surface_for_bit((uint8_t)OMNI_HAL_CAP_BIT_COUNT);                             // | || [A.1.2] S1_OOB  ||
  const uint8_t all_sm = omni_cap_bus_surface_mask((uint64_t)OMNI_HAL_CAP_VALID_MASK16);                             // | || [A.1.2] S1_ASM  ||
  const bool injected = (OMNI_CAP_BUS_CFG_INJECTED > 0);                                                             // | || [A.1.2] S1_INJ  ||
  uint8_t bi;                                                                                                        // | || [A.1.2] S1_BI   ||
  bool map_ok = true;                                                                                                // | || [A.1.2] S1_MP   ||
  for (bi = OMNI_CAP_BUS_ZERO_U8; bi < (uint8_t)OMNI_HAL_CAP_BIT_COUNT; ++bi) {                                      // | || [A.1.2] S1_LP   ||
    const uint8_t sid = omni_cap_bus_surface_for_bit(bi);                                                            // | || [A.1.2] S1_SID  ||
    if (!omni_cap_bus_surface_is_valid(sid)) {                                                                       // | || [A.1.2] S1_BAD  ||
      map_ok = false;                                                                                                // | || [A.1.2] S1_F    ||
    }                                                                                                                // | || [A.1.2] S1_EB   ||
  }                                                                                                                  // | || [A.1.2] S1_ELP  ||
  const enum omnicode_cap_bus_status v_df = omni_cap_bus_validate_cfg(&df);                                          // | || [A.1.2] S1_VDF  ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [A.1.2] S1_G1   ||
      map_ok && (oob_sid == OMNI_CAP_BUS_INVALID_U8)                                                                 // | || [A.1.2] S1_G2   ||
          && ((uint32_t)OMNI_INTEGRITY_SEALED != 0U)                                                                 // | || [A.1.2] S1_G2B  ||
          && (all_sm == (uint8_t)OMNI_HAL_SURFACE_MASK_ALL)                                                          // | || [A.1.2] S1_G3   ||
          && (omni_cap_bus_validate_cfg(&fb) == OMNI_CAP_BUS_PROCEED)                                                // | || [A.1.2] S1_G4   ||
          && (v_df >= OMNI_CAP_BUS_AWAIT),                                                                           // | || [A.1.2] S1_G4B  ||
      OMNI_CAP_BUS_HALT);                                                                                            // | || [A.1.2] S1_G5   ||
  if (injected && !allow_injected_proceed) {                                                                         // | || [A.1.2] S1_AWT1 ||
    return OMNI_CAP_BUS_AWAIT;                                                                                       // | || [A.1.2] S1_AWT2 ||
  }                                                                                                                  // | || [A.1.2] S1_AWTE ||
  return v_df;                                                                                                     // ==| || [A.1.2] S1_RET  ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Adversarial Fault Injection & Non-Mutation) | Z=0 NEVER_FAIL ]------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Injects void rev, BUS_LOCK off, offline/global clash, @-7 misalignment (0xF8) & canary non-mutation.| || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves every fail-closed tripwire fires cleanly without ever mutating caller sinks on fault.        | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 executes all negative cases on pure stack PODs and asserts exact HALT/ROLLBACK/0xF8 verdicts. | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all faults invert | 0:AWAIT narrow/relaxed | -1:ROLLBACK @-7/OOB | NULL:HALT egress breach. | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Adversarial Fault-Inversion Suite (Void, Egress Breach, @-7 Align 0xF8, OOB & Canary) ]------------ | || [A.2.1] SEC2    ||
/** @brief Section 2 Never-Fail adversarial fault-inversion & canary non-mutation self-audit. */                     // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_cap_bus_status                                                            // | || [A.2.1] RET_S2  ||
omni_cap_bus_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                   // | || [A.2.1] FN_S2   ||
  const omnicode_cap_bus_cfg_t base = omni_cap_bus_fallback_cfg();                                                   // | || [A.2.1] S2_BS   ||
  omnicode_cap_bus_cfg_t c_void = base;                                                                              // | || [A.2.1] S2_VD   ||
  omnicode_cap_bus_cfg_t c_nolock = base;                                                                            // | || [A.2.1] S2_NL   ||
  omnicode_cap_bus_cfg_t c_egress = base;                                                                            // | || [A.2.1] S2_EG   ||
  omnicode_cap_bus_cfg_t c_stale = base;                                                                             // | || [A.2.1] S2_ST   ||
  omnicode_cap_bus_cfg_t c_rung = base;                                                                              // | || [A.2.1] S2_RN   ||
  omnicode_cap_bus_cfg_t c_pacer = base;                                                                             // | || [A.2.1] S2_PC   ||
  omnicode_cap_bus_cfg_t canary = base;                                                                              // | || [A.2.1] S2_CN   ||
  omnicode_cap_bus_source_t csrc = OMNI_CAP_BUS_SRC_DATA;                                                            // | || [A.2.1] S2_CS   ||
  omnicode_cap_envelope_t env_ok;                                                                                    // | || [A.2.1] S2_EO   ||
  omnicode_cap_envelope_t env_flt;                                                                                   // | || [A.2.1] S2_EF   ||
  omnicode_hal_bus_descriptor_t b_canary;                                                                            // | || [A.2.1] S2_BC   ||
  bool halt_ok;                                                                                                      // | || [A.2.1] S2_HO   ||
  bool rbk_ok;                                                                                                       // | || [A.2.1] S2_RO   ||
  bool ptr_ok;                                                                                                       // | || [A.2.1] S2_PO   ||
  bool cny_ok;                                                                                                       // | || [A.2.1] S2_CO   ||
  c_void.interface_rev = OMNI_CAP_BUS_VOID_U16;                                                                      // | || [A.2.1] ST_VD   ||
  c_nolock.mode_mask = OMNI_CAP_BUS_POISON_NO_LOCK;                                                                  // | || [A.2.1] ST_NL   ||
  c_egress.enforce_offline_egress = OMNI_CAP_BUS_ONE_U8;                                                             // | || [A.2.1] ST_EG1  ||
  c_egress.allow_global_egress = OMNI_CAP_BUS_ONE_U8;                                                                // | || [A.2.1] ST_EG2  ||
  c_stale.interface_rev = OMNI_CAP_BUS_STALE_REV4;                                                                   // | || [A.2.1] ST_ST   ||
  c_rung.offline_max_rung = OMNI_CAP_BUS_BAD_RUNG_HI;                                                                // | || [A.2.1] ST_RN   ||
  c_pacer.pacer_max_delta_ms = OMNI_CAP_BUS_BAD_DELTA_HI;                                                            // | || [A.2.1] ST_PC   ||
  canary.interface_rev = OMNI_CAP_BUS_CANARY_REV;                                                                    // | || [A.2.1] ST_CN   ||
  omni_cap_bus_clear(&b_canary);                                                                                     // | || [A.2.1] CL_BC   ||
  b_canary.interface_rev = (uint32_t)OMNI_CAP_BUS_CANARY_REV;                                                        // | || [A.2.1] ST_BC   ||
  omni_cap_envelope_clear(&env_ok);                                                                                  // | || [A.2.1] CL_EO   ||
  omni_cap_envelope_clear(&env_flt);                                                                                 // | || [A.2.1] CL_EF   ||
  {                                                                                                                  // | || [A.2.1] EN_BLK  ||
    const omnicode_cap_envelope_cfg_t ecfg = omni_cap_envelope_fallback_cfg();                                       // | || [A.2.1] EN_CF   ||
    const enum omnicode_cap_envelope_status es1 =                                                                    // | || [A.2.1] EN_S1A  ||
        omni_cap_envelope_init_tier((uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL, &ecfg, &env_ok);                           // | || [A.2.1] EN_S1B  ||
    const enum omnicode_cap_envelope_status es2 =                                                                    // | || [A.2.1] EN_S2A  ||
        omni_cap_envelope_init_tier((uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL, &ecfg, &env_flt);                      // | || [A.2.1] EN_S2B  ||
    OMNI_TRIPWIRE_GATE(                                                                                              // | || [A.2.1] EN_TR1  ||
        (es1 == OMNI_CAP_ENVELOPE_PROCEED) && (es2 == OMNI_CAP_ENVELOPE_HALT), OMNI_CAP_BUS_HALT);                   // | || [A.2.1] EN_TR2  ||
  }                                                                                                                  // | || [A.2.1] EN_END  ||
  halt_ok = (omni_cap_bus_validate_cfg(&c_void) == OMNI_CAP_BUS_HALT)                                                // | || [A.2.1] H1      ||
      && (omni_cap_bus_validate_cfg(&c_nolock) == OMNI_CAP_BUS_HALT)                                                 // | || [A.2.1] H2      ||
      && (omni_cap_bus_validate_cfg(&c_egress) == OMNI_CAP_BUS_HALT)                                                 // | || [A.2.1] H3      ||
      && (omni_cap_bus_resolve_cfg(&c_egress, (omnicode_cap_bus_cfg_t *)OMNI_NULL,                                   // | || [A.2.1] H4A     ||
          (omnicode_cap_bus_source_t *)OMNI_NULL) == OMNI_CAP_BUS_HALT)                                              // | || [A.2.1] H4B     ||
      && (omni_cap_bus_synthesize(OMNI_CAP_BUS_PROBE_FULL_MASK64, OMNI_CAP_BUS_ZERO_U64, &env_flt,                   // | || [A.2.1] H5A     ||
          OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_RAM, OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_VRAM,                         // | || [A.2.1] H5B     ||
          (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                            // | || [A.2.1] H5C     ||
          &base, &b_canary, &csrc) == OMNI_CAP_BUS_HALT);                                                            // | || [A.2.1] H5D     ||
  rbk_ok = (omni_cap_bus_validate_cfg((const omnicode_cap_bus_cfg_t *)OMNI_NULL)                                     // | || [A.2.1] R1A     ||
            == OMNI_CAP_BUS_ROLLBACK)                                                                                // | || [A.2.1] R1B     ||
      && (omni_cap_bus_validate_cfg(&c_stale) == OMNI_CAP_BUS_ROLLBACK)                                              // | || [A.2.1] R2      ||
      && (omni_cap_bus_validate_cfg(&c_rung) == OMNI_CAP_BUS_ROLLBACK)                                               // | || [A.2.1] R3      ||
      && (omni_cap_bus_validate_cfg(&c_pacer) == OMNI_CAP_BUS_ROLLBACK)                                              // | || [A.2.1] R4      ||
      && (omni_cap_bus_resolve_cfg(&c_stale, &canary, &csrc) == OMNI_CAP_BUS_ROLLBACK)                               // | || [A.2.1] R5      ||
      && (omni_cap_bus_synthesize(OMNI_CAP_BUS_POISON_UPPER_MASK64, OMNI_CAP_BUS_ZERO_U64, &env_ok,                  // | || [A.2.1] R6A     ||
          OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_RAM, OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_VRAM,                         // | || [A.2.1] R6B     ||
          (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                            // | || [A.2.1] R6C     ||
          &base, &b_canary, &csrc) == OMNI_CAP_BUS_ROLLBACK)                                                         // | || [A.2.1] R6D     ||
      && (omni_cap_bus_synthesize(                                                                                   // | || [A.2.1] R7A1    ||
          OMNI_CAP_BUS_PROBE_IDEAL_MASK64, OMNI_CAP_BUS_POISON_EXT_MASK64, &env_ok,                                  // | || [A.2.1] R7A2    ||
          OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_RAM, OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_VRAM,                         // | || [A.2.1] R7B     ||
          (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                            // | || [A.2.1] R7C     ||
          &base, &b_canary, &csrc) == OMNI_CAP_BUS_ROLLBACK);                                                        // | || [A.2.1] R7D     ||
  {                                                                                                                  // | || [A.2.1] PT_BLK  ||
    const int8_t slot_ok = (int8_t)OMNI_HAL_BUS_CSR_SLOT;                                                            // | || [A.2.1] PT_SL   ||
    ptr_ok = (omni_cap_bus_ptr_sentinel(OMNI_CAP_BUS_PROBE_ADDR_ALIGNED, slot_ok, &base)                             // | || [A.2.1] P1A     ||
            == (uint8_t)OMNI_SENTINEL_PROCEED)                                                                       // | || [A.2.1] P1B     ||
        && (omni_cap_bus_ptr_sentinel(OMNI_CAP_BUS_PROBE_ADDR_MISALIGNED, slot_ok, &base)                            // | || [A.2.1] P2A     ||
            == (uint8_t)OMNI_TRAP_BUS)                                                                               // | || [A.2.1] P2B     ||
        && (omni_cap_bus_ptr_sentinel(OMNI_CAP_BUS_ZERO_U64, slot_ok, &base)                                         // | || [A.2.1] P3A     ||
            == (uint8_t)OMNI_TRAP_BUS)                                                                               // | || [A.2.1] P3B     ||
        && (omni_cap_bus_ptr_sentinel(                                                                               // | || [A.2.1] P4A     ||
                OMNI_CAP_BUS_PROBE_ADDR_ALIGNED, OMNI_CAP_BUS_PROBE_BAD_SLOT, &base)                                 // | || [A.2.1] P4B     ||
            == (uint8_t)OMNI_TRAP_BUS);                                                                              // | || [A.2.1] P4C     ||
  }                                                                                                                  // | || [A.2.1] PT_END  ||
  cny_ok = (canary.interface_rev == OMNI_CAP_BUS_CANARY_REV)                                                         // | || [A.2.1] C1      ||
      && (b_canary.interface_rev == (uint32_t)OMNI_CAP_BUS_CANARY_REV)                                               // | || [A.2.1] C2      ||
      && (csrc == OMNI_CAP_BUS_SRC_DATA);                                                                            // | || [A.2.1] C3      ||
  OMNI_TRIPWIRE_GATE(halt_ok && rbk_ok && ptr_ok && cny_ok, OMNI_CAP_BUS_HALT);                                      // | || [A.2.1] S2_TRP  ||
  return OMNI_CAP_BUS_PROCEED;                                                                                     // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Leaf 2 self-audit wrapper delegating cleanly to Section 2 Never-Fail bench. */                            // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_cap_bus_self_audit(void) OMNI_NOEXCEPT {                                      // | || [A.2.1] FN_SA   ||
  return omni_cap_bus_sec2_never_fail() == OMNI_CAP_BUS_PROCEED;                                                   // ==| || [A.2.1] SA_RET  ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Assertions & 4-Signal Quad Triad Gate | Z=0 ASSERTIONS ]---------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Evaluates caller or default 12B policy corridor through 4-Signal Quad triad_gate_core_.             | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps 1x sec2 verification & 2-bit provenance decoupled from Block 5 without duplicating work.      | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 pins OMNI_TRIPWIRE, omni_cap_bus_triad_gate_core_ and public triad_gate / _from wrappers.     | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED nominal | 0:AWAIT fallback/narrow | -1:ROLLBACK skew/OOB | NULL:HALT lock/egress breach.    | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Compile-Time Tripwire, 4-Signal Quad Policy Gate & Live Assertion Conduit ]------------------------ | || [A.3.1] TRIAD   ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (OMNI_CAP_BUS_INTERFACE_REV == OMNI_U_CONST(5))                                                                  // | || [A.3.1] WIRE_2  ||
        && (OMNI_HAL_BUS_DESC_BYTES == OMNI_U_CONST(64))                                                             // | || [A.3.1] WIRE_3  ||
        && (OMNI_CAP_BUS_BATON_MASK == OMNI_U_CONST(0x07)),                                                          // | || [A.3.1] WIRE_4  ||
    cap_bus_rev5_wire,                                                                                               // | || [A.3.1] WIRE_5  ||
    "Tripwire: capabilities/bus.h must lock Rev 5, 64B HalBusDescriptor and baton 0x07");                          // ==| || [A.3.1] WIRE_6  ||
/** @brief Single-pass internal triad gate resolving cfg/src once after sec2 check. */                               // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_cap_bus_status omni_cap_bus_triad_gate_core_(                             // | || [A.3.1] FN_TGC1 ||
    const omnicode_cap_bus_cfg_t *cfg,                                                                               // | || [A.3.1] FN_TGC2 ||
    omnicode_cap_bus_source_t caller_src,                                                                            // | || [A.3.1] FN_TGCS ||
    bool sec2_ok,                                                                                                    // | || [A.3.1] FN_TGC3 ||
    omnicode_cap_bus_cfg_t *OMNI_RESTRICT out_res,                                                                   // | || [A.3.1] FN_TGC4 ||
    omnicode_cap_bus_source_t *OMNI_RESTRICT out_src                                                                 // | || [A.3.1] FN_TGC5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGC6 ||
  omnicode_cap_bus_cfg_t res_cfg = OMNI_CAP_BUS_DEFAULT_CFG;                                                         // | || [A.3.1] TG_CFG  ||
  omnicode_cap_bus_source_t res_src = OMNI_CAP_BUS_SRC_FALLBACK;                                                     // | || [A.3.1] TG_SRC  ||
  const enum omnicode_cap_bus_status st =                                                                            // | || [A.3.1] TG_RS1  ||
      omni_cap_bus_resolve_cfg_from(cfg, caller_src, &res_cfg, &res_src);                                            // | || [A.3.1] TG_RS2  ||
  OMNI_TRIPWIRE_GATE(sec2_ok && (st != OMNI_CAP_BUS_HALT), OMNI_CAP_BUS_HALT);                                       // | || [A.3.1] TG_TRP  ||
  OMNI_THROW_IF(st == OMNI_CAP_BUS_ROLLBACK, OMNI_CAP_BUS_ROLLBACK);                                                 // | || [A.3.1] TG_THW  ||
  if (out_res != OMNI_NULL) {                                                                                        // | || [A.3.1] TG_WR1  ||
    *out_res = res_cfg;                                                                                              // | || [A.3.1] TG_WR2  ||
  }                                                                                                                  // | || [A.3.1] TG_WRE  ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [A.3.1] TG_WS1  ||
    *out_src = res_src;                                                                                              // | || [A.3.1] TG_WS2  ||
  }                                                                                                                  // | || [A.3.1] TG_WSE  ||
  OMNI_CLEAR_IF(st == OMNI_CAP_BUS_PROCEED, OMNI_CAP_BUS_PROCEED);                                                   // | || [A.3.1] TG_CLR  ||
  return OMNI_CAP_BUS_AWAIT;                                                                                       // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Public provenance-aware 4-Signal Quad triad gate for Floor 4A Leaf 2 bus policies. */                     // | || [A.3.1] DOC_TGF ||
OMNI_NODISCARD static inline enum omnicode_cap_bus_status omni_cap_bus_triad_gate_from(                              // | || [A.3.1] FN_TGF1 ||
    const omnicode_cap_bus_cfg_t *cfg, omnicode_cap_bus_source_t caller_src                                          // | || [A.3.1] FN_TGF2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGF3 ||
  return omni_cap_bus_triad_gate_core_(                                                                              // | || [A.3.1] TGF_D1  ||
      cfg, caller_src, omni_cap_bus_sec2_never_fail() == OMNI_CAP_BUS_PROCEED,                                       // | || [A.3.1] TGF_D2  ||
      (omnicode_cap_bus_cfg_t *)OMNI_NULL, (omnicode_cap_bus_source_t *)OMNI_NULL);                                // ==| || [A.3.1] TGF_D3  ||
}                                                                                                                    // | || [A.3.1] END_TGF ||
/** @brief Public 4-Signal Quad triad gate delegating with SRC_DATA provenance cleanly. */                           // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_cap_bus_status omni_cap_bus_triad_gate(                                   // | || [A.3.1] FN_TG1  ||
    const omnicode_cap_bus_cfg_t *cfg                                                                                // | || [A.3.1] FN_TG2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TG3  ||
  return omni_cap_bus_triad_gate_from(cfg, OMNI_CAP_BUS_SRC_DATA);                                                 // ==| || [A.3.1] TG_DL   ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Bus Synthesis, FaithNet Clamp, Hydration & DAR Map | Z=0 EMERGENCE ]---+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Exercises 64B synthesis across tiers, FaithNet Rung<=3 clamp, 120B table hydration & DAR_MAP 1..4.  | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves probe.h & capabilities.h inherit coherent 64B descriptors & Floor 5 hydration parity.        | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 runs omni_cap_bus_edge_probe(); A.4.2 maps DAR faults to capabilities.toml 0x040F..0x0416.    | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED 64B/7-surf/120B ok | 0:AWAIT MIN/fallback | -1:ROLLBACK skew | NULL:HALT thermal fault.     | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up 64B Bus Synthesis, FaithNet Rung Ceiling & 120B Table Hydration Probe ]--------------- | || [A.4.1] EMERGE  ||
/** @brief Section 4 1-layer-up emergence probe over 64B synthesis, FaithNet rungs & 120B table. */                  // | || [A.4.1] DOC_EP  ||
OMNI_NODISCARD static inline enum omnicode_cap_bus_status                                                            // | || [A.4.1] RET_EP  ||
omni_cap_bus_edge_probe(void) OMNI_NOEXCEPT {                                                                        // | || [A.4.1] FN_EP   ||
  const omnicode_cap_bus_cfg_t fb_cfg = omni_cap_bus_fallback_cfg();                                                 // | || [A.4.1] EP_CFG  ||
  const omnicode_cap_envelope_cfg_t e_cfg = omni_cap_envelope_fallback_cfg();                                        // | || [A.4.1] EP_ECF  ||
  omnicode_cap_envelope_t e_idl;                                                                                     // | || [A.4.1] EP_E1   ||
  omnicode_cap_envelope_t e_min;                                                                                     // | || [A.4.1] EP_E0   ||
  omnicode_hal_bus_descriptor_t b_idl;                                                                               // | || [A.4.1] EP_B1   ||
  omnicode_hal_bus_descriptor_t b_min;                                                                               // | || [A.4.1] EP_B0   ||
  omnicode_hal_bus_descriptor_t b_hyd;                                                                               // | || [A.4.1] EP_BH   ||
  omnicode_cap_bus_table_t tbl;                                                                                      // | || [A.4.1] EP_TBL  ||
  omnicode_cap_bus_source_t s_idl = OMNI_CAP_BUS_SRC_FALLBACK;                                                       // | || [A.4.1] EP_SI   ||
  omnicode_cap_bus_source_t s_min = OMNI_CAP_BUS_SRC_FALLBACK;                                                       // | || [A.4.1] EP_SM   ||
  omnicode_cap_bus_source_t s_tbl = OMNI_CAP_BUS_SRC_DATA;                                                           // | || [A.4.1] EP_ST   ||
  omnicode_cap_bus_source_t s_hyd = OMNI_CAP_BUS_SRC_FALLBACK;                                                       // | || [A.4.1] EP_SH   ||
  bool env_ok;                                                                                                       // | || [A.4.1] EP_EO   ||
  bool syn_ok;                                                                                                       // | || [A.4.1] EP_SO   ||
  bool fnp_ok;                                                                                                       // | || [A.4.1] EP_FO   ||
  bool hyd_ok;                                                                                                       // | || [A.4.1] EP_HO   ||
  omni_cap_envelope_clear(&e_idl);                                                                                   // | || [A.4.1] CL_E1   ||
  omni_cap_envelope_clear(&e_min);                                                                                   // | || [A.4.1] CL_E0   ||
  omni_cap_bus_clear(&b_idl);                                                                                        // | || [A.4.1] CL_B1   ||
  omni_cap_bus_clear(&b_min);                                                                                        // | || [A.4.1] CL_B0   ||
  omni_cap_bus_clear(&b_hyd);                                                                                        // | || [A.4.1] CL_BH   ||
  omni_zero_bytes(&tbl, sizeof(tbl));                                                                                // | || [A.4.1] CL_TBL  ||
  {                                                                                                                  // | || [A.4.1] EV_BLK  ||
    const enum omnicode_cap_envelope_status st1 =                                                                    // | || [A.4.1] EV_S1A  ||
        omni_cap_envelope_init_tier((uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL, &e_cfg, &e_idl);                           // | || [A.4.1] EV_S1B  ||
    const enum omnicode_cap_envelope_status st0 =                                                                    // | || [A.4.1] EV_S0A  ||
        omni_cap_envelope_init_tier((uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN, &e_cfg, &e_min);                             // | || [A.4.1] EV_S0B  ||
    env_ok = (st1 == OMNI_CAP_ENVELOPE_PROCEED) && (st0 == OMNI_CAP_ENVELOPE_AWAIT);                                 // | || [A.4.1] EV_OK   ||
  }                                                                                                                  // | || [A.4.1] EV_END  ||
  OMNI_TRIPWIRE_GATE(env_ok, OMNI_CAP_BUS_HALT);                                                                     // | || [A.4.1] EV_TRP  ||
  {                                                                                                                  // | || [A.4.1] SY_BLK  ||
    omnicode_hal_bus_descriptor_t b_ext;                                                                             // | || [A.4.1] SY_BX   ||
    const uint64_t ext_pair = (uint64_t)OMNI_HAL_EXT_DMA | (uint64_t)OMNI_HAL_EXT_IOMMU;                             // | || [A.4.1] SY_EP   ||
    enum omnicode_cap_bus_status bs1;                                                                                // | || [A.4.1] SY_S1   ||
    enum omnicode_cap_bus_status bsx;                                                                                // | || [A.4.1] SY_SX   ||
    enum omnicode_cap_bus_status bs0;                                                                                // | || [A.4.1] SY_S0   ||
    omni_cap_bus_clear(&b_ext);                                                                                      // | || [A.4.1] SY_CBX  ||
    bs1 = omni_cap_bus_synthesize(                                                                                   // | || [A.4.1] SY_1A   ||
        OMNI_CAP_BUS_PROBE_IDEAL_MASK64, OMNI_CAP_BUS_ZERO_U64, &e_idl,                                              // | || [A.4.1] SY_1B   ||
        OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_RAM, OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_VRAM,                           // | || [A.4.1] SY_1C   ||
        (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                              // | || [A.4.1] SY_1D   ||
        &fb_cfg, &b_idl, &s_idl);                                                                                    // | || [A.4.1] SY_1E   ||
    bsx = omni_cap_bus_synthesize(                                                                                   // | || [A.4.1] SY_XA   ||
        OMNI_CAP_BUS_PROBE_IDEAL_MASK64, ext_pair, &e_idl,                                                           // | || [A.4.1] SY_XB   ||
        OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_RAM, OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_VRAM,                           // | || [A.4.1] SY_XC   ||
        (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                              // | || [A.4.1] SY_XD   ||
        &fb_cfg, &b_ext, (omnicode_cap_bus_source_t *)OMNI_NULL);                                                    // | || [A.4.1] SY_XE   ||
    bs0 = omni_cap_bus_synthesize(                                                                                   // | || [A.4.1] SY_0A   ||
        OMNI_CAP_BUS_PROBE_MIN_MASK64, OMNI_CAP_BUS_ZERO_U64, &e_min,                                                // | || [A.4.1] SY_0B   ||
        (uint32_t)OMNI_CAP_ENV_RAM_HEADLESS_FLOOR_MIB, OMNI_CAP_BUS_ZERO_U32,                                        // | || [A.4.1] SY_0C   ||
        (uint16_t)OMNI_CAP_BUS_VIEW_COLS_MIN, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_MIN,                                  // | || [A.4.1] SY_0D   ||
        &fb_cfg, &b_min, &s_min);                                                                                    // | || [A.4.1] SY_0E   ||
    syn_ok = (bs1 == OMNI_CAP_BUS_PROCEED) && (bsx == OMNI_CAP_BUS_PROCEED)                                          // | || [A.4.1] SY_OK1  ||
        && (bs0 == OMNI_CAP_BUS_AWAIT)                                                                               // | || [A.4.1] SY_OK1B ||
        && omni_cap_bus_is_coherent(&b_idl) && omni_cap_bus_is_coherent(&b_ext)                                      // | || [A.4.1] SY_OK2  ||
        && omni_cap_bus_is_coherent(&b_min)                                                                          // | || [A.4.1] SY_OK2B ||
        && omni_hal_bus_has_ext_cap(&b_ext, (uint64_t)OMNI_HAL_EXT_DMA)                                              // | || [A.4.1] SY_EX1  ||
        && omni_hal_bus_has_ext_cap(&b_ext, (uint64_t)OMNI_HAL_EXT_IOMMU)                                            // | || [A.4.1] SY_EX2  ||
        && !omni_hal_bus_has_ext_cap(&b_ext, (uint64_t)OMNI_HAL_EXT_VIRTIO)                                          // | || [A.4.1] SY_EX3  ||
        && (b_idl.surface_mask == (uint8_t)OMNI_HAL_SURFACE_MASK_ALL)                                                // | || [A.4.1] SY_OK3  ||
        && (b_idl.faithnet_max_rung == (uint8_t)OMNI_FAITHNET_RUNG_LOCAL)                                            // | || [A.4.1] SY_OK4  ||
        && (b_idl.allow_global_egress == OMNI_CAP_BUS_ZERO_U8)                                                       // | || [A.4.1] SY_OK5  ||
        && (b_idl.sector_bytes == (uint32_t)OMNI_HAL_SECTOR_BYTES_512)                                               // | || [A.4.1] SY_OK6  ||
        && (b_idl.csr_bus_slot == (int8_t)OMNI_HAL_BUS_CSR_SLOT)                                                     // | || [A.4.1] SY_OK7  ||
        && (s_idl == OMNI_CAP_BUS_SRC_DATA) && (s_min == OMNI_CAP_BUS_SRC_DATA);                                     // | || [A.4.1] SY_OK8  ||
  }                                                                                                                  // | || [A.4.1] SY_END  ||
  {                                                                                                                  // | || [A.4.1] FN_BLK  ||
    omnicode_cap_bus_cfg_t c_air = fb_cfg;                                                                           // | || [A.4.1] FN_AIR  ||
    c_air.enforce_offline_egress = OMNI_CAP_BUS_ZERO_U8;                                                             // | || [A.4.1] FN_OF0  ||
    c_air.allow_global_egress = OMNI_CAP_BUS_ONE_U8;                                                                 // | || [A.4.1] FN_GL1  ||
    fnp_ok = (omni_cap_bus_faithnet_rung_from_mask(OMNI_CAP_BUS_PROBE_FULL_MASK64, &fb_cfg)                          // | || [A.4.1] FN_OK1  ||
            == (uint8_t)OMNI_FAITHNET_RUNG_LOCAL)                                                                    // | || [A.4.1] FN_OK2  ||
        && (omni_cap_bus_faithnet_rung_from_mask(OMNI_CAP_BUS_PROBE_FULL_MASK64, &c_air)                             // | || [A.4.1] FN_OK3  ||
            == (uint8_t)OMNI_FAITHNET_RUNG_GLOBAL);                                                                  // | || [A.4.1] FN_OK4  ||
  }                                                                                                                  // | || [A.4.1] FN_END  ||
  {                                                                                                                  // | || [A.4.1] HY_BLK  ||
    const enum omnicode_cap_bus_status ts = omni_cap_bus_table_fallback(&tbl, &s_tbl);                               // | || [A.4.1] HY_TB   ||
    const enum omnicode_cap_bus_status hs = omni_cap_bus_init_from_table(                                            // | || [A.4.1] HY_IF1  ||
        &tbl, &e_idl, OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_RAM,                                                       // | || [A.4.1] HY_IF2A ||
        OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_VRAM,                                                                    // | || [A.4.1] HY_IF2B ||
        (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                              // | || [A.4.1] HY_IF3  ||
        &fb_cfg, OMNI_CAP_BUS_SRC_DATA, &b_hyd, &s_hyd);                                                             // | || [A.4.1] HY_IF4  ||
    uint64_t f_idl = OMNI_CAP_BUS_ZERO_U64;                                                                          // | || [A.4.1] HY_FI   ||
    uint64_t f_min = OMNI_CAP_BUS_ZERO_U64;                                                                          // | || [A.4.1] HY_FM   ||
    uint32_t c_idl = OMNI_CAP_BUS_ZERO_U32;                                                                          // | || [A.4.1] HY_CI   ||
    uint32_t c_min = OMNI_CAP_BUS_ZERO_U32;                                                                          // | || [A.4.1] HY_CM   ||
    const bool at_ok = omni_cap_bus_attest(&b_idl, &f_idl, &c_idl)                                                   // | || [A.4.1] HY_AT1  ||
        && omni_cap_bus_attest(&b_min, &f_min, &c_min) && (f_idl != OMNI_CAP_BUS_ZERO_U64)                           // | || [A.4.1] HY_AT2  ||
        && (f_idl != f_min) && (c_idl != c_min)                                                                      // | || [A.4.1] HY_AT3  ||
        && !omni_cap_bus_attest((const omnicode_hal_bus_descriptor_t *)OMNI_NULL, &f_idl, &c_idl)                    // | || [A.4.1] HY_AT4  ||
        && (omni_cap_bus_table_fnv1a64(&tbl) != OMNI_CAP_BUS_ZERO_U64)                                               // | || [A.4.1] HY_AT5  ||
        && (omni_cap_bus_table_fnv1a64((const omnicode_cap_bus_table_t *)OMNI_NULL)                                  // | || [A.4.1] HY_AT6A ||
            == OMNI_CAP_BUS_ZERO_U64);                                                                               // | || [A.4.1] HY_AT6B ||
    hyd_ok = (ts == OMNI_CAP_BUS_AWAIT) && omni_cap_bus_source_is_fallback(s_tbl)                                    // | || [A.4.1] HY_OK1  ||
        && omni_cap_bus_table_is_valid(&tbl) && (hs == OMNI_CAP_BUS_AWAIT)                                           // | || [A.4.1] HY_OK2  ||
        && (s_hyd == OMNI_CAP_BUS_SRC_DATA) && omni_cap_bus_ct_equal(&b_hyd, &b_idl) && at_ok;                       // | || [A.4.1] HY_OK3  ||
  }                                                                                                                  // | || [A.4.1] HY_END  ||
  OMNI_TRIPWIRE_GATE(env_ok && syn_ok && fnp_ok && hyd_ok, OMNI_CAP_BUS_HALT);                                       // | || [A.4.1] EP_TRP  ||
  return OMNI_CAP_BUS_PROCEED;                                                                                     // ==| || [A.4.1] EP_RET  ||
}                                                                                                                    // | || [A.4.1] END_EP  ||
// || | ---[ A.4.2: DAR Fault-Localization Map (data/abi/error_codes/capabilities.toml 0x040F..0x0416) ]--------------- | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 | target=bus.h:O.3..4     | res=R20 | code=T0.F4A.BUS.ERR_LOCK_OR_EGRESS_BREACH     | 0xF3   | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=bus.h:B.1..2     | res=R10 | code=T0.F4A.BUS.ERR_HAL_PTR_ALIGNMENT         | 0xF8   | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=bus:resolve      | res=R15 | code=T0.F4A.BUS.ERR_MASK_OR_PACER_BOUNDS      | 0xF9   | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=probe+cap_hub    | res=R5  | code=T0.F4A.BUS.ERR_NULL_BUS_OR_SINK          | 0xF4   | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Twin-Rail Clarity & Composite Arbiter (AUDIT --> CLOSING) | Z=0 PROOF ]-+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes sec1..sec4 via t4_meet(), O(frontier) Leaf 1 CPI- clarity & live VALID/SOUND sheet.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Macro CPI- ground clarity (CLEAR/CATCH/THROW/TRIP) decoupled from Micro -SI request control.  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exposes si<->cpi transducers, pure macro_from_ground, live macro_clarity & audit_verdict().   | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Twin-Rail Transducers, Macro CPI- Clarity Evaluator & Composite Four-Section T4 Arbiter ]---------- | || [A.5.1] ARBITER ||
/** @brief Translate a -SI HAL bus status into its corresponding CPI- clarity signal. */                             // | || [A.5.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_cap_bus_cpi_signal                                                        // | || [A.5.1] RET_S2C ||
omni_cap_bus_si_to_cpi(enum omnicode_cap_bus_status st) OMNI_NOEXCEPT {                                              // | || [A.5.1] FN_S2C  ||
  OMNI_CLEAR_IF(st == OMNI_CAP_BUS_PROCEED, OMNI_CAP_BUS_CPI_CLEAR);                                                 // | || [A.5.1] S2C_CLR ||
  if (st == OMNI_CAP_BUS_AWAIT) {                                                                                    // | || [A.5.1] S2C_A   ||
    return OMNI_CAP_BUS_CPI_CATCH;                                                                                   // | || [A.5.1] S2C_CAT ||
  }                                                                                                                  // | || [A.5.1] S2C_EA  ||
  OMNI_THROW_IF(st == OMNI_CAP_BUS_ROLLBACK, OMNI_CAP_BUS_CPI_THROW);                                                // | || [A.5.1] S2C_THW ||
  return OMNI_CAP_BUS_CPI_TRIP;                                                                                    // ==| || [A.5.1] S2C_TRP ||
}                                                                                                                    // | || [A.5.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI bus control value. */                               // | || [A.5.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_cap_bus_status                                                            // | || [A.5.1] RET_C2S ||
omni_cap_bus_cpi_to_si(enum omnicode_cap_bus_cpi_signal sig) OMNI_NOEXCEPT {                                         // | || [A.5.1] FN_C2S  ||
  OMNI_CLEAR_IF(sig == OMNI_CAP_BUS_CPI_CLEAR, OMNI_CAP_BUS_PROCEED);                                                // | || [A.5.1] C2S_PRD ||
  if (sig == OMNI_CAP_BUS_CPI_CATCH) {                                                                               // | || [A.5.1] C2S_K   ||
    return OMNI_CAP_BUS_AWAIT;                                                                                       // | || [A.5.1] C2S_AWT ||
  }                                                                                                                  // | || [A.5.1] C2S_EK  ||
  OMNI_THROW_IF(sig == OMNI_CAP_BUS_CPI_THROW, OMNI_CAP_BUS_ROLLBACK);                                               // | || [A.5.1] C2S_RBK ||
  return OMNI_CAP_BUS_HALT;                                                                                        // ==| || [A.5.1] C2S_HLT ||
}                                                                                                                    // | || [A.5.1] END_C2S ||
/** @brief Project precomputed ground meet (s1 & s2 & s4) onto Macro CPI- clarity rail cleanly. */                   // | || [A.5.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_cap_bus_cpi_signal                                                        // | || [A.5.1] RET_MFG ||
omni_cap_bus_macro_from_ground(enum omnicode_cap_bus_status s_ground) OMNI_NOEXCEPT {                                // | || [A.5.1] FN_MFG  ||
  const bool injected = (OMNI_CAP_BUS_CFG_INJECTED > 0);                                                             // | || [A.5.1] MFG_INJ ||
  if ((s_ground == OMNI_CAP_BUS_PROCEED) && injected) {                                                              // | || [A.5.1] MFG_IF  ||
    return OMNI_CAP_BUS_CPI_CATCH;                                                                                   // | || [A.5.1] MFG_CAT ||
  }                                                                                                                  // | || [A.5.1] MFG_EIF ||
  return omni_cap_bus_si_to_cpi(s_ground);                                                                         // ==| || [A.5.1] MFG_RET ||
}                                                                                                                    // | || [A.5.1] END_MFG ||
/** @brief O(frontier) upstream gate verifying static latches & Leaf 1 envelope_is_ready 1x. */                      // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_cap_bus_upstreams_ready_(void) OMNI_NOEXCEPT {                                // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                                       // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_PRELUDE_ACTIVE_MASK == (uint32_t)OMNI_CAP_BUS_UPSTREAM_PRELUDE_MASK)                        // | || [A.5.1] UPR_2   ||
      && ((uint32_t)OMNI_CHASSIS_CELLS_SEALED != 0U)                                                                 // | || [A.5.1] UPR_3   ||
      && ((uint32_t)OMNI_CELLS_BATON_BIT == (uint32_t)OMNI_CAP_BUS_UPSTREAM_CELLS_BIT)                               // | || [A.5.1] UPR_4   ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.5.1] UPR_5   ||
      && ((uint32_t)OMNI_CODES_BATON_BIT == (uint32_t)OMNI_CAP_BUS_UPSTREAM_CODES_BIT)                               // | || [A.5.1] UPR_6   ||
      && ((uint32_t)OMNI_CAPABILITIES_ENVELOPE_SEALED != 0U)                                                         // | || [A.5.1] UPR_7   ||
      && ((uint32_t)OMNI_CAP_ENVELOPE_BATON_MASK == (uint32_t)OMNI_CAP_BUS_UPSTREAM_ENVELOPE_MASK)                   // | || [A.5.1] UPR_8   ||
      && ((uint32_t)OMNI_INTEGRITY_SEALED != 0U)                                                                     // | || [A.5.1] UPR_8B  ||
      && omni_cap_envelope_is_ready();                                                                             // ==| || [A.5.1] UPR_9   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/sec4 & frontier Leaf 1 live readiness. */                    // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_cap_bus_cpi_signal                                                        // | || [A.5.1] RET_MAC ||
omni_cap_bus_macro_clarity(void) OMNI_NOEXCEPT {                                                                     // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_cap_bus_upstreams_ready_();                                                                // | || [A.5.1] MAC_UP  ||
  enum omnicode_cap_bus_status s24;                                                                                  // | || [A.5.1] MAC_24  ||
  enum omnicode_cap_bus_status s_ground;                                                                             // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_CAP_BUS_CPI_TRIP);                                                                  // | || [A.5.1] MAC_TRP ||
  s24 = omni_cap_bus_t4_meet(omni_cap_bus_sec2_never_fail(), omni_cap_bus_edge_probe());                             // | || [A.5.1] MAC_C1  ||
  s_ground = omni_cap_bus_t4_meet(omni_cap_bus_sec1_always_pass(true), s24);                                         // | || [A.5.1] MAC_CGN ||
  return omni_cap_bus_macro_from_ground(s_ground);                                                                 // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 HAL bus proof sections & ground via T4 meet-lattice. */                                     // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_cap_bus_status                                                            // | || [A.5.1] RET_VRD ||
omni_cap_bus_audit_verdict(const omnicode_cap_bus_cfg_t *cfg) OMNI_NOEXCEPT {                                        // | || [A.5.1] FN_VRD  ||
  const bool up_ok = omni_cap_bus_upstreams_ready_();                                                                // | || [A.5.1] VRD_UP  ||
  const enum omnicode_cap_bus_status s1 = OMNI_CATCH_OR(                                                             // | || [A.5.1] RUN_S1A ||
      up_ok, omni_cap_bus_sec1_always_pass(true), OMNI_CAP_BUS_HALT);                                                // | || [A.5.1] RUN_S1B ||
  const enum omnicode_cap_bus_status s2 = omni_cap_bus_sec2_never_fail();                                            // | || [A.5.1] RUN_S2  ||
  const enum omnicode_cap_bus_status s3 = omni_cap_bus_triad_gate_core_(                                             // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_CAP_BUS_SRC_DATA, s2 == OMNI_CAP_BUS_PROCEED,                                                        // | || [A.5.1] RUN_S3B ||
      (omnicode_cap_bus_cfg_t *)OMNI_NULL, (omnicode_cap_bus_source_t *)OMNI_NULL);                                  // | || [A.5.1] RUN_S3C ||
  const enum omnicode_cap_bus_status s4 = omni_cap_bus_edge_probe();                                                 // | || [A.5.1] RUN_S4  ||
  const enum omnicode_cap_bus_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                  // | || [A.5.1] VRD_M1  ||
      up_ok,                                                                                                         // | || [A.5.1] VRD_M2  ||
      omni_cap_bus_macro_from_ground(omni_cap_bus_t4_meet(s1, omni_cap_bus_t4_meet(s2, s4))),                        // | || [A.5.1] VRD_M3  ||
      OMNI_CAP_BUS_CPI_TRIP);                                                                                        // | || [A.5.1] VRD_M4  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] MEET_1  ||
      up_ok, omni_cap_bus_t4_meet(omni_cap_bus_cpi_to_si(macro_cpi), s3), OMNI_CAP_BUS_HALT);                      // ==| || [A.5.1] MEET_2  ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms every peripheral gauge, alignment check, offline airlock, and pacing clamp    : || [A.6] HUMAN     ||
// ||   :   holds true on the stack before handing the 64-byte dashboard card up to live CPU/hardware probing.          : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 2 [CAPABILITIES] 4x4 state-machine bench pinning 11 static    : || [A.6] ENGINE    ||
// ||   :   asserts, @-7 ptr 0xF8 traps, FaithNet Rung<=3, O(frontier) Leaf 1 check & DAR_MAP (0x040F..0x0416).         : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=capabilities | subsystems=3 | archetype=c_header_abi                  : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=11 | self_audit=true            : || [A.6] CONTRACT+ ||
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
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 2 closing port (baton 0x07 -> probe.h).      | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect HAL Bus Execution & 20B Flight Card | Z=0 EXECUTION ]--------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes the 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x07 passes only after 64B bus, 7 surfaces, FaithNet & Leaf 1 (0x03) clear cleanly.   | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 checks Leaf 1 frontier 1x, runs sec1..sec4 strictly 1x & projects Macro CPI- onto final_t4.   | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 2 Flight Card synthesizer returning resolved cfg/src (1x resolve). */                    // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_cap_bus_status omni_cap_bus_flight_card_resolved_(                        // | || [C.1.1] FN_FCR1 ||
    const omnicode_cap_bus_cfg_t *cfg,                                                                               // | || [C.1.1] FN_FCR2 ||
    omnicode_cap_bus_source_t caller_src,                                                                            // | || [C.1.1] FN_FCRS ||
    omnicode_cap_bus_flight_card_t *OMNI_RESTRICT out_card,                                                          // | || [C.1.1] FN_FCR3 ||
    omnicode_cap_bus_cfg_t *OMNI_RESTRICT out_res,                                                                   // | || [C.1.1] FN_FCR4 ||
    omnicode_cap_bus_source_t *OMNI_RESTRICT out_src                                                                 // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_cap_bus_cfg_t res_cfg = OMNI_CAP_BUS_DEFAULT_CFG;                                                         // | || [C.1.1] RES_CF  ||
  omnicode_cap_bus_source_t res_src = OMNI_CAP_BUS_SRC_FALLBACK;                                                     // | || [C.1.1] RES_SR  ||
  const bool up_ok = omni_cap_bus_upstreams_ready_();                                                                // | || [C.1.1] UP_OK   ||
  enum omnicode_cap_bus_status s1;                                                                                   // | || [C.1.1] VAR_S1  ||
  enum omnicode_cap_bus_status s2;                                                                                   // | || [C.1.1] VAR_S2  ||
  enum omnicode_cap_bus_status s3;                                                                                   // | || [C.1.1] VAR_S3  ||
  enum omnicode_cap_bus_status s4;                                                                                   // | || [C.1.1] VAR_S4  ||
  enum omnicode_cap_bus_cpi_signal macro_cpi;                                                                        // | || [C.1.1] VAR_MC  ||
  enum omnicode_cap_bus_status macro_st;                                                                             // | || [C.1.1] VAR_MS  ||
  enum omnicode_cap_bus_status final_st;                                                                             // | || [C.1.1] VAR_FN  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  s1 = OMNI_CATCH_OR(up_ok, omni_cap_bus_sec1_always_pass(true), OMNI_CAP_BUS_HALT);                                 // | || [C.1.1] RUN_S1  ||
  s2 = omni_cap_bus_sec2_never_fail();                                                                               // | || [C.1.1] RUN_S2  ||
  s3 = omni_cap_bus_triad_gate_core_(                                                                                // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_CAP_BUS_PROCEED, &res_cfg, &res_src);                                              // | || [C.1.1] RUN_S3B ||
  s4 = omni_cap_bus_edge_probe();                                                                                    // | || [C.1.1] RUN_S4  ||
  macro_cpi = OMNI_CATCH_OR(                                                                                         // | || [C.1.1] RUN_MC1 ||
      up_ok,                                                                                                         // | || [C.1.1] RUN_MC2 ||
      omni_cap_bus_macro_from_ground(omni_cap_bus_t4_meet(s1, omni_cap_bus_t4_meet(s2, s4))),                        // | || [C.1.1] RUN_MC3 ||
      OMNI_CAP_BUS_CPI_TRIP);                                                                                        // | || [C.1.1] RUN_MC4 ||
  macro_st = omni_cap_bus_cpi_to_si(macro_cpi);                                                                      // | || [C.1.1] C2S_MC  ||
  final_st = OMNI_CATCH_OR(up_ok, omni_cap_bus_t4_meet(macro_st, s3), OMNI_CAP_BUS_HALT);                            // | || [C.1.1] TWIN_M  ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_cap_bus_t4_meet(final_st, OMNI_CAP_BUS_ROLLBACK);                                                    // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_CAP_BUS_AWAIT)) {                                                                   // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_CAP_BUS_BATON_MASK;                                                                   // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) {                                                                                      // | || [C.1.1] WR_R1   ||
      *out_res = res_cfg;                                                                                            // | || [C.1.1] WR_R2   ||
    }                                                                                                                // | || [C.1.1] WR_RE   ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [C.1.1] WR_S1   ||
      *out_src = res_src;                                                                                            // | || [C.1.1] WR_S2   ||
    }                                                                                                                // | || [C.1.1] WR_SE   ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_CAP_BUS_INTERFACE_REV;                                                    // | || [C.1.1] ST_REV  ||
  out_card->valid_cap_mask16 = (uint16_t)OMNI_HAL_CAP_VALID_MASK16;                                                  // | || [C.1.1] ST_MSK  ||
  out_card->surface_count = (uint8_t)OMNI_HAL_SURFACE_COUNT;                                                         // | || [C.1.1] ST_CNT  ||
  out_card->desc_bytes = (uint8_t)OMNI_HAL_BUS_DESC_BYTES;                                                           // | || [C.1.1] ST_BYT  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->upstream_mask = (uint8_t)OMNI_CAP_ENVELOPE_BATON_MASK;                                                   // | || [C.1.1] ST_UPM  ||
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
/** @brief Populate provenance-aware Leaf 2 20B Flight Card joining Macro CPI-, Micro -SI & 0x07. */                 // | || [C.1.1] DOC_FCF ||
OMNI_NODISCARD static inline enum omnicode_cap_bus_status omni_cap_bus_flight_card_from(                             // | || [C.1.1] FN_FCF1 ||
    const omnicode_cap_bus_cfg_t *cfg,                                                                               // | || [C.1.1] FN_FCF2 ||
    omnicode_cap_bus_source_t caller_src,                                                                            // | || [C.1.1] FN_FCF3 ||
    omnicode_cap_bus_flight_card_t *OMNI_RESTRICT out_card                                                           // | || [C.1.1] FN_FCF4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCF5 ||
  return omni_cap_bus_flight_card_resolved_(                                                                         // | || [C.1.1] FCF_DL1 ||
      cfg, caller_src, out_card, (omnicode_cap_bus_cfg_t *)OMNI_NULL,                                                // | || [C.1.1] FCF_DL2 ||
      (omnicode_cap_bus_source_t *)OMNI_NULL);                                                                     // ==| || [C.1.1] FCF_DL3 ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Populate Leaf 2 20B Flight Card delegating with SRC_DATA provenance cleanly. */                           // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_cap_bus_status omni_cap_bus_flight_card(                                  // | || [C.1.1] FN_FC1  ||
    const omnicode_cap_bus_cfg_t *cfg,                                                                               // | || [C.1.1] FN_FC2  ||
    omnicode_cap_bus_flight_card_t *OMNI_RESTRICT out_card                                                           // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_cap_bus_flight_card_from(cfg, OMNI_CAP_BUS_SRC_DATA, out_card);                                      // ==| || [C.1.1] FC_DL1  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Provenance-aware Sandwich-Effect closing gate routing through Block 4 Flight Card. */                     // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_cap_bus_status omni_cap_bus_execute_from(                                 // | || [C.1.1] FN_EXF1 ||
    const omnicode_cap_bus_cfg_t *cfg,                                                                               // | || [C.1.1] FN_EXF2 ||
    omnicode_cap_bus_source_t caller_src,                                                                            // | || [C.1.1] FN_EXFS ||
    omnicode_cap_bus_cfg_t *OMNI_RESTRICT out_cfg,                                                                   // | || [C.1.1] FN_EXF3 ||
    omnicode_cap_bus_source_t *OMNI_RESTRICT out_src,                                                                // | || [C.1.1] FN_EXF4 ||
    omnicode_cap_bus_flight_card_t *OMNI_RESTRICT out_card                                                           // | || [C.1.1] FN_EXF5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EXF6 ||
  omnicode_cap_bus_flight_card_t card;                                                                               // | || [C.1.1] EX_CRD  ||
  omnicode_cap_bus_cfg_t res_cfg = OMNI_CAP_BUS_DEFAULT_CFG;                                                         // | || [C.1.1] EX_RCF  ||
  omnicode_cap_bus_source_t res_src = OMNI_CAP_BUS_SRC_FALLBACK;                                                     // | || [C.1.1] EX_RSR  ||
  const enum omnicode_cap_bus_status card_st =                                                                       // | || [C.1.1] EX_BL1  ||
      omni_cap_bus_flight_card_resolved_(cfg, caller_src, &card, &res_cfg, &res_src);                                // | || [C.1.1] EX_BL2  ||
  enum omnicode_cap_bus_status final_st;                                                                             // | || [C.1.1] EX_FST  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_CAP_BUS_HALT);                                              // | || [C.1.1] EX_WHL  ||
    final_st = omni_cap_bus_t4_meet(card_st, OMNI_CAP_BUS_ROLLBACK);                                                 // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_CAP_BUS_HALT, OMNI_CAP_BUS_ROLLBACK);                       // | || [C.1.1] EX_NM1  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    card.commit_ok = 0U;                                                                                             // | || [C.1.1] EX_NCM  ||
    card.baton_mask = 0U;                                                                                            // | || [C.1.1] EX_NBT  ||
    if (out_card != OMNI_NULL) {                                                                                     // | || [C.1.1] EX_NW1  ||
      *out_card = card;                                                                                              // | || [C.1.1] EX_NW2  ||
    }                                                                                                                // | || [C.1.1] EX_NWE  ||
    return final_st;                                                                                                 // | || [C.1.1] EX_NRT  ||
  }                                                                                                                  // | || [C.1.1] EX_NEN  ||
  if (card.commit_ok == 0U) {                                                                                        // | || [C.1.1] EX_RF1  ||
    if (out_card != OMNI_NULL) {                                                                                     // | || [C.1.1] EX_RW1  ||
      *out_card = card;                                                                                              // | || [C.1.1] EX_RW2  ||
    }                                                                                                                // | || [C.1.1] EX_RWE  ||
    return card_st;                                                                                                  // | || [C.1.1] EX_RFR  ||
  }                                                                                                                  // | || [C.1.1] EX_RFE  ||
  *out_cfg = res_cfg;                                                                                                // | || [C.1.1] EX_WCF  ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [C.1.1] EX_WS1  ||
    *out_src = res_src;                                                                                              // | || [C.1.1] EX_WS2  ||
  }                                                                                                                  // | || [C.1.1] EX_WSE  ||
  if (out_card != OMNI_NULL) {                                                                                       // | || [C.1.1] EX_WC1  ||
    *out_card = card;                                                                                                // | || [C.1.1] EX_WC2  ||
  }                                                                                                                  // | || [C.1.1] EX_WCE  ||
  return card_st;                                                                                                  // ==| || [C.1.1] EX_RET  ||
}                                                                                                                    // | || [C.1.1] END_EXF ||
/** @brief Sandwich-Effect closing gate delegating with SRC_DATA provenance cleanly. */                              // | || [C.1.1] DOC_EX  ||
OMNI_NODISCARD static inline enum omnicode_cap_bus_status omni_cap_bus_execute(                                      // | || [C.1.1] FN_EX1  ||
    const omnicode_cap_bus_cfg_t *cfg,                                                                               // | || [C.1.1] FN_EX2  ||
    omnicode_cap_bus_cfg_t *OMNI_RESTRICT out_cfg,                                                                   // | || [C.1.1] FN_EX3  ||
    omnicode_cap_bus_source_t *OMNI_RESTRICT out_src,                                                                // | || [C.1.1] FN_EX4  ||
    omnicode_cap_bus_flight_card_t *OMNI_RESTRICT out_card                                                           // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_cap_bus_execute_from(cfg, OMNI_CAP_BUS_SRC_DATA, out_cfg, out_src, out_card);                        // ==| || [C.1.1] EX_DL1  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 2 Flight Card commits baton 0x07 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_cap_bus_is_ready(void) OMNI_NOEXCEPT {                                        // | || [C.1.1] FN_RDY  ||
  const omnicode_cap_bus_cfg_t act_cfg = OMNI_CAP_BUS_DEFAULT_CFG;                                                   // | || [C.1.1] RDY_CF  ||
  omnicode_cap_bus_flight_card_t card;                                                                               // | || [C.1.1] RDY_CD  ||
  const enum omnicode_cap_bus_status st = omni_cap_bus_flight_card(&act_cfg, &card);                                 // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_CAP_BUS_AWAIT)                                                                                  // | || [C.1.1] RDY_OK1 ||
      && (card.valid_cap_mask16 == (uint16_t)OMNI_HAL_CAP_VALID_MASK16)                                              // | || [C.1.1] RDY_OK2 ||
      && (card.surface_count == (uint8_t)OMNI_HAL_SURFACE_COUNT)                                                     // | || [C.1.1] RDY_OK3 ||
      && (card.desc_bytes == (uint8_t)OMNI_HAL_BUS_DESC_BYTES)                                                       // | || [C.1.1] RDY_OK4 ||
      && (card.commit_ok != 0U)                                                                                      // | || [C.1.1] RDY_OK5 ||
      && (card.baton_mask == (uint8_t)OMNI_CAP_BUS_BATON_MASK);                                                    // ==| || [C.1.1] RDY_OK6 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
/** @brief Floor 4A capabilities readiness alias delegating to omni_cap_bus_is_ready(). */                           // | || [C.1.1] DOC_CRD ||
OMNI_NODISCARD static inline bool omni_capabilities_bus_is_ready(void) OMNI_NOEXCEPT {                               // | || [C.1.1] FN_CRD  ||
  return omni_cap_bus_is_ready();                                                                                  // ==| || [C.1.1] CRD_RET ||
}                                                                                                                    // | || [C.1.1] END_CRD ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 2 ABI) ]--------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 0x0F mode, 64B bus, 7 surf & Leaf 1 ok; b=0x07 )       | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback, narrow, partial or MIN; b=0x07 )      | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> stale rev, @-7 0xF8 or OOB; b=0 )          | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> BUS_LOCK off, offline/global breach or Leaf 1 fault )      | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 2 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives probe.h, capabilities.h & ASM TUs verifiable identity and clean C++ extern "C" exit.          | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[probe.h, capabilities.h]                            | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 4A Leaf 2 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_CAP_BUS_HEADER_ID "omnicode.track0.bedrock.capabilities.bus.h"                                          // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 4A Leaf 2 Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_CAPABILITIES_BUS_SEALED OMNI_U_CONST(1)                                                               // ==| || [C.3.1] SEALED  ||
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
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving all 7 peripheral gauges, alignment checks, offline : || [C.5] HUMAN     ||
// ||   :   FaithNet ceiling, and pacing rules hold true before passing cumulative baton 0x07 forward to live probing.  : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating (Closing -> Audit -> Body) across   : || [C.5] ENGINE    ||
// ||   :   O(frontier) Leaf 1 readiness, exporting HEADER_ID/SEALED and closing extern "C" cleanly at EOF.             : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F mode, 64B bus, 7 surf & Leaf 1 ok, baton 0x07 out.      : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback, narrow, partial or MIN rests cleanly. : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; stale rev, @-7 0xF8 or OOB mask/pacer refused.        : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; BUS_LOCK off, offline/global breach or Leaf 1 fault locked.      : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Judges 8:2 (open:WEB) [C27.161[0++++]]                                                   : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_CAPABILITIES_BUS_H */
