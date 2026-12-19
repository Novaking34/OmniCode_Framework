// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 4A Leaf 3 Live Probes     | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 128B body, 7 ISAs, CSR bind & handoff.   | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Floor 4A Leaf 3 brief.  | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/capabilities/probe.h               | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.capabilities.probe.h                                                     | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 4A Leaf 3 (128B BodyCapabilities, 7-ISA Probes, CSR Bind & 8B Handoff)   | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_capabilities_leaf_3                                                      | || [M.2] KIND      ||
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
// || | @system        OmniCode Track 0 Silicon ABI (Floor 4A 128B BodyCapabilities, Multi-ISA Probe & CSR Binding)     | || [M.4] SYSTEM    ||
// || | @role          ASM-Safe 128B BodyCapabilities, 7 ISA Baselines, Atomic RegBank CSR Bind & 8B Floor 4B Handoff   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 4A Leaf 3 Silicon Synthesis Contract)   | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | c99..c23 + c++11..23 | asm_safe                     | || [M.5] PROFILE   ||
// || | @scale         O(1) 7-ISA baseline LUT, 128B 2-cacheline body synthesis, 6-CSR atomic bind & 8B handoff export  | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_pod | asm_safe                                                      | || [EXT] FORMAT    ||
// || | @width_ladder  128B body | 12B cfg | 16B ISA row | 120B table | 20B Flight Card | 8B handoff @+24               | || [EXT] LADDER    ||
// || | @envelope      7 ISA profiles (0..6) | 6 CSRs (-8/-7/-10/-11/-12/-13) | 8 valves | MODE=0x08..0x0F | BATON=0x0F | || [EXT] ENVELOPE  ||
// || | @tags          domain:capabilities subsystem:probe subsystems:3 class:c_header floor:4 leaf:3                   | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude, codes, chassis/probe, registers/bank, capabilities/{types,envelope,bus} | out: hub  | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Zero libc/scan/readers dep; 128B BodyCapabilities packs 2x64B cachelines with 0 implicit pad. | || [M.6] INVAR 2   ||
// || |                3. Supervisor-only atomic CSR bind (@-8/-7/-10..-13) & clean hi16==0 8B handoff export locked.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Corinthians 12:18                                                                            : || [Z:-1] KJV (0)  ||
// ||   :   "But now hath God set the members every one of them in the body, as it hath pleased him."                   : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Romans 12:5                                                                                    : || [Z:-1] WEB (+1) ||
// ||   :   "so we, who are many, are one body in Christ, and individually members one of another."                     : || [Z:-1] LIGHT    ||
// ||   : @principle     Set every silicon member into one coherent 128-byte body before binding supervisor CSRs        : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:2f424a285d483ee3f97dbb71:85395424356a7c00d816b8a713c5781ac82f6a6413b8df69      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Combines the machine's CPU, heat budget, memory reserves, and peripheral bus gauges  : || [M.8] HUMAN     ||
// ||   :     into one clean 128-byte body report before locking the supervisor register slots and boot handoff word.   : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 4A Leaf 3 (`0x08` -> `0x0F`) unifying `chassis/probe.h`, : || [M.8] ENGINE    ||
// ||   :     `types.h`, `envelope.h`, `bus.h` & `registers/bank.h` into 128B `BodyCapabilities`, 6 CSRs & 8B handoff.  : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 128B BodyCapabilities, 7 ISA profiles, 6-CSR bind & 8B handoff locked; yielding X -> Block 2.       : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | 128B BodyCapabilities & 7 ISAs    | [Z:+1] THRESH  || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 4A Leaf 3 Probe Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 4A Leaf 3 probe leaf.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Floor 0..4A2 Intake & C++    : Mounts 7 upstream headers (0xFF/0x08/0x03/0x07) & C++ extern "C".     | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, 128B body, 7 ISA masks, 6 CSR slots, 8B handoff & 0x0F baton.  | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 8 clamped valves, 128B/12B/16B/120B/20B zero-pad PODs.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience body synthesis model + verified c_header intake posture.| || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 4A Leaf 3 once-guard matched at EOF in Block 5.    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents re-entry loops across capabilities.h while giving clangd one canonical document root.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_CAPABILITIES_PROBE_H outside !__ASSEMBLER__ for GAS .S parity.        | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 4A Leaf 3 128B BodyCapabilities, 7-ISA probes, CSR bind & handoff. */                 // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_CAPABILITIES_PROBE_H                                                                 // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_CAPABILITIES_PROBE_H                                                               // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0..4A Leaf 2 Intake & Extern-C Baton | Z=0 FIREWALL ]--------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls prelude, codes, chassis/probe, registers/bank, capabilities/{types,envelope,bus} & extern C.  | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (Leaf 3 -> Floors 0/1/2A/3/4A2, zero scan/readers) keeping ASM pure.   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes all 7 upstream headers before !__ASSEMBLER__ so ASM inherits OMNI_U_CONST & ABI pins.      | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#include "bedrock/integrity/integrity.h"                                                                             // | || [O.2] INTEGRITY ||
#include "bedrock/chassis/probe.h"                                                                                   // | || [O.2] CHAS_PRB  ||
#include "bedrock/registers/bank.h"                                                                                  // | || [O.2] REG_BANK  ||
#include "bedrock/capabilities/types.h"                                                                              // | || [O.2] CAP_TYPES ||
#include "bedrock/capabilities/envelope.h"                                                                           // | || [O.2] CAP_ENV   ||
#include "bedrock/capabilities/bus.h"                                                                                // | || [O.2] CAP_BUS   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, 128B Body, 7 ISA Baselines, 6 CSRs & 8B Handoff | Z=0 AXIOMS ]-------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, 128B body/8B align, 7 ISA masks, 6 CSR slots, 8B handoff @+24, modes & baton 0x0F.     | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps body layout, ISA baselines & CSR bindings 1:1 with capabilities.toml and zero magic numbers.  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe scalars/slots/batons; O.3.2 mirrors hoverable enums, 7 masks & probe tokens.    | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, 128B Body, 7 ISAs, 6 CSR Slots, Handoff & Baton Pins ]---------------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 4A Leaf 3 Probe ABI interface revision pin (Rev 5). */                                    // | || [O.3.1] DOC_REV ||
#define OMNI_CAP_PROBE_INTERFACE_REV OMNI_U_CONST(5)                                                               // ==| || [PIN] REV=5     ||
#if (OMNI_CAPABILITIES_INTERFACE_REV != OMNI_CAP_PROBE_INTERFACE_REV)                                                // | || [O.3.1] CLM_RV1 ||
#error "O.3 OMNI_CAPABILITIES_INTERFACE_REV diverged from OMNI_CAP_PROBE_INTERFACE_REV (5)"                          // | || [O.3.1] ERR_RV1 ||
#endif                                                                                                               // | || [O.3.1] END_RV1 ||
#if (OMNI_CAP_BUS_INTERFACE_REV != OMNI_CAP_PROBE_INTERFACE_REV)                                                     // | || [O.3.1] CLM_RV2 ||
#error "O.3 OMNI_CAP_BUS_INTERFACE_REV diverged from OMNI_CAP_PROBE_INTERFACE_REV (5)"                               // | || [O.3.1] ERR_RV2 ||
#endif                                                                                                               // | || [O.3.1] END_RV2 ||
#if (OMNI_PROBE_INTERFACE_REV != OMNI_CAP_PROBE_INTERFACE_REV)                                                       // | || [O.3.1] CLM_RV3 ||
#error "O.3 OMNI_PROBE_INTERFACE_REV diverged from OMNI_CAP_PROBE_INTERFACE_REV (5)"                                 // | || [O.3.1] ERR_RV3 ||
#endif                                                                                                               // | || [O.3.1] END_RV3 ||
#if (OMNI_REG_BANK_INTERFACE_REV != OMNI_CAP_PROBE_INTERFACE_REV)                                                    // | || [O.3.1] CLM_RV4 ||
#error "O.3 OMNI_REG_BANK_INTERFACE_REV diverged from OMNI_CAP_PROBE_INTERFACE_REV (5)"                              // | || [O.3.1] ERR_RV4 ||
#endif                                                                                                               // | || [O.3.1] END_RV4 ||
/** @brief Exact ABI byte size of 2-cacheline omnicode_body_capabilities_t POD (128 B). */                           // | || [O.3.1] DOC_BDY ||
#define OMNI_BODY_CAPABILITIES_BYTES OMNI_U_CONST(128)                                                             // ==| || [PIN] BODY_128B ||
/** @brief Mandatory natural alignment in bytes of omnicode_body_capabilities_t (8 B). */                            // | || [O.3.1] DOC_ALN ||
#define OMNI_BODY_CAPABILITIES_ALIGN_BYTES OMNI_U_CONST(8)                                                         // ==| || [PIN] ALN_8B    ||
/** @brief Total bounded ISA baseline profile rows matching OMNI_ARCH_* 0..6 (7). */                                 // | || [O.3.1] DOC_ISA ||
#define OMNI_CAP_ISA_PROFILE_COUNT OMNI_U_CONST(7)                                                                 // ==| || [PIN] ISAS=7    ||
/** @brief Exact ABI byte size of Leaf 3 omnicode_cap_probe_cfg_t POD (12 B). */                                     // | || [O.3.1] DOC_CFB ||
#define OMNI_CAP_PROBE_CFG_BYTES OMNI_U_CONST(12)                                                                    // | || [PIN] CFG_12B   ||
/** @brief Exact ABI byte size of Floor 5 hydration omnicode_cap_isa_profile_row_t POD (16 B). */                    // | || [O.3.1] DOC_RWB ||
#define OMNI_CAP_ISA_ROW_BYTES OMNI_U_CONST(16)                                                                      // | || [PIN] ROW_16B   ||
/** @brief Exact ABI byte size of Floor 5 hydration omnicode_cap_probe_table_t POD (120 B). */                       // | || [O.3.1] DOC_TBB ||
#define OMNI_CAP_PROBE_TABLE_BYTES OMNI_U_CONST(120)                                                                 // | || [PIN] TBL_120B  ||
/** @brief Exact ABI byte size of Leaf 3 omnicode_cap_probe_flight_card_t POD (20 B). */                             // | || [O.3.1] DOC_FCB ||
#define OMNI_CAP_PROBE_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                            // | || [PIN] FC_20B    ||
/** @brief Exact byte size of Floor 4B OMNI05LM boot-handoff capability word export (8 B). */                        // | || [O.3.1] DOC_HNB ||
#define OMNI_CAP_HANDOFF_EXPORT_BYTES OMNI_U_CONST(8)                                                              // ==| || [PIN] HND_8B    ||
/** @brief Byte offset of capability mask64 inside Floor 4B OMNI05LM boot-handoff header (+24). */                   // | || [O.3.1] DOC_HNO ||
#define OMNI_CAP_HANDOFF_OFFSET_BYTES OMNI_U_CONST(24)                                                             // ==| || [PIN] HND_OFF24 ||
/** @brief Option 4 signed CSR slot for 48-bit CPU capability rights (@-8 whose/rights). */                          // | || [O.3.1] DOC_S8  ||
#define OMNI_CAP_PROBE_CSR_RIGHTS_SLOT (-8)                                                                        // ==| || [PIN] CSR_M8    ||
/** @brief Option 4 signed CSR slot for 64B HalBusDescriptor SRAM pointer (@-7 them/bus). */                         // | || [O.3.1] DOC_S7  ||
#define OMNI_CAP_PROBE_CSR_BUS_SLOT (-7)                                                                           // ==| || [PIN] CSR_M7    ||
/** @brief Zero-page boot handoff header slice in bytes (64 B: 256+64+64+128 == 512 B). */                           // | || [O.3.1] DOC_H64 ||
#define OMNI_CAP_HANDOFF_SECTOR_SLICE_BYTES OMNI_U_CONST(64)                                                       // ==| || [PIN] HND_64B   ||
/** @brief Extended signed CSR slot for DMA/IOMMU/ext HAL telemetry (@-10 those/dma). */                             // | || [O.3.1] DOC_S10 ||
#define OMNI_CAP_PROBE_CSR_DMA_SLOT (-10)                                                                          // ==| || [PIN] CSR_M10   ||
/** @brief Extended signed CSR slot for SIMD/vector & OS-save telemetry (@-11 those/vector). */                      // | || [O.3.1] DOC_S11 ||
#define OMNI_CAP_PROBE_CSR_VECTOR_SLOT (-11)                                                                       // ==| || [PIN] CSR_M11   ||
/** @brief Extended signed CSR slot for VRAM/surface/FaithNet telemetry (@-12 these/surface). */                     // | || [O.3.1] DOC_S12 ||
#define OMNI_CAP_PROBE_CSR_SURFACE_SLOT (-12)                                                                      // ==| || [PIN] CSR_M12   ||
/** @brief Extended signed CSR slot for RAM/thermal/tier power telemetry (@-13 us/power). */                         // | || [O.3.1] DOC_S13 ||
#define OMNI_CAP_PROBE_CSR_POWER_SLOT (-13)                                                                        // ==| || [PIN] CSR_M13   ||
/** @brief CSR bind bitmask bit 0: @-8 whose/rights bound in RegBank (0x01). */                                      // | || [O.3.1] DOC_B0  ||
#define OMNI_CAP_CSR_BIND_RIGHTS OMNI_U_CONST(0x01)                                                                  // | || [PIN] BND_01    ||
/** @brief CSR bind bitmask bit 1: @-7 them/bus SRAM pointer bound in RegBank (0x02). */                             // | || [O.3.1] DOC_B1  ||
#define OMNI_CAP_CSR_BIND_BUS OMNI_U_CONST(0x02)                                                                     // | || [PIN] BND_02    ||
/** @brief CSR bind bitmask bit 2: @-11 those/vector pack bound in RegBank (0x04). */                                // | || [O.3.1] DOC_B2  ||
#define OMNI_CAP_CSR_BIND_VECTOR OMNI_U_CONST(0x04)                                                                  // | || [PIN] BND_04    ||
/** @brief CSR bind bitmask bit 3: @-12 these/surface pack bound in RegBank (0x08). */                               // | || [O.3.1] DOC_B3  ||
#define OMNI_CAP_CSR_BIND_SURFACE OMNI_U_CONST(0x08)                                                                 // | || [PIN] BND_08    ||
/** @brief CSR bind bitmask bit 4: @-13 us/power pack bound in RegBank (0x10). */                                    // | || [O.3.1] DOC_B4  ||
#define OMNI_CAP_CSR_BIND_POWER OMNI_U_CONST(0x10)                                                                   // | || [PIN] BND_10    ||
/** @brief CSR bind bitmask bit 5: @-10 DMA/IOMMU/ext HAL pack bound in RegBank (0x20). */                           // | || [O.3.1] DOC_B5  ||
#define OMNI_CAP_CSR_BIND_DMA OMNI_U_CONST(0x20)                                                                     // | || [PIN] BND_20    ||
/** @brief Total supervisor CSR slots bound by full RegBank bind (6: -8,-7,-10,-11,-12,-13). */                      // | || [O.3.1] DOC_BCT ||
#define OMNI_CAP_PROBE_CSR_BIND_COUNT OMNI_U_CONST(6)                                                              // ==| || [PIN] BND_CNT6  ||
/** @brief Core Option 4 CSR bind bitmask covering @-8 | @-7 (0x03). */                                              // | || [O.3.1] DOC_BCR ||
#define OMNI_CAP_CSR_BIND_CORE OMNI_U_CONST(0x03)                                                                  // ==| || [PIN] BND_CORE  ||
/** @brief Full 6-CSR bind bitmask covering @-8, @-7, @-10, @-11, @-12 & @-13 (0x3F). */                             // | || [O.3.1] DOC_BFL ||
#define OMNI_CAP_CSR_BIND_FULL OMNI_U_CONST(0x3F)                                                                  // ==| || [PIN] BND_FULL  ||
/** @brief Minimum legal default thermal headroom percentage valve clamp (5%). */                                    // | || [O.3.1] DOC_HMN ||
#define OMNI_CAP_PROBE_HEADROOM_MIN_PCT OMNI_U_CONST(5)                                                              // | || [PIN] HRM_5     ||
/** @brief Default compile-time synthesis thermal headroom percentage (55%). */                                      // | || [O.3.1] DOC_HDF ||
#define OMNI_CAP_PROBE_HEADROOM_DEFAULT_PCT OMNI_U_CONST(55)                                                         // | || [PIN] HRM_55    ||
/** @brief Maximum legal thermal headroom percentage valve clamp (100%). */                                          // | || [O.3.1] DOC_HMX ||
#define OMNI_CAP_PROBE_HEADROOM_MAX_PCT OMNI_U_CONST(100)                                                            // | || [PIN] HRM_100   ||
/** @brief Minimum legal fallback RAM budget clamp matching headless survival floor (64 MiB). */                     // | || [O.3.1] DOC_RMN ||
#define OMNI_CAP_PROBE_FALLBACK_RAM_MIN_MIB OMNI_U_CONST(64)                                                         // | || [PIN] FRM_64    ||
/** @brief Default compile-time fallback RAM budget in MiB (4096 MiB). */                                            // | || [O.3.1] DOC_RDF ||
#define OMNI_CAP_PROBE_FALLBACK_RAM_DEFAULT_MIB OMNI_U_CONST(4096)                                                   // | || [PIN] FRM_4096  ||
/** @brief Maximum legal uint16 fallback RAM budget clamp excluding 0xFFFF void (65534 MiB). */                      // | || [O.3.1] DOC_RMX ||
#define OMNI_CAP_PROBE_FALLBACK_RAM_MAX_MIB OMNI_U_CONST(65534)                                                      // | || [PIN] FRM_65534 ||
/** @brief Minimum legal fallback VRAM budget clamp (0 MiB for headless/iGPU-free hosts). */                         // | || [O.3.1] DOC_VMN ||
#define OMNI_CAP_PROBE_FALLBACK_VRAM_MIN_MIB OMNI_U_CONST(0)                                                         // | || [PIN] FVR_0     ||
/** @brief Default compile-time fallback VRAM budget in MiB (512 MiB). */                                            // | || [O.3.1] DOC_VDF ||
#define OMNI_CAP_PROBE_FALLBACK_VRAM_DEFAULT_MIB OMNI_U_CONST(512)                                                   // | || [PIN] FVR_512   ||
/** @brief Maximum legal uint16 fallback VRAM budget clamp excluding 0xFFFF void (65534 MiB). */                     // | || [O.3.1] DOC_VMX ||
#define OMNI_CAP_PROBE_FALLBACK_VRAM_MAX_MIB OMNI_U_CONST(65534)                                                     // | || [PIN] FVR_65534 ||
/** @brief Mode lane bit 0: 7-ISA baseline LUT & compile-time mask48 probe active (0x01). */                         // | || [O.3.1] DOC_M0  ||
#define OMNI_CAP_PROBE_MODE_ISA_BASELINE OMNI_U_CONST(0x01)                                                          // | || [PIN] MODE_ISA  ||
/** @brief Mode lane bit 1: 128B BodyCapabilities synthesis & 120B table hydration active (0x02). */                 // | || [O.3.1] DOC_M1  ||
#define OMNI_CAP_PROBE_MODE_BODY_SYNTH OMNI_U_CONST(0x02)                                                            // | || [PIN] MODE_SYN  ||
/** @brief Mode lane bit 2: Atomic 6-CSR RegBank binder & 8B handoff export active (0x04). */                        // | || [O.3.1] DOC_M2  ||
#define OMNI_CAP_PROBE_MODE_CSR_HANDOFF OMNI_U_CONST(0x04)                                                           // | || [PIN] MODE_CSR  ||
/** @brief Mode lane bit 3: mandatory fail-closed hi16==0, supervisor & coherence lock (0x08). */                    // | || [O.3.1] DOC_M3  ||
#define OMNI_CAP_PROBE_MODE_PROBE_LOCK OMNI_U_CONST(0x08)                                                          // ==| || [PIN] PRB_LOCK  ||
/** @brief Full 4-lane Floor 4A Leaf 3 Probe mode mask (0x0F). */                                                    // | || [O.3.1] DOC_MAL ||
#define OMNI_CAP_PROBE_MODE_ALL OMNI_U_CONST(0x0F)                                                                   // | || [PIN] MODE_0F   ||
/** @brief Total operational lanes governed by OMNI_CAP_PROBE_MODE_ALL (4). */                                       // | || [O.3.1] DOC_MCT ||
#define OMNI_CAP_PROBE_MODE_COUNT OMNI_U_CONST(4)                                                                    // | || [PIN] MODES=4   ||
/** @brief Required upstream Floor 0 prelude.h full Twin-Wing active mask (0xFF). */                                 // | || [O.3.1] DOC_UP0 ||
#define OMNI_CAP_PROBE_UPSTREAM_PRELUDE_MASK OMNI_U_CONST(0xFF)                                                      // | || [PIN] UP_PRE_FF ||
/** @brief Required upstream Floor 2A sentinels/codes.h baton bit (0x01). */                                         // | || [O.3.1] DOC_UP2 ||
#define OMNI_CAP_PROBE_UPSTREAM_CODES_BIT OMNI_U_CONST(0x01)                                                         // | || [PIN] UP_CDS_01 ||
/** @brief Required upstream Floor 1 chassis/probe.h baton bit (0x08). */                                            // | || [O.3.1] DOC_UPC ||
#define OMNI_CAP_PROBE_UPSTREAM_CHASSIS_BIT OMNI_PROBE_BATON_BIT                                                     // | || [PIN] UP_CHS_08 ||
/** @brief Required upstream Floor 3 registers/bank.h cumulative baton mask (0x03). */                               // | || [O.3.1] DOC_UPR ||
#define OMNI_CAP_PROBE_UPSTREAM_REGBANK_MASK OMNI_REG_BANK_BATON_MASK                                                // | || [PIN] UP_RGB_03 ||
/** @brief Required upstream Floor 4A Leaf 2 capabilities/bus.h cumulative mask (0x07). */                           // | || [O.3.1] DOC_UPB ||
#define OMNI_CAP_PROBE_UPSTREAM_BUS_MASK OMNI_CAP_MASK_BUS                                                           // | || [PIN] UP_BUS_07 ||
/** @brief Floor 4A Leaf 3 own DAG bit (0x08 = capabilities/probe.h). */                                             // | || [O.3.1] DOC_LBT ||
#define OMNI_CAP_PROBE_LEAF_BIT OMNI_CAP_BIT_PROBE                                                                   // | || [PIN] LEAF_08   ||
/** @brief Floor 4A Leaf 3 baton bit handed forward to capabilities.h sub-hub (0x08). */                             // | || [O.3.1] DOC_BTB ||
#define OMNI_CAP_PROBE_BATON_BIT OMNI_CAP_PROBE_LEAF_BIT                                                           // ==| || [PIN] BATON_08  ||
/** @brief Cumulative Floor 4A mask through Leaf 3: types|envelope|bus|probe (0x0F). */                              // | || [O.3.1] DOC_CMK ||
#define OMNI_CAP_PROBE_CUMULATIVE_MASK OMNI_CAP_MASK_ALL                                                             // | || [PIN] CUMUL_0F  ||
/** @brief Uniform 4-macro baton alias matching cumulative mask (0x0F). */                                           // | || [O.3.1] DOC_BMK ||
#define OMNI_CAP_PROBE_BATON_MASK OMNI_CAP_PROBE_CUMULATIVE_MASK                                                   // ==| || [PIN] BMASK_0F  ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors, 7 ISA Baseline Masks & Adversarial Fault Probes (!__ASSEMBLER__) ]-------  | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 4A Leaf 3 axioms for IDE tooling. */                             // | || [O.3.2] DOC_AX  ||
enum omnicode_cap_probe_axioms {                                                                                     // | || [O.3.2] EN_AX   ||
  OMNI_CAP_PROBE_AXIOM_REV = 5,           /**< Immutable Rev 5 Leaf 3 ABI version pin. */                            // | || [AX] REV=5      ||
  OMNI_CAP_PROBE_AXIOM_BODY_BYTES = 128,  /**< Fixed 128-byte BodyCapabilities POD size. */                          // | || [AX] BODY=128   ||
  OMNI_CAP_PROBE_AXIOM_ISA_COUNT = 7,     /**< Seven bounded OMNI_ARCH_* ISA baselines (0..6). */                    // | || [AX] ISAS=7     ||
  OMNI_CAP_PROBE_AXIOM_CFG_BYTES = 12,    /**< Fixed 12-byte Leaf 3 policy card POD size. */                         // | || [AX] CFG=12     ||
  OMNI_CAP_PROBE_AXIOM_ROW_BYTES = 16,    /**< Fixed 16-byte ISA baseline row POD size. */                           // | || [AX] ROW=16     ||
  OMNI_CAP_PROBE_AXIOM_TBL_BYTES = 120,   /**< Fixed 120-byte 7-row probe table POD size. */                         // | || [AX] TBL=120    ||
  OMNI_CAP_PROBE_AXIOM_FC_BYTES = 20,     /**< Fixed 20-byte Leaf 3 Flight Card POD size. */                         // | || [AX] FC=20      ||
  OMNI_CAP_PROBE_AXIOM_HND_BYTES = 8,     /**< Fixed 8-byte Floor 4B handoff cap word export. */                     // | || [AX] HND=8      ||
  OMNI_CAP_PROBE_AXIOM_BATON_MASK = 0x0F  /**< Cumulative Floor 4A 4-leaf baton mask (0x0F). */                      // | || [AX] BATON=0X0F ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief ISA baseline mask48 for arch 0 OMNI_ARCH_UNKNOWN (capabilities.toml B.4.1). */                            // | || [O.3.2] DOC_M00 ||
#define OMNI_CAP_ISA_BASE_UNKNOWN_MASK48 ((uint64_t)0x0000010140000000ULL)                                           // | || [PIN] ISA_UNK   ||
/** @brief ISA baseline mask48 for arch 1 OMNI_ARCH_X86_64 (capabilities.toml B.4.1). */                             // | || [O.3.2] DOC_M01 ||
#define OMNI_CAP_ISA_BASE_X86_64_MASK48 ((uint64_t)0x0000030171001141ULL)                                            // | || [PIN] ISA_X64   ||
/** @brief ISA baseline mask48 for arch 2 OMNI_ARCH_AARCH64 (capabilities.toml B.4.1). */                            // | || [O.3.2] DOC_M02 ||
#define OMNI_CAP_ISA_BASE_AARCH64_MASK48 ((uint64_t)0x0000030159001141ULL)                                           // | || [PIN] ISA_A64   ||
/** @brief ISA baseline mask48 for arch 3 OMNI_ARCH_RISCV64 (capabilities.toml B.4.1). */                            // | || [O.3.2] DOC_M03 ||
#define OMNI_CAP_ISA_BASE_RISCV64_MASK48 ((uint64_t)0x000001014D000100ULL)                                           // | || [PIN] ISA_RV64  ||
/** @brief ISA baseline mask48 for arch 4 OMNI_ARCH_X86_32 (capabilities.toml B.4.1). */                             // | || [O.3.2] DOC_M04 ||
#define OMNI_CAP_ISA_BASE_X86_32_MASK48 ((uint64_t)0x0000010171001100ULL)                                            // | || [PIN] ISA_X32   ||
/** @brief ISA baseline mask48 for arch 5 OMNI_ARCH_ARM32 (capabilities.toml B.4.1). */                              // | || [O.3.2] DOC_M05 ||
#define OMNI_CAP_ISA_BASE_ARM32_MASK48 ((uint64_t)0x0000010159001100ULL)                                             // | || [PIN] ISA_A32   ||
/** @brief ISA baseline mask48 for arch 6 OMNI_ARCH_RISCV32 (capabilities.toml B.4.1). */                            // | || [O.3.2] DOC_M06 ||
#define OMNI_CAP_ISA_BASE_RISCV32_MASK48 ((uint64_t)0x000001014D000100ULL)                                           // | || [PIN] ISA_RV32  ||
/** @brief Reference host Inspiron 16 5640 clean 48b capability mask (Raptor Lake i5-1334U). */                      // | || [O.3.2] DOC_INS ||
#define OMNI_CAP_PROBE_INSPIRON_MASK48 ((uint64_t)0x00005767F3B7FFCFULL)                                             // | || [PIN] INSP_M48  ||
/** @brief Reference host Inspiron 16 5640 clean 16b HAL bus readiness mask (0x57FF). */                             // | || [O.3.2] DOC_INB ||
#define OMNI_CAP_PROBE_INSPIRON_BUS_MASK64 ((uint64_t)0x00000000000057FFULL)                                         // | || [PIN] INSP_BUS  ||
/** @brief Named zero/one typed constants avoiding bare numeric literals across Blocks 3..4. */                      // | || [O.3.2] DOC_Z08 ||
#define OMNI_CAP_PROBE_ZERO_U8 ((uint8_t)OMNI_U_CONST(0))                                                            // | || [PIN] Z0_U8     ||
#define OMNI_CAP_PROBE_ONE_U8 ((uint8_t)OMNI_U_CONST(1))                                                             // | || [PIN] O1_U8     ||
#define OMNI_CAP_PROBE_ZERO_U16 ((uint16_t)OMNI_U_CONST(0))                                                          // | || [PIN] Z0_U16    ||
#define OMNI_CAP_PROBE_ZERO_U32 ((uint32_t)OMNI_U_CONST(0))                                                          // | || [PIN] Z0_U32    ||
#define OMNI_CAP_PROBE_ZERO_U64 ((uint64_t)0U)                                                                       // | || [PIN] Z0_U64    ||
/** @brief Bit shifts for packing extended supervisor CSRs (@-11 vector, @-12 surface, @-13 pwr). */                 // | || [O.3.2] DOC_CSH ||
#define OMNI_CAP_PROBE_CSR_SHIFT_8 OMNI_U_CONST(8)                                                                   // | || [PIN] SHF_8     ||
#define OMNI_CAP_PROBE_CSR_SHIFT_9 OMNI_U_CONST(9)                                                                   // | || [PIN] SHF_9     ||
#define OMNI_CAP_PROBE_CSR_SHIFT_16 OMNI_U_CONST(16)                                                                 // | || [PIN] SHF_16    ||
#define OMNI_CAP_PROBE_CSR_SHIFT_24 OMNI_U_CONST(24)                                                                 // | || [PIN] SHF_24    ||
#define OMNI_CAP_PROBE_CSR_SHIFT_32 OMNI_U_CONST(32)                                                                 // | || [PIN] SHF_32    ||
#define OMNI_CAP_PROBE_CSR_SHIFT_48 OMNI_U_CONST(48)                                                                 // | || [PIN] SHF_48    ||
#define OMNI_CAP_PROBE_CSR_SHIFT_56 OMNI_U_CONST(56)                                                                 // | || [PIN] SHF_56    ||
/** @brief Void 16-bit poison revision sentinel (0xFFFF) forcing immediate NULL:HALT (-2). */                        // | || [O.3.2] DOC_V16 ||
#define OMNI_CAP_PROBE_VOID_U16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                     // | || [PIN] VOID_U16  ||
/** @brief Void 8-bit poison sentinel (0xFF) forcing immediate NULL:HALT (-2). */                                    // | || [O.3.2] DOC_V8  ||
#define OMNI_CAP_PROBE_VOID_U8 ((uint8_t)OMNI_U_CONST(0xFF))                                                         // | || [PIN] VOID_U8   ||
/** @brief Stale Rev 4 probe token triggering -1:ROLLBACK in Block 4 fault inversion. */                             // | || [O.3.2] DOC_ST4 ||
#define OMNI_CAP_PROBE_STALE_REV4 ((uint16_t)OMNI_U_CONST(4))                                                        // | || [PIN] STALE_RV4 ||
/** @brief Disarmed mode probe (0x07: missing mandatory 0x08 PROBE_LOCK -> -2:HALT). */                              // | || [O.3.2] DOC_NLK ||
#define OMNI_CAP_PROBE_POISON_NO_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                  // | || [PIN] NO_LOCK   ||
/** @brief Narrowed valid mode probe (0x0B: ISA|BODY|PROBE_LOCK -> 0:AWAIT). */                                      // | || [O.3.2] DOC_NRW ||
#define OMNI_CAP_PROBE_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                   // | || [PIN] NARROW_0B ||
/** @brief Out-of-corridor mode probe (0x1F > 0x0F -> -1:ROLLBACK). */                                               // | || [O.3.2] DOC_HMD ||
#define OMNI_CAP_PROBE_POISON_HIGH_MODE ((uint8_t)OMNI_U_CONST(0x1F))                                                // | || [PIN] HIGH_MODE ||
/** @brief Invalid boolean flag probe (2 > 1 -> -1:ROLLBACK). */                                                     // | || [O.3.2] DOC_BBL ||
#define OMNI_CAP_PROBE_BAD_BOOL ((uint8_t)OMNI_U_CONST(2))                                                           // | || [PIN] BAD_BOOL  ||
/** @brief Out-of-corridor low headroom probe (4% < 5% -> -1:ROLLBACK cfg / -2:HALT live). */                        // | || [O.3.2] DOC_HLO ||
#define OMNI_CAP_PROBE_BAD_HEADROOM_LO ((uint8_t)OMNI_U_CONST(4))                                                    // | || [PIN] BAD_HLO   ||
/** @brief Out-of-corridor high headroom probe (105% > 100% -> -1:ROLLBACK). */                                      // | || [O.3.2] DOC_HHI ||
#define OMNI_CAP_PROBE_BAD_HEADROOM_HI ((uint8_t)OMNI_U_CONST(105))                                                  // | || [PIN] BAD_HHI   ||
/** @brief Out-of-corridor low fallback RAM probe (32 < 64 MiB -> -1:ROLLBACK). */                                   // | || [O.3.2] DOC_BRL ||
#define OMNI_CAP_PROBE_BAD_RAM_LO ((uint16_t)OMNI_U_CONST(32))                                                       // | || [PIN] BAD_RLO   ||
/** @brief Out-of-corridor arch ID probe (7 >= OMNI_CAP_ISA_PROFILE_COUNT -> fail-closed). */                        // | || [O.3.2] DOC_BAR ||
#define OMNI_CAP_PROBE_BAD_ARCH7 ((uint8_t)OMNI_U_CONST(7))                                                          // | || [PIN] BAD_ARC7  ||
/** @brief Pre-seeded 16-bit canary revision token verifying atomic non-mutation on fault. */                        // | || [O.3.2] DOC_CNY ||
#define OMNI_CAP_PROBE_CANARY_REV ((uint16_t)OMNI_U_CONST(0xCAFE))                                                   // | || [PIN] CANARY_16 ||
/** @brief Pre-seeded 64-bit canary word verifying atomic non-mutation on handoff/CSR fault. */                      // | || [O.3.2] DOC_CN6 ||
#define OMNI_CAP_PROBE_CANARY_U64 ((uint64_t)0xC0DEC0DE5A5AA5A5ULL)                                                  // | || [PIN] CANARY_64 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, 8 Clamped Policy Valves, 128B Body, 12B Cfg, 120B Table & 20B Card | Z=0 FALLBACK ]-------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 8 probe valves & defines 128B/12B/16B/120B/20B zero-pad PODs.   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Leaf 3 policy tunable inside O.3 rails while locking 2-cacheline 128B BodyCapabilities ABI.   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps 8 Floor 4A valves; O.4.3 defines statuses, PODs & defaults.       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 3 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_CAP_PROBE_HAS_GEN_CONFIG 1                                                                              // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_CAP_PROBE_HAS_GEN_CONFIG                                                                                // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_CAP_PROBE_HAS_GEN_CONFIG 0                                                                              // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 4A Leaf 3 O.4.1 intake seam. */                             // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_CAP_PROBE_HAS_GEN_CONFIG                                                    // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if (OMNI_CAP_PROBE_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                         // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_CAP_PROBE_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_CAP_PROBE_DEF_MODE_MASK) || defined(OMNI_CAP_PROBE_REQUIRE_64BIT)                                 // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or REQUIRE_64BIT was set. */                             // | || [O.4.1] DOC_IN2 ||
#define OMNI_CAP_PROBE_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_CAP_PROBE_STRICT_CSR_BIND) || defined(OMNI_CAP_PROBE_BIND_EXT_CSRS)                               // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D STRICT_CSR_BIND or BIND_EXT_CSRS was set. */                           // | || [O.4.1] DOC_IN3 ||
#define OMNI_CAP_PROBE_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON3 ||
#elif defined(OMNI_CAP_PROBE_DEFAULT_HEADROOM_PCT) || defined(OMNI_CAP_PROBE_FALLBACK_RAM_MIB)                       // | || [O.4.1] CHK_IN4 ||
/** @brief Compile-time provenance: 1 when -D DEFAULT_HEADROOM_PCT or FALLBACK_RAM_MIB was set. */                   // | || [O.4.1] DOC_IN4 ||
#define OMNI_CAP_PROBE_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON4 ||
#elif defined(OMNI_CAP_PROBE_FALLBACK_VRAM_MIB)                                                                      // | || [O.4.1] CHK_IN5 ||
/** @brief Compile-time provenance: 1 when -D FALLBACK_VRAM_MIB was set. */                                          // | || [O.4.1] DOC_IN5 ||
#define OMNI_CAP_PROBE_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON5 ||
#elif defined(OMNI_CAP_PROBE_OS_VEC_SAVE_INJECTED_) && (OMNI_CAP_PROBE_OS_VEC_SAVE_INJECTED_ > 0)                    // | || [O.4.1] CHK_IN6 ||
/** @brief Compile-time provenance: 1 when -D REQUIRE_OS_VEC_SAVE was supplied upstream. */                          // | || [O.4.1] DOC_IN6 ||
#define OMNI_CAP_PROBE_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON6 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 probe fallback applies. */                             // | || [O.4.1] DOC_IN0 ||
#define OMNI_CAP_PROBE_CFG_INJECTED 0                                                                                // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Probe Policy Valves (8) & Immutable O.3 Axiom Clamps ]--------------------------------  | || [O.4.2] CLAMPS  ||
#ifndef OMNI_CAP_PROBE_DEF_MODE_MASK                                                                                 // | || [O.4.2] IF_MOD  ||
/** @brief Quarantined default Leaf 3 mode mask (default 0x0F; bit 3 PROBE_LOCK mandatory). */                       // | || [O.4.2] DOC_MOD ||
#define OMNI_CAP_PROBE_DEF_MODE_MASK OMNI_CAP_PROBE_MODE_ALL                                                         // | || [DFLT] MOD=0X0F ||
#endif /* OMNI_CAP_PROBE_DEF_MODE_MASK */                                                                            // | || [O.4.2] END_MOD ||
#ifndef OMNI_CAP_PROBE_REQUIRE_OS_VEC_SAVE                                                                           // | || [O.4.2] IF_OSV  ||
/** @brief Require OS vector-state save bit 6 before wide SIMD activates (default 1, [0..1]). */                     // | || [O.4.2] DOC_OSV ||
#define OMNI_CAP_PROBE_REQUIRE_OS_VEC_SAVE OMNI_U_CONST(1)                                                           // | || [DFLT] OSV=1    ||
#endif /* OMNI_CAP_PROBE_REQUIRE_OS_VEC_SAVE */                                                                      // | || [O.4.2] END_OSV ||
#ifndef OMNI_CAP_PROBE_REQUIRE_64BIT                                                                                 // | || [O.4.2] IF_R64  ||
/** @brief Enforce 64-bit host pointers during BodyCapabilities synthesis (default 0, [0..1]). */                    // | || [O.4.2] DOC_R64 ||
#define OMNI_CAP_PROBE_REQUIRE_64BIT OMNI_U_CONST(0)                                                                 // | || [DFLT] R64=0    ||
#endif /* OMNI_CAP_PROBE_REQUIRE_64BIT */                                                                            // | || [O.4.2] END_R64 ||
#ifndef OMNI_CAP_PROBE_STRICT_CSR_BIND                                                                               // | || [O.4.2] IF_CSR  ||
/** @brief Enforce supervisor-only & 8B-aligned @-7 CSR binding hygiene (default 1, [0..1]). */                      // | || [O.4.2] DOC_CSR ||
#define OMNI_CAP_PROBE_STRICT_CSR_BIND OMNI_U_CONST(1)                                                               // | || [DFLT] CSR=1    ||
#endif /* OMNI_CAP_PROBE_STRICT_CSR_BIND */                                                                          // | || [O.4.2] END_CSR ||
#ifndef OMNI_CAP_PROBE_BIND_EXT_CSRS                                                                                 // | || [O.4.2] IF_EXT  ||
/** @brief Also bind extended telemetry CSRs @-11/-12/-13 on RegBank bind (default 1, [0..1]). */                    // | || [O.4.2] DOC_EXT ||
#define OMNI_CAP_PROBE_BIND_EXT_CSRS OMNI_U_CONST(1)                                                                 // | || [DFLT] EXT=1    ||
#endif /* OMNI_CAP_PROBE_BIND_EXT_CSRS */                                                                            // | || [O.4.2] END_EXT ||
#ifndef OMNI_CAP_PROBE_DEFAULT_HEADROOM_PCT                                                                          // | || [O.4.2] IF_HRM  ||
/** @brief Default compile-time synthesis thermal headroom percentage (default 55, [5..100]). */                     // | || [O.4.2] DOC_HRM ||
#define OMNI_CAP_PROBE_DEFAULT_HEADROOM_PCT OMNI_CAP_PROBE_HEADROOM_DEFAULT_PCT                                      // | || [DFLT] HRM=55   ||
#endif /* OMNI_CAP_PROBE_DEFAULT_HEADROOM_PCT */                                                                     // | || [O.4.2] END_HRM ||
#ifndef OMNI_CAP_PROBE_FALLBACK_RAM_MIB                                                                              // | || [O.4.2] IF_RAM  ||
/** @brief Default compile-time fallback RAM budget in MiB (default 4096, [64..65534]). */                           // | || [O.4.2] DOC_RAM ||
#define OMNI_CAP_PROBE_FALLBACK_RAM_MIB OMNI_CAP_PROBE_FALLBACK_RAM_DEFAULT_MIB                                      // | || [DFLT] RAM=4096 ||
#endif /* OMNI_CAP_PROBE_FALLBACK_RAM_MIB */                                                                         // | || [O.4.2] END_RAM ||
#ifndef OMNI_CAP_PROBE_FALLBACK_VRAM_MIB                                                                             // | || [O.4.2] IF_VRM  ||
/** @brief Default compile-time fallback VRAM budget in MiB (default 512, [0..65534]). */                            // | || [O.4.2] DOC_VRM ||
#define OMNI_CAP_PROBE_FALLBACK_VRAM_MIB OMNI_CAP_PROBE_FALLBACK_VRAM_DEFAULT_MIB                                    // | || [DFLT] VRM=512  ||
#endif /* OMNI_CAP_PROBE_FALLBACK_VRAM_MIB */                                                                        // | || [O.4.2] END_VRM ||
#if (((OMNI_CAP_PROBE_DEF_MODE_MASK) & OMNI_CAP_PROBE_MODE_PROBE_LOCK) == OMNI_U_CONST(0))                           // | || [O.4.2] CLM_PLK ||
#error "O.4 OMNI_CAP_PROBE_DEF_MODE_MASK must keep bit 3 (0x08 PROBE_LOCK) armed"                                    // | || [O.4.2] ERR_PLK ||
#endif                                                                                                               // | || [O.4.2] END_CPL ||
#if ((OMNI_CAP_PROBE_DEF_MODE_MASK) > OMNI_CAP_PROBE_MODE_ALL)                                                       // | || [O.4.2] CLM_MMX ||
#error "O.4 OMNI_CAP_PROBE_DEF_MODE_MASK exceeded O.3 4-bit ceiling (0x0F)"                                          // | || [O.4.2] ERR_MMX ||
#endif                                                                                                               // | || [O.4.2] END_CMX ||
#if ((OMNI_CAP_PROBE_REQUIRE_OS_VEC_SAVE) > OMNI_U_CONST(1))                                                         // | || [O.4.2] CLM_OSV ||
#error "O.4 OMNI_CAP_PROBE_REQUIRE_OS_VEC_SAVE must lie in [0..1]"                                                   // | || [O.4.2] ERR_OSV ||
#endif                                                                                                               // | || [O.4.2] END_COS ||
#if ((OMNI_CAP_PROBE_REQUIRE_64BIT) > OMNI_U_CONST(1))                                                               // | || [O.4.2] CLM_R64 ||
#error "O.4 OMNI_CAP_PROBE_REQUIRE_64BIT must lie in [0..1]"                                                         // | || [O.4.2] ERR_R64 ||
#endif                                                                                                               // | || [O.4.2] END_CR6 ||
#if (OMNI_CAP_PROBE_REQUIRE_64BIT == OMNI_U_CONST(1)) && (OMNI_PTR_BITS != OMNI_TARGET_PTR_ABS_MAX)                  // | || [O.4.2] CLM_P64 ||
#error "O.4 OMNI_CAP_PROBE_REQUIRE_64BIT=1 forbids compiling on non-64-bit targets"                                  // | || [O.4.2] ERR_P64 ||
#endif                                                                                                               // | || [O.4.2] END_CP6 ||
#if ((OMNI_CAP_PROBE_STRICT_CSR_BIND) > OMNI_U_CONST(1))                                                             // | || [O.4.2] CLM_CSR ||
#error "O.4 OMNI_CAP_PROBE_STRICT_CSR_BIND must lie in [0..1]"                                                       // | || [O.4.2] ERR_CSR ||
#endif                                                                                                               // | || [O.4.2] END_CCS ||
#if ((OMNI_CAP_PROBE_BIND_EXT_CSRS) > OMNI_U_CONST(1))                                                               // | || [O.4.2] CLM_EXT ||
#error "O.4 OMNI_CAP_PROBE_BIND_EXT_CSRS must lie in [0..1]"                                                         // | || [O.4.2] ERR_EXT ||
#endif                                                                                                               // | || [O.4.2] END_CEX ||
#if ((OMNI_CAP_PROBE_DEFAULT_HEADROOM_PCT) < OMNI_CAP_PROBE_HEADROOM_MIN_PCT)                                        // | || [O.4.2] CLM_HMN ||
#error "O.4 OMNI_CAP_PROBE_DEFAULT_HEADROOM_PCT fell below O.3 survival floor (5%)"                                  // | || [O.4.2] ERR_HMN ||
#endif                                                                                                               // | || [O.4.2] END_CHM ||
#if ((OMNI_CAP_PROBE_DEFAULT_HEADROOM_PCT) > OMNI_CAP_PROBE_HEADROOM_MAX_PCT)                                        // | || [O.4.2] CLM_HMX ||
#error "O.4 OMNI_CAP_PROBE_DEFAULT_HEADROOM_PCT exceeded O.3 ceiling (100%)"                                         // | || [O.4.2] ERR_HMX ||
#endif                                                                                                               // | || [O.4.2] END_CHX ||
#if ((OMNI_CAP_PROBE_FALLBACK_RAM_MIB) < OMNI_CAP_PROBE_FALLBACK_RAM_MIN_MIB)                                        // | || [O.4.2] CLM_RMN ||
#error "O.4 OMNI_CAP_PROBE_FALLBACK_RAM_MIB fell below O.3 headless floor (64 MiB)"                                  // | || [O.4.2] ERR_RMN ||
#endif                                                                                                               // | || [O.4.2] END_CRM ||
#if ((OMNI_CAP_PROBE_FALLBACK_RAM_MIB) > OMNI_CAP_PROBE_FALLBACK_RAM_MAX_MIB)                                        // | || [O.4.2] CLM_RMX ||
#error "O.4 OMNI_CAP_PROBE_FALLBACK_RAM_MIB exceeded O.3 uint16 ceiling (65534 MiB)"                                 // | || [O.4.2] ERR_RMX ||
#endif                                                                                                               // | || [O.4.2] END_CRX ||
#if ((OMNI_CAP_PROBE_FALLBACK_VRAM_MIB) > OMNI_CAP_PROBE_FALLBACK_VRAM_MAX_MIB)                                      // | || [O.4.2] CLM_VMX ||
#error "O.4 OMNI_CAP_PROBE_FALLBACK_VRAM_MIB exceeded O.3 uint16 ceiling (65534 MiB)"                                // | || [O.4.2] ERR_VMX ||
#endif                                                                                                               // | || [O.4.2] END_CVX ||
// || | ---[ O.4.3: Quad-State Enums, 128B BodyCapabilities, 12B Cfg, 16B/120B Table & 20B Card (!ASM) ]--------------  | || [O.4.3] ONTOLOGY||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Two-bit orthogonal provenance mask (0=FALLBACK, 1=CONFIG, 2=DATA, 3=CONFIG|DATA). */                      // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_cap_probe_source {                                                                             // | || [O.4.3] SRC_ENM ||
  OMNI_CAP_PROBE_SRC_FALLBACK = 0,   /**< 0b00: Pure Block 2 O.4.2 fallback (0:AWAIT). */                            // | || [O.4.3] SRC_FLB ||
  OMNI_CAP_PROBE_SRC_CONFIG = 1,     /**< 0b01: Compile-time config via O.4.1 or -D. */                              // | || [O.4.3] SRC_CFG ||
  OMNI_CAP_PROBE_SRC_DATA = 2,       /**< 0b10: Verified data/ or caller Leaf 3 policy. */                           // | || [O.4.3] SRC_DAT ||
  OMNI_CAP_PROBE_SRC_CONFIG_DATA = 3 /**< 0b11: Combined config (1) | data (2) mask. */                              // | || [O.4.3] SRC_CDT ||
} omnicode_cap_probe_source_t;                                                                                       // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI control status for Leaf 3 BodyCapabilities synthesis & CSR bind. */                        // | || [O.4.3] DOC_T4S ||
typedef enum omnicode_cap_probe_status {                                                                             // | || [O.4.3] ST_ENUM ||
  OMNI_CAP_PROBE_PROCEED = 1,   /**< Nominal +1:PROCEED: 128B body, CSRs & handoff clear. */                         // | || [+1] PROCEED    ||
  OMNI_CAP_PROBE_AWAIT = 0,     /**< Balanced 0:AWAIT: fallback, OS-save or thermal step-down. */                    // | || [0] AWAIT       ||
  OMNI_CAP_PROBE_ROLLBACK = -1, /**< Reject -1:ROLLBACK: stale rev, guest CSR, @-7 align or OOB. */                  // | || [-1] ROLLBACK   ||
  OMNI_CAP_PROBE_HALT = -2      /**< Fail-closed NULL:HALT (-2): lock off, hi16!=0 or <5% heat. */                   // | || [NULL] HALT     ||
} omnicode_cap_probe_status_t;                                                                                       // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_cap_probe_cpi_signal {                                                                         // | || [O.4.3] CPI_ENM ||
  OMNI_CAP_PROBE_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed bus/chassis/bank frontier & body. */                    // | || [+1] CPI_CLEAR  ||
  OMNI_CAP_PROBE_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on inject, OS-save or step-down. */                    // | || [0] CPI_CATCH   ||
  OMNI_CAP_PROBE_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary signal on cfg/CSR/table fault. */                   // | || [-1] CPI_THROW  ||
  OMNI_CAP_PROBE_CPI_TRIP = -2   /**< NULL:TRIP (-2): Breaker on void/lock/hi16/thermal breach. */                   // | || [NULL] CPI_TRIP ||
} omnicode_cap_probe_cpi_signal_t;                                                                                   // | || [O.4.3] CPI_END ||
/** @brief Stack-only 128B BodyCapabilities POD (2x64B cachelines, 8B align, 0 pad, #[repr(C)]). */                  // | || [O.4.3] DOC_BDY ||
typedef struct omnicode_body_capabilities {                                                                          // | || [O.4.3] BDY_STR ||
  omnicode_hal_bus_descriptor_t bus; /**< 64B Option 4 @-7 HalBusDescriptor (bytes 0..63). */                        // | || [POD] BUS_64B   ||
  omnicode_cap_set_t caps;           /**< 24B compiled/probed/effective masks (bytes 64..87). */                     // | || [POD] CAPS_24B  ||
  uint64_t handoff_cap_word64;       /**< 8B Floor 4B OMNI05LM @+24 export word (bytes 88..95). */                   // | || [POD] HND_8B    ||
  omnicode_chassis_probe_t chassis;  /**< 12B Floor 1 host ChassisProbe (bytes 96..107). */                          // | || [POD] CHAS_12B  ||
  omnicode_cap_envelope_t envelope;  /**< 8B Floor 4A1 thermal/reserve envelope (108..115). */                       // | || [POD] ENV_8B    ||
  uint16_t interface_rev;            /**< Rev 5 ABI pin (bytes 116..117). */                                         // | || [POD] INTF_REV  ||
  uint8_t active_tier;               /**< Active envelope tier 0/1/2/255 (byte 118). */                              // | || [POD] ACT_TIER  ||
  uint8_t isa_profile_id;            /**< Matched OMNI_ARCH_* ISA profile 0..6 (byte 119). */                        // | || [POD] ISA_ID    ||
  uint8_t os_vec_save_ok;            /**< 1 iff OS_SAVE_OK bit 6 is live on silicon (byte 120). */                   // | || [POD] OS_SAVE   ||
  uint8_t csr_bind_mask;             /**< Bound CSR mask 0x00..0x3F (-8/-7/-10..-13, byte 121). */                   // | || [POD] CSR_BND   ||
  uint8_t source;                    /**< 2-bit provenance probe_source_t 0..3 (byte 122). */                        // | || [POD] SOURCE    ||
  int8_t synthesis_t4;               /**< Synthesis T4 verdict (+1 PROCEED / 0 AWAIT, byte 123). */                  // | || [POD] SYN_T4    ||
  uint8_t reserved_pad[4];           /**< Mandatory explicit zero pad locked == 0 (124..127). */                     // | || [POD] RSV_PAD   ||
} omnicode_body_capabilities_t;                                                                                    // ==| || [POD] END_BDY   ||
/** @brief Stack-only 12B Leaf 3 policy card carrying all 8 clamped probe valves (#[repr(C)]). */                    // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_cap_probe_cfg {                                                                              // | || [O.4.3] CFG_STR ||
  uint16_t interface_rev;        /**< Interface rev matching OMNI_CAP_PROBE_INTERFACE_REV (0..1). */                 // | || [POD] REV       ||
  uint8_t mode_mask;             /**< Active Leaf 3 mode mask in [0x08..0x0F] (byte 2). */                           // | || [POD] MODE_MSK  ||
  uint8_t require_os_vec_save;   /**< Gate wide SIMD on OS_SAVE_OK bit 6 [0..1] (byte 3). */                         // | || [POD] REQ_OSV   ||
  uint8_t require_64bit;         /**< Reject 32-bit hosts during synthesis [0..1] (byte 4). */                       // | || [POD] REQ_64B   ||
  uint8_t strict_csr_bind;       /**< Enforce supervisor & 8B @-7 CSR align [0..1] (byte 5). */                      // | || [POD] STR_CSR   ||
  uint8_t bind_ext_csrs;         /**< Bind extended CSRs @-10/-11/-12/-13 too [0..1] (byte 6). */                    // | || [POD] BND_EXT   ||
  uint8_t default_headroom_pct;  /**< Compile-time default headroom % [5..100] (byte 7). */                          // | || [POD] DEF_HRM   ||
  uint16_t fallback_ram_mib;     /**< Compile-time fallback RAM MiB [64..65534] (bytes 8..9). */                     // | || [POD] FLB_RAM   ||
  uint16_t fallback_vram_mib;    /**< Compile-time fallback VRAM MiB [0..65534] (bytes 10..11). */                   // | || [POD] FLB_VRM   ||
} omnicode_cap_probe_cfg_t;                                                                                        // ==| || [POD] END_CFG   ||
/** @brief Stack-only 16B POD holding one OMNI_ARCH_* ISA baseline profile for Floor 5 hydration. */                 // | || [O.4.3] DOC_IRW ||
typedef struct omnicode_cap_isa_profile_row {                                                                        // | || [O.4.3] IRW_STR ||
  uint64_t baseline_mask48;        /**< Clean 48-bit baseline capability mask (bytes 0..7). */                       // | || [POD] IR_MSK48  ||
  uint8_t arch_id;                 /**< Canonical OMNI_ARCH_* ID 0..6 (byte 8). */                                   // | || [POD] IR_ARCH   ||
  uint8_t ptr_bits;                /**< Native pointer bit rung {32, 64} (byte 9). */                                // | || [POD] IR_PTR    ||
  uint8_t min_simd_bytes;          /**< Baseline SIMD width in bytes {8, 16, 32, 64} (byte 10). */                   // | || [POD] IR_SIMD   ||
  uint8_t default_tier;            /**< Default startup envelope tier 0..2 (byte 11). */                             // | || [POD] IR_TIER   ||
  uint8_t os_vec_save_default;     /**< Default OS_SAVE_OK state {0, 1} (byte 12). */                                // | || [POD] IR_OSV    ||
  uint8_t default_cacheline_bytes; /**< Baseline L1 cacheline stride {32, 64, 128} (byte 13). */                     // | || [POD] IR_CL     ||
  uint8_t reserved_pad[2];         /**< Mandatory explicit zero pad locked == 0 (bytes 14..15). */                   // | || [POD] IR_PAD    ||
} omnicode_cap_isa_profile_row_t;                                                                                  // ==| || [POD] END_IRW   ||
/** @brief Stack-only 120B POD holding all 7 hydrated OMNI_ARCH_* ISA baseline rows (0 heap). */                     // | || [O.4.3] DOC_PTB ||
typedef struct omnicode_cap_probe_table {                                                                            // | || [O.4.3] PTB_STR ||
  omnicode_cap_isa_profile_row_t rows[OMNI_CAP_ISA_PROFILE_COUNT]; /**< 7x16B rows (0..111). */                      // | || [POD] PT_ROWS   ||
  uint16_t interface_rev;                                          /**< Rev 5 pin (112..113). */                     // | || [POD] PT_REV    ||
  uint8_t row_count;                                               /**< Row count == 7 (114). */                     // | || [POD] PT_CNT    ||
  uint8_t source;                                                  /**< Provenance 0..3 (115). */                    // | || [POD] PT_SRC    ||
  uint8_t seeded_ok;                                               /**< 1 iff seeded (116). */                       // | || [POD] PT_SED    ||
  uint8_t reserved_pad[3];                                         /**< Zero pad (117..119). */                      // | || [POD] PT_PAD    ||
} omnicode_cap_probe_table_t;                                                                                      // ==| || [POD] END_PTB   ||
/** @brief Stack-only 20B POD Flight Card carrying 128B body pins, T4 rails & 0x0F baton. */                         // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_cap_probe_flight_card {                                                                      // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev;     /**< Rev matching OMNI_CAP_PROBE_INTERFACE_REV (bytes 0..3). */                        // | || [FC] INTF_REV   ||
  uint16_t body_cap_bytes;    /**< Fixed BodyCapabilities POD size == 128 (bytes 4..5). */                           // | || [FC] BODY_128   ||
  uint8_t isa_profile_count;  /**< Bounded OMNI_ARCH_* ISA baseline count == 7 (byte 6). */                          // | || [FC] ISAS_7     ||
  uint8_t handoff_cap_bytes;  /**< Fixed Floor 4B handoff cap export size == 8 (byte 7). */                          // | || [FC] HND_8      ||
  uint8_t mode_mask;          /**< Resolved Leaf 3 mode mask in [0x08..0x0F] (byte 8). */                            // | || [FC] MODE_MSK   ||
  uint8_t upstream_mask;      /**< Active upstream Floor 4A Leaf 2 mask 0x07 (byte 9). */                            // | || [FC] UP_MASK    ||
  uint8_t source;             /**< Provenance probe_source_t (0..3, byte 10). */                                     // | || [FC] SOURCE     ||
  uint8_t commit_ok;          /**< Closing commit latch (1=pass_on/rest, 0=locked, byte 11). */                      // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;         /**< Block 4 A.1 static/layout/ISA caliber verdict (byte 12). */                       // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;       /**< Block 4 A.2 fault-inversion & CSR guard verdict (byte 13). */                     // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;          /**< Block 4 A.3 4-Signal Quad triad_gate (byte 14). */                                // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;         /**< Block 4 A.4 body/CSR/handoff/table emergence (byte 15). */                        // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;           /**< Macro CPI- ground clarity (+1/0/-1/-2, byte 16). */                               // | || [FC] MACRO_CPI  ||
  int8_t micro_si;            /**< Micro -SI execution control state (+1/0/-1/-2, byte 17). */                       // | || [FC] MICRO_SI   ||
  int8_t final_t4;            /**< Composite meet(macro_cpi, micro_si) (byte 18). */                                 // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;         /**< Floor 4A baton (0x0F on commit_ok=1, else 0, byte 19). */                         // | || [FC] BATON_MSK  ||
} omnicode_cap_probe_flight_card_t;                                                                                // ==| || [FC] END_FC     ||
/** @brief Internal narrowing-safe aliases for single-line default 12B policy card initializer. */                   // | || [O.4.3] DOC_SH  ||
#define OMNI_CP_R ((uint16_t)OMNI_CAP_PROBE_AXIOM_REV)                                                               // | || [O.4.3] SH_REV  ||
#define OMNI_CP_M ((uint8_t)OMNI_CAP_PROBE_DEF_MODE_MASK)                                                            // | || [O.4.3] SH_MOD  ||
#define OMNI_CP_O ((uint8_t)OMNI_CAP_PROBE_REQUIRE_OS_VEC_SAVE)                                                      // | || [O.4.3] SH_OSV  ||
#define OMNI_CP_6 ((uint8_t)OMNI_CAP_PROBE_REQUIRE_64BIT)                                                            // | || [O.4.3] SH_R64  ||
#define OMNI_CP_S ((uint8_t)OMNI_CAP_PROBE_STRICT_CSR_BIND)                                                          // | || [O.4.3] SH_CSR  ||
#define OMNI_CP_E ((uint8_t)OMNI_CAP_PROBE_BIND_EXT_CSRS)                                                            // | || [O.4.3] SH_EXT  ||
#define OMNI_CP_H ((uint8_t)OMNI_CAP_PROBE_DEFAULT_HEADROOM_PCT)                                                     // | || [O.4.3] SH_HRM  ||
#define OMNI_CP_A ((uint16_t)OMNI_CAP_PROBE_FALLBACK_RAM_MIB)                                                        // | || [O.4.3] SH_RAM  ||
#define OMNI_CP_V ((uint16_t)OMNI_CAP_PROBE_FALLBACK_VRAM_MIB)                                                       // | || [O.4.3] SH_VRM  ||
#define OMNI_CP_DHEAD OMNI_CP_R, OMNI_CP_M, OMNI_CP_O, OMNI_CP_6, OMNI_CP_S                                          // | || [O.4.3] SH_DHD  ||
#define OMNI_CP_DTAIL OMNI_CP_E, OMNI_CP_H, OMNI_CP_A, OMNI_CP_V                                                     // | || [O.4.3] SH_DTL  ||
/** @brief Compiled active 12B policy card built from O.3 rev & all 8 O.4.2 probe valves. */                         // | || [O.4.3] DOC_INI ||
#define OMNI_CAP_PROBE_DEFAULT_CFG {OMNI_CP_DHEAD, OMNI_CP_DTAIL}                                                    // | || [O.4.3] DFLT_CF ||
/** @brief Internal baseline aliases for pure O.3 un-overridden fallback 12B policy card. */                         // | || [O.4.3] DOC_FB  ||
#define OMNI_CP_FM ((uint8_t)OMNI_CAP_PROBE_MODE_ALL)                                                                // | || [O.4.3] FB_MOD  ||
#define OMNI_CP_FO OMNI_CAP_PROBE_ONE_U8                                                                             // | || [O.4.3] FB_OSV  ||
#define OMNI_CP_F6 OMNI_CAP_PROBE_ZERO_U8                                                                            // | || [O.4.3] FB_R64  ||
#define OMNI_CP_FS OMNI_CAP_PROBE_ONE_U8                                                                             // | || [O.4.3] FB_CSR  ||
#define OMNI_CP_FE OMNI_CAP_PROBE_ONE_U8                                                                             // | || [O.4.3] FB_EXT  ||
#define OMNI_CP_FH ((uint8_t)OMNI_CAP_PROBE_HEADROOM_DEFAULT_PCT)                                                    // | || [O.4.3] FB_HRM  ||
#define OMNI_CP_FA ((uint16_t)OMNI_CAP_PROBE_FALLBACK_RAM_DEFAULT_MIB)                                               // | || [O.4.3] FB_RAM  ||
#define OMNI_CP_FV ((uint16_t)OMNI_CAP_PROBE_FALLBACK_VRAM_DEFAULT_MIB)                                              // | || [O.4.3] FB_VRM  ||
#define OMNI_CP_FHEAD OMNI_CP_R, OMNI_CP_FM, OMNI_CP_FO, OMNI_CP_F6, OMNI_CP_FS                                      // | || [O.4.3] FB_FHD  ||
#define OMNI_CP_FTAIL OMNI_CP_FE, OMNI_CP_FH, OMNI_CP_FA, OMNI_CP_FV                                                 // | || [O.4.3] FB_FTL  ||
/** @brief Pure baseline survival fallback 12B policy card pinned directly to O.3 ideal rails. */                    // | || [O.4.3] DOC_FBC ||
#define OMNI_CAP_PROBE_FALLBACK_CFG {OMNI_CP_FHEAD, OMNI_CP_FTAIL}                                                   // | || [O.4.3] FLBK_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Gathers the host's CPU profile, active heat/memory limits, and peripheral bus status   : || [O.5] HUMAN     ||
// ||   :   into one clean 128-byte body card, then stamps supervisor register slots and the boot handoff word safely.  : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Completes Static Hemisphere X for Floor 4A Leaf 3 (`0x08` -> `0x0F`)    : || [O.5] ENGINE    ||
// ||   :   over prelude/codes/chassis/regbank/bus: 128B BodyCapabilities, 7 ISA masks, 6 CSR binds & 8B handoff @+24.  : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : 128B BodyCapabilities, 7 ISA baselines, 6 CSR pins, 8B handoff & 8 clamped valves locked; yielding -> BODY.   : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | 128B BodyCapabilities, 7 ISAs & CSR Bind  | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] ISA/Policy/DAR | [B.2] 128B Body/Table | [B.3] 6-CSR/Handoff | [B.4] WHY & Contract || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Operational Leaf 3 Cogs (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-+ || [B.0] ORG_CHART ||
// || | - [B.1] [Square]   ISA LUT, Policy & DAR  : 7 ISA baseline rows, compile_mask48, validate/resolve & Tryte5 DAR. | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> 128B Body & 120B Table : clear, coherent, ct_eq, synthesize, compile_time & table hydration. | || [B.0] COG_2     ||
// || | - [B.3] {Circle}   6-CSR Bind & 8B Export : pack @-10..-13, atomic supervisor RegBank bind & 8B handoff export. | || [B.0] COG_3     ||
// || | - [B.4] {Circle}   Dual WHY & Contract    : Z=-1 stewardship summary & 6-key @body_contract (subsystems=3).     | || [B.0] COG_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] 7-ISA Baseline LUT, Policy Validator/Resolver & Tryte5 DAR Map | Z=0 COGS ]-------------------+ || [B.1] ISA_POL   ||
// || | DOC: WHAT - Maps OMNI_ARCH_* 0..6 via nospec LUT, composes compile_mask48, resolves 12B cfg & maps Tryte5 DAR.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps compile-time ISA floors 1:1 with capabilities.toml while guaranteeing Null-Sink Dominance.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 handles 7-ISA LUT & compile_mask48; B.1.2 handles t4_meet, validate/resolve & fault_sentinel. | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Nospec 7-ISA Baseline LUT & Freestanding Compile-Time Feature Mask Synthesis ]--------------------- | || [B.1.1] ISA_LUT ||
/** @brief Return true iff arch_id lies inside bounded OMNI_ARCH_* profiles [0..6]. */                               // | || [B.1.1] DOC_AV  ||
OMNI_NODISCARD static inline bool omni_cap_probe_arch_is_valid(uint8_t arch_id) OMNI_NOEXCEPT {                      // | || [B.1.1] FN_AV   ||
  return arch_id < (uint8_t)OMNI_CAP_ISA_PROFILE_COUNT;                                                            // ==| || [B.1.1] AV_RET  ||
}                                                                                                                    // | || [B.1.1] END_AV  ||
/** @brief Return immutable 16B ISA baseline row for arch_id [0..6] (UNKNOWN on OOB, nospec). */                     // | || [B.1.1] DOC_IR  ||
OMNI_NODISCARD static inline omnicode_cap_isa_profile_row_t                                                          // | || [B.1.1] RET_IR  ||
omni_cap_probe_isa_row_fallback(uint8_t arch_id) OMNI_NOEXCEPT {                                                     // | || [B.1.1] FN_IR   ||
  static const omnicode_cap_isa_profile_row_t k_rows[OMNI_CAP_ISA_PROFILE_COUNT] = {                                 // | || [B.1.1] IR_TBL  ||
      {OMNI_CAP_ISA_BASE_UNKNOWN_MASK48, (uint8_t)OMNI_ARCH_UNKNOWN,                                                 // | || [B.1.1] R0_A    ||
       (uint8_t)OMNI_TARGET_PTR_ABS_MIN, (uint8_t)OMNI_CAP_SIMD_SCALAR_BYTES,                                        // | || [B.1.1] R0_B    ||
       (uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN, OMNI_CAP_PROBE_ZERO_U8,                                                   // | || [B.1.1] R0_C    ||
       (uint8_t)OMNI_REG_CACHELINE_MIN_BYTES, {0U, 0U}},                                                             // | || [B.1.1] R0_D    ||
      {OMNI_CAP_ISA_BASE_X86_64_MASK48, (uint8_t)OMNI_ARCH_X86_64,                                                   // | || [B.1.1] R1_A    ||
       (uint8_t)OMNI_TARGET_PTR_ABS_MAX, (uint8_t)OMNI_CAP_SIMD_128_BYTES,                                           // | || [B.1.1] R1_B    ||
       (uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL, OMNI_CAP_PROBE_ONE_U8,                                                  // | || [B.1.1] R1_C    ||
       (uint8_t)OMNI_REG_CACHELINE_IDEAL_BYTES, {0U, 0U}},                                                           // | || [B.1.1] R1_D    ||
      {OMNI_CAP_ISA_BASE_AARCH64_MASK48, (uint8_t)OMNI_ARCH_AARCH64,                                                 // | || [B.1.1] R2_A    ||
       (uint8_t)OMNI_TARGET_PTR_ABS_MAX, (uint8_t)OMNI_CAP_SIMD_128_BYTES,                                           // | || [B.1.1] R2_B    ||
       (uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL, OMNI_CAP_PROBE_ONE_U8,                                                  // | || [B.1.1] R2_C    ||
       (uint8_t)OMNI_REG_CACHELINE_IDEAL_BYTES, {0U, 0U}},                                                           // | || [B.1.1] R2_D    ||
      {OMNI_CAP_ISA_BASE_RISCV64_MASK48, (uint8_t)OMNI_ARCH_RISCV64,                                                 // | || [B.1.1] R3_A    ||
       (uint8_t)OMNI_TARGET_PTR_ABS_MAX, (uint8_t)OMNI_CAP_SIMD_SCALAR_BYTES,                                        // | || [B.1.1] R3_B    ||
       (uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL, OMNI_CAP_PROBE_ZERO_U8,                                                 // | || [B.1.1] R3_C    ||
       (uint8_t)OMNI_REG_CACHELINE_IDEAL_BYTES, {0U, 0U}},                                                           // | || [B.1.1] R3_D    ||
      {OMNI_CAP_ISA_BASE_X86_32_MASK48, (uint8_t)OMNI_ARCH_X86_32,                                                   // | || [B.1.1] R4_A    ||
       (uint8_t)OMNI_TARGET_PTR_ABS_MIN, (uint8_t)OMNI_CAP_SIMD_SCALAR_BYTES,                                        // | || [B.1.1] R4_B    ||
       (uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN, OMNI_CAP_PROBE_ZERO_U8,                                                   // | || [B.1.1] R4_C    ||
       (uint8_t)OMNI_REG_CACHELINE_IDEAL_BYTES, {0U, 0U}},                                                           // | || [B.1.1] R4_D    ||
      {OMNI_CAP_ISA_BASE_ARM32_MASK48, (uint8_t)OMNI_ARCH_ARM32,                                                     // | || [B.1.1] R5_A    ||
       (uint8_t)OMNI_TARGET_PTR_ABS_MIN, (uint8_t)OMNI_CAP_SIMD_SCALAR_BYTES,                                        // | || [B.1.1] R5_B    ||
       (uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN, OMNI_CAP_PROBE_ZERO_U8,                                                   // | || [B.1.1] R5_C    ||
       (uint8_t)OMNI_REG_CACHELINE_MIN_BYTES, {0U, 0U}},                                                             // | || [B.1.1] R5_D    ||
      {OMNI_CAP_ISA_BASE_RISCV32_MASK48, (uint8_t)OMNI_ARCH_RISCV32,                                                 // | || [B.1.1] R6_A    ||
       (uint8_t)OMNI_TARGET_PTR_ABS_MIN, (uint8_t)OMNI_CAP_SIMD_SCALAR_BYTES,                                        // | || [B.1.1] R6_B    ||
       (uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN, OMNI_CAP_PROBE_ZERO_U8,                                                   // | || [B.1.1] R6_C    ||
       (uint8_t)OMNI_REG_CACHELINE_MIN_BYTES, {0U, 0U}}                                                              // | || [B.1.1] R6_D    ||
  };                                                                                                                 // | || [B.1.1] IR_END  ||
  size_t idx;                                                                                                        // | || [B.1.1] IR_IDX  ||
  if (!omni_cap_probe_arch_is_valid(arch_id)) {                                                                      // | || [B.1.1] IR_BAD  ||
    return k_rows[OMNI_ARCH_UNKNOWN];                                                                                // | || [B.1.1] IR_R0   ||
  }                                                                                                                  // | || [B.1.1] IR_EBD  ||
  idx = omni_index_nospec((size_t)arch_id, (size_t)OMNI_CAP_ISA_PROFILE_COUNT);                                      // | || [B.1.1] IR_NS   ||
  return k_rows[idx];                                                                                              // ==| || [B.1.1] IR_RET  ||
}                                                                                                                    // | || [B.1.1] END_IR  ||
/** @brief Synthesize clean 48-bit compile-time ISA capability mask for active target toolchain. */                  // | || [B.1.1] DOC_CM  ||
OMNI_NODISCARD static inline uint64_t omni_cap_probe_compile_mask48(void) OMNI_NOEXCEPT {                            // | || [B.1.1] FN_CM   ||
  const omnicode_cap_isa_profile_row_t base =                                                                        // | || [B.1.1] CM_BS1  ||
      omni_cap_probe_isa_row_fallback((uint8_t)OMNI_ARCH_ID);                                                        // | || [B.1.1] CM_BS2  ||
  uint64_t m = base.baseline_mask48;                                                                                 // | || [B.1.1] CM_INI  ||
#if (OMNI_ISA_HAS_AVX2 > 0)                                                                                          // | || [B.1.1] IF_AX2  ||
  m |= OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_SIMD_256);                                                                  // | || [B.1.1] OR_AX2  ||
#endif                                                                                                               // | || [B.1.1] EN_AX2  ||
#if (OMNI_ISA_HAS_AVX512F > 0)                                                                                       // | || [B.1.1] IF_512  ||
  m |= OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_SIMD_512);                                                                  // | || [B.1.1] OR_512  ||
#endif                                                                                                               // | || [B.1.1] EN_512  ||
#if (OMNI_ISA_HAS_FMA > 0)                                                                                           // | || [B.1.1] IF_FMA  ||
  m |= OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_SIMD_FMA_FP16);                                                             // | || [B.1.1] OR_FMA  ||
#endif                                                                                                               // | || [B.1.1] EN_FMA  ||
#if (OMNI_ISA_HAS_SCALABLE > 0)                                                                                      // | || [B.1.1] IF_SCL  ||
  m |= OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_SIMD_SCALABLE);                                                             // | || [B.1.1] OR_SCL  ||
#endif                                                                                                               // | || [B.1.1] EN_SCL  ||
#if (OMNI_ISA_HAS_CRC32 > 0)                                                                                         // | || [B.1.1] IF_CRC  ||
  m |= OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_SIMD_128_EXT);                                                              // | || [B.1.1] OR_S1E  ||
  m |= OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_CRYPTO_CRC32);                                                              // | || [B.1.1] OR_CRC  ||
#endif                                                                                                               // | || [B.1.1] EN_CRC  ||
#if (OMNI_ISA_HAS_POPCNT > 0)                                                                                        // | || [B.1.1] IF_POP  ||
  m |= OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_ALU_POPCNT);                                                                // | || [B.1.1] OR_POP  ||
#endif                                                                                                               // | || [B.1.1] EN_POP  ||
#if (OMNI_ISA_HAS_BMI1 > 0)                                                                                          // | || [B.1.1] IF_BM1  ||
  m |= OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_ALU_BMI1);                                                                  // | || [B.1.1] OR_BM1  ||
#endif                                                                                                               // | || [B.1.1] EN_BM1  ||
#if (OMNI_ISA_HAS_BMI2 > 0)                                                                                          // | || [B.1.1] IF_BM2  ||
  m |= OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_ALU_BMI2);                                                                  // | || [B.1.1] OR_BM2  ||
#endif                                                                                                               // | || [B.1.1] EN_BM2  ||
#if (OMNI_ISA_HAS_CLMUL > 0)                                                                                         // | || [B.1.1] IF_CLM  ||
  m |= OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_ALU_CLMUL);                                                                 // | || [B.1.1] OR_CLM  ||
#endif                                                                                                               // | || [B.1.1] EN_CLM  ||
#if (OMNI_ISA_HAS_AES > 0)                                                                                           // | || [B.1.1] IF_AES  ||
  m |= OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_CRYPTO_AES);                                                                // | || [B.1.1] OR_AES  ||
#endif                                                                                                               // | || [B.1.1] EN_AES  ||
#if (OMNI_ISA_HAS_SHA > 0)                                                                                           // | || [B.1.1] IF_SHA  ||
  m |= OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_CRYPTO_SHA256);                                                             // | || [B.1.1] OR_SHA  ||
#endif                                                                                                               // | || [B.1.1] EN_SHA  ||
#if (OMNI_ISA_HAS_DOTPROD > 0)                                                                                       // | || [B.1.1] IF_DOT  ||
  m |= OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_SIMD_DOTPROD_VNNI);                                                         // | || [B.1.1] OR_DOT  ||
#endif                                                                                                               // | || [B.1.1] EN_DOT  ||
  return omni_cap_mask48_scrub(m);                                                                                 // ==| || [B.1.1] CM_RET  ||
}                                                                                                                    // | || [B.1.1] END_CM  ||
// || | ---[ B.1.2: Monotone T4 Meet, 12B Policy Validator/Resolver, Provenance & Tryte5 DAR Map ]--------------------  | || [B.1.2] POLICY  ||
/** @brief Monotone T4 meet-lattice returning the more severe of two -SI probe statuses. */                          // | || [B.1.2] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status omni_cap_probe_t4_meet(                                  // | || [B.1.2] FN_MT1  ||
    enum omnicode_cap_probe_status a, enum omnicode_cap_probe_status b                                               // | || [B.1.2] FN_MT2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_MT3  ||
  return ((int)a < (int)b) ? a : b;                                                                                // ==| || [B.1.2] MT_RET  ||
}                                                                                                                    // | || [B.1.2] END_MT  ||
/** @brief Return active compiled default 12B Leaf 3 policy card reflecting all 8 O.4.2 valves. */                   // | || [B.1.2] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_cap_probe_cfg_t                                                                // | || [B.1.2] RET_DCF ||
omni_cap_probe_default_cfg(void) OMNI_NOEXCEPT {                                                                     // | || [B.1.2] FN_DCF  ||
  const omnicode_cap_probe_cfg_t cfg = OMNI_CAP_PROBE_DEFAULT_CFG;                                                   // | || [B.1.2] DCF_VAL ||
  return cfg;                                                                                                      // ==| || [B.1.2] DCF_RET ||
}                                                                                                                    // | || [B.1.2] END_DCF ||
/** @brief Return pure un-overridden O.3 survival fallback 12B policy card (0x0F, strict=1). */                      // | || [B.1.2] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_cap_probe_cfg_t                                                                // | || [B.1.2] RET_FCF ||
omni_cap_probe_fallback_cfg(void) OMNI_NOEXCEPT {                                                                    // | || [B.1.2] FN_FCF  ||
  const omnicode_cap_probe_cfg_t cfg = OMNI_CAP_PROBE_FALLBACK_CFG;                                                  // | || [B.1.2] FCF_VAL ||
  return cfg;                                                                                                      // ==| || [B.1.2] FCF_RET ||
}                                                                                                                    // | || [B.1.2] END_FCF ||
/** @brief Validate caller 12B Leaf 3 policy card (+1 nominal, 0 narrow/relax, -1 skew, -2 HALT). */                 // | || [B.1.2] DOC_VLC ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status                                                          // | || [B.1.2] RET_VLC ||
omni_cap_probe_validate_cfg(const omnicode_cap_probe_cfg_t *cfg) OMNI_NOEXCEPT {                                     // | || [B.1.2] FN_VLC  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.1.2] VL_NUL  ||
    return OMNI_CAP_PROBE_ROLLBACK;                                                                                  // | || [B.1.2] VL_RNUL ||
  }                                                                                                                  // | || [B.1.2] VL_ENUL ||
  if ((cfg->interface_rev == OMNI_CAP_PROBE_VOID_U16)                                                                // | || [B.1.2] VL_PS1  ||
      || (cfg->mode_mask == OMNI_CAP_PROBE_VOID_U8)                                                                  // | || [B.1.2] VL_PS2  ||
      || ((cfg->mode_mask & (uint8_t)OMNI_CAP_PROBE_MODE_PROBE_LOCK) == OMNI_CAP_PROBE_ZERO_U8)) {                   // | || [B.1.2] VL_PS3  ||
    return OMNI_CAP_PROBE_HALT;                                                                                      // | || [B.1.2] VL_RHLT ||
  }                                                                                                                  // | || [B.1.2] VL_EPS  ||
  if ((cfg->interface_rev != (uint16_t)OMNI_CAP_PROBE_INTERFACE_REV)                                                 // | || [B.1.2] VL_SK1  ||
      || (cfg->mode_mask > (uint8_t)OMNI_CAP_PROBE_MODE_ALL)                                                         // | || [B.1.2] VL_SK2  ||
      || (cfg->require_os_vec_save > OMNI_CAP_PROBE_ONE_U8)                                                          // | || [B.1.2] VL_SK3  ||
      || (cfg->require_64bit > OMNI_CAP_PROBE_ONE_U8)                                                                // | || [B.1.2] VL_SK4  ||
      || (cfg->strict_csr_bind > OMNI_CAP_PROBE_ONE_U8)                                                              // | || [B.1.2] VL_SK5  ||
      || (cfg->bind_ext_csrs > OMNI_CAP_PROBE_ONE_U8)                                                                // | || [B.1.2] VL_SK6  ||
      || (cfg->default_headroom_pct < (uint8_t)OMNI_CAP_PROBE_HEADROOM_MIN_PCT)                                      // | || [B.1.2] VL_SK7  ||
      || (cfg->default_headroom_pct > (uint8_t)OMNI_CAP_PROBE_HEADROOM_MAX_PCT)                                      // | || [B.1.2] VL_SK8  ||
      || (cfg->fallback_ram_mib < (uint16_t)OMNI_CAP_PROBE_FALLBACK_RAM_MIN_MIB)                                     // | || [B.1.2] VL_SK9  ||
      || (cfg->fallback_ram_mib > (uint16_t)OMNI_CAP_PROBE_FALLBACK_RAM_MAX_MIB)                                     // | || [B.1.2] VL_SKA  ||
      || (cfg->fallback_vram_mib > (uint16_t)OMNI_CAP_PROBE_FALLBACK_VRAM_MAX_MIB)) {                                // | || [B.1.2] VL_SKB  ||
    return OMNI_CAP_PROBE_ROLLBACK;                                                                                  // | || [B.1.2] VL_RRBK ||
  }                                                                                                                  // | || [B.1.2] VL_ESK  ||
  if ((cfg->mode_mask != (uint8_t)OMNI_CAP_PROBE_MODE_ALL)                                                           // | || [B.1.2] VL_AW1  ||
      || (cfg->require_os_vec_save == OMNI_CAP_PROBE_ZERO_U8)                                                        // | || [B.1.2] VL_AW2  ||
      || (cfg->strict_csr_bind == OMNI_CAP_PROBE_ZERO_U8)) {                                                         // | || [B.1.2] VL_AW3  ||
    return OMNI_CAP_PROBE_AWAIT;                                                                                     // | || [B.1.2] VL_RAWT ||
  }                                                                                                                  // | || [B.1.2] VL_EAW  ||
  return OMNI_CAP_PROBE_PROCEED;                                                                                   // ==| || [B.1.2] VL_RPRD ||
}                                                                                                                    // | || [B.1.2] END_VLC ||
/** @brief Return true iff src lies inside the valid 2-bit provenance range [0..3]. */                               // | || [B.1.2] DOC_SV  ||
OMNI_NODISCARD static inline bool omni_cap_probe_source_is_valid(                                                    // | || [B.1.2] FN_SV1  ||
    omnicode_cap_probe_source_t src                                                                                  // | || [B.1.2] FN_SV2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_SV3  ||
  return ((int)src >= (int)OMNI_CAP_PROBE_SRC_FALLBACK)                                                              // | || [B.1.2] SV_LO   ||
      && ((int)src <= (int)OMNI_CAP_PROBE_SRC_CONFIG_DATA);                                                        // ==| || [B.1.2] SV_HI   ||
}                                                                                                                    // | || [B.1.2] END_SV  ||
/** @brief Return true iff provenance tag represents pure survival fallback (0b00). */                               // | || [B.1.2] DOC_SF  ||
OMNI_NODISCARD static inline bool omni_cap_probe_source_is_fallback(                                                 // | || [B.1.2] FN_SF1  ||
    omnicode_cap_probe_source_t src                                                                                  // | || [B.1.2] FN_SF2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_SF3  ||
  return src == OMNI_CAP_PROBE_SRC_FALLBACK;                                                                       // ==| || [B.1.2] SF_RET  ||
}                                                                                                                    // | || [B.1.2] END_SF  ||
/** @brief Return true iff valid provenance carries the config bit (0b01 or 0b11). */                                // | || [B.1.2] DOC_SC  ||
OMNI_NODISCARD static inline bool omni_cap_probe_source_has_config(                                                  // | || [B.1.2] FN_SC1  ||
    omnicode_cap_probe_source_t src                                                                                  // | || [B.1.2] FN_SC2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_SC3  ||
  return omni_cap_probe_source_is_valid(src)                                                                         // | || [B.1.2] SC_VLD  ||
      && ((((unsigned)src) & (unsigned)OMNI_CAP_PROBE_SRC_CONFIG) != 0U);                                          // ==| || [B.1.2] SC_BIT  ||
}                                                                                                                    // | || [B.1.2] END_SC  ||
/** @brief Return true iff valid provenance carries the data bit (0b10 or 0b11). */                                  // | || [B.1.2] DOC_SD  ||
OMNI_NODISCARD static inline bool omni_cap_probe_source_has_data(                                                    // | || [B.1.2] FN_SD1  ||
    omnicode_cap_probe_source_t src                                                                                  // | || [B.1.2] FN_SD2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_SD3  ||
  return omni_cap_probe_source_is_valid(src)                                                                         // | || [B.1.2] SD_VLD  ||
      && ((((unsigned)src) & (unsigned)OMNI_CAP_PROBE_SRC_DATA) != 0U);                                            // ==| || [B.1.2] SD_BIT  ||
}                                                                                                                    // | || [B.1.2] END_SD  ||
/** @brief Provenance-aware Null-Sink-Dominant resolver (HALT beats NULL sink or bad src). */                        // | || [B.1.2] DOC_RF  ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status omni_cap_probe_resolve_cfg_from(                         // | || [B.1.2] FN_RF1  ||
    const omnicode_cap_probe_cfg_t *cfg,                                                                             // | || [B.1.2] FN_RF2  ||
    omnicode_cap_probe_source_t caller_src,                                                                          // | || [B.1.2] FN_RF3  ||
    omnicode_cap_probe_cfg_t *OMNI_RESTRICT out_cfg,                                                                 // | || [B.1.2] FN_RF4  ||
    omnicode_cap_probe_source_t *OMNI_RESTRICT out_src                                                               // | || [B.1.2] FN_RF5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_RF6  ||
  omnicode_cap_probe_cfg_t chosen = OMNI_CAP_PROBE_DEFAULT_CFG;                                                      // | || [B.1.2] RS_DEF  ||
  omnicode_cap_probe_source_t src = (OMNI_CAP_PROBE_CFG_INJECTED > 0)                                                // | || [B.1.2] RS_SR1  ||
      ? OMNI_CAP_PROBE_SRC_CONFIG : OMNI_CAP_PROBE_SRC_FALLBACK;                                                     // | || [B.1.2] RS_SR2  ||
  enum omnicode_cap_probe_status st;                                                                                 // | || [B.1.2] RS_ST   ||
  if (cfg != OMNI_NULL) {                                                                                            // | || [B.1.2] RS_HAS  ||
    chosen = *cfg;                                                                                                   // | || [B.1.2] RS_CPY  ||
  }                                                                                                                  // | || [B.1.2] RS_EHAS ||
  st = omni_cap_probe_validate_cfg(&chosen);                                                                         // | || [B.1.2] RS_VAL  ||
  if (st == OMNI_CAP_PROBE_HALT) {                                                                                   // | || [B.1.2] RS_HLT  ||
    return OMNI_CAP_PROBE_HALT;                                                                                      // | || [B.1.2] RS_RHL  ||
  }                                                                                                                  // | || [B.1.2] RS_EHL  ||
  if ((out_cfg == OMNI_NULL) || (st == OMNI_CAP_PROBE_ROLLBACK)                                                      // | || [B.1.2] RS_RB1  ||
      || !omni_cap_probe_source_is_valid(caller_src)) {                                                              // | || [B.1.2] RS_RB2  ||
    return OMNI_CAP_PROBE_ROLLBACK;                                                                                  // | || [B.1.2] RS_RRB  ||
  }                                                                                                                  // | || [B.1.2] RS_ERB  ||
  if (cfg != OMNI_NULL) {                                                                                            // | || [B.1.2] RS_CS1  ||
    src = omni_cap_probe_source_is_fallback(caller_src)                                                              // | || [B.1.2] RS_CS2  ||
        ? OMNI_CAP_PROBE_SRC_DATA : caller_src;                                                                      // | || [B.1.2] RS_CS3  ||
  }                                                                                                                  // | || [B.1.2] RS_ECS  ||
  *out_cfg = chosen;                                                                                                 // | || [B.1.2] RS_WCF  ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [B.1.2] RS_WS1  ||
    *out_src = src;                                                                                                  // | || [B.1.2] RS_WS2  ||
  }                                                                                                                  // | || [B.1.2] RS_WSE  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.1.2] RS_NUL  ||
    return OMNI_CAP_PROBE_AWAIT;                                                                                     // | || [B.1.2] RS_RAW  ||
  }                                                                                                                  // | || [B.1.2] RS_ENL  ||
  if (omni_cap_probe_source_has_config(src)) {                                                                       // | || [B.1.2] RS_CF1  ||
    return omni_cap_probe_t4_meet(st, OMNI_CAP_PROBE_AWAIT);                                                         // | || [B.1.2] RS_CF2  ||
  }                                                                                                                  // | || [B.1.2] RS_ECF  ||
  return st;                                                                                                       // ==| || [B.1.2] RS_RET  ||
}                                                                                                                    // | || [B.1.2] END_RF  ||
/** @brief Null-Sink-Dominant policy resolver delegating with SRC_DATA provenance cleanly. */                        // | || [B.1.2] DOC_RES ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status omni_cap_probe_resolve_cfg(                              // | || [B.1.2] FN_RES1 ||
    const omnicode_cap_probe_cfg_t *cfg,                                                                             // | || [B.1.2] FN_RES2 ||
    omnicode_cap_probe_cfg_t *OMNI_RESTRICT out_cfg,                                                                 // | || [B.1.2] FN_RES3 ||
    omnicode_cap_probe_source_t *OMNI_RESTRICT out_src                                                               // | || [B.1.2] FN_RES4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_RES5 ||
  return omni_cap_probe_resolve_cfg_from(cfg, OMNI_CAP_PROBE_SRC_DATA, out_cfg, out_src);                          // ==| || [B.1.2] RS_DL   ||
}                                                                                                                    // | || [B.1.2] END_RES ||
/** @brief Non-mutating protocol status preview for caller or default Leaf 3 policy card. */                         // | || [B.1.2] DOC_PST ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status omni_cap_probe_protocol_status(                          // | || [B.1.2] FN_PST1 ||
    const omnicode_cap_probe_cfg_t *cfg                                                                              // | || [B.1.2] FN_PST2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_PST3 ||
  omnicode_cap_probe_cfg_t res = OMNI_CAP_PROBE_DEFAULT_CFG;                                                         // | || [B.1.2] PS_CFG  ||
  omnicode_cap_probe_source_t src = OMNI_CAP_PROBE_SRC_FALLBACK;                                                     // | || [B.1.2] PS_SRC  ||
  return omni_cap_probe_resolve_cfg(cfg, &res, &src);                                                              // ==| || [B.1.2] PS_RET  ||
}                                                                                                                    // | || [B.1.2] END_PST ||
/** @brief Map Leaf 3 -SI status onto Floor 2A Tryte5 sentinel code (0xF6/0xF5/0xF9/0xF3). */                        // | || [B.1.2] DOC_FSN ||
OMNI_NODISCARD static inline uint8_t omni_cap_probe_fault_sentinel(                                                  // | || [B.1.2] FN_FSN1 ||
    enum omnicode_cap_probe_status st                                                                                // | || [B.1.2] FN_FSN2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_FSN3 ||
  if (st == OMNI_CAP_PROBE_PROCEED) {                                                                                // | || [B.1.2] FS_PRD  ||
    return (uint8_t)OMNI_SENTINEL_PROCEED;                                                                           // | || [B.1.2] FS_RF6  ||
  }                                                                                                                  // | || [B.1.2] FS_EPR  ||
  if (st == OMNI_CAP_PROBE_AWAIT) {                                                                                  // | || [B.1.2] FS_AWT  ||
    return (uint8_t)OMNI_SENTINEL_AWAIT;                                                                             // | || [B.1.2] FS_RF5  ||
  }                                                                                                                  // | || [B.1.2] FS_EAW  ||
  if (st == OMNI_CAP_PROBE_ROLLBACK) {                                                                               // | || [B.1.2] FS_RBK  ||
    return (uint8_t)OMNI_TRAP_BOUNDS;                                                                                // | || [B.1.2] FS_RF9  ||
  }                                                                                                                  // | || [B.1.2] FS_ERB  ||
  return (uint8_t)OMNI_SENTINEL_HALT;                                                                              // ==| || [B.1.2] FS_RF3  ||
}                                                                                                                    // | || [B.1.2] END_FSN ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> 128B BodyCapabilities Synthesis, Coherence & 120B ISA Table Hydration | Z=0 SYNTH ]---------+ || [B.2] SYNTH     ||
// || | DOC: WHAT - Scrubs/validates 128B BodyCapabilities, synthesizes live bodies & hydrates 120B 7-ISA probe table.  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces Validate-Before-Write & HALT-over-Null-Sink so hi16/thermal faults never mutate live pods. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 runs clear/coherent/ct_eq/synthesize/compile_time; B.2.2 runs 120B table fallback & hydrate.  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Volatile 128B Body Scrub, Coherence, CT-Eq & Validate-Before-Write Body Synthesis ]---------------  | || [B.2.1] BODY_OP ||
/** @brief Volatile-scrub all 128 bytes of an omnicode_body_capabilities_t via Floor 0 bytes.h. */                   // | || [B.2.1] DOC_CLR ||
static inline void omni_cap_probe_clear(omnicode_body_capabilities_t *body) OMNI_NOEXCEPT {                          // | || [B.2.1] FN_CLR  ||
  if (body == OMNI_NULL) {                                                                                           // | || [B.2.1] CL_NUL  ||
    return;                                                                                                          // | || [B.2.1] CL_RET  ||
  }                                                                                                                  // | || [B.2.1] CL_ENL  ||
  omni_memzero_fixed((void *)body, sizeof(omnicode_body_capabilities_t));                                          // ==| || [B.2.1] CL_ZRO  ||
}                                                                                                                    // | || [B.2.1] END_CLR ||
/** @brief Constant-time 128B BodyCapabilities equality check via Floor 0 omni_ct_bytes_eq. */                       // | || [B.2.1] DOC_CEQ ||
OMNI_NODISCARD static inline bool omni_cap_probe_ct_equal(                                                           // | || [B.2.1] FN_CEQ1 ||
    const omnicode_body_capabilities_t *a, const omnicode_body_capabilities_t *b                                     // | || [B.2.1] FN_CEQ2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_CEQ3 ||
  if ((a == OMNI_NULL) || (b == OMNI_NULL)) {                                                                        // | || [B.2.1] EQ_NUL  ||
    return false;                                                                                                    // | || [B.2.1] EQ_RF   ||
  }                                                                                                                  // | || [B.2.1] EQ_ENL  ||
  return omni_ct_bytes_eq(                                                                                           // | || [B.2.1] EQ_CT1  ||
      (const uint8_t *)(const void *)a,                                                                              // | || [B.2.1] EQ_CT2A ||
      (const uint8_t *)(const void *)b, sizeof(omnicode_body_capabilities_t));                                     // ==| || [B.2.1] EQ_CT2B ||
}                                                                                                                    // | || [B.2.1] END_CEQ ||
/** @brief Return true iff 128B BodyCapabilities obeys Rev 5, CapSet, Envelope, Bus & handoff. */                    // | || [B.2.1] DOC_COH ||
OMNI_NODISCARD static inline bool omni_cap_probe_body_is_coherent(                                                   // | || [B.2.1] FN_COH1 ||
    const omnicode_body_capabilities_t *body                                                                         // | || [B.2.1] FN_COH2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_COH3 ||
  if (body == OMNI_NULL) {                                                                                           // | || [B.2.1] CH_NUL  ||
    return false;                                                                                                    // | || [B.2.1] CH_RNL  ||
  }                                                                                                                  // | || [B.2.1] CH_ENL  ||
  if ((body->interface_rev != (uint16_t)OMNI_CAP_PROBE_INTERFACE_REV)                                                // | || [B.2.1] CH_RV   ||
      || !omni_cap_probe_arch_is_valid(body->isa_profile_id)                                                         // | || [B.2.1] CH_ARC  ||
      || (body->chassis.arch_id != body->isa_profile_id)                                                             // | || [B.2.1] CH_CAR  ||
      || !OMNI_TARGET_IS_RUNG_PTR_BITS(body->chassis.ptr_bits)                                                       // | || [B.2.1] CH_PTR  ||
      || (body->os_vec_save_ok > OMNI_CAP_PROBE_ONE_U8)                                                              // | || [B.2.1] CH_OSV  ||
      || ((body->csr_bind_mask & ~((uint8_t)OMNI_CAP_CSR_BIND_FULL)) != OMNI_CAP_PROBE_ZERO_U8)                      // | || [B.2.1] CH_CSR  ||
      || !omni_cap_probe_source_is_valid((omnicode_cap_probe_source_t)body->source)                                  // | || [B.2.1] CH_SRC  ||
      || (body->synthesis_t4 < (int8_t)OMNI_CAP_PROBE_AWAIT)                                                         // | || [B.2.1] CH_T4A  ||
      || (body->synthesis_t4 > (int8_t)OMNI_CAP_PROBE_PROCEED)                                                       // | || [B.2.1] CH_T4B  ||
      || !omni_cap_set_is_coherent(&body->caps)                                                                      // | || [B.2.1] CH_SET  ||
      || !omni_cap_envelope_is_coherent(&body->envelope)                                                             // | || [B.2.1] CH_ENV  ||
      || !omni_cap_bus_is_coherent(&body->bus)                                                                       // | || [B.2.1] CH_BUS  ||
      || (body->active_tier != body->envelope.tier_code)                                                             // | || [B.2.1] CH_TR1  ||
      || (body->bus.active_tier != body->active_tier)                                                                // | || [B.2.1] CH_TR2  ||
      || !omni_cap_mask48_is_clean(body->handoff_cap_word64)                                                         // | || [B.2.1] CH_HC1  ||
      || (body->handoff_cap_word64 != body->caps.effective_mask48)                                                   // | || [B.2.1] CH_HC2  ||
      || !omni_ct_is_zero(body->reserved_pad, sizeof(body->reserved_pad))) {                                         // | || [B.2.1] CH_PPD  ||
    return false;                                                                                                    // | || [B.2.1] CH_RF1  ||
  }                                                                                                                  // | || [B.2.1] CH_EF1  ||
  return true;                                                                                                     // ==| || [B.2.1] CH_RET  ||
}                                                                                                                    // | || [B.2.1] END_COH ||
/** @brief Single-pass internal 128B body synthesizer sharing pre-resolved cfg & provenance. */                      // | || [B.2.1] DOC_SYR ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status omni_cap_probe_synthesize_resolved_(                     // | || [B.2.1] FN_SYR1 ||
    const omnicode_chassis_probe_t *chassis,                                                                         // | || [B.2.1] FN_SYR2 ||
    uint64_t compiled_mask,                                                                                          // | || [B.2.1] FN_SYR3 ||
    uint64_t probed_mask,                                                                                            // | || [B.2.1] FN_SYR4 ||
    uint64_t bus_ready_mask64,                                                                                       // | || [B.2.1] FN_SYR5 ||
    uint8_t headroom_pct,                                                                                            // | || [B.2.1] FN_SYR6 ||
    uint32_t total_ram_mib,                                                                                          // | || [B.2.1] FN_SYR7 ||
    uint32_t total_vram_mib,                                                                                         // | || [B.2.1] FN_SYR8 ||
    uint16_t view_cols,                                                                                              // | || [B.2.1] FN_SYR9 ||
    uint16_t view_rows,                                                                                              // | || [B.2.1] FN_SYRA ||
    const omnicode_cap_probe_cfg_t *res_cfg,                                                                         // | || [B.2.1] FN_SYRB ||
    omnicode_cap_probe_source_t res_src,                                                                             // | || [B.2.1] FN_SYRC ||
    enum omnicode_cap_probe_status cfg_st,                                                                           // | || [B.2.1] FN_SYRD ||
    omnicode_body_capabilities_t *OMNI_RESTRICT out_body,                                                            // | || [B.2.1] FN_SYRE ||
    omnicode_cap_probe_source_t *OMNI_RESTRICT out_src                                                               // | || [B.2.1] FN_SYRF ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_SYRG ||
  omnicode_chassis_probe_t ch;                                                                                       // | || [B.2.1] SR_CH   ||
  omnicode_cap_types_cfg_t tcfg = omni_cap_types_fallback_cfg();                                                     // | || [B.2.1] SR_TCF  ||
  omnicode_cap_envelope_cfg_t ecfg = omni_cap_envelope_fallback_cfg();                                               // | || [B.2.1] SR_ECF  ||
  const omnicode_cap_bus_cfg_t bcfg = omni_cap_bus_fallback_cfg();                                                   // | || [B.2.1] SR_BCF  ||
  omnicode_cap_set_t raw_caps;                                                                                       // | || [B.2.1] SR_RC   ||
  omnicode_cap_set_t shed_caps;                                                                                      // | || [B.2.1] SR_SC   ||
  omnicode_cap_envelope_t env;                                                                                       // | || [B.2.1] SR_ENV  ||
  omnicode_hal_bus_descriptor_t bus_desc;                                                                            // | || [B.2.1] SR_BUS  ||
  omnicode_body_capabilities_t tmp;                                                                                  // | || [B.2.1] SR_TMP  ||
  enum omnicode_cap_probe_status st = cfg_st;                                                                        // | || [B.2.1] SR_ST   ||
  enum omnicode_cap_types_status cst;                                                                                // | || [B.2.1] SR_CST  ||
  enum omnicode_cap_envelope_status est;                                                                             // | || [B.2.1] SR_EST  ||
  enum omnicode_cap_envelope_status sst;                                                                             // | || [B.2.1] SR_SST  ||
  enum omnicode_cap_bus_status bst;                                                                                  // | || [B.2.1] SR_BST  ||
  uint64_t inter_mask;                                                                                               // | || [B.2.1] SR_INT  ||
  uint32_t usable_ram;                                                                                               // | || [B.2.1] SR_URAM ||
  uint32_t usable_vram;                                                                                              // | || [B.2.1] SR_UVRM ||
  if (cfg_st == OMNI_CAP_PROBE_HALT) {                                                                               // | || [B.2.1] SR_HL1  ||
    return OMNI_CAP_PROBE_HALT;                                                                                      // | || [B.2.1] SR_RH1  ||
  }                                                                                                                  // | || [B.2.1] SR_EH1  ||
  if (!omni_cap_mask48_is_clean(compiled_mask) || !omni_cap_mask48_is_clean(probed_mask)) {                          // | || [B.2.1] SR_H16  ||
    return OMNI_CAP_PROBE_HALT;                                                                                      // | || [B.2.1] SR_RH2  ||
  }                                                                                                                  // | || [B.2.1] SR_E16  ||
  if (headroom_pct > (uint8_t)OMNI_CAP_PROBE_HEADROOM_MAX_PCT) {                                                     // | || [B.2.1] SR_HHI  ||
    return OMNI_CAP_PROBE_ROLLBACK;                                                                                  // | || [B.2.1] SR_RHI  ||
  }                                                                                                                  // | || [B.2.1] SR_EHI  ||
  if (headroom_pct < (uint8_t)OMNI_CAP_PROBE_HEADROOM_MIN_PCT) {                                                     // | || [B.2.1] SR_HLO  ||
    return OMNI_CAP_PROBE_HALT;                                                                                      // | || [B.2.1] SR_RH3  ||
  }                                                                                                                  // | || [B.2.1] SR_EHL  ||
  if ((cfg_st == OMNI_CAP_PROBE_ROLLBACK) || (res_cfg == OMNI_NULL) || (out_body == OMNI_NULL)                       // | || [B.2.1] SR_RB1  ||
      || !omni_cap_bus_view_is_valid(view_cols, view_rows)) {                                                        // | || [B.2.1] SR_RB2  ||
    return OMNI_CAP_PROBE_ROLLBACK;                                                                                  // | || [B.2.1] SR_RRB  ||
  }                                                                                                                  // | || [B.2.1] SR_ERB  ||
  ch = (chassis != OMNI_NULL) ? *chassis : omni_chassis_probe_compile_time();                                        // | || [B.2.1] SR_GCH  ||
  if (!omni_cap_probe_arch_is_valid(ch.arch_id) || !OMNI_TARGET_IS_RUNG_PTR_BITS(ch.ptr_bits)) {                     // | || [B.2.1] SR_CB1  ||
    return OMNI_CAP_PROBE_ROLLBACK;                                                                                  // | || [B.2.1] SR_CRB  ||
  }                                                                                                                  // | || [B.2.1] SR_ECB  ||
  if ((res_cfg->require_64bit != OMNI_CAP_PROBE_ZERO_U8)                                                             // | || [B.2.1] SR_64A  ||
      && (ch.ptr_bits != (uint8_t)OMNI_TARGET_PTR_ABS_MAX)) {                                                        // | || [B.2.1] SR_64B  ||
    return OMNI_CAP_PROBE_ROLLBACK;                                                                                  // | || [B.2.1] SR_R64  ||
  }                                                                                                                  // | || [B.2.1] SR_E64  ||
  tcfg.gate_wide_simd_os_save = res_cfg->require_os_vec_save;                                                        // | || [B.2.1] SR_TOS  ||
  cst = omni_cap_set_build(compiled_mask, probed_mask, &tcfg, &raw_caps);                                            // | || [B.2.1] SR_CSB  ||
  if (cst == OMNI_CAP_TYPES_HALT) {                                                                                  // | || [B.2.1] SR_CSH  ||
    return OMNI_CAP_PROBE_HALT;                                                                                      // | || [B.2.1] SR_RCH  ||
  }                                                                                                                  // | || [B.2.1] SR_ECH  ||
  if (cst == OMNI_CAP_TYPES_ROLLBACK) {                                                                              // | || [B.2.1] SR_CSR  ||
    return OMNI_CAP_PROBE_ROLLBACK;                                                                                  // | || [B.2.1] SR_RCR  ||
  }                                                                                                                  // | || [B.2.1] SR_ECR  ||
  if (cst == OMNI_CAP_TYPES_AWAIT) {                                                                                 // | || [B.2.1] SR_CSA  ||
    st = omni_cap_probe_t4_meet(st, OMNI_CAP_PROBE_AWAIT);                                                           // | || [B.2.1] SR_MCA  ||
  }                                                                                                                  // | || [B.2.1] SR_ECA  ||
  inter_mask = compiled_mask & probed_mask;                                                                          // | || [B.2.1] SR_IMK  ||
  if ((res_cfg->require_os_vec_save != OMNI_CAP_PROBE_ZERO_U8)                                                       // | || [B.2.1] SR_OS1  ||
      && !omni_cap_has_feature(inter_mask, (uint8_t)OMNI_CAP_BIT_SIMD_OS_SAVE_OK)                                    // | || [B.2.1] SR_OS2  ||
      && ((inter_mask & OMNI_CAP_WIDE_VEC_OS_GATE_MASK64) != OMNI_CAP_PROBE_ZERO_U64)) {                             // | || [B.2.1] SR_OS3  ||
    st = omni_cap_probe_t4_meet(st, OMNI_CAP_PROBE_AWAIT);                                                           // | || [B.2.1] SR_OSA  ||
  }                                                                                                                  // | || [B.2.1] SR_EOS  ||
  if (headroom_pct < (uint8_t)OMNI_CAP_ENV_THERMAL_FLOOR_IDEAL_PCT) {                                                // | || [B.2.1] SR_THS  ||
    ecfg.strict_thermal_trap = OMNI_CAP_PROBE_ZERO_U8;                                                               // | || [B.2.1] SR_TH0  ||
  }                                                                                                                  // | || [B.2.1] SR_ETH  ||
  est = omni_cap_envelope_eval_headroom(headroom_pct, &ecfg, &env);                                                  // | || [B.2.1] SR_EVH  ||
  if (est == OMNI_CAP_ENVELOPE_HALT) {                                                                               // | || [B.2.1] SR_EVL  ||
    return OMNI_CAP_PROBE_HALT;                                                                                      // | || [B.2.1] SR_REH  ||
  }                                                                                                                  // | || [B.2.1] SR_EEH  ||
  if (est == OMNI_CAP_ENVELOPE_ROLLBACK) {                                                                           // | || [B.2.1] SR_EVR  ||
    return OMNI_CAP_PROBE_ROLLBACK;                                                                                  // | || [B.2.1] SR_RER  ||
  }                                                                                                                  // | || [B.2.1] SR_EER  ||
  if (est == OMNI_CAP_ENVELOPE_AWAIT) {                                                                              // | || [B.2.1] SR_EVA  ||
    st = omni_cap_probe_t4_meet(st, OMNI_CAP_PROBE_AWAIT);                                                           // | || [B.2.1] SR_MEA  ||
  }                                                                                                                  // | || [B.2.1] SR_EEA  ||
  sst = omni_cap_envelope_shed_cap_set(&raw_caps, &env, &ecfg, &shed_caps);                                          // | || [B.2.1] SR_SHD  ||
  if (sst == OMNI_CAP_ENVELOPE_HALT) {                                                                               // | || [B.2.1] SR_SHH  ||
    return OMNI_CAP_PROBE_HALT;                                                                                      // | || [B.2.1] SR_RSH  ||
  }                                                                                                                  // | || [B.2.1] SR_ESH  ||
  if (sst == OMNI_CAP_ENVELOPE_ROLLBACK) {                                                                           // | || [B.2.1] SR_SHR  ||
    return OMNI_CAP_PROBE_ROLLBACK;                                                                                  // | || [B.2.1] SR_RSR  ||
  }                                                                                                                  // | || [B.2.1] SR_ESR  ||
  if ((sst == OMNI_CAP_ENVELOPE_AWAIT)                                                                               // | || [B.2.1] SR_SHA1 ||
      || (shed_caps.effective_mask48 != raw_caps.effective_mask48)) {                                                // | || [B.2.1] SR_SHA2 ||
    st = omni_cap_probe_t4_meet(st, OMNI_CAP_PROBE_AWAIT);                                                           // | || [B.2.1] SR_MSA  ||
  }                                                                                                                  // | || [B.2.1] SR_ESA  ||
  usable_ram = omni_cap_envelope_usable_ram_mib(total_ram_mib, env.ram_reserve_mib);                                 // | || [B.2.1] SR_GRM  ||
  usable_vram = omni_cap_envelope_usable_vram_mib(total_vram_mib, env.vram_reserve_mib);                             // | || [B.2.1] SR_GVR  ||
  bst = omni_cap_bus_synthesize_from(                                                                                // | || [B.2.1] SR_BS1  ||
      bus_ready_mask64, OMNI_CAP_PROBE_ZERO_U64, &env, usable_ram, usable_vram,                                      // | || [B.2.1] SR_BS2  ||
      view_cols, view_rows, &bcfg, OMNI_CAP_BUS_SRC_DATA, &bus_desc,                                                 // | || [B.2.1] SR_BS3  ||
      (omnicode_cap_bus_source_t *)OMNI_NULL);                                                                       // | || [B.2.1] SR_BS4  ||
  if (bst == OMNI_CAP_BUS_HALT) {                                                                                    // | || [B.2.1] SR_BSH  ||
    return OMNI_CAP_PROBE_HALT;                                                                                      // | || [B.2.1] SR_RBH  ||
  }                                                                                                                  // | || [B.2.1] SR_EBH  ||
  if (bst == OMNI_CAP_BUS_ROLLBACK) {                                                                                // | || [B.2.1] SR_BSR  ||
    return OMNI_CAP_PROBE_ROLLBACK;                                                                                  // | || [B.2.1] SR_RBR  ||
  }                                                                                                                  // | || [B.2.1] SR_EBR  ||
  if ((bst == OMNI_CAP_BUS_AWAIT) || (ch.ptr_bits != (uint8_t)OMNI_TARGET_PTR_ABS_MAX)                               // | || [B.2.1] SR_DG1  ||
      || (ch.arch_id == (uint8_t)OMNI_ARCH_UNKNOWN)) {                                                               // | || [B.2.1] SR_DG2  ||
    st = omni_cap_probe_t4_meet(st, OMNI_CAP_PROBE_AWAIT);                                                           // | || [B.2.1] SR_MDG  ||
  }                                                                                                                  // | || [B.2.1] SR_EDG  ||
  omni_cap_probe_clear(&tmp);                                                                                        // | || [B.2.1] SR_ZRO  ||
  tmp.bus = bus_desc;                                                                                                // | || [B.2.1] SR_W01  ||
  tmp.caps = shed_caps;                                                                                              // | || [B.2.1] SR_W02  ||
  tmp.handoff_cap_word64 = shed_caps.effective_mask48;                                                               // | || [B.2.1] SR_W03  ||
  tmp.chassis = ch;                                                                                                  // | || [B.2.1] SR_W04  ||
  tmp.envelope = env;                                                                                                // | || [B.2.1] SR_W05  ||
  tmp.interface_rev = (uint16_t)OMNI_CAP_PROBE_INTERFACE_REV;                                                        // | || [B.2.1] SR_W06  ||
  tmp.active_tier = env.tier_code;                                                                                   // | || [B.2.1] SR_W07  ||
  tmp.isa_profile_id = ch.arch_id;                                                                                   // | || [B.2.1] SR_W08  ||
  tmp.os_vec_save_ok = omni_cap_has_feature(                                                                         // | || [B.2.1] SR_W09A ||
      shed_caps.effective_mask48, (uint8_t)OMNI_CAP_BIT_SIMD_OS_SAVE_OK)                                             // | || [B.2.1] SR_W09B ||
      ? OMNI_CAP_PROBE_ONE_U8 : OMNI_CAP_PROBE_ZERO_U8;                                                              // | || [B.2.1] SR_W09C ||
  tmp.csr_bind_mask = OMNI_CAP_PROBE_ZERO_U8;                                                                        // | || [B.2.1] SR_W10  ||
  tmp.source = (uint8_t)res_src;                                                                                     // | || [B.2.1] SR_W11  ||
  tmp.synthesis_t4 = (int8_t)st;                                                                                     // | || [B.2.1] SR_W12  ||
  if (!omni_cap_probe_body_is_coherent(&tmp)) {                                                                      // | || [B.2.1] SR_COH  ||
    return OMNI_CAP_PROBE_ROLLBACK;                                                                                  // | || [B.2.1] SR_RCH2 ||
  }                                                                                                                  // | || [B.2.1] SR_ECOH ||
  *out_body = tmp;                                                                                                   // | || [B.2.1] SR_CMT  ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [B.2.1] SR_OSW1 ||
    *out_src = res_src;                                                                                              // | || [B.2.1] SR_OSW2 ||
  }                                                                                                                  // | || [B.2.1] SR_EOSW ||
  return st;                                                                                                       // ==| || [B.2.1] SR_RET  ||
}                                                                                                                    // | || [B.2.1] END_SYR ||
/** @brief Provenance-aware 128B BodyCapabilities synthesizer (Validate-Before-Write). */                            // | || [B.2.1] DOC_SYF ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status omni_cap_probe_synthesize_from(                          // | || [B.2.1] FN_SYF1 ||
    const omnicode_chassis_probe_t *chassis,                                                                         // | || [B.2.1] FN_SYF2 ||
    uint64_t compiled_mask,                                                                                          // | || [B.2.1] FN_SYF3 ||
    uint64_t probed_mask,                                                                                            // | || [B.2.1] FN_SYF4 ||
    uint64_t bus_ready_mask64,                                                                                       // | || [B.2.1] FN_SYF5 ||
    uint8_t headroom_pct,                                                                                            // | || [B.2.1] FN_SYF6 ||
    uint32_t total_ram_mib,                                                                                          // | || [B.2.1] FN_SYF7 ||
    uint32_t total_vram_mib,                                                                                         // | || [B.2.1] FN_SYF8 ||
    uint16_t view_cols,                                                                                              // | || [B.2.1] FN_SYF9 ||
    uint16_t view_rows,                                                                                              // | || [B.2.1] FN_SYFA ||
    const omnicode_cap_probe_cfg_t *cfg,                                                                             // | || [B.2.1] FN_SYFB ||
    omnicode_cap_probe_source_t caller_src,                                                                          // | || [B.2.1] FN_SYFC ||
    omnicode_body_capabilities_t *OMNI_RESTRICT out_body,                                                            // | || [B.2.1] FN_SYFD ||
    omnicode_cap_probe_source_t *OMNI_RESTRICT out_src                                                               // | || [B.2.1] FN_SYFE ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_SYFF ||
  omnicode_cap_probe_cfg_t res_cfg = OMNI_CAP_PROBE_DEFAULT_CFG;                                                     // | || [B.2.1] SF_CFG  ||
  omnicode_cap_probe_source_t res_src = OMNI_CAP_PROBE_SRC_FALLBACK;                                                 // | || [B.2.1] SF_SRC  ||
  const enum omnicode_cap_probe_status cfg_st =                                                                      // | || [B.2.1] SF_RS1  ||
      omni_cap_probe_resolve_cfg_from(cfg, caller_src, &res_cfg, &res_src);                                          // | || [B.2.1] SF_RS2  ||
  return omni_cap_probe_synthesize_resolved_(                                                                        // | || [B.2.1] SF_GO1  ||
      chassis, compiled_mask, probed_mask, bus_ready_mask64, headroom_pct, total_ram_mib,                            // | || [B.2.1] SF_GO2  ||
      total_vram_mib, view_cols, view_rows, &res_cfg, res_src, cfg_st, out_body, out_src);                         // ==| || [B.2.1] SF_GO3  ||
}                                                                                                                    // | || [B.2.1] END_SYF ||
/** @brief Synthesize 128B BodyCapabilities delegating with SRC_DATA provenance cleanly. */                          // | || [B.2.1] DOC_SYN ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status omni_cap_probe_synthesize(                               // | || [B.2.1] FN_SYN1 ||
    const omnicode_chassis_probe_t *chassis,                                                                         // | || [B.2.1] FN_SYN2 ||
    uint64_t compiled_mask,                                                                                          // | || [B.2.1] FN_SYN3 ||
    uint64_t probed_mask,                                                                                            // | || [B.2.1] FN_SYN4 ||
    uint64_t bus_ready_mask64,                                                                                       // | || [B.2.1] FN_SYN5 ||
    uint8_t headroom_pct,                                                                                            // | || [B.2.1] FN_SYN6 ||
    uint32_t total_ram_mib,                                                                                          // | || [B.2.1] FN_SYN7 ||
    uint32_t total_vram_mib,                                                                                         // | || [B.2.1] FN_SYN8 ||
    uint16_t view_cols,                                                                                              // | || [B.2.1] FN_SYN9 ||
    uint16_t view_rows,                                                                                              // | || [B.2.1] FN_SYNA ||
    const omnicode_cap_probe_cfg_t *cfg,                                                                             // | || [B.2.1] FN_SYNB ||
    omnicode_body_capabilities_t *OMNI_RESTRICT out_body,                                                            // | || [B.2.1] FN_SYNC ||
    omnicode_cap_probe_source_t *OMNI_RESTRICT out_src                                                               // | || [B.2.1] FN_SYND ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_SYNE ||
  return omni_cap_probe_synthesize_from(                                                                             // | || [B.2.1] SN_GO1  ||
      chassis, compiled_mask, probed_mask, bus_ready_mask64, headroom_pct, total_ram_mib,                            // | || [B.2.1] SN_GO2  ||
      total_vram_mib, view_cols, view_rows, cfg, OMNI_CAP_PROBE_SRC_DATA, out_body, out_src);                      // ==| || [B.2.1] SN_GO3  ||
}                                                                                                                    // | || [B.2.1] END_SYN ||
/** @brief Zero-syscall compile-time 128B BodyCapabilities snapshot for the active host target. */                   // | || [B.2.1] DOC_CTM ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status omni_cap_probe_compile_time(                             // | || [B.2.1] FN_CTM1 ||
    const omnicode_cap_probe_cfg_t *cfg,                                                                             // | || [B.2.1] FN_CTM2 ||
    omnicode_body_capabilities_t *OMNI_RESTRICT out_body,                                                            // | || [B.2.1] FN_CTM3 ||
    omnicode_cap_probe_source_t *OMNI_RESTRICT out_src                                                               // | || [B.2.1] FN_CTM4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_CTM5 ||
  omnicode_cap_probe_cfg_t res_cfg = OMNI_CAP_PROBE_DEFAULT_CFG;                                                     // | || [B.2.1] CT_CFG  ||
  omnicode_cap_probe_source_t res_src = OMNI_CAP_PROBE_SRC_FALLBACK;                                                 // | || [B.2.1] CT_SRC  ||
  const enum omnicode_cap_probe_status cfg_st =                                                                      // | || [B.2.1] CT_RS1  ||
      omni_cap_probe_resolve_cfg(cfg, &res_cfg, &res_src);                                                           // | || [B.2.1] CT_RS2  ||
  const omnicode_chassis_probe_t ch = omni_chassis_probe_compile_time();                                             // | || [B.2.1] CT_CH   ||
  const uint64_t comp_mask = omni_cap_probe_compile_mask48();                                                        // | || [B.2.1] CT_MK   ||
  const uint64_t bus_mask = (ch.hosted_env != OMNI_CAP_PROBE_ZERO_U8)                                                // | || [B.2.1] CT_BM1  ||
      ? OMNI_CAP_BUS_PROBE_IDEAL_MASK64 : OMNI_CAP_BUS_PROBE_MIN_MASK64;                                             // | || [B.2.1] CT_BM2  ||
  const uint16_t cols = omni_cap_bus_view_is_valid(                                                                  // | || [B.2.1] CT_CL1A ||
      ch.view_cols_max, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL)                                                      // | || [B.2.1] CT_CL1B ||
      ? ch.view_cols_max : (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL;                                                   // | || [B.2.1] CT_CL2  ||
  return omni_cap_probe_synthesize_resolved_(                                                                        // | || [B.2.1] CT_GO1  ||
      &ch, comp_mask, comp_mask, bus_mask, res_cfg.default_headroom_pct,                                             // | || [B.2.1] CT_GO2  ||
      (uint32_t)res_cfg.fallback_ram_mib, (uint32_t)res_cfg.fallback_vram_mib,                                       // | || [B.2.1] CT_GO3  ||
      cols, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL, &res_cfg, res_src, cfg_st, out_body, out_src);                 // ==| || [B.2.1] CT_GO4  ||
}                                                                                                                    // | || [B.2.1] END_CTM ||
// || | ---[ B.2.2: Zero-Heap 120B ISA Table Scrub, Fallback, Validator & Floor 5 Hydration Seam ]--------------------  | || [B.2.2] HYDRATE ||
/** @brief Volatile-scrub all 120 bytes of an omnicode_cap_probe_table_t via Floor 0 bytes.h. */                     // | || [B.2.2] DOC_TCL ||
static inline void omni_cap_probe_table_clear(omnicode_cap_probe_table_t *tbl) OMNI_NOEXCEPT {                       // | || [B.2.2] FN_TCL  ||
  if (tbl == OMNI_NULL) {                                                                                            // | || [B.2.2] TC_NUL  ||
    return;                                                                                                          // | || [B.2.2] TC_RET  ||
  }                                                                                                                  // | || [B.2.2] TC_ENL  ||
  omni_memzero_fixed((void *)tbl, sizeof(omnicode_cap_probe_table_t));                                             // ==| || [B.2.2] TC_ZRO  ||
}                                                                                                                    // | || [B.2.2] END_TCL ||
/** @brief Populate pure O.3 120B 7-ISA table with SRC_FALLBACK (returns 0:AWAIT honestly). */                       // | || [B.2.2] DOC_TFB ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status omni_cap_probe_table_fallback(                           // | || [B.2.2] FN_TFB1 ||
    omnicode_cap_probe_table_t *OMNI_RESTRICT out_tbl,                                                               // | || [B.2.2] FN_TFB2 ||
    omnicode_cap_probe_source_t *OMNI_RESTRICT out_src                                                               // | || [B.2.2] FN_TFB3 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_TFB4 ||
  uint8_t aid;                                                                                                       // | || [B.2.2] TB_AID  ||
  if (out_tbl == OMNI_NULL) {                                                                                        // | || [B.2.2] TB_NUL  ||
    return OMNI_CAP_PROBE_ROLLBACK;                                                                                  // | || [B.2.2] TB_RNL  ||
  }                                                                                                                  // | || [B.2.2] TB_ENL  ||
  omni_cap_probe_table_clear(out_tbl);                                                                               // | || [B.2.2] TB_ZRO  ||
  for (aid = OMNI_CAP_PROBE_ZERO_U8; aid < (uint8_t)OMNI_CAP_ISA_PROFILE_COUNT; ++aid) {                             // | || [B.2.2] TB_LP   ||
    const size_t ai = omni_index_nospec((size_t)aid, (size_t)OMNI_CAP_ISA_PROFILE_COUNT);                            // | || [B.2.2] TB_AI   ||
    out_tbl->rows[ai] = omni_cap_probe_isa_row_fallback(aid);                                                        // | || [B.2.2] TB_ROW  ||
  }                                                                                                                  // | || [B.2.2] TB_ELP  ||
  out_tbl->interface_rev = (uint16_t)OMNI_CAP_PROBE_INTERFACE_REV;                                                   // | || [B.2.2] TB_REV  ||
  out_tbl->row_count = (uint8_t)OMNI_CAP_ISA_PROFILE_COUNT;                                                          // | || [B.2.2] TB_CNT  ||
  out_tbl->source = (uint8_t)OMNI_CAP_PROBE_SRC_FALLBACK;                                                            // | || [B.2.2] TB_SRC  ||
  out_tbl->seeded_ok = OMNI_CAP_PROBE_ONE_U8;                                                                        // | || [B.2.2] TB_SED  ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [B.2.2] TB_OS1  ||
    *out_src = OMNI_CAP_PROBE_SRC_FALLBACK;                                                                          // | || [B.2.2] TB_OS2  ||
  }                                                                                                                  // | || [B.2.2] TB_EOS  ||
  return OMNI_CAP_PROBE_AWAIT;                                                                                     // ==| || [B.2.2] TB_RET  ||
}                                                                                                                    // | || [B.2.2] END_TFB ||
/** @brief Return true iff 120B 7-ISA table is Rev-5 valid, clean hi16==0 & zero-padded. */                          // | || [B.2.2] DOC_TV  ||
OMNI_NODISCARD static inline bool omni_cap_probe_table_is_valid(                                                     // | || [B.2.2] FN_TV1  ||
    const omnicode_cap_probe_table_t *tbl                                                                            // | || [B.2.2] FN_TV2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_TV3  ||
  uint8_t aid;                                                                                                       // | || [B.2.2] TV_AID  ||
  if (tbl == OMNI_NULL) {                                                                                            // | || [B.2.2] TV_NUL  ||
    return false;                                                                                                    // | || [B.2.2] TV_RNL  ||
  }                                                                                                                  // | || [B.2.2] TV_ENL  ||
  if ((tbl->interface_rev != (uint16_t)OMNI_CAP_PROBE_INTERFACE_REV)                                                 // | || [B.2.2] TV_REV  ||
      || (tbl->row_count != (uint8_t)OMNI_CAP_ISA_PROFILE_COUNT)                                                     // | || [B.2.2] TV_CNT  ||
      || !omni_cap_probe_source_is_valid((omnicode_cap_probe_source_t)tbl->source)                                   // | || [B.2.2] TV_SRC  ||
      || (tbl->seeded_ok != OMNI_CAP_PROBE_ONE_U8)                                                                   // | || [B.2.2] TV_SED  ||
      || !omni_ct_is_zero(tbl->reserved_pad, sizeof(tbl->reserved_pad))) {                                           // | || [B.2.2] TV_PPD  ||
    return false;                                                                                                    // | || [B.2.2] TV_RF1  ||
  }                                                                                                                  // | || [B.2.2] TV_EF1  ||
  for (aid = OMNI_CAP_PROBE_ZERO_U8; aid < (uint8_t)OMNI_CAP_ISA_PROFILE_COUNT; ++aid) {                             // | || [B.2.2] TV_LP   ||
    const size_t ai = omni_index_nospec((size_t)aid, (size_t)OMNI_CAP_ISA_PROFILE_COUNT);                            // | || [B.2.2] TV_AI   ||
    const omnicode_cap_isa_profile_row_t *r = &tbl->rows[ai];                                                        // | || [B.2.2] TV_ROW  ||
    const bool simd_ok = (r->min_simd_bytes == (uint8_t)OMNI_CAP_SIMD_SCALAR_BYTES)                                  // | || [B.2.2] TV_SM1  ||
        || (r->min_simd_bytes == (uint8_t)OMNI_CAP_SIMD_128_BYTES)                                                   // | || [B.2.2] TV_SM2  ||
        || (r->min_simd_bytes == (uint8_t)OMNI_CAP_SIMD_256_BYTES)                                                   // | || [B.2.2] TV_SM3  ||
        || (r->min_simd_bytes == (uint8_t)OMNI_CAP_SIMD_512_BYTES);                                                  // | || [B.2.2] TV_SM4  ||
    const bool cl_ok = (r->default_cacheline_bytes == (uint8_t)OMNI_REG_CACHELINE_MIN_BYTES)                         // | || [B.2.2] TV_CL1  ||
        || (r->default_cacheline_bytes == (uint8_t)OMNI_REG_CACHELINE_IDEAL_BYTES)                                   // | || [B.2.2] TV_CL2  ||
        || (r->default_cacheline_bytes == (uint8_t)OMNI_REG_CACHELINE_MAX_BYTES);                                    // | || [B.2.2] TV_CL3  ||
    if ((r->arch_id != aid) || !omni_cap_mask48_is_clean(r->baseline_mask48)                                         // | || [B.2.2] TV_R1   ||
        || !OMNI_TARGET_IS_RUNG_PTR_BITS(r->ptr_bits) || !simd_ok                                                    // | || [B.2.2] TV_R2   ||
        || !omni_cap_envelope_tier_is_active(r->default_tier)                                                        // | || [B.2.2] TV_R3   ||
        || (r->os_vec_save_default > OMNI_CAP_PROBE_ONE_U8) || !cl_ok                                                // | || [B.2.2] TV_R4   ||
        || !omni_ct_is_zero(r->reserved_pad, sizeof(r->reserved_pad))) {                                             // | || [B.2.2] TV_R5   ||
      return false;                                                                                                  // | || [B.2.2] TV_RF2  ||
    }                                                                                                                // | || [B.2.2] TV_EF2  ||
  }                                                                                                                  // | || [B.2.2] TV_ELP  ||
  return true;                                                                                                     // ==| || [B.2.2] TV_RET  ||
}                                                                                                                    // | || [B.2.2] END_TV  ||
/** @brief Compute canonical LE FNV-1a-64 attestation over a validated 120B 7-ISA probe table. */                    // | || [B.2.2] DOC_PFN ||
OMNI_NODISCARD static inline uint64_t omni_cap_probe_table_fnv1a64(                                                  // | || [B.2.2] FN_PFN1 ||
    const omnicode_cap_probe_table_t *tbl                                                                            // | || [B.2.2] FN_PFN2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_PFN3 ||
  uint64_t h;                                                                                                        // | || [B.2.2] PFN_H   ||
  uint8_t aid;                                                                                                       // | || [B.2.2] PFN_AID ||
  if (!omni_cap_probe_table_is_valid(tbl)) { return OMNI_CAP_PROBE_ZERO_U64; }                                       // | || [B.2.2] PFN_BAD ||
  h = omni_fnv1a64_init();                                                                                           // | || [B.2.2] PFN_INI ||
  h = omni_fnv1a64_u16_le(h, tbl->interface_rev);                                                                    // | || [B.2.2] PFN_RV  ||
  h = omni_fnv1a64_u8(h, tbl->row_count);                                                                            // | || [B.2.2] PFN_CNT ||
  h = omni_fnv1a64_u8(h, tbl->source);                                                                               // | || [B.2.2] PFN_SRC ||
  h = omni_fnv1a64_u8(h, tbl->seeded_ok);                                                                            // | || [B.2.2] PFN_SED ||
  for (aid = OMNI_CAP_PROBE_ZERO_U8; aid < (uint8_t)OMNI_CAP_ISA_PROFILE_COUNT; ++aid) {                             // | || [B.2.2] PFN_LP  ||
    const size_t ai = omni_index_nospec((size_t)aid, (size_t)OMNI_CAP_ISA_PROFILE_COUNT);                            // | || [B.2.2] PFN_AI  ||
    const omnicode_cap_isa_profile_row_t *r = &tbl->rows[ai];                                                        // | || [B.2.2] PFN_ROW ||
    h = omni_fnv1a64_u64_le(h, r->baseline_mask48);                                                                  // | || [B.2.2] PFN_MK  ||
    h = omni_fnv1a64_u8(h, r->arch_id);                                                                              // | || [B.2.2] PFN_AR  ||
    h = omni_fnv1a64_u8(h, r->ptr_bits);                                                                             // | || [B.2.2] PFN_PT  ||
    h = omni_fnv1a64_u8(h, r->min_simd_bytes);                                                                       // | || [B.2.2] PFN_SM  ||
    h = omni_fnv1a64_u8(h, r->default_tier);                                                                         // | || [B.2.2] PFN_TR  ||
    h = omni_fnv1a64_u8(h, r->os_vec_save_default);                                                                  // | || [B.2.2] PFN_OS  ||
    h = omni_fnv1a64_u8(h, r->default_cacheline_bytes);                                                              // | || [B.2.2] PFN_CL  ||
  }                                                                                                                  // | || [B.2.2] PFN_ELP ||
  return h;                                                                                                        // ==| || [B.2.2] PFN_RET ||
}                                                                                                                    // | || [B.2.2] END_PFN ||
/** @brief Hydrate 128B BodyCapabilities from validated 120B ISA table (single-resolve src). */                      // | || [B.2.2] DOC_IFT ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status omni_cap_probe_init_from_table(                          // | || [B.2.2] FN_IFT1 ||
    const omnicode_cap_probe_table_t *tbl,                                                                           // | || [B.2.2] FN_IFT2 ||
    const omnicode_chassis_probe_t *chassis,                                                                         // | || [B.2.2] FN_IFT3 ||
    uint64_t live_probed_mask,                                                                                       // | || [B.2.2] FN_IFT4 ||
    uint64_t bus_ready_mask64,                                                                                       // | || [B.2.2] FN_IFT5 ||
    uint8_t headroom_pct,                                                                                            // | || [B.2.2] FN_IFT6 ||
    uint32_t total_ram_mib,                                                                                          // | || [B.2.2] FN_IFT7 ||
    uint32_t total_vram_mib,                                                                                         // | || [B.2.2] FN_IFT8 ||
    uint16_t view_cols,                                                                                              // | || [B.2.2] FN_IFT9 ||
    uint16_t view_rows,                                                                                              // | || [B.2.2] FN_IFTA ||
    const omnicode_cap_probe_cfg_t *cfg,                                                                             // | || [B.2.2] FN_IFTB ||
    omnicode_cap_probe_source_t caller_src,                                                                          // | || [B.2.2] FN_IFTC ||
    omnicode_body_capabilities_t *OMNI_RESTRICT out_body,                                                            // | || [B.2.2] FN_IFTD ||
    omnicode_cap_probe_source_t *OMNI_RESTRICT out_src                                                               // | || [B.2.2] FN_IFTE ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_IFTF ||
  omnicode_cap_probe_cfg_t chk_cfg = OMNI_CAP_PROBE_DEFAULT_CFG;                                                     // | || [B.2.2] IF_CFG  ||
  omnicode_cap_probe_source_t chk_src = OMNI_CAP_PROBE_SRC_FALLBACK;                                                 // | || [B.2.2] IF_SRC  ||
  const enum omnicode_cap_probe_status cfg_st =                                                                      // | || [B.2.2] IF_RS1  ||
      omni_cap_probe_resolve_cfg_from(cfg, caller_src, &chk_cfg, &chk_src);                                          // | || [B.2.2] IF_RS2  ||
  omnicode_chassis_probe_t ch;                                                                                       // | || [B.2.2] IF_CH   ||
  const omnicode_cap_isa_profile_row_t *row;                                                                         // | || [B.2.2] IF_ROW  ||
  omnicode_cap_probe_source_t comb_src;                                                                              // | || [B.2.2] IF_CS   ||
  enum omnicode_cap_probe_status base_st;                                                                            // | || [B.2.2] IF_BST  ||
  if (cfg_st == OMNI_CAP_PROBE_HALT) {                                                                               // | || [B.2.2] IF_HLT  ||
    return OMNI_CAP_PROBE_HALT;                                                                                      // | || [B.2.2] IF_RHL  ||
  }                                                                                                                  // | || [B.2.2] IF_EHL  ||
  if (!omni_cap_mask48_is_clean(live_probed_mask)) {                                                                 // | || [B.2.2] IF_H16  ||
    return OMNI_CAP_PROBE_HALT;                                                                                      // | || [B.2.2] IF_RH2  ||
  }                                                                                                                  // | || [B.2.2] IF_E16  ||
  if (headroom_pct > (uint8_t)OMNI_CAP_PROBE_HEADROOM_MAX_PCT) {                                                     // | || [B.2.2] IF_THI  ||
    return OMNI_CAP_PROBE_ROLLBACK;                                                                                  // | || [B.2.2] IF_RHI  ||
  }                                                                                                                  // | || [B.2.2] IF_EHI  ||
  if (headroom_pct < (uint8_t)OMNI_CAP_PROBE_HEADROOM_MIN_PCT) {                                                     // | || [B.2.2] IF_TH1  ||
    return OMNI_CAP_PROBE_HALT;                                                                                      // | || [B.2.2] IF_RTH  ||
  }                                                                                                                  // | || [B.2.2] IF_ETH  ||
  if ((cfg_st == OMNI_CAP_PROBE_ROLLBACK) || !omni_cap_probe_table_is_valid(tbl)                                     // | || [B.2.2] IF_RB1  ||
      || (out_body == OMNI_NULL)) {                                                                                  // | || [B.2.2] IF_RB2  ||
    return OMNI_CAP_PROBE_ROLLBACK;                                                                                  // | || [B.2.2] IF_RRB  ||
  }                                                                                                                  // | || [B.2.2] IF_ERB  ||
  ch = (chassis != OMNI_NULL) ? *chassis : omni_chassis_probe_compile_time();                                        // | || [B.2.2] IF_GCH  ||
  if (!omni_cap_probe_arch_is_valid(ch.arch_id)) {                                                                   // | || [B.2.2] IF_BAR  ||
    return OMNI_CAP_PROBE_ROLLBACK;                                                                                  // | || [B.2.2] IF_RBA  ||
  }                                                                                                                  // | || [B.2.2] IF_EBA  ||
  row = &tbl->rows[omni_index_nospec((size_t)ch.arch_id, (size_t)OMNI_CAP_ISA_PROFILE_COUNT)];                       // | || [B.2.2] IF_NS   ||
  comb_src = (omnicode_cap_probe_source_t)(((unsigned)tbl->source) | ((unsigned)chk_src));                           // | || [B.2.2] IF_CMB  ||
  base_st = cfg_st;                                                                                                  // | || [B.2.2] IF_BS0  ||
  if (omni_cap_probe_source_is_fallback((omnicode_cap_probe_source_t)tbl->source)                                    // | || [B.2.2] IF_FB1  ||
      || omni_cap_probe_source_has_config(comb_src)) {                                                               // | || [B.2.2] IF_FB2  ||
    base_st = omni_cap_probe_t4_meet(base_st, OMNI_CAP_PROBE_AWAIT);                                                 // | || [B.2.2] IF_FBA  ||
  }                                                                                                                  // | || [B.2.2] IF_EFB  ||
  return omni_cap_probe_synthesize_resolved_(                                                                        // | || [B.2.2] IF_GO1  ||
      &ch, row->baseline_mask48, live_probed_mask, bus_ready_mask64, headroom_pct, total_ram_mib,                    // | || [B.2.2] IF_GO2  ||
      total_vram_mib, view_cols, view_rows, &chk_cfg, comb_src, base_st, out_body, out_src);                       // ==| || [B.2.2] IF_GO3  ||
}                                                                                                                    // | || [B.2.2] END_IFT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Atomic 6-CSR Floor 3 RegBank Binder & 8B Floor 4B Handoff Export | Z=0 CSR_HANDOFF ]----------+ || [B.3] CSR_HND   ||
// || | DOC: WHAT - Packs @-10..-13 telemetry words, binds RegBank atomically, attests 128B body & exports LE8 handoff. | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces supervisor-only CSR mutation, @-7 8B alignment, zero half-writes & clean hi16==0 handoffs. | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 stages all CSR writes on a stack RegBank copy before committing; B.3.2 exports 8B @+24 word.  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Extended CSR Telemetry Packers & Atomic Supervisor Floor 3 RegBank Binder ]-----------------------  | || [B.3.1] CSR_OPS ||
/** @brief Pack 64-bit @-11 (those/vector) telemetry word from coherent 128B BodyCapabilities. */                    // | || [B.3.1] DOC_PKV ||
OMNI_NODISCARD static inline uint64_t omni_cap_probe_pack_vector_csr(                                                // | || [B.3.1] FN_PKV1 ||
    const omnicode_body_capabilities_t *body                                                                         // | || [B.3.1] FN_PKV2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_PKV3 ||
  uint64_t w;                                                                                                        // | || [B.3.1] PV_W    ||
  if (!omni_cap_probe_body_is_coherent(body)) {                                                                      // | || [B.3.1] PV_BAD  ||
    return OMNI_CAP_PROBE_ZERO_U64;                                                                                  // | || [B.3.1] PV_R0   ||
  }                                                                                                                  // | || [B.3.1] PV_EBD  ||
  w = (uint64_t)omni_cap_max_simd_bytes_for_mask(body->caps.effective_mask48);                                       // | || [B.3.1] PV_B0   ||
  w |= ((uint64_t)body->envelope.simd_max_bytes) << OMNI_CAP_PROBE_CSR_SHIFT_8;                                      // | || [B.3.1] PV_B1   ||
  w |= ((uint64_t)body->os_vec_save_ok) << OMNI_CAP_PROBE_CSR_SHIFT_16;                                              // | || [B.3.1] PV_B2   ||
  w |= ((uint64_t)omni_cap_extract_domain_byte(                                                                      // | || [B.3.1] PV_B3A  ||
           body->caps.effective_mask48, (uint8_t)OMNI_CAP_DOMAIN_SIMD_VECTOR))                                       // | || [B.3.1] PV_B3B  ||
      << OMNI_CAP_PROBE_CSR_SHIFT_24;                                                                                // | || [B.3.1] PV_B3C  ||
  w |= ((uint64_t)body->isa_profile_id) << OMNI_CAP_PROBE_CSR_SHIFT_32;                                              // | || [B.3.1] PV_B4   ||
  return w;                                                                                                        // ==| || [B.3.1] PV_RET  ||
}                                                                                                                    // | || [B.3.1] END_PKV ||
/** @brief Pack 64-bit @-12 (these/surface) telemetry word (VRAM, reserve, surfaces & FaithNet). */                  // | || [B.3.1] DOC_PKS ||
OMNI_NODISCARD static inline uint64_t omni_cap_probe_pack_surface_csr(                                               // | || [B.3.1] FN_PKS1 ||
    const omnicode_body_capabilities_t *body                                                                         // | || [B.3.1] FN_PKS2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_PKS3 ||
  uint64_t w;                                                                                                        // | || [B.3.1] PS_W    ||
  if (!omni_cap_probe_body_is_coherent(body)) {                                                                      // | || [B.3.1] PS_BAD  ||
    return OMNI_CAP_PROBE_ZERO_U64;                                                                                  // | || [B.3.1] PS_R0   ||
  }                                                                                                                  // | || [B.3.1] PS_EBD  ||
  w = (uint64_t)body->bus.usable_vram_mib;                                                                           // | || [B.3.1] PS_B0   ||
  w |= ((uint64_t)body->envelope.vram_reserve_mib) << OMNI_CAP_PROBE_CSR_SHIFT_32;                                   // | || [B.3.1] PS_B1   ||
  w |= ((uint64_t)body->bus.surface_mask) << OMNI_CAP_PROBE_CSR_SHIFT_48;                                            // | || [B.3.1] PS_B2   ||
  w |= ((uint64_t)body->bus.faithnet_max_rung) << OMNI_CAP_PROBE_CSR_SHIFT_56;                                       // | || [B.3.1] PS_B3   ||
  return w;                                                                                                        // ==| || [B.3.1] PS_RET  ||
}                                                                                                                    // | || [B.3.1] END_PKS ||
/** @brief Pack 64-bit @-13 (us/power) telemetry word (RAM, reserve, headroom % & active tier). */                   // | || [B.3.1] DOC_PKP ||
OMNI_NODISCARD static inline uint64_t omni_cap_probe_pack_power_csr(                                                 // | || [B.3.1] FN_PKP1 ||
    const omnicode_body_capabilities_t *body                                                                         // | || [B.3.1] FN_PKP2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_PKP3 ||
  uint64_t w;                                                                                                        // | || [B.3.1] PP_W    ||
  if (!omni_cap_probe_body_is_coherent(body)) {                                                                      // | || [B.3.1] PP_BAD  ||
    return OMNI_CAP_PROBE_ZERO_U64;                                                                                  // | || [B.3.1] PP_R0   ||
  }                                                                                                                  // | || [B.3.1] PP_EBD  ||
  w = (uint64_t)body->bus.usable_ram_mib;                                                                            // | || [B.3.1] PP_B0   ||
  w |= ((uint64_t)body->envelope.ram_reserve_mib) << OMNI_CAP_PROBE_CSR_SHIFT_32;                                    // | || [B.3.1] PP_B1   ||
  w |= ((uint64_t)body->envelope.thermal_headroom_pct) << OMNI_CAP_PROBE_CSR_SHIFT_48;                               // | || [B.3.1] PP_B2   ||
  w |= ((uint64_t)body->active_tier) << OMNI_CAP_PROBE_CSR_SHIFT_56;                                                 // | || [B.3.1] PP_B3   ||
  return w;                                                                                                        // ==| || [B.3.1] PP_RET  ||
}                                                                                                                    // | || [B.3.1] END_PKP ||
/** @brief Pack extended DMA/IOMMU/sector CSR word for supervisor slot @-10. */                                      // | || [B.3.1] DOC_PKD ||
OMNI_NODISCARD static inline uint64_t omni_cap_probe_pack_dma_csr(                                                   // | || [B.3.1] FN_PKD1 ||
    const omnicode_body_capabilities_t *body                                                                         // | || [B.3.1] FN_PKD2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_PKD3 ||
  uint64_t w;                                                                                                        // | || [B.3.1] PD_W    ||
  if (!omni_cap_probe_body_is_coherent(body)) {                                                                      // | || [B.3.1] PD_BAD  ||
    return OMNI_CAP_PROBE_ZERO_U64;                                                                                  // | || [B.3.1] PD_R0   ||
  }                                                                                                                  // | || [B.3.1] PD_EBD  ||
  w = body->bus.ext_ready_mask64 & (uint64_t)OMNI_HAL_EXT_KNOWN_MASK64;                                              // | || [B.3.1] PD_B0   ||
  if (omni_hal_bus_has_ext_cap(&body->bus, (uint64_t)OMNI_HAL_EXT_DMA)) {                                            // | || [B.3.1] PD_DMA1 ||
    w |= ((uint64_t)1U) << OMNI_CAP_PROBE_CSR_SHIFT_8;                                                               // | || [B.3.1] PD_DMA2 ||
  }                                                                                                                  // | || [B.3.1] PD_DMAE ||
  if (omni_hal_bus_has_ext_cap(&body->bus, (uint64_t)OMNI_HAL_EXT_IOMMU)) {                                          // | || [B.3.1] PD_IOM1 ||
    w |= ((uint64_t)1U) << OMNI_CAP_PROBE_CSR_SHIFT_9;                                                               // | || [B.3.1] PD_IOM2 ||
  }                                                                                                                  // | || [B.3.1] PD_IOME ||
  w |= ((uint64_t)body->bus.sector_bytes) << OMNI_CAP_PROBE_CSR_SHIFT_16;                                            // | || [B.3.1] PD_B1   ||
  w |= ((uint64_t)body->active_tier) << OMNI_CAP_PROBE_CSR_SHIFT_56;                                                 // | || [B.3.1] PD_B2   ||
  return w;                                                                                                        // ==| || [B.3.1] PD_RET  ||
}                                                                                                                    // | || [B.3.1] END_PKD ||
/** @brief Atomically bind @-8/@-7 (+ optional @-10..-13) into Floor 3 RegBank (zero partial). */                    // | || [B.3.1] DOC_BND ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status omni_cap_probe_bind_regbank(                             // | || [B.3.1] FN_BND1 ||
    omnicode_body_capabilities_t *body,                                                                              // | || [B.3.1] FN_BND2 ||
    omnicode_regbank_t *bank,                                                                                        // | || [B.3.1] FN_BND3 ||
    uint64_t bus_sram_addr,                                                                                          // | || [B.3.1] FN_BND4 ||
    uint8_t priv_mode,                                                                                               // | || [B.3.1] FN_BND5 ||
    const omnicode_cap_probe_cfg_t *cfg                                                                              // | || [B.3.1] FN_BND6 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_BND7 ||
  omnicode_cap_probe_cfg_t res_cfg = OMNI_CAP_PROBE_DEFAULT_CFG;                                                     // | || [B.3.1] BN_CFG  ||
  omnicode_cap_probe_source_t res_src = OMNI_CAP_PROBE_SRC_FALLBACK;                                                 // | || [B.3.1] BN_SRC  ||
  const enum omnicode_cap_probe_status cfg_st =                                                                      // | || [B.3.1] BN_RS1  ||
      omni_cap_probe_resolve_cfg(cfg, &res_cfg, &res_src);                                                           // | || [B.3.1] BN_RS2  ||
  omnicode_reg_bank_cfg_t rb_cfg = OMNI_REG_BANK_FALLBACK_CFG;                                                       // | || [B.3.1] BN_RBC  ||
  omnicode_regbank_t staged;                                                                                         // | || [B.3.1] BN_STG  ||
  uint8_t bind_mask = (uint8_t)OMNI_CAP_CSR_BIND_CORE;                                                               // | || [B.3.1] BN_MSK  ||
  enum omnicode_cap_probe_status out_st = cfg_st;                                                                    // | || [B.3.1] BN_OST  ||
  if (cfg_st == OMNI_CAP_PROBE_HALT) {                                                                               // | || [B.3.1] BN_HLT  ||
    return OMNI_CAP_PROBE_HALT;                                                                                      // | || [B.3.1] BN_RHL  ||
  }                                                                                                                  // | || [B.3.1] BN_EHL  ||
  if ((body != OMNI_NULL)                                                                                            // | || [B.3.1] BN_H16A ||
      && (!omni_cap_mask48_is_clean(body->caps.effective_mask48)                                                     // | || [B.3.1] BN_H16B ||
          || !omni_cap_mask48_is_clean(body->handoff_cap_word64))) {                                                 // | || [B.3.1] BN_H16C ||
    return OMNI_CAP_PROBE_HALT;                                                                                      // | || [B.3.1] BN_RH2  ||
  }                                                                                                                  // | || [B.3.1] BN_EH16 ||
  if ((cfg_st == OMNI_CAP_PROBE_ROLLBACK) || (body == OMNI_NULL) || (bank == OMNI_NULL)                              // | || [B.3.1] BN_RB1  ||
      || !omni_cap_probe_body_is_coherent(body)                                                                      // | || [B.3.1] BN_RB2  ||
      || (priv_mode != (uint8_t)OMNI_REG_PRIV_SUPERVISOR)                                                            // | || [B.3.1] BN_PRV  ||
      || (bus_sram_addr == OMNI_CAP_PROBE_ZERO_U64)) {                                                               // | || [B.3.1] BN_NUL  ||
    return OMNI_CAP_PROBE_ROLLBACK;                                                                                  // | || [B.3.1] BN_RRB  ||
  }                                                                                                                  // | || [B.3.1] BN_ERB  ||
  if ((res_cfg.strict_csr_bind != OMNI_CAP_PROBE_ZERO_U8)                                                            // | || [B.3.1] BN_AL1  ||
      && !omni_cap_bus_ptr_is_aligned(bus_sram_addr)) {                                                              // | || [B.3.1] BN_AL2  ||
    return OMNI_CAP_PROBE_ROLLBACK;                                                                                  // | || [B.3.1] BN_RAL  ||
  }                                                                                                                  // | || [B.3.1] BN_EAL  ||
  if (res_cfg.strict_csr_bind == OMNI_CAP_PROBE_ZERO_U8) {                                                           // | || [B.3.1] BN_RLX  ||
    rb_cfg.enforce_option4 = OMNI_CAP_PROBE_ZERO_U8;                                                                 // | || [B.3.1] BN_RL0  ||
    out_st = omni_cap_probe_t4_meet(out_st, OMNI_CAP_PROBE_AWAIT);                                                   // | || [B.3.1] BN_RLA  ||
  }                                                                                                                  // | || [B.3.1] BN_ERL  ||
  staged = *bank;                                                                                                    // | || [B.3.1] BN_CPY  ||
  if ((omni_regbank_write_checked(                                                                                   // | || [B.3.1] BN_W8A  ||
           &staged, (int8_t)OMNI_CAP_PROBE_CSR_RIGHTS_SLOT, body->caps.effective_mask48,                             // | || [B.3.1] BN_W8B  ||
           priv_mode, &rb_cfg) < OMNI_REG_BANK_AWAIT)                                                                // | || [B.3.1] BN_W8C  ||
      || (omni_regbank_write_checked(                                                                                // | || [B.3.1] BN_W7A  ||
              &staged, (int8_t)OMNI_CAP_PROBE_CSR_BUS_SLOT, bus_sram_addr,                                           // | || [B.3.1] BN_W7B  ||
              priv_mode, &rb_cfg) < OMNI_REG_BANK_AWAIT)) {                                                          // | || [B.3.1] BN_W7C  ||
    return OMNI_CAP_PROBE_ROLLBACK;                                                                                  // | || [B.3.1] BN_RWC  ||
  }                                                                                                                  // | || [B.3.1] BN_EWC  ||
  if (res_cfg.bind_ext_csrs != OMNI_CAP_PROBE_ZERO_U8) {                                                             // | || [B.3.1] BN_EXT  ||
    if ((omni_regbank_write_checked(                                                                                 // | || [B.3.1] BN_W10A ||
             &staged, (int8_t)OMNI_CAP_PROBE_CSR_DMA_SLOT,                                                           // | || [B.3.1] BN_W10B ||
             omni_cap_probe_pack_dma_csr(body), priv_mode, &rb_cfg) < OMNI_REG_BANK_AWAIT)                           // | || [B.3.1] BN_W10C ||
        || (omni_regbank_write_checked(                                                                              // | || [B.3.1] BN_W11A ||
                &staged, (int8_t)OMNI_CAP_PROBE_CSR_VECTOR_SLOT,                                                     // | || [B.3.1] BN_W11B ||
                omni_cap_probe_pack_vector_csr(body), priv_mode, &rb_cfg) < OMNI_REG_BANK_AWAIT)                     // | || [B.3.1] BN_W11C ||
        || (omni_regbank_write_checked(                                                                              // | || [B.3.1] BN_W12A ||
                &staged, (int8_t)OMNI_CAP_PROBE_CSR_SURFACE_SLOT,                                                    // | || [B.3.1] BN_W12B ||
                omni_cap_probe_pack_surface_csr(body), priv_mode, &rb_cfg) < OMNI_REG_BANK_AWAIT)                    // | || [B.3.1] BN_W12C ||
        || (omni_regbank_write_checked(                                                                              // | || [B.3.1] BN_W13A ||
                &staged, (int8_t)OMNI_CAP_PROBE_CSR_POWER_SLOT,                                                      // | || [B.3.1] BN_W13B ||
                omni_cap_probe_pack_power_csr(body), priv_mode, &rb_cfg) < OMNI_REG_BANK_AWAIT)) {                   // | || [B.3.1] BN_W13C ||
      return OMNI_CAP_PROBE_ROLLBACK;                                                                                // | || [B.3.1] BN_RWE  ||
    }                                                                                                                // | || [B.3.1] BN_EWE  ||
    bind_mask = (uint8_t)OMNI_CAP_CSR_BIND_FULL;                                                                     // | || [B.3.1] BN_M3F  ||
  } else {                                                                                                           // | || [B.3.1] BN_ELX  ||
    out_st = omni_cap_probe_t4_meet(out_st, OMNI_CAP_PROBE_AWAIT);                                                   // | || [B.3.1] BN_MEA  ||
  }                                                                                                                  // | || [B.3.1] BN_EEX  ||
  *bank = staged;                                                                                                    // | || [B.3.1] BN_CM1  ||
  body->csr_bind_mask = bind_mask;                                                                                   // | || [B.3.1] BN_CM2  ||
  if (body->synthesis_t4 == (int8_t)OMNI_CAP_PROBE_AWAIT) {                                                          // | || [B.3.1] BN_SA1  ||
    out_st = omni_cap_probe_t4_meet(out_st, OMNI_CAP_PROBE_AWAIT);                                                   // | || [B.3.1] BN_SA2  ||
  }                                                                                                                  // | || [B.3.1] BN_ESA  ||
  return out_st;                                                                                                   // ==| || [B.3.1] BN_RET  ||
}                                                                                                                    // | || [B.3.1] END_BND ||
/** @brief Atomically bind capability CSRs into a 256B cache-isolated omnicode_aligned_regbank_t. */                 // | || [B.3.1] DOC_ABN ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status omni_cap_probe_bind_aligned_regbank(                     // | || [B.3.1] FN_ABN1 ||
    omnicode_body_capabilities_t *body,                                                                              // | || [B.3.1] FN_ABN2 ||
    omnicode_aligned_regbank_t *abank,                                                                               // | || [B.3.1] FN_ABN3 ||
    uint64_t bus_sram_addr,                                                                                          // | || [B.3.1] FN_ABN4 ||
    uint8_t priv_mode,                                                                                               // | || [B.3.1] FN_ABN5 ||
    const omnicode_cap_probe_cfg_t *cfg                                                                              // | || [B.3.1] FN_ABN6 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_ABN7 ||
  if (abank == OMNI_NULL) {                                                                                          // | || [B.3.1] AB_NUL  ||
    return omni_cap_probe_bind_regbank(                                                                              // | || [B.3.1] AB_DL1  ||
        body, (omnicode_regbank_t *)OMNI_NULL, bus_sram_addr, priv_mode, cfg);                                       // | || [B.3.1] AB_DL2  ||
  }                                                                                                                  // | || [B.3.1] AB_ENL  ||
  return omni_cap_probe_bind_regbank(body, &abank->bank, bus_sram_addr, priv_mode, cfg);                           // ==| || [B.3.1] AB_RET  ||
}                                                                                                                    // | || [B.3.1] END_ABN ||
// || | ---[ B.3.2: Floor 4B OMNI05LM Offset +24 Clean 8-Byte Boot-Handoff Capability Word Export ]------------------   | || [B.3.2] HANDOFF ||
/** @brief Export clean 8B Floor 4B OMNI05LM offset +24 capability word (HALT beats NULL sink). */                   // | || [B.3.2] DOC_HND ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status omni_cap_probe_export_handoff_word64(                    // | || [B.3.2] FN_HND1 ||
    const omnicode_body_capabilities_t *body,                                                                        // | || [B.3.2] FN_HND2 ||
    uint64_t *OMNI_RESTRICT out_word64                                                                               // | || [B.3.2] FN_HND3 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_HND4 ||
  if ((body != OMNI_NULL)                                                                                            // | || [B.3.2] HN_H16A ||
      && (!omni_cap_mask48_is_clean(body->handoff_cap_word64)                                                        // | || [B.3.2] HN_H16B ||
          || !omni_cap_mask48_is_clean(body->caps.effective_mask48))) {                                              // | || [B.3.2] HN_H16C ||
    return OMNI_CAP_PROBE_HALT;                                                                                      // | || [B.3.2] HN_RHL  ||
  }                                                                                                                  // | || [B.3.2] HN_EH16 ||
  if ((body == OMNI_NULL) || (out_word64 == OMNI_NULL) || !omni_cap_probe_body_is_coherent(body)) {                  // | || [B.3.2] HN_RBK  ||
    return OMNI_CAP_PROBE_ROLLBACK;                                                                                  // | || [B.3.2] HN_RRB  ||
  }                                                                                                                  // | || [B.3.2] HN_ERB  ||
  *out_word64 = body->handoff_cap_word64;                                                                            // | || [B.3.2] HN_WRT  ||
  return (body->synthesis_t4 == (int8_t)OMNI_CAP_PROBE_PROCEED)                                                      // | || [B.3.2] HN_RT1  ||
      ? OMNI_CAP_PROBE_PROCEED : OMNI_CAP_PROBE_AWAIT;                                                             // ==| || [B.3.2] HN_RT2  ||
}                                                                                                                    // | || [B.3.2] END_HND ||
/** @brief Canonical LE FNV-1a-64 + CRC32C attestation over a coherent 128B BodyCapabilities. */                     // | || [B.3.2] DOC_BAT ||
OMNI_NODISCARD static inline bool omni_cap_probe_body_attest(                                                        // | || [B.3.2] FN_BAT1 ||
    const omnicode_body_capabilities_t *body,                                                                        // | || [B.3.2] FN_BAT2 ||
    uint64_t *OMNI_RESTRICT out_fnv64,                                                                               // | || [B.3.2] FN_BAT3 ||
    uint32_t *OMNI_RESTRICT out_crc32c                                                                               // | || [B.3.2] FN_BAT4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_BAT5 ||
  uint64_t bus_fnv = OMNI_CAP_PROBE_ZERO_U64;                                                                        // | || [B.3.2] BA_BFN  ||
  uint32_t bus_crc = (uint32_t)0U;                                                                                   // | || [B.3.2] BA_BCR  ||
  uint8_t tail[OMNI_HAL_BUS_DESC_BYTES];                                                                             // | || [B.3.2] BA_TL   ||
  size_t pos = (size_t)0U;                                                                                           // | || [B.3.2] BA_POS  ||
  if (!omni_cap_probe_body_is_coherent(body)                                                                         // | || [B.3.2] BA_BD1  ||
      || ((out_fnv64 == OMNI_NULL) && (out_crc32c == OMNI_NULL))) {                                                  // | || [B.3.2] BA_BD2  ||
    return false;                                                                                                    // | || [B.3.2] BA_RF   ||
  }                                                                                                                  // | || [B.3.2] BA_EBD  ||
  if (!omni_cap_bus_attest(&body->bus, &bus_fnv, &bus_crc)) { return false; }                                        // | || [B.3.2] BA_BUS  ||
  omni_zero_bytes(tail, sizeof(tail));                                                                               // | || [B.3.2] BA_ZRO  ||
  omni_store_le64_unaligned(&tail[pos], body->caps.compiled_mask48);                                                 // | || [B.3.2] BA_W00  ||
  pos += sizeof(body->caps.compiled_mask48);                                                                         // | || [B.3.2] BA_P00  ||
  omni_store_le64_unaligned(&tail[pos], body->caps.probed_mask48);                                                   // | || [B.3.2] BA_W08  ||
  pos += sizeof(body->caps.probed_mask48);                                                                           // | || [B.3.2] BA_P08  ||
  omni_store_le64_unaligned(&tail[pos], body->caps.effective_mask48);                                                // | || [B.3.2] BA_W16  ||
  pos += sizeof(body->caps.effective_mask48);                                                                        // | || [B.3.2] BA_P16  ||
  omni_store_le64_unaligned(&tail[pos], body->handoff_cap_word64);                                                   // | || [B.3.2] BA_W24  ||
  pos += sizeof(body->handoff_cap_word64);                                                                           // | || [B.3.2] BA_P24  ||
  tail[pos++] = body->chassis.arch_id;                                                                               // | || [B.3.2] BA_W32  ||
  tail[pos++] = body->chassis.plat_id;                                                                               // | || [B.3.2] BA_W33  ||
  tail[pos++] = body->chassis.ptr_bits;                                                                              // | || [B.3.2] BA_W34  ||
  tail[pos++] = body->chassis.endian_little;                                                                         // | || [B.3.2] BA_W35  ||
  tail[pos++] = body->chassis.c_std_tier;                                                                            // | || [B.3.2] BA_W36  ||
  tail[pos++] = body->chassis.cxx_std_tier;                                                                          // | || [B.3.2] BA_W37  ||
  tail[pos++] = body->chassis.hosted_env;                                                                            // | || [B.3.2] BA_W38  ||
  tail[pos++] = body->chassis.default_tier;                                                                          // | || [B.3.2] BA_W39  ||
  omni_store_le16_unaligned(&tail[pos], body->chassis.view_cols_min);                                                // | || [B.3.2] BA_W40  ||
  pos += sizeof(body->chassis.view_cols_min);                                                                        // | || [B.3.2] BA_P40  ||
  omni_store_le16_unaligned(&tail[pos], body->chassis.view_cols_max);                                                // | || [B.3.2] BA_W42  ||
  pos += sizeof(body->chassis.view_cols_max);                                                                        // | || [B.3.2] BA_P42  ||
  tail[pos++] = body->envelope.tier_code;                                                                            // | || [B.3.2] BA_W40  ||
  tail[pos++] = body->envelope.thermal_headroom_pct;                                                                 // | || [B.3.2] BA_W41  ||
  tail[pos++] = body->envelope.thermal_floor_pct;                                                                    // | || [B.3.2] BA_W42  ||
  tail[pos++] = body->envelope.simd_max_bytes;                                                                       // | || [B.3.2] BA_W43  ||
  omni_store_le16_unaligned(&tail[pos], body->envelope.ram_reserve_mib);                                             // | || [B.3.2] BA_W44  ||
  pos += sizeof(body->envelope.ram_reserve_mib);                                                                     // | || [B.3.2] BA_P44  ||
  omni_store_le16_unaligned(&tail[pos], body->envelope.vram_reserve_mib);                                            // | || [B.3.2] BA_W46  ||
  pos += sizeof(body->envelope.vram_reserve_mib);                                                                    // | || [B.3.2] BA_P46  ||
  omni_store_le16_unaligned(&tail[pos], body->interface_rev);                                                        // | || [B.3.2] BA_W48  ||
  pos += sizeof(body->interface_rev);                                                                                // | || [B.3.2] BA_P48  ||
  tail[pos++] = body->active_tier;                                                                                   // | || [B.3.2] BA_W50  ||
  tail[pos++] = body->isa_profile_id;                                                                                // | || [B.3.2] BA_W51  ||
  tail[pos++] = body->os_vec_save_ok;                                                                                // | || [B.3.2] BA_W52  ||
  tail[pos++] = body->csr_bind_mask;                                                                                 // | || [B.3.2] BA_W53  ||
  tail[pos++] = body->source;                                                                                        // | || [B.3.2] BA_W54  ||
  tail[pos++] = (uint8_t)body->synthesis_t4;                                                                         // | || [B.3.2] BA_W55  ||
  if (out_fnv64 != OMNI_NULL) {                                                                                      // | || [B.3.2] BA_FN1  ||
    uint64_t h = omni_fnv1a64_u64_le(omni_fnv1a64_init(), bus_fnv);                                                  // | || [B.3.2] BA_FN2  ||
    *out_fnv64 = omni_fnv1a64_update(h, tail, sizeof(tail));                                                         // | || [B.3.2] BA_FN3  ||
  }                                                                                                                  // | || [B.3.2] BA_EFN  ||
  if (out_crc32c != OMNI_NULL) {                                                                                     // | || [B.3.2] BA_CR1  ||
    *out_crc32c = omni_crc32c_update(bus_crc, tail, sizeof(tail));                                                   // | || [B.3.2] BA_CR2  ||
  }                                                                                                                  // | || [B.3.2] BA_ECR  ||
  return true;                                                                                                     // ==| || [B.3.2] BA_RET  ||
}                                                                                                                    // | || [B.3.2] END_BAT ||
/** @brief Export Floor 4B OMNI05LM @+24 handoff word as LE8 bytes & fold optional FNV-64. */                        // | || [B.3.2] DOC_HLE ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status omni_cap_probe_export_handoff_le8(                       // | || [B.3.2] FN_HLE1 ||
    const omnicode_body_capabilities_t *body,                                                                        // | || [B.3.2] FN_HLE2 ||
    uint8_t out_le8[OMNI_CAP_HANDOFF_EXPORT_BYTES],                                                                  // | || [B.3.2] FN_HLE3 ||
    uint64_t *OMNI_RESTRICT inout_fnv64                                                                              // | || [B.3.2] FN_HLE4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_HLE5 ||
  uint64_t w = OMNI_CAP_PROBE_ZERO_U64;                                                                              // | || [B.3.2] HL_W    ||
  enum omnicode_cap_probe_status st;                                                                                 // | || [B.3.2] HL_ST   ||
  if ((body != OMNI_NULL)                                                                                            // | || [B.3.2] HL_H16A ||
      && (!omni_cap_mask48_is_clean(body->handoff_cap_word64)                                                        // | || [B.3.2] HL_H16B ||
          || !omni_cap_mask48_is_clean(body->caps.effective_mask48))) {                                              // | || [B.3.2] HL_H16C ||
    return OMNI_CAP_PROBE_HALT;                                                                                      // | || [B.3.2] HL_RHL  ||
  }                                                                                                                  // | || [B.3.2] HL_EH16 ||
  if (out_le8 == OMNI_NULL) { return OMNI_CAP_PROBE_ROLLBACK; }                                                      // | || [B.3.2] HL_RNL  ||
  st = omni_cap_probe_export_handoff_word64(body, &w);                                                               // | || [B.3.2] HL_EXP  ||
  if (st < OMNI_CAP_PROBE_AWAIT) { return st; }                                                                      // | || [B.3.2] HL_ERR  ||
  omni_store_le64_unaligned(out_le8, w);                                                                             // | || [B.3.2] HL_STR  ||
  if (inout_fnv64 != OMNI_NULL) {                                                                                    // | || [B.3.2] HL_FN1  ||
    const size_t n8 = (size_t)OMNI_CAP_HANDOFF_EXPORT_BYTES;                                                         // | || [B.3.2] HL_N8   ||
    *inout_fnv64 = omni_fnv1a64_update(*inout_fnv64, out_le8, n8);                                                   // | || [B.3.2] HL_FN2  ||
  }                                                                                                                  // | || [B.3.2] HL_EFN  ||
  return st;                                                                                                       // ==| || [B.3.2] HL_RET  ||
}                                                                                                                    // | || [B.3.2] END_HLE ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Assembles the host CPU baseline, active heat/memory limits, and peripheral bus state   : || [B.4] HUMAN     ||
// ||   :   into one 128-byte body snapshot, then binds the supervisor register slots and boot handoff word cleanly.    : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Three freestanding subsystems (B.1 7-ISA LUT/policy/DAR, B.2 128B body  : || [B.4] ENGINE    ||
// ||   :   synthesis & 120B table hydration, B.3 atomic 6-CSR RegBank bind & 8B handoff) with zero heap & no half-rw.  : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | archetype=operational | subsystems=3 | zero_heap=true | omni_null=true        : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V&V] T4 STATE MACHINE | AUDIT --> CLOSING | Leaf 3 128B Body & CSR Bench  | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: Floor 4A Leaf 3 4x4 Proof Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 INDEX ]---+ || [A.0] QA_INDEX  ||
// || | - [class]  c_header : Freestanding [CAPABILITIES] 4x4 bench (128B body, 7 ISAs, 6-CSR bind & 8B handoff).       | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   Always Pass  : 11 static asserts (128B/offsets/12B/16B/120B/20B, 6 CSRs, 0x0F) & sec1().  | || [A.0] STEP_1    ||
// || | - [A.2]    [VALIDATE] Never Fail   : Adversarial void/lock/hi16/<5% heat/guest CSR/@-7 align & canary checks.   | || [A.0] STEP_2    ||
// || | - [A.3]    [ASSERT]   Live Triad   : 4-Signal Quad triad_gate_core_ & public triad_gate over policy corridor.   | || [A.0] STEP_3    ||
// || | - [A.4]    [EMERGE]   1-Layer Up   : Inspiron 16 synthesis, 6-CSR bind, 8B handoff, table & DAR_MAP 0x0417..1E. | || [A.0] STEP_4    ||
// || | - [A.5]    [PROOF]    Proof Sheet  : Twin-Rail transducers, O(frontier) 3-leaf check & composite audit_verdict. | || [A.0] STEP_5    ||
// || | - [A.6]    [WHY]      WHY/Contract : Z=-1 dual WHY & honest @audit_contract (static_asserts=11, subsystems=3).  | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (10 Static Asserts & Layout/ISA Calipers) | Z=0 ALWAYS_PASS ]---------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Pins 128B body & all offsets, 12B/16B/120B/20B PODs, 7 ISAs, 6 CSR slots, 8B handoff & 0x0F baton.  | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Catches struct padding, CSR slot drift, or ISA table mismatch at compile time before runtime.       | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 fires 10 OMNI_STATIC_ASSERT pins; A.1.2 runs omni_cap_probe_sec1_always_pass(bool).           | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all 10 pins & 7 ISAs ok | 0:AWAIT -D inject | -1:ROLLBACK skew | NULL:HALT breach.          | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Ten Compile-Time Static ABI, Byte-Offset, CSR Slot & Baton Asserts ]------------------------------- | || [A.1.1] ASSERTS ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA1_OP  ||
    (sizeof(omnicode_body_capabilities_t) == (size_t)OMNI_BODY_CAPABILITIES_BYTES)                                   // | || [A.1.1] SA1_C1  ||
        && (OMNI_ALIGNOF(omnicode_body_capabilities_t)                                                               // | || [A.1.1] SA1_C2A ||
            == (size_t)OMNI_BODY_CAPABILITIES_ALIGN_BYTES)                                                           // | || [A.1.1] SA1_C2B ||
        && ((sizeof(omnicode_aligned_regbank_t)                                                                      // | || [A.1.1] SA1_C3A ||
             + (size_t)OMNI_CAP_HANDOFF_SECTOR_SLICE_BYTES                                                           // | || [A.1.1] SA1_C3B ||
             + sizeof(omnicode_hal_bus_descriptor_t)                                                                 // | || [A.1.1] SA1_C3C ||
             + sizeof(omnicode_body_capabilities_t)) == (size_t)OMNI_SECTOR_SIZE_BYTES),                             // | || [A.1.1] SA1_C3D ||
    cap_probe_body_size_128b_align8_pin,                                                                             // | || [A.1.1] SA1_NM  ||
    "BodyCapabilities must be 128B align-8 and zero-page 256+64+64+128 must equal 512B");                            // | || [A.1.1] SA1_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA2_OP  ||
    (offsetof(omnicode_body_capabilities_t, bus) == (size_t)0U)                                                      // | || [A.1.1] SA2_C1  ||
        && (offsetof(omnicode_body_capabilities_t, caps) == (size_t)64U)                                             // | || [A.1.1] SA2_C2  ||
        && (offsetof(omnicode_body_capabilities_t, handoff_cap_word64) == (size_t)88U)                               // | || [A.1.1] SA2_C3  ||
        && (offsetof(omnicode_body_capabilities_t, chassis) == (size_t)96U)                                          // | || [A.1.1] SA2_C4  ||
        && (offsetof(omnicode_body_capabilities_t, envelope) == (size_t)108U)                                        // | || [A.1.1] SA2_C5  ||
        && (offsetof(omnicode_body_capabilities_t, interface_rev) == (size_t)116U)                                   // | || [A.1.1] SA2_C6  ||
        && (offsetof(omnicode_body_capabilities_t, reserved_pad) == (size_t)124U),                                   // | || [A.1.1] SA2_C7  ||
    cap_probe_body_exact_offsets_pin,                                                                                // | || [A.1.1] SA2_NM  ||
    "BodyCapabilities field offsets must match capabilities.toml 0/64/88/96/108/116/124");                           // | || [A.1.1] SA2_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA3_OP  ||
    sizeof(omnicode_cap_probe_cfg_t) == (size_t)OMNI_CAP_PROBE_CFG_BYTES,                                            // | || [A.1.1] SA3_C1  ||
    cap_probe_cfg_size_12b_pin,                                                                                      // | || [A.1.1] SA3_NM  ||
    "omnicode_cap_probe_cfg_t must occupy exactly 12 bytes with zero padding");                                      // | || [A.1.1] SA3_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA4_OP  ||
    (sizeof(omnicode_cap_isa_profile_row_t) == (size_t)OMNI_CAP_ISA_ROW_BYTES)                                       // | || [A.1.1] SA4_C1  ||
        && (sizeof(omnicode_cap_probe_table_t) == (size_t)OMNI_CAP_PROBE_TABLE_BYTES),                               // | || [A.1.1] SA4_C2  ||
    cap_probe_isa_table_size_pin,                                                                                    // | || [A.1.1] SA4_NM  ||
    "ISA baseline row (16B) and 7-row hydration table (120B) must pack with zero padding");                          // | || [A.1.1] SA4_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA5_OP  ||
    sizeof(omnicode_cap_probe_flight_card_t) == (size_t)OMNI_CAP_PROBE_FLIGHT_CARD_BYTES,                            // | || [A.1.1] SA5_C1  ||
    cap_probe_flight_card_size_20b_pin,                                                                              // | || [A.1.1] SA5_NM  ||
    "omnicode_cap_probe_flight_card_t must occupy exactly 20 bytes with zero padding");                              // | || [A.1.1] SA5_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA6_OP  ||
    (OMNI_CAP_ISA_PROFILE_COUNT == OMNI_U_CONST(7))                                                                  // | || [A.1.1] SA6_C1  ||
        && (OMNI_ARCH_MAX == OMNI_U_CONST(6)),                                                                       // | || [A.1.1] SA6_C2  ||
    cap_probe_7_isa_profiles_pin,                                                                                    // | || [A.1.1] SA6_NM  ||
    "ISA baseline roster must cover all 7 bounded OMNI_ARCH_* IDs (0..6)");                                          // | || [A.1.1] SA6_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA7_OP  ||
    (OMNI_CAP_PROBE_BATON_BIT == OMNI_U_CONST(0x08))                                                                 // | || [A.1.1] SA7_C1  ||
        && (OMNI_CAP_PROBE_BATON_MASK == OMNI_U_CONST(0x0F))                                                         // | || [A.1.1] SA7_C2  ||
        && (OMNI_CAP_PROBE_UPSTREAM_BUS_MASK == OMNI_U_CONST(0x07)),                                                 // | || [A.1.1] SA7_C3  ||
    cap_probe_baton_ladder_0x0f_pin,                                                                                 // | || [A.1.1] SA7_NM  ||
    "Leaf 3 locks baton bit 0x08 and full 4-leaf mask 0x0F over Leaf 2 0x07");                                       // | || [A.1.1] SA7_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA8_OP  ||
    (OMNI_CAP_PROBE_CSR_RIGHTS_SLOT == (-8)) && (OMNI_CAP_PROBE_CSR_BUS_SLOT == (-7))                                // | || [A.1.1] SA8_C1  ||
        && (OMNI_CAP_PROBE_CSR_DMA_SLOT == (-10))                                                                    // | || [A.1.1] SA8_C1B ||
        && (OMNI_CAP_PROBE_CSR_VECTOR_SLOT == (-11))                                                                 // | || [A.1.1] SA8_C2  ||
        && (OMNI_CAP_PROBE_CSR_SURFACE_SLOT == (-12))                                                                // | || [A.1.1] SA8_C3  ||
        && (OMNI_CAP_PROBE_CSR_POWER_SLOT == (-13))                                                                  // | || [A.1.1] SA8_C4  ||
        && (OMNI_CAP_PROBE_CSR_BIND_COUNT == OMNI_U_CONST(6)),                                                       // | || [A.1.1] SA8_C5  ||
    cap_probe_5_csr_slots_pin,                                                                                       // | || [A.1.1] SA8_NM  ||
    "6 bound supervisor CSR slots must stay pinned to -8, -7, -10, -11, -12, -13");                                  // | || [A.1.1] SA8_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA9_OP  ||
    (OMNI_CAP_CSR_BIND_CORE == OMNI_U_CONST(0x03))                                                                   // | || [A.1.1] SA9_C1  ||
        && (OMNI_CAP_CSR_BIND_DMA == OMNI_U_CONST(0x20))                                                             // | || [A.1.1] SA9_C1B ||
        && (OMNI_CAP_CSR_BIND_FULL == OMNI_U_CONST(0x3F))                                                            // | || [A.1.1] SA9_C2  ||
        && (OMNI_CAP_HANDOFF_EXPORT_BYTES == OMNI_U_CONST(8))                                                        // | || [A.1.1] SA9_C3  ||
        && (OMNI_CAP_HANDOFF_OFFSET_BYTES == OMNI_U_CONST(24)),                                                      // | || [A.1.1] SA9_C4  ||
    cap_probe_bind_mask_handoff_pin,                                                                                 // | || [A.1.1] SA9_NM  ||
    "CSR bind masks (0x03/0x3F) and 8B Floor 4B handoff @+24 must stay pinned");                                     // | || [A.1.1] SA9_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA10_OP ||
    ((int)OMNI_CAP_PROBE_HALT < (int)OMNI_CAP_PROBE_ROLLBACK)                                                        // | || [A.1.1] SA10_C1 ||
        && ((int)OMNI_CAP_PROBE_ROLLBACK < (int)OMNI_CAP_PROBE_AWAIT)                                                // | || [A.1.1] SA10_C2 ||
        && ((int)OMNI_CAP_PROBE_AWAIT < (int)OMNI_CAP_PROBE_PROCEED)                                                 // | || [A.1.1] SA10_C3 ||
        && (OMNI_TRAP_BUS == OMNI_U_CONST(0xF8))                                                                     // | || [A.1.1] SA10_C4 ||
        && (OMNI_TRAP_BOUNDS == OMNI_U_CONST(0xF9))                                                                  // | || [A.1.1] SA10_C5 ||
        && (OMNI_TRAP_THERMAL_POWER == OMNI_U_CONST(0xFD)),                                                          // | || [A.1.1] SA10_C6 ||
    cap_probe_twin_rail_trap_lattice_pin,                                                                            // | || [A.1.1] SA10_NM ||
    "Leaf 3 T4 lattice and Tryte5 0xF8/0xF9/0xFD traps must remain monotone");                                       // | || [A.1.1] SA10_MS ||
// || | ---[ A.1.2: Runtime Section 1 Static Geometry, 7-ISA Cleanliness & Baseline Calipers ]------------------------  | || [A.1.2] SEC1    ||
/** @brief Section 1 Always-Pass caliper proving 7 clean ISA baselines & valid policy defaults. */                   // | || [A.1.2] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status omni_cap_probe_sec1_always_pass(                         // | || [A.1.2] FN_S1A  ||
    bool allow_injected_proceed                                                                                      // | || [A.1.2] FN_S1B  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.1.2] FN_S1C  ||
  const omnicode_cap_probe_cfg_t fb = omni_cap_probe_fallback_cfg();                                                 // | || [A.1.2] S1_FB   ||
  const omnicode_cap_probe_cfg_t df = omni_cap_probe_default_cfg();                                                  // | || [A.1.2] S1_DF   ||
  const omnicode_cap_isa_profile_row_t oob =                                                                         // | || [A.1.2] S1_OOB1 ||
      omni_cap_probe_isa_row_fallback(OMNI_CAP_PROBE_BAD_ARCH7);                                                     // | || [A.1.2] S1_OOB2 ||
  const uint64_t host_m = omni_cap_probe_compile_mask48();                                                           // | || [A.1.2] S1_HM   ||
  const bool injected = (OMNI_CAP_PROBE_CFG_INJECTED > 0);                                                           // | || [A.1.2] S1_INJ  ||
  uint8_t aid;                                                                                                       // | || [A.1.2] S1_AID  ||
  bool isa_ok = true;                                                                                                // | || [A.1.2] S1_OK   ||
  for (aid = OMNI_CAP_PROBE_ZERO_U8; aid < (uint8_t)OMNI_CAP_ISA_PROFILE_COUNT; ++aid) {                             // | || [A.1.2] S1_LP   ||
    const omnicode_cap_isa_profile_row_t r = omni_cap_probe_isa_row_fallback(aid);                                   // | || [A.1.2] S1_ROW  ||
    if ((r.arch_id != aid) || !omni_cap_mask48_is_clean(r.baseline_mask48)                                           // | || [A.1.2] S1_CK1  ||
        || !OMNI_TARGET_IS_RUNG_PTR_BITS(r.ptr_bits)) {                                                              // | || [A.1.2] S1_CK2  ||
      isa_ok = false;                                                                                                // | || [A.1.2] S1_BAD  ||
    }                                                                                                                // | || [A.1.2] S1_ECK  ||
  }                                                                                                                  // | || [A.1.2] S1_ELP  ||
  const enum omnicode_cap_probe_status v_df = omni_cap_probe_validate_cfg(&df);                                      // | || [A.1.2] S1_VDF  ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [A.1.2] S1_G1   ||
      isa_ok && (oob.arch_id == (uint8_t)OMNI_ARCH_UNKNOWN) && omni_cap_mask48_is_clean(host_m)                      // | || [A.1.2] S1_G2   ||
          && ((uint32_t)OMNI_INTEGRITY_SEALED != 0U)                                                                 // | || [A.1.2] S1_G2B  ||
          && (omni_cap_probe_validate_cfg(&fb) == OMNI_CAP_PROBE_PROCEED)                                            // | || [A.1.2] S1_G3   ||
          && (v_df >= OMNI_CAP_PROBE_AWAIT),                                                                         // | || [A.1.2] S1_G4   ||
      OMNI_CAP_PROBE_HALT);                                                                                          // | || [A.1.2] S1_G5   ||
  if (injected && !allow_injected_proceed) {                                                                         // | || [A.1.2] S1_AWT1 ||
    return OMNI_CAP_PROBE_AWAIT;                                                                                     // | || [A.1.2] S1_AWT2 ||
  }                                                                                                                  // | || [A.1.2] S1_AWTE ||
  return v_df;                                                                                                     // ==| || [A.1.2] S1_RET  ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Adversarial Fault Injection & Non-Mutation) | Z=0 NEVER_FAIL ]------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Injects void/lock/hi16/<5% thermal/guest CSR/@-7 misalignment & proves zero canary mutation.        | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves every fail-closed tripwire & supervisor boundary fires cleanly without corrupting sinks.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 executes all negative cases on pure stack PODs and asserts exact HALT/ROLLBACK verdicts.      | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all faults invert | 0:AWAIT narrow/relaxed | -1:ROLLBACK guest/@-7 | NULL:HALT hi16/heat.   | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Adversarial Fault-Inversion Suite (Void, Lock, hi16, Thermal, Guest CSR, @-7 Align & Canaries) ]--- | || [A.2.1] SEC2    ||
/** @brief Section 2 Never-Fail adversarial fault-inversion & canary non-mutation self-audit. */                     // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status                                                          // | || [A.2.1] RET_S2  ||
omni_cap_probe_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                 // | || [A.2.1] FN_S2   ||
  const omnicode_cap_probe_cfg_t base = omni_cap_probe_fallback_cfg();                                               // | || [A.2.1] S2_BS   ||
  omnicode_cap_probe_cfg_t c_void = base;                                                                            // | || [A.2.1] S2_VD   ||
  omnicode_cap_probe_cfg_t c_nolock = base;                                                                          // | || [A.2.1] S2_NL   ||
  omnicode_cap_probe_cfg_t c_stale = base;                                                                           // | || [A.2.1] S2_ST   ||
  omnicode_cap_probe_cfg_t c_hlo = base;                                                                             // | || [A.2.1] S2_HL   ||
  omnicode_cap_probe_cfg_t c_ram = base;                                                                             // | || [A.2.1] S2_RM   ||
  omnicode_cap_probe_cfg_t canary = base;                                                                            // | || [A.2.1] S2_CN   ||
  omnicode_cap_probe_source_t csrc = OMNI_CAP_PROBE_SRC_DATA;                                                        // | || [A.2.1] S2_CS   ||
  omnicode_body_capabilities_t b_good;                                                                               // | || [A.2.1] S2_BG   ||
  omnicode_body_capabilities_t b_dirty;                                                                              // | || [A.2.1] S2_BD   ||
  omnicode_body_capabilities_t b_canary;                                                                             // | || [A.2.1] S2_BC   ||
  omnicode_chassis_probe_t ch_x64 = omni_chassis_probe_compile_time();                                               // | || [A.2.1] S2_CH   ||
  omnicode_regbank_t bank_cny;                                                                                       // | || [A.2.1] S2_BK   ||
  uint64_t hnd_cny = OMNI_CAP_PROBE_CANARY_U64;                                                                      // | || [A.2.1] S2_HC   ||
  uint64_t r8_cny = OMNI_CAP_PROBE_ZERO_U64;                                                                         // | || [A.2.1] S2_R8   ||
  bool halt_ok;                                                                                                      // | || [A.2.1] S2_HO   ||
  bool rbk_ok;                                                                                                       // | || [A.2.1] S2_RO   ||
  bool csr_ok;                                                                                                       // | || [A.2.1] S2_CO   ||
  bool cny_ok;                                                                                                       // | || [A.2.1] S2_KO   ||
  c_void.interface_rev = OMNI_CAP_PROBE_VOID_U16;                                                                    // | || [A.2.1] ST_VD   ||
  c_nolock.mode_mask = OMNI_CAP_PROBE_POISON_NO_LOCK;                                                                // | || [A.2.1] ST_NL   ||
  c_stale.interface_rev = OMNI_CAP_PROBE_STALE_REV4;                                                                 // | || [A.2.1] ST_ST   ||
  c_hlo.default_headroom_pct = OMNI_CAP_PROBE_BAD_HEADROOM_LO;                                                       // | || [A.2.1] ST_HL   ||
  c_ram.fallback_ram_mib = OMNI_CAP_PROBE_BAD_RAM_LO;                                                                // | || [A.2.1] ST_RM   ||
  canary.interface_rev = OMNI_CAP_PROBE_CANARY_REV;                                                                  // | || [A.2.1] ST_CN   ||
  ch_x64.arch_id = (uint8_t)OMNI_ARCH_X86_64;                                                                        // | || [A.2.1] ST_ARC  ||
  ch_x64.ptr_bits = (uint8_t)OMNI_TARGET_PTR_ABS_MAX;                                                                // | || [A.2.1] ST_PTR  ||
  omni_cap_probe_clear(&b_good);                                                                                     // | || [A.2.1] CL_BG   ||
  omni_cap_probe_clear(&b_dirty);                                                                                    // | || [A.2.1] CL_BD   ||
  omni_cap_probe_clear(&b_canary);                                                                                   // | || [A.2.1] CL_BC   ||
  b_canary.interface_rev = OMNI_CAP_PROBE_CANARY_REV;                                                                // | || [A.2.1] ST_BC   ||
  omni_regbank_init(&bank_cny);                                                                                      // | || [A.2.1] IN_BK   ||
  {                                                                                                                  // | || [A.2.1] BG_BLK  ||
    const enum omnicode_cap_probe_status gs = omni_cap_probe_synthesize(                                             // | || [A.2.1] BG_S1   ||
        &ch_x64, OMNI_CAP_PROBE_INSPIRON_MASK48, OMNI_CAP_PROBE_INSPIRON_MASK48,                                     // | || [A.2.1] BG_S2   ||
        OMNI_CAP_PROBE_INSPIRON_BUS_MASK64, (uint8_t)OMNI_CAP_PROBE_HEADROOM_DEFAULT_PCT,                            // | || [A.2.1] BG_S3   ||
        OMNI_CAP_ENVELOPE_PROBE_HOST_RAM_MIB, OMNI_CAP_ENVELOPE_PROBE_HOST_VRAM_MIB,                                 // | || [A.2.1] BG_S4   ||
        (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                              // | || [A.2.1] BG_S5   ||
        &base, &b_good, (omnicode_cap_probe_source_t *)OMNI_NULL);                                                   // | || [A.2.1] BG_S6   ||
    OMNI_TRIPWIRE_GATE(gs == OMNI_CAP_PROBE_PROCEED, OMNI_CAP_PROBE_HALT);                                           // | || [A.2.1] BG_TR   ||
  }                                                                                                                  // | || [A.2.1] BG_END  ||
  b_dirty = b_good;                                                                                                  // | || [A.2.1] BD_CP   ||
  b_dirty.handoff_cap_word64 |= OMNI_CAP_TYPES_PROBE_RSV_DIRTY;                                                      // | || [A.2.1] BD_OR   ||
  halt_ok = (omni_cap_probe_validate_cfg(&c_void) == OMNI_CAP_PROBE_HALT)                                            // | || [A.2.1] H1      ||
      && (omni_cap_probe_validate_cfg(&c_nolock) == OMNI_CAP_PROBE_HALT)                                             // | || [A.2.1] H2      ||
      && (omni_cap_probe_resolve_cfg(&c_nolock, (omnicode_cap_probe_cfg_t *)OMNI_NULL,                               // | || [A.2.1] H3A     ||
          (omnicode_cap_probe_source_t *)OMNI_NULL) == OMNI_CAP_PROBE_HALT)                                          // | || [A.2.1] H3B     ||
      && (omni_cap_probe_synthesize(                                                                                 // | || [A.2.1] H4A1    ||
              &ch_x64, OMNI_CAP_TYPES_PROBE_RSV_DIRTY, OMNI_CAP_PROBE_INSPIRON_MASK48,                               // | || [A.2.1] H4A2    ||
              OMNI_CAP_PROBE_INSPIRON_BUS_MASK64, (uint8_t)OMNI_CAP_ENVELOPE_PROBE_BALANCED_PCT,                     // | || [A.2.1] H4B     ||
              OMNI_CAP_ENVELOPE_PROBE_HOST_RAM_MIB, OMNI_CAP_ENVELOPE_PROBE_HOST_VRAM_MIB,                           // | || [A.2.1] H4C     ||
              (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                        // | || [A.2.1] H4D     ||
              &base, (omnicode_body_capabilities_t *)OMNI_NULL,                                                      // | || [A.2.1] H4E1    ||
              (omnicode_cap_probe_source_t *)OMNI_NULL)                                                              // | || [A.2.1] H4E2    ||
          == OMNI_CAP_PROBE_HALT)                                                                                    // | || [A.2.1] H4F     ||
      && (omni_cap_probe_synthesize(                                                                                 // | || [A.2.1] H5A1    ||
              &ch_x64, OMNI_CAP_PROBE_INSPIRON_MASK48, OMNI_CAP_PROBE_INSPIRON_MASK48,                               // | || [A.2.1] H5A2    ||
              OMNI_CAP_PROBE_INSPIRON_BUS_MASK64, OMNI_CAP_PROBE_BAD_HEADROOM_LO,                                    // | || [A.2.1] H5B     ||
              OMNI_CAP_ENVELOPE_PROBE_HOST_RAM_MIB, OMNI_CAP_ENVELOPE_PROBE_HOST_VRAM_MIB,                           // | || [A.2.1] H5C     ||
              (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                        // | || [A.2.1] H5D     ||
              &base, &b_canary, &csrc) == OMNI_CAP_PROBE_HALT)                                                       // | || [A.2.1] H5E     ||
      && (omni_cap_probe_export_handoff_word64(&b_dirty, (uint64_t *)OMNI_NULL)                                      // | || [A.2.1] H6A     ||
          == OMNI_CAP_PROBE_HALT);                                                                                   // | || [A.2.1] H6B     ||
  rbk_ok = (omni_cap_probe_validate_cfg((const omnicode_cap_probe_cfg_t *)OMNI_NULL)                                 // | || [A.2.1] R1A     ||
            == OMNI_CAP_PROBE_ROLLBACK)                                                                              // | || [A.2.1] R1B     ||
      && (omni_cap_probe_validate_cfg(&c_stale) == OMNI_CAP_PROBE_ROLLBACK)                                          // | || [A.2.1] R2      ||
      && (omni_cap_probe_validate_cfg(&c_hlo) == OMNI_CAP_PROBE_ROLLBACK)                                            // | || [A.2.1] R3      ||
      && (omni_cap_probe_validate_cfg(&c_ram) == OMNI_CAP_PROBE_ROLLBACK)                                            // | || [A.2.1] R4      ||
      && (omni_cap_probe_resolve_cfg(&c_stale, &canary, &csrc) == OMNI_CAP_PROBE_ROLLBACK)                           // | || [A.2.1] R5      ||
      && (omni_cap_probe_export_handoff_word64(&b_canary, &hnd_cny) == OMNI_CAP_PROBE_ROLLBACK);                     // | || [A.2.1] R6      ||
  csr_ok = (omni_cap_probe_bind_regbank(                                                                             // | || [A.2.1] B1A     ||
                &b_good, &bank_cny, OMNI_CAP_BUS_PROBE_ADDR_ALIGNED,                                                 // | || [A.2.1] B1B     ||
                (uint8_t)OMNI_REG_PRIV_GUEST, &base) == OMNI_CAP_PROBE_ROLLBACK)                                     // | || [A.2.1] B1C     ||
      && (omni_cap_probe_bind_regbank(                                                                               // | || [A.2.1] B2A     ||
              &b_good, &bank_cny, OMNI_CAP_BUS_PROBE_ADDR_MISALIGNED,                                                // | || [A.2.1] B2B     ||
              (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &base) == OMNI_CAP_PROBE_ROLLBACK)                                  // | || [A.2.1] B2C     ||
      && (omni_cap_probe_bind_regbank(                                                                               // | || [A.2.1] B3A     ||
              &b_dirty, &bank_cny, OMNI_CAP_BUS_PROBE_ADDR_ALIGNED,                                                  // | || [A.2.1] B3B     ||
              (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &base) == OMNI_CAP_PROBE_HALT)                                      // | || [A.2.1] B3C     ||
      && omni_regbank_read(&bank_cny, (int8_t)OMNI_CAP_PROBE_CSR_RIGHTS_SLOT, &r8_cny)                               // | || [A.2.1] B4A     ||
      && (r8_cny == OMNI_CAP_PROBE_ZERO_U64) && (b_good.csr_bind_mask == OMNI_CAP_PROBE_ZERO_U8);                    // | || [A.2.1] B4B     ||
  cny_ok = (canary.interface_rev == OMNI_CAP_PROBE_CANARY_REV)                                                       // | || [A.2.1] C1      ||
      && (b_canary.interface_rev == OMNI_CAP_PROBE_CANARY_REV)                                                       // | || [A.2.1] C2      ||
      && (hnd_cny == OMNI_CAP_PROBE_CANARY_U64) && (csrc == OMNI_CAP_PROBE_SRC_DATA);                                // | || [A.2.1] C3      ||
  OMNI_TRIPWIRE_GATE(halt_ok && rbk_ok && csr_ok && cny_ok, OMNI_CAP_PROBE_HALT);                                    // | || [A.2.1] S2_TRP  ||
  return OMNI_CAP_PROBE_PROCEED;                                                                                   // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Leaf 3 self-audit wrapper delegating cleanly to Section 2 Never-Fail bench. */                            // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_cap_probe_self_audit(void) OMNI_NOEXCEPT {                                    // | || [A.2.1] FN_SA   ||
  return omni_cap_probe_sec2_never_fail() == OMNI_CAP_PROBE_PROCEED;                                               // ==| || [A.2.1] SA_RET  ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Assertions & 4-Signal Quad Triad Gate | Z=0 ASSERTIONS ]---------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Evaluates caller or default 12B policy corridor through 4-Signal Quad triad_gate_core_.             | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps 1x sec2 verification & 2-bit provenance decoupled from Block 5 without duplicating work.      | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 pins OMNI_TRIPWIRE, omni_cap_probe_triad_gate_core_ and public triad_gate / _from wrappers.   | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED nominal | 0:AWAIT fallback/narrow | -1:ROLLBACK skew/OOB | NULL:HALT lock breach.           | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Compile-Time Tripwire, 4-Signal Quad Policy Gate & Live Assertion Conduit ]------------------------ | || [A.3.1] TRIAD   ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (OMNI_CAP_PROBE_INTERFACE_REV == OMNI_U_CONST(5))                                                                // | || [A.3.1] WIRE_2  ||
        && (OMNI_BODY_CAPABILITIES_BYTES == OMNI_U_CONST(128))                                                       // | || [A.3.1] WIRE_3  ||
        && (OMNI_CAP_PROBE_BATON_MASK == OMNI_U_CONST(0x0F)),                                                        // | || [A.3.1] WIRE_4  ||
    cap_probe_rev5_wire,                                                                                             // | || [A.3.1] WIRE_5  ||
    "Tripwire: capabilities/probe.h must lock Rev 5, 128B BodyCapabilities and baton 0x0F");                       // ==| || [A.3.1] WIRE_6  ||
/** @brief Single-pass internal triad gate resolving cfg/src once after sec2 check. */                               // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status omni_cap_probe_triad_gate_core_(                         // | || [A.3.1] FN_TGC1 ||
    const omnicode_cap_probe_cfg_t *cfg,                                                                             // | || [A.3.1] FN_TGC2 ||
    omnicode_cap_probe_source_t caller_src,                                                                          // | || [A.3.1] FN_TGCS ||
    bool sec2_ok,                                                                                                    // | || [A.3.1] FN_TGC3 ||
    omnicode_cap_probe_cfg_t *OMNI_RESTRICT out_res,                                                                 // | || [A.3.1] FN_TGC4 ||
    omnicode_cap_probe_source_t *OMNI_RESTRICT out_src                                                               // | || [A.3.1] FN_TGC5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGC6 ||
  omnicode_cap_probe_cfg_t res_cfg = OMNI_CAP_PROBE_DEFAULT_CFG;                                                     // | || [A.3.1] TG_CFG  ||
  omnicode_cap_probe_source_t res_src = OMNI_CAP_PROBE_SRC_FALLBACK;                                                 // | || [A.3.1] TG_SRC  ||
  const enum omnicode_cap_probe_status st =                                                                          // | || [A.3.1] TG_RS1  ||
      omni_cap_probe_resolve_cfg_from(cfg, caller_src, &res_cfg, &res_src);                                          // | || [A.3.1] TG_RS2  ||
  OMNI_TRIPWIRE_GATE(sec2_ok && (st != OMNI_CAP_PROBE_HALT), OMNI_CAP_PROBE_HALT);                                   // | || [A.3.1] TG_TRP  ||
  OMNI_THROW_IF(st == OMNI_CAP_PROBE_ROLLBACK, OMNI_CAP_PROBE_ROLLBACK);                                             // | || [A.3.1] TG_THW  ||
  if (out_res != OMNI_NULL) {                                                                                        // | || [A.3.1] TG_WR1  ||
    *out_res = res_cfg;                                                                                              // | || [A.3.1] TG_WR2  ||
  }                                                                                                                  // | || [A.3.1] TG_WRE  ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [A.3.1] TG_WS1  ||
    *out_src = res_src;                                                                                              // | || [A.3.1] TG_WS2  ||
  }                                                                                                                  // | || [A.3.1] TG_WSE  ||
  OMNI_CLEAR_IF(st == OMNI_CAP_PROBE_PROCEED, OMNI_CAP_PROBE_PROCEED);                                               // | || [A.3.1] TG_CLR  ||
  return OMNI_CAP_PROBE_AWAIT;                                                                                     // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Public provenance-aware 4-Signal Quad triad gate for Floor 4A Leaf 3 probe policies. */                   // | || [A.3.1] DOC_TGF ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status omni_cap_probe_triad_gate_from(                          // | || [A.3.1] FN_TGF1 ||
    const omnicode_cap_probe_cfg_t *cfg, omnicode_cap_probe_source_t caller_src                                      // | || [A.3.1] FN_TGF2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGF3 ||
  return omni_cap_probe_triad_gate_core_(                                                                            // | || [A.3.1] TGF_D1  ||
      cfg, caller_src, omni_cap_probe_sec2_never_fail() == OMNI_CAP_PROBE_PROCEED,                                   // | || [A.3.1] TGF_D2  ||
      (omnicode_cap_probe_cfg_t *)OMNI_NULL, (omnicode_cap_probe_source_t *)OMNI_NULL);                            // ==| || [A.3.1] TGF_D3  ||
}                                                                                                                    // | || [A.3.1] END_TGF ||
/** @brief Public 4-Signal Quad triad gate delegating with SRC_DATA provenance cleanly. */                           // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status omni_cap_probe_triad_gate(                               // | || [A.3.1] FN_TG1  ||
    const omnicode_cap_probe_cfg_t *cfg                                                                              // | || [A.3.1] FN_TG2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TG3  ||
  return omni_cap_probe_triad_gate_from(cfg, OMNI_CAP_PROBE_SRC_DATA);                                             // ==| || [A.3.1] TG_DL   ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Body Synthesis, 6-CSR Bind, Handoff & DAR Map | Z=0 EMERGENCE ]--------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Exercises Inspiron 16 synthesis, step-downs, 6-CSR RegBank bind, 8B handoff, table & DAR_MAP 1..4.  | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves capabilities.h & Floor 4B landmarks inherit coherent 128B bodies, CSR packs & 8B handoffs.   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 runs omni_cap_probe_edge_probe(); A.4.2 maps DAR faults to capabilities.toml 0x0417..0x041E.  | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED 128B/6-CSR/8B ok | 0:AWAIT OS/thermal step | -1:ROLLBACK skew | NULL:HALT hi16/heat breach. | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up 128B Synthesis, 6-CSR RegBank Bind, 8B Handoff & 120B Table Hydration Probe ]--------- | || [A.4.1] EMERGE  ||
/** @brief Section 4 1-layer-up emergence probe over 128B body, 6-CSR bind, 8B handoff & table. */                   // | || [A.4.1] DOC_EP  ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status                                                          // | || [A.4.1] RET_EP  ||
omni_cap_probe_edge_probe(void) OMNI_NOEXCEPT {                                                                      // | || [A.4.1] FN_EP   ||
  const omnicode_cap_probe_cfg_t fb_cfg = omni_cap_probe_fallback_cfg();                                             // | || [A.4.1] EP_CFG  ||
  omnicode_chassis_probe_t ch_x64 = omni_chassis_probe_compile_time();                                               // | || [A.4.1] EP_CH   ||
  omnicode_body_capabilities_t b_insp;                                                                               // | || [A.4.1] EP_BI   ||
  omnicode_body_capabilities_t b_min;                                                                                // | || [A.4.1] EP_BM   ||
  omnicode_body_capabilities_t b_nos;                                                                                // | || [A.4.1] EP_BN   ||
  omnicode_body_capabilities_t b_hyd;                                                                                // | || [A.4.1] EP_BH   ||
  omnicode_body_capabilities_t b_ct;                                                                                 // | || [A.4.1] EP_BC   ||
  omnicode_cap_probe_table_t tbl;                                                                                    // | || [A.4.1] EP_TBL  ||
  omnicode_regbank_t bank;                                                                                           // | || [A.4.1] EP_BNK  ||
  omnicode_cap_probe_source_t s_insp = OMNI_CAP_PROBE_SRC_FALLBACK;                                                  // | || [A.4.1] EP_SI   ||
  omnicode_cap_probe_source_t s_tbl = OMNI_CAP_PROBE_SRC_DATA;                                                       // | || [A.4.1] EP_ST   ||
  omnicode_cap_probe_source_t s_hyd = OMNI_CAP_PROBE_SRC_FALLBACK;                                                   // | || [A.4.1] EP_SH   ||
  omnicode_cap_probe_source_t s_ct = OMNI_CAP_PROBE_SRC_FALLBACK;                                                    // | || [A.4.1] EP_SC   ||
  uint64_t hnd_word = OMNI_CAP_PROBE_ZERO_U64;                                                                       // | || [A.4.1] EP_HW   ||
  uint64_t r8 = OMNI_CAP_PROBE_ZERO_U64;                                                                             // | || [A.4.1] EP_R8   ||
  uint64_t r7 = OMNI_CAP_PROBE_ZERO_U64;                                                                             // | || [A.4.1] EP_R7   ||
  uint64_t r10 = OMNI_CAP_PROBE_ZERO_U64;                                                                            // | || [A.4.1] EP_R10  ||
  uint64_t r11 = OMNI_CAP_PROBE_ZERO_U64;                                                                            // | || [A.4.1] EP_R11  ||
  uint64_t r12 = OMNI_CAP_PROBE_ZERO_U64;                                                                            // | || [A.4.1] EP_R12  ||
  uint64_t r13 = OMNI_CAP_PROBE_ZERO_U64;                                                                            // | || [A.4.1] EP_R13  ||
  bool syn_ok;                                                                                                       // | || [A.4.1] EP_SO   ||
  bool stp_ok;                                                                                                       // | || [A.4.1] EP_PO   ||
  bool csr_ok;                                                                                                       // | || [A.4.1] EP_CO   ||
  bool hyd_ok;                                                                                                       // | || [A.4.1] EP_HO   ||
  ch_x64.arch_id = (uint8_t)OMNI_ARCH_X86_64;                                                                        // | || [A.4.1] ST_ARC  ||
  ch_x64.ptr_bits = (uint8_t)OMNI_TARGET_PTR_ABS_MAX;                                                                // | || [A.4.1] ST_PTR  ||
  omni_cap_probe_clear(&b_insp);                                                                                     // | || [A.4.1] CL_BI   ||
  omni_cap_probe_clear(&b_min);                                                                                      // | || [A.4.1] CL_BM   ||
  omni_cap_probe_clear(&b_nos);                                                                                      // | || [A.4.1] CL_BN   ||
  omni_cap_probe_clear(&b_hyd);                                                                                      // | || [A.4.1] CL_BH   ||
  omni_cap_probe_clear(&b_ct);                                                                                       // | || [A.4.1] CL_BC   ||
  omni_zero_bytes(&tbl, sizeof(tbl));                                                                                // | || [A.4.1] CL_TBL  ||
  {                                                                                                                  // | || [A.4.1] SY_BLK  ||
    const enum omnicode_cap_probe_status ps = omni_cap_probe_synthesize(                                             // | || [A.4.1] SY_1A   ||
        &ch_x64, OMNI_CAP_PROBE_INSPIRON_MASK48, OMNI_CAP_PROBE_INSPIRON_MASK48,                                     // | || [A.4.1] SY_1B   ||
        OMNI_CAP_PROBE_INSPIRON_BUS_MASK64, (uint8_t)OMNI_CAP_PROBE_HEADROOM_DEFAULT_PCT,                            // | || [A.4.1] SY_1C   ||
        OMNI_CAP_ENVELOPE_PROBE_HOST_RAM_MIB, OMNI_CAP_ENVELOPE_PROBE_HOST_VRAM_MIB,                                 // | || [A.4.1] SY_1D   ||
        (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                              // | || [A.4.1] SY_1E   ||
        &fb_cfg, &b_insp, &s_insp);                                                                                  // | || [A.4.1] SY_1F   ||
    const enum omnicode_cap_probe_status hs =                                                                        // | || [A.4.1] SY_HND1 ||
        omni_cap_probe_export_handoff_word64(&b_insp, &hnd_word);                                                    // | || [A.4.1] SY_HND2 ||
    syn_ok = (ps == OMNI_CAP_PROBE_PROCEED) && (hs == OMNI_CAP_PROBE_PROCEED)                                        // | || [A.4.1] SY_OK1  ||
        && omni_cap_probe_body_is_coherent(&b_insp) && (s_insp == OMNI_CAP_PROBE_SRC_DATA)                           // | || [A.4.1] SY_OK2  ||
        && (b_insp.active_tier == (uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX)                                             // | || [A.4.1] SY_OK3  ||
        && (b_insp.bus.usable_ram_mib == OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_RAM)                                    // | || [A.4.1] SY_OK4  ||
        && (b_insp.bus.usable_vram_mib == OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_VRAM)                                  // | || [A.4.1] SY_OK5  ||
        && (b_insp.caps.effective_mask48 == OMNI_CAP_PROBE_INSPIRON_MASK48)                                          // | || [A.4.1] SY_OK6  ||
        && (hnd_word == OMNI_CAP_PROBE_INSPIRON_MASK48);                                                             // | || [A.4.1] SY_OK7  ||
  }                                                                                                                  // | || [A.4.1] SY_END  ||
  {                                                                                                                  // | || [A.4.1] ST_BLK  ||
    const enum omnicode_cap_probe_status ts = omni_cap_probe_synthesize(                                             // | || [A.4.1] ST_T1   ||
        &ch_x64, OMNI_CAP_PROBE_INSPIRON_MASK48, OMNI_CAP_PROBE_INSPIRON_MASK48,                                     // | || [A.4.1] ST_T2   ||
        OMNI_CAP_PROBE_INSPIRON_BUS_MASK64, (uint8_t)OMNI_CAP_ENVELOPE_PROBE_SURVIVAL_PCT,                           // | || [A.4.1] ST_T3   ||
        OMNI_CAP_ENVELOPE_PROBE_HOST_RAM_MIB, OMNI_CAP_ENVELOPE_PROBE_HOST_VRAM_MIB,                                 // | || [A.4.1] ST_T4   ||
        (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                              // | || [A.4.1] ST_T5   ||
        &fb_cfg, &b_min, (omnicode_cap_probe_source_t *)OMNI_NULL);                                                  // | || [A.4.1] ST_T6   ||
    const enum omnicode_cap_probe_status os = omni_cap_probe_synthesize(                                             // | || [A.4.1] ST_O1   ||
        &ch_x64, OMNI_CAP_TYPES_PROBE_VAES_NO_OS, OMNI_CAP_TYPES_PROBE_VAES_NO_OS,                                   // | || [A.4.1] ST_O2   ||
        OMNI_CAP_PROBE_INSPIRON_BUS_MASK64, (uint8_t)OMNI_CAP_ENVELOPE_PROBE_BALANCED_PCT,                           // | || [A.4.1] ST_O3   ||
        OMNI_CAP_ENVELOPE_PROBE_HOST_RAM_MIB, OMNI_CAP_ENVELOPE_PROBE_HOST_VRAM_MIB,                                 // | || [A.4.1] ST_O4   ||
        (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                              // | || [A.4.1] ST_O5   ||
        &fb_cfg, &b_nos, (omnicode_cap_probe_source_t *)OMNI_NULL);                                                  // | || [A.4.1] ST_O6   ||
    stp_ok = (ts == OMNI_CAP_PROBE_AWAIT)                                                                            // | || [A.4.1] ST_OK1A ||
        && (b_min.active_tier == (uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN)                                                 // | || [A.4.1] ST_OK1B ||
        && (os == OMNI_CAP_PROBE_AWAIT)                                                                              // | || [A.4.1] ST_OK2A ||
        && (b_nos.caps.effective_mask48 == OMNI_CAP_TYPES_PROBE_VAES_SAFE);                                          // | || [A.4.1] ST_OK2B ||
  }                                                                                                                  // | || [A.4.1] ST_END  ||
  {                                                                                                                  // | || [A.4.1] CS_BLK  ||
    enum omnicode_cap_probe_status bs;                                                                               // | || [A.4.1] CS_BS   ||
    omni_regbank_init(&bank);                                                                                        // | || [A.4.1] CS_INI  ||
    bs = omni_cap_probe_bind_regbank(                                                                                // | || [A.4.1] CS_B1   ||
        &b_insp, &bank, OMNI_CAP_BUS_PROBE_ADDR_ALIGNED,                                                             // | || [A.4.1] CS_B2A  ||
        (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &fb_cfg);                                                                 // | || [A.4.1] CS_B2B  ||
    csr_ok = (bs == OMNI_CAP_PROBE_PROCEED)                                                                          // | || [A.4.1] CS_OK1  ||
        && (b_insp.csr_bind_mask == (uint8_t)OMNI_CAP_CSR_BIND_FULL)                                                 // | || [A.4.1] CS_OK2  ||
        && omni_regbank_read(&bank, (int8_t)OMNI_CAP_PROBE_CSR_RIGHTS_SLOT, &r8)                                     // | || [A.4.1] CS_OK3  ||
        && omni_regbank_read(&bank, (int8_t)OMNI_CAP_PROBE_CSR_BUS_SLOT, &r7)                                        // | || [A.4.1] CS_OK4  ||
        && omni_regbank_read(&bank, (int8_t)OMNI_CAP_PROBE_CSR_DMA_SLOT, &r10)                                       // | || [A.4.1] CS_OK4B ||
        && omni_regbank_read(&bank, (int8_t)OMNI_CAP_PROBE_CSR_VECTOR_SLOT, &r11)                                    // | || [A.4.1] CS_OK5  ||
        && omni_regbank_read(&bank, (int8_t)OMNI_CAP_PROBE_CSR_SURFACE_SLOT, &r12)                                   // | || [A.4.1] CS_OK6  ||
        && omni_regbank_read(&bank, (int8_t)OMNI_CAP_PROBE_CSR_POWER_SLOT, &r13)                                     // | || [A.4.1] CS_OK7  ||
        && (r8 == OMNI_CAP_PROBE_INSPIRON_MASK48) && (r7 == OMNI_CAP_BUS_PROBE_ADDR_ALIGNED)                         // | || [A.4.1] CS_OK8  ||
        && (r10 == omni_cap_probe_pack_dma_csr(&b_insp))                                                             // | || [A.4.1] CS_OK8B ||
        && (r11 == omni_cap_probe_pack_vector_csr(&b_insp))                                                          // | || [A.4.1] CS_OK9  ||
        && (r12 == omni_cap_probe_pack_surface_csr(&b_insp))                                                         // | || [A.4.1] CS_OKA  ||
        && (r13 == omni_cap_probe_pack_power_csr(&b_insp));                                                          // | || [A.4.1] CS_OKB  ||
  }                                                                                                                  // | || [A.4.1] CS_END  ||
  {                                                                                                                  // | || [A.4.1] HY_BLK  ||
    const enum omnicode_cap_probe_status ts = omni_cap_probe_table_fallback(&tbl, &s_tbl);                           // | || [A.4.1] HY_TB   ||
    const enum omnicode_cap_probe_status hs = omni_cap_probe_init_from_table(                                        // | || [A.4.1] HY_IF1  ||
        &tbl, &ch_x64, OMNI_CAP_PROBE_INSPIRON_MASK48, OMNI_CAP_PROBE_INSPIRON_BUS_MASK64,                           // | || [A.4.1] HY_IF2  ||
        (uint8_t)OMNI_CAP_ENVELOPE_PROBE_BALANCED_PCT, OMNI_CAP_ENVELOPE_PROBE_HOST_RAM_MIB,                         // | || [A.4.1] HY_IF3  ||
        OMNI_CAP_ENVELOPE_PROBE_HOST_VRAM_MIB, (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL,                               // | || [A.4.1] HY_IF4  ||
        (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL, &fb_cfg, OMNI_CAP_PROBE_SRC_DATA, &b_hyd, &s_hyd);                   // | || [A.4.1] HY_IF5  ||
    const enum omnicode_cap_probe_status cs = omni_cap_probe_compile_time(&fb_cfg, &b_ct, &s_ct);                    // | || [A.4.1] HY_CT   ||
    uint64_t f_bi = OMNI_CAP_PROBE_ZERO_U64;                                                                         // | || [A.4.1] HY_FBI  ||
    uint64_t f_bm = OMNI_CAP_PROBE_ZERO_U64;                                                                         // | || [A.4.1] HY_FBM  ||
    uint32_t c_bi = (uint32_t)0U;                                                                                    // | || [A.4.1] HY_CBI  ||
    uint32_t c_bm = (uint32_t)0U;                                                                                    // | || [A.4.1] HY_CBM  ||
    uint8_t le8[OMNI_CAP_HANDOFF_EXPORT_BYTES];                                                                      // | || [A.4.1] HY_LE8  ||
    uint64_t h_acc = omni_fnv1a64_init();                                                                            // | || [A.4.1] HY_ACC  ||
    enum omnicode_cap_probe_status hle;                                                                              // | || [A.4.1] HY_HLE0 ||
    bool at_ok;                                                                                                      // | || [A.4.1] HY_AT0  ||
    omni_zero_bytes(le8, sizeof(le8));                                                                               // | || [A.4.1] HY_CL8  ||
    hle = omni_cap_probe_export_handoff_le8(&b_insp, le8, &h_acc);                                                   // | || [A.4.1] HY_HLE2 ||
    at_ok = omni_cap_probe_body_attest(&b_insp, &f_bi, &c_bi)                                                        // | || [A.4.1] HY_AT1  ||
        && omni_cap_probe_body_attest(&b_min, &f_bm, &c_bm) && (f_bi != OMNI_CAP_PROBE_ZERO_U64)                     // | || [A.4.1] HY_AT2  ||
        && (f_bi != f_bm) && (c_bi != c_bm)                                                                          // | || [A.4.1] HY_AT3  ||
        && (omni_cap_probe_table_fnv1a64(&tbl) != OMNI_CAP_PROBE_ZERO_U64)                                           // | || [A.4.1] HY_AT4  ||
        && (hle == OMNI_CAP_PROBE_PROCEED)                                                                           // | || [A.4.1] HY_AT5  ||
        && (omni_load_le64_unaligned(le8) == OMNI_CAP_PROBE_INSPIRON_MASK48)                                         // | || [A.4.1] HY_AT6  ||
        && (h_acc != omni_fnv1a64_init());                                                                           // | || [A.4.1] HY_AT7  ||
    hyd_ok = (ts == OMNI_CAP_PROBE_AWAIT) && omni_cap_probe_source_is_fallback(s_tbl)                                // | || [A.4.1] HY_OK1  ||
        && omni_cap_probe_table_is_valid(&tbl) && (hs == OMNI_CAP_PROBE_AWAIT)                                       // | || [A.4.1] HY_OK2  ||
        && (s_hyd == OMNI_CAP_PROBE_SRC_DATA) && omni_cap_probe_body_is_coherent(&b_hyd)                             // | || [A.4.1] HY_OK3  ||
        && (cs >= OMNI_CAP_PROBE_AWAIT) && omni_cap_probe_body_is_coherent(&b_ct)                                    // | || [A.4.1] HY_OK4  ||
        && (s_ct == OMNI_CAP_PROBE_SRC_DATA) && at_ok;                                                               // | || [A.4.1] HY_OK5  ||
  }                                                                                                                  // | || [A.4.1] HY_END  ||
  OMNI_TRIPWIRE_GATE(syn_ok && stp_ok && csr_ok && hyd_ok, OMNI_CAP_PROBE_HALT);                                     // | || [A.4.1] EP_TRP  ||
  return OMNI_CAP_PROBE_PROCEED;                                                                                   // ==| || [A.4.1] EP_RET  ||
}                                                                                                                    // | || [A.4.1] END_EP  ||
// || | ---[ A.4.2: DAR Fault-Localization Map (data/abi/error_codes/capabilities.toml 0x0417..0x041E) ]--------------- | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 | target=probe.h:O.3..4   | res=R20 | code=T0.F4A.PROBE.ERR_UPSTREAM_UNSEALED        | 0xFF  | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=probe.h:B.1..3   | res=R10 | code=T0.F4A.PROBE.ERR_RESERVED_HI16_BREACH     | 0xF3  | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=probe:bind_csr   | res=R15 | code=T0.F4A.PROBE.ERR_CSR_BUS_PTR_MISALIGNED   | 0xF8  | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=capabilities.h   | res=R5  | code=T0.F4A.PROBE.ERR_BODY_SYNTHESIS_INCOHERENT| 0xFB  | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Twin-Rail Clarity & Composite Arbiter (AUDIT --> CLOSING) | Z=0 PROOF ]-+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes sec1..sec4 via t4_meet(), O(frontier) 3-leaf CPI- clarity & live VALID/SOUND sheet.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Macro CPI- ground clarity (CLEAR/CATCH/THROW/TRIP) decoupled from Micro -SI request control.  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exposes si<->cpi transducers, pure macro_from_ground, live macro_clarity & audit_verdict().   | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Twin-Rail Transducers, O(frontier) 3-Leaf Upstream Check & Composite Four-Section T4 Arbiter ]----- | || [A.5.1] ARBITER ||
/** @brief Translate a -SI probe status into its corresponding CPI- clarity signal. */                               // | || [A.5.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_cpi_signal                                                      // | || [A.5.1] RET_S2C ||
omni_cap_probe_si_to_cpi(enum omnicode_cap_probe_status st) OMNI_NOEXCEPT {                                          // | || [A.5.1] FN_S2C  ||
  OMNI_CLEAR_IF(st == OMNI_CAP_PROBE_PROCEED, OMNI_CAP_PROBE_CPI_CLEAR);                                             // | || [A.5.1] S2C_CLR ||
  if (st == OMNI_CAP_PROBE_AWAIT) {                                                                                  // | || [A.5.1] S2C_A   ||
    return OMNI_CAP_PROBE_CPI_CATCH;                                                                                 // | || [A.5.1] S2C_CAT ||
  }                                                                                                                  // | || [A.5.1] S2C_EA  ||
  OMNI_THROW_IF(st == OMNI_CAP_PROBE_ROLLBACK, OMNI_CAP_PROBE_CPI_THROW);                                            // | || [A.5.1] S2C_THW ||
  return OMNI_CAP_PROBE_CPI_TRIP;                                                                                  // ==| || [A.5.1] S2C_TRP ||
}                                                                                                                    // | || [A.5.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI probe control value. */                             // | || [A.5.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status                                                          // | || [A.5.1] RET_C2S ||
omni_cap_probe_cpi_to_si(enum omnicode_cap_probe_cpi_signal sig) OMNI_NOEXCEPT {                                     // | || [A.5.1] FN_C2S  ||
  OMNI_CLEAR_IF(sig == OMNI_CAP_PROBE_CPI_CLEAR, OMNI_CAP_PROBE_PROCEED);                                            // | || [A.5.1] C2S_PRD ||
  if (sig == OMNI_CAP_PROBE_CPI_CATCH) {                                                                             // | || [A.5.1] C2S_K   ||
    return OMNI_CAP_PROBE_AWAIT;                                                                                     // | || [A.5.1] C2S_AWT ||
  }                                                                                                                  // | || [A.5.1] C2S_EK  ||
  OMNI_THROW_IF(sig == OMNI_CAP_PROBE_CPI_THROW, OMNI_CAP_PROBE_ROLLBACK);                                           // | || [A.5.1] C2S_RBK ||
  return OMNI_CAP_PROBE_HALT;                                                                                      // ==| || [A.5.1] C2S_HLT ||
}                                                                                                                    // | || [A.5.1] END_C2S ||
/** @brief Project precomputed ground meet (s1 & s2 & s4) onto Macro CPI- clarity rail cleanly. */                   // | || [A.5.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_cpi_signal                                                      // | || [A.5.1] RET_MFG ||
omni_cap_probe_macro_from_ground(enum omnicode_cap_probe_status s_ground) OMNI_NOEXCEPT {                            // | || [A.5.1] FN_MFG  ||
  const bool injected = (OMNI_CAP_PROBE_CFG_INJECTED > 0);                                                           // | || [A.5.1] MFG_INJ ||
  if ((s_ground == OMNI_CAP_PROBE_PROCEED) && injected) {                                                            // | || [A.5.1] MFG_IF  ||
    return OMNI_CAP_PROBE_CPI_CATCH;                                                                                 // | || [A.5.1] MFG_CAT ||
  }                                                                                                                  // | || [A.5.1] MFG_EIF ||
  return omni_cap_probe_si_to_cpi(s_ground);                                                                       // ==| || [A.5.1] MFG_RET ||
}                                                                                                                    // | || [A.5.1] END_MFG ||
/** @brief O(frontier) upstream gate: O(1) cross-ladder batons & intra-ladder bus.h 1x. */                           // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_cap_probe_upstreams_ready_(void) OMNI_NOEXCEPT {                              // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                                       // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_PRELUDE_ACTIVE_MASK == (uint32_t)OMNI_CAP_PROBE_UPSTREAM_PRELUDE_MASK)                      // | || [A.5.1] UPR_2   ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.5.1] UPR_3   ||
      && ((uint32_t)OMNI_CODES_BATON_BIT == (uint32_t)OMNI_CAP_PROBE_UPSTREAM_CODES_BIT)                             // | || [A.5.1] UPR_4   ||
      && ((uint32_t)OMNI_CHASSIS_PROBE_SEALED != 0U)                                                                 // | || [A.5.1] UPR_5   ||
      && ((uint32_t)OMNI_PROBE_BATON_BIT == (uint32_t)OMNI_CAP_PROBE_UPSTREAM_CHASSIS_BIT)                           // | || [A.5.1] UPR_6   ||
      && ((uint32_t)OMNI_REGISTERS_BANK_SEALED != 0U)                                                                // | || [A.5.1] UPR_7   ||
      && ((uint32_t)OMNI_REG_BANK_BATON_MASK == (uint32_t)OMNI_CAP_PROBE_UPSTREAM_REGBANK_MASK)                      // | || [A.5.1] UPR_8   ||
      && ((uint32_t)OMNI_CAPABILITIES_BUS_SEALED != 0U)                                                              // | || [A.5.1] UPR_9   ||
      && ((uint32_t)OMNI_CAP_BUS_BATON_MASK == (uint32_t)OMNI_CAP_PROBE_UPSTREAM_BUS_MASK)                           // | || [A.5.1] UPR_A   ||
      && ((uint32_t)OMNI_INTEGRITY_SEALED != 0U)                                                                     // | || [A.5.1] UPR_AB  ||
      && omni_cap_bus_is_ready();                                                                                  // ==| || [A.5.1] UPR_B   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/sec4 & frontier live readiness. */                           // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_cpi_signal                                                      // | || [A.5.1] RET_MAC ||
omni_cap_probe_macro_clarity(void) OMNI_NOEXCEPT {                                                                   // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_cap_probe_upstreams_ready_();                                                              // | || [A.5.1] MAC_UP  ||
  enum omnicode_cap_probe_status s24;                                                                                // | || [A.5.1] MAC_24  ||
  enum omnicode_cap_probe_status s_ground;                                                                           // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_CAP_PROBE_CPI_TRIP);                                                                // | || [A.5.1] MAC_TRP ||
  s24 = omni_cap_probe_t4_meet(omni_cap_probe_sec2_never_fail(), omni_cap_probe_edge_probe());                       // | || [A.5.1] MAC_C1  ||
  s_ground = omni_cap_probe_t4_meet(omni_cap_probe_sec1_always_pass(true), s24);                                     // | || [A.5.1] MAC_CGN ||
  return omni_cap_probe_macro_from_ground(s_ground);                                                               // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 probe proof sections & frontier ground via T4 meet-lattice. */                              // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status                                                          // | || [A.5.1] RET_VRD ||
omni_cap_probe_audit_verdict(const omnicode_cap_probe_cfg_t *cfg) OMNI_NOEXCEPT {                                    // | || [A.5.1] FN_VRD  ||
  const bool up_ok = omni_cap_probe_upstreams_ready_();                                                              // | || [A.5.1] VRD_UP  ||
  const enum omnicode_cap_probe_status s1 = OMNI_CATCH_OR(                                                           // | || [A.5.1] RUN_S1A ||
      up_ok, omni_cap_probe_sec1_always_pass(true), OMNI_CAP_PROBE_HALT);                                            // | || [A.5.1] RUN_S1B ||
  const enum omnicode_cap_probe_status s2 = omni_cap_probe_sec2_never_fail();                                        // | || [A.5.1] RUN_S2  ||
  const enum omnicode_cap_probe_status s3 = omni_cap_probe_triad_gate_core_(                                         // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_CAP_PROBE_SRC_DATA, s2 == OMNI_CAP_PROBE_PROCEED,                                                    // | || [A.5.1] RUN_S3B ||
      (omnicode_cap_probe_cfg_t *)OMNI_NULL, (omnicode_cap_probe_source_t *)OMNI_NULL);                              // | || [A.5.1] RUN_S3C ||
  const enum omnicode_cap_probe_status s4 = omni_cap_probe_edge_probe();                                             // | || [A.5.1] RUN_S4  ||
  const enum omnicode_cap_probe_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                // | || [A.5.1] VRD_M1  ||
      up_ok,                                                                                                         // | || [A.5.1] VRD_M2  ||
      omni_cap_probe_macro_from_ground(omni_cap_probe_t4_meet(s1, omni_cap_probe_t4_meet(s2, s4))),                  // | || [A.5.1] VRD_M3  ||
      OMNI_CAP_PROBE_CPI_TRIP);                                                                                      // | || [A.5.1] VRD_M4  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] MEET_1  ||
      up_ok, omni_cap_probe_t4_meet(omni_cap_probe_cpi_to_si(macro_cpi), s3), OMNI_CAP_PROBE_HALT);                // ==| || [A.5.1] MEET_2  ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms the 128-byte body report, all 7 CPU profiles, supervisor register locks, and  : || [A.6] HUMAN     ||
// ||   :   boot handoff word hold true on the stack before passing the full 4-leaf baton up to capabilities.h.         : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 3 [CAPABILITIES] 4x4 state-machine bench pinning 11 static    : || [A.6] ENGINE    ||
// ||   :   asserts, 128B offsets, atomic 6-CSR bind, 8B handoff, O(frontier) 3-leaf check & DAR_MAP (0x0417..0x041E).  : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=capabilities | subsystems=3 | archetype=c_header_abi                  : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=11 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & TWIN-RAIL GATE | AUDIT --> CLOSING | Leaf 3 Baton    | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Sandwich & Flight Card | [C.2] Safe-Stop | [C.3] Record | [C.4] Commit | [C.5]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 3 closing port (baton 0x0F -> capabilities). | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Probe Execution & 20B Flight Card | Z=0 EXECUTION ]----------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes the 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures full 4-leaf baton 0x0F passes only after 128B body, 6 CSRs, 8B handoff & upstreams clear.   | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 checks bus/chassis/bank 1x, runs sec1..sec4 strictly 1x & projects Macro CPI- onto final_t4.  | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 3 Flight Card synthesizer returning resolved cfg/src (1x resolve). */                    // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status omni_cap_probe_flight_card_resolved_(                    // | || [C.1.1] FN_FCR1 ||
    const omnicode_cap_probe_cfg_t *cfg,                                                                             // | || [C.1.1] FN_FCR2 ||
    omnicode_cap_probe_source_t caller_src,                                                                          // | || [C.1.1] FN_FCRS ||
    omnicode_cap_probe_flight_card_t *OMNI_RESTRICT out_card,                                                        // | || [C.1.1] FN_FCR3 ||
    omnicode_cap_probe_cfg_t *OMNI_RESTRICT out_res,                                                                 // | || [C.1.1] FN_FCR4 ||
    omnicode_cap_probe_source_t *OMNI_RESTRICT out_src                                                               // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_cap_probe_cfg_t res_cfg = OMNI_CAP_PROBE_DEFAULT_CFG;                                                     // | || [C.1.1] RES_CF  ||
  omnicode_cap_probe_source_t res_src = OMNI_CAP_PROBE_SRC_FALLBACK;                                                 // | || [C.1.1] RES_SR  ||
  const bool up_ok = omni_cap_probe_upstreams_ready_();                                                              // | || [C.1.1] UP_OK   ||
  enum omnicode_cap_probe_status s1;                                                                                 // | || [C.1.1] VAR_S1  ||
  enum omnicode_cap_probe_status s2;                                                                                 // | || [C.1.1] VAR_S2  ||
  enum omnicode_cap_probe_status s3;                                                                                 // | || [C.1.1] VAR_S3  ||
  enum omnicode_cap_probe_status s4;                                                                                 // | || [C.1.1] VAR_S4  ||
  enum omnicode_cap_probe_cpi_signal macro_cpi;                                                                      // | || [C.1.1] VAR_MC  ||
  enum omnicode_cap_probe_status macro_st;                                                                           // | || [C.1.1] VAR_MS  ||
  enum omnicode_cap_probe_status final_st;                                                                           // | || [C.1.1] VAR_FN  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  s1 = OMNI_CATCH_OR(up_ok, omni_cap_probe_sec1_always_pass(true), OMNI_CAP_PROBE_HALT);                             // | || [C.1.1] RUN_S1  ||
  s2 = omni_cap_probe_sec2_never_fail();                                                                             // | || [C.1.1] RUN_S2  ||
  s3 = omni_cap_probe_triad_gate_core_(                                                                              // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_CAP_PROBE_PROCEED, &res_cfg, &res_src);                                            // | || [C.1.1] RUN_S3B ||
  s4 = omni_cap_probe_edge_probe();                                                                                  // | || [C.1.1] RUN_S4  ||
  macro_cpi = OMNI_CATCH_OR(                                                                                         // | || [C.1.1] RUN_MC1 ||
      up_ok,                                                                                                         // | || [C.1.1] RUN_MC2 ||
      omni_cap_probe_macro_from_ground(omni_cap_probe_t4_meet(s1, omni_cap_probe_t4_meet(s2, s4))),                  // | || [C.1.1] RUN_MC3 ||
      OMNI_CAP_PROBE_CPI_TRIP);                                                                                      // | || [C.1.1] RUN_MC4 ||
  macro_st = omni_cap_probe_cpi_to_si(macro_cpi);                                                                    // | || [C.1.1] C2S_MC  ||
  final_st = OMNI_CATCH_OR(up_ok, omni_cap_probe_t4_meet(macro_st, s3), OMNI_CAP_PROBE_HALT);                        // | || [C.1.1] TWIN_M  ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_cap_probe_t4_meet(final_st, OMNI_CAP_PROBE_ROLLBACK);                                                // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_CAP_PROBE_AWAIT)) {                                                                 // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_CAP_PROBE_BATON_MASK;                                                                 // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) {                                                                                      // | || [C.1.1] WR_R1   ||
      *out_res = res_cfg;                                                                                            // | || [C.1.1] WR_R2   ||
    }                                                                                                                // | || [C.1.1] WR_RE   ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [C.1.1] WR_S1   ||
      *out_src = res_src;                                                                                            // | || [C.1.1] WR_S2   ||
    }                                                                                                                // | || [C.1.1] WR_SE   ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_CAP_PROBE_INTERFACE_REV;                                                  // | || [C.1.1] ST_REV  ||
  out_card->body_cap_bytes = (uint16_t)OMNI_BODY_CAPABILITIES_BYTES;                                                 // | || [C.1.1] ST_BDY  ||
  out_card->isa_profile_count = (uint8_t)OMNI_CAP_ISA_PROFILE_COUNT;                                                 // | || [C.1.1] ST_ISA  ||
  out_card->handoff_cap_bytes = (uint8_t)OMNI_CAP_HANDOFF_EXPORT_BYTES;                                              // | || [C.1.1] ST_HND  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->upstream_mask = (uint8_t)OMNI_CAP_BUS_BATON_MASK;                                                        // | || [C.1.1] ST_UPM  ||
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
/** @brief Populate provenance-aware Leaf 3 20B Flight Card joining Macro CPI-, Micro -SI & 0x0F. */                 // | || [C.1.1] DOC_FCF ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status omni_cap_probe_flight_card_from(                         // | || [C.1.1] FN_FCF1 ||
    const omnicode_cap_probe_cfg_t *cfg,                                                                             // | || [C.1.1] FN_FCF2 ||
    omnicode_cap_probe_source_t caller_src,                                                                          // | || [C.1.1] FN_FCF3 ||
    omnicode_cap_probe_flight_card_t *OMNI_RESTRICT out_card                                                         // | || [C.1.1] FN_FCF4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCF5 ||
  return omni_cap_probe_flight_card_resolved_(                                                                       // | || [C.1.1] FCF_DL1 ||
      cfg, caller_src, out_card, (omnicode_cap_probe_cfg_t *)OMNI_NULL,                                              // | || [C.1.1] FCF_DL2 ||
      (omnicode_cap_probe_source_t *)OMNI_NULL);                                                                   // ==| || [C.1.1] FCF_DL3 ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Populate Leaf 3 20B Flight Card delegating with SRC_DATA provenance cleanly. */                           // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status omni_cap_probe_flight_card(                              // | || [C.1.1] FN_FC1  ||
    const omnicode_cap_probe_cfg_t *cfg,                                                                             // | || [C.1.1] FN_FC2  ||
    omnicode_cap_probe_flight_card_t *OMNI_RESTRICT out_card                                                         // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_cap_probe_flight_card_from(cfg, OMNI_CAP_PROBE_SRC_DATA, out_card);                                  // ==| || [C.1.1] FC_DL1  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Provenance-aware Sandwich-Effect closing gate routing through Block 4 Flight Card. */                     // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_cap_probe_status omni_cap_probe_execute_from(                             // | || [C.1.1] FN_EXF1 ||
    const omnicode_cap_probe_cfg_t *cfg,                                                                             // | || [C.1.1] FN_EXF2 ||
    omnicode_cap_probe_source_t caller_src,                                                                          // | || [C.1.1] FN_EXFS ||
    omnicode_cap_probe_cfg_t *OMNI_RESTRICT out_cfg,                                                                 // | || [C.1.1] FN_EXF3 ||
    omnicode_cap_probe_source_t *OMNI_RESTRICT out_src,                                                              // | || [C.1.1] FN_EXF4 ||
    omnicode_cap_probe_flight_card_t *OMNI_RESTRICT out_card                                                         // | || [C.1.1] FN_EXF5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EXF6 ||
  omnicode_cap_probe_flight_card_t card;                                                                             // | || [C.1.1] EX_CRD  ||
  omnicode_cap_probe_cfg_t res_cfg = OMNI_CAP_PROBE_DEFAULT_CFG;                                                     // | || [C.1.1] EX_RCF  ||
  omnicode_cap_probe_source_t res_src = OMNI_CAP_PROBE_SRC_FALLBACK;                                                 // | || [C.1.1] EX_RSR  ||
  const enum omnicode_cap_probe_status card_st =                                                                     // | || [C.1.1] EX_BL1  ||
      omni_cap_probe_flight_card_resolved_(cfg, caller_src, &card, &res_cfg, &res_src);                              // | || [C.1.1] EX_BL2  ||
  enum omnicode_cap_probe_status final_st;                                                                           // | || [C.1.1] EX_FST  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_CAP_PROBE_HALT);                                            // | || [C.1.1] EX_WHL  ||
    final_st = omni_cap_probe_t4_meet(card_st, OMNI_CAP_PROBE_ROLLBACK);                                             // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_CAP_PROBE_HALT, OMNI_CAP_PROBE_ROLLBACK);                   // | || [C.1.1] EX_NM1  ||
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
OMNI_NODISCARD static inline enum omnicode_cap_probe_status omni_cap_probe_execute(                                  // | || [C.1.1] FN_EX1  ||
    const omnicode_cap_probe_cfg_t *cfg,                                                                             // | || [C.1.1] FN_EX2  ||
    omnicode_cap_probe_cfg_t *OMNI_RESTRICT out_cfg,                                                                 // | || [C.1.1] FN_EX3  ||
    omnicode_cap_probe_source_t *OMNI_RESTRICT out_src,                                                              // | || [C.1.1] FN_EX4  ||
    omnicode_cap_probe_flight_card_t *OMNI_RESTRICT out_card                                                         // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_cap_probe_execute_from(cfg, OMNI_CAP_PROBE_SRC_DATA, out_cfg, out_src, out_card);                    // ==| || [C.1.1] EX_DL1  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 3 Flight Card commits baton 0x0F cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_cap_probe_is_ready(void) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_RDY  ||
  const omnicode_cap_probe_cfg_t act_cfg = OMNI_CAP_PROBE_DEFAULT_CFG;                                               // | || [C.1.1] RDY_CF  ||
  omnicode_cap_probe_flight_card_t card;                                                                             // | || [C.1.1] RDY_CD  ||
  const enum omnicode_cap_probe_status st = omni_cap_probe_flight_card(&act_cfg, &card);                             // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_CAP_PROBE_AWAIT)                                                                                // | || [C.1.1] RDY_OK1 ||
      && (card.body_cap_bytes == (uint16_t)OMNI_BODY_CAPABILITIES_BYTES)                                             // | || [C.1.1] RDY_OK2 ||
      && (card.isa_profile_count == (uint8_t)OMNI_CAP_ISA_PROFILE_COUNT)                                             // | || [C.1.1] RDY_OK3 ||
      && (card.handoff_cap_bytes == (uint8_t)OMNI_CAP_HANDOFF_EXPORT_BYTES)                                          // | || [C.1.1] RDY_OK4 ||
      && (card.commit_ok != 0U)                                                                                      // | || [C.1.1] RDY_OK5 ||
      && (card.baton_mask == (uint8_t)OMNI_CAP_PROBE_BATON_MASK);                                                  // ==| || [C.1.1] RDY_OK6 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
/** @brief Floor 4A capabilities readiness alias delegating to omni_cap_probe_is_ready(). */                         // | || [C.1.1] DOC_CRD ||
OMNI_NODISCARD static inline bool omni_capabilities_probe_is_ready(void) OMNI_NOEXCEPT {                             // | || [C.1.1] FN_CRD  ||
  return omni_cap_probe_is_ready();                                                                                // ==| || [C.1.1] CRD_RET ||
}                                                                                                                    // | || [C.1.1] END_CRD ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 3 ABI) ]--------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 0x0F mode, 128B body, 5 CSRs & 8B ok; b=0x0F )         | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback, OS-save or thermal step; b=0x0F )     | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> stale rev, guest CSR or @-7 0xF8; b=0 )    | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> PROBE_LOCK off, hi16!=0, <5% heat or frontier unsealed )   | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 3 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives capabilities.h, Floor 4B landmarks & ASM TUs verifiable identity and clean C++ exit.          | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[capabilities.h, landmarks/handoff.h]                | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 4A Leaf 3 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_CAP_PROBE_HEADER_ID "omnicode.track0.bedrock.capabilities.probe.h"                                      // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 4A Leaf 3 Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_CAPABILITIES_PROBE_SEALED OMNI_U_CONST(1)                                                             // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x0F strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving the 128-byte body report, 7 CPU profiles, 5        : || [C.5] HUMAN     ||
// ||   :   supervisor register slots, and 8-byte boot handoff hold true before releasing the full 4-leaf 0x0F baton.   : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating (Closing -> Audit -> Body) across   : || [C.5] ENGINE    ||
// ||   :   O(frontier) bus/chassis/regbank readiness, exporting HEADER_ID/SEALED and closing extern "C" at EOF.        : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F mode, 128B body, 5 CSRs & 8B ok, baton 0x0F out.        : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback, OS-save or thermal step rests clean.  : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; stale rev, guest CSR, @-7 0xF8 or OOB table refused.  : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; PROBE_LOCK off, hi16!=0, <5% heat or frontier unsealed locked.   : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Exodus 38:24 (open:WEB) [C10.227[++0-+]]                                                 : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_CAPABILITIES_PROBE_H */
