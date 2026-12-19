// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 4A Leaf 0 Cap Types       | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 48 flags, 6 domains, 24B CapSet & seams. | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Floor 4A Leaf 0 brief.  | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/capabilities/types.h               | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.capabilities.types.h                                                     | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 4A Leaf 0 (48-Bit Cross-ISA Feature Vocabulary, 6 Domains & 24B CapSet)  | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_capabilities_leaf_0                                                      | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-12                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-13                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon ABI (Floor 4A Hardware Capabilities & Option 4 @-8 Rights Mask)         | || [M.4] SYSTEM    ||
// || | @role          ASM-Safe 48-Bit Flag Vocabulary, 6 Domain Slices, OS Vec-Save Gate, 24B CapSet & 8B/20B Cards    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 4A Leaf 0 Capabilities Types Foundation)| || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | c99..c23 + c++11..23 | asm_safe                     | || [M.5] PROFILE   ||
// || | @scale         O(1) 48-bit mask hygiene, 6-domain slice/query, 24B CapSet coherence & SIMD width resolution     | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_pod | asm_safe                                                      | || [EXT] FORMAT    ||
// || | @width_ladder  8B scalar | 16B SIMD128 | 32B SIMD256 | 64B SIMD512/SVE | 24B CapSet | 8B cfg | 20B Flight Card  | || [EXT] LADDER    ||
// || | @envelope      48 active bits (6x8b) | bits 48..63==0 | @-8 rights / @-7 bus | MODE=0x08..0x0F | BATON=0x01     | || [EXT] ENVELOPE  ||
// || | @tags          domain:capabilities subsystem:types subsystems:3 class:c_header floor:4 leaf:0                   | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude.h (0xFF), target.h (0x01), cells.h (0x04), codes.h (0x01) | out: capabilities/*.h    | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Zero libc & zero scan/ dep; dogfoods prelude.h (bytes/bits) & sentinels/codes.h cleanly.      | || [M.6] INVAR 2   ||
// || |                3. 6x8=48 canonical cross-ISA bits; bits 48..63 locked 0; effective <= compiled & probed.        | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Proverbs 2:11                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "Discretion shall preserve thee, understanding shall keep thee:"                                            : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Ephesians 4:7                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "But to each one of us was the grace given according to the measure of the gift of Christ."                 : || [Z:-1] LIGHT    ||
// ||   : @principle     Measure every hardware feature bit inside 48 clean lanes before granting capability            : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:bcfb32709ac19d33c1a10430:9998e846b3c5db1553bd8874a5a6aebaa0b84fa09e724672      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Names all 48 hardware capability switches across six clean families (vectors, math,  : || [M.8] HUMAN     ||
// ||   :     crypto, atomics, security, boot) and keeps compiled vs live-probed promises honest with zero guesswork.   : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 4A Leaf 0 exporting ASM-safe 48-bit indices, 6x8-bit     : || [M.8] ENGINE    ||
// ||   :     domain slices, OS_SAVE_OK wide-SIMD gating, 24B CapSet POD (compiled/probed/effective) & 8B/20B Cards.    : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 48-bit/6-domain partition, Option 4 @-8/-7 alignment, W^X & V2 seal locked; yielding X -> Block 2.  : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | 48-Bit Flags, 6 Domains & PODs    | [Z:+1] THRESH  || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 4A Leaf 0 Capability Types Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 4A Leaf 0 types leaf.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Floor 0/1/2A Intake & C++    : Includes prelude (0xFF), target/cells, codes (0x01) & extern "C".     | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, 48 cross-ISA bits, 6 domains, modes, 24B/8B/20B PODs & probes. | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 4 clamped valves, 24B CapSet, 8B cfg & 20B Flight Card.  | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience feature/ABI model + verified class=c_header posture.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 4A Leaf 0 once-guard matched at EOF in Block 5.    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents re-entry loops across envelope/bus/probe/capabilities while giving clangd one doc root.    | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_CAPABILITIES_TYPES_H outside !__ASSEMBLER__ for GAS .S parity.        | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 4A Leaf 0 48-bit capability flags, 6 domains & 24B CapSet ABI. */                     // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_CAPABILITIES_TYPES_H                                                                 // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_CAPABILITIES_TYPES_H                                                               // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0 Prelude, Floor 1 Chassis, Floor 2A Codes Intake & Extern-C Baton | Z=0 FIREWALL ]--------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls prelude.h (0xFF), target.h (0x01), cells.h (0x04), codes.h (0x01) & opens extern "C".         | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (Floor 4A Leaf 0 -> Floors 0/1/2A, zero scan/) keeping GAS .S pure.    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes all four upstream headers before !__ASSEMBLER__ so ASM inherits OMNI_U_CONST cleanly.      | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/chassis/target.h"                                                                                  // | || [O.2] TARGET    ||
#include "bedrock/chassis/cells.h"                                                                                   // | || [O.2] CELLS     ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#include "bedrock/integrity/integrity.h"                                                                             // | || [O.2] INTEGRITY ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, 48-Bit Flag, 6-Domain, Mode & Probe Axioms | Z=0 AXIOMS ]------------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, 48 cross-ISA bit indices (0..47), 6 domains, Floor 4A masks, modes, PODs & probes.     | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps capability bit coordinates immutable across ASM, C99..C23 & C++11..23 with zero magic numbers.| || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe indices/domains/modes; O.3.2 mirrors hoverable enums, 64-bit masks & probes.    | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, 6-Domain, 48-Bit Index, Mode & Baton Pins ]--------------------------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 4A Leaf 0 Capability Types ABI interface revision pin (Rev 5). */                         // | || [O.3.1] DOC_REV ||
#define OMNI_CAP_TYPES_INTERFACE_REV OMNI_U_CONST(5)                                                               // ==| || [PIN] REV=5     ||
#ifndef OMNI_CAPABILITIES_INTERFACE_REV                                                                              // | || [O.3.1] CHK_CRV ||
/** @brief Track 0 Floor 4A capabilities module ABI revision pinned to Rev 5. */                                     // | || [O.3.1] DOC_CRV ||
#define OMNI_CAPABILITIES_INTERFACE_REV OMNI_CAP_TYPES_INTERFACE_REV                                               // ==| || [PIN] CP_REV5   ||
#endif /* OMNI_CAPABILITIES_INTERFACE_REV */                                                                         // | || [O.3.1] END_CRV ||
#if (OMNI_CAPABILITIES_INTERFACE_REV != OMNI_CAP_TYPES_INTERFACE_REV)                                                // | || [O.3.1] CLM_CRV ||
#error "O.3 OMNI_CAPABILITIES_INTERFACE_REV diverged from OMNI_CAP_TYPES_INTERFACE_REV (5)"                          // | || [O.3.1] ERR_CRV ||
#endif                                                                                                               // | || [O.3.1] END_CLM ||
/** @brief Floor 6 bedrock.h limb bit assigned to Floor 4A capabilities (bit 6 = 0x40). */                           // | || [O.3.1] DOC_LMB ||
#define OMNI_CAP_BEDROCK_LIMB_BIT OMNI_U_CONST(0x40)                                                               // ==| || [PIN] LIMB_40   ||
/** @brief Option 4 fixed signed CSR slot for 48-bit CPU capability rights (@-8 whose/rights). */                    // | || [O.3.1] DOC_SR8 ||
#define OMNI_CAP_CSR_RIGHTS_SLOT (-8)                                                                              // ==| || [PIN] CSR_R=-8  ||
/** @brief Option 4 fixed signed CSR slot for HalBusDescriptor SRAM pointer (@-7 them/bus). */                       // | || [O.3.1] DOC_SB7 ||
#define OMNI_CAP_CSR_BUS_SLOT (-7)                                                                                 // ==| || [PIN] CSR_B=-7  ||
/** @brief Total hardware capability domains partitioning bits 0..47 (6 domains x 8 bits). */                        // | || [O.3.1] DOC_DMC ||
#define OMNI_CAP_DOMAIN_COUNT OMNI_U_CONST(6)                                                                      // ==| || [PIN] DOMS=6    ||
/** @brief Exact number of capability feature bits inside each domain byte band (8). */                              // | || [O.3.1] DOC_BPD ||
#define OMNI_CAP_BITS_PER_DOMAIN OMNI_U_CONST(8)                                                                     // | || [PIN] BPD=8     ||
/** @brief Base-2 shift mapping bit index <-> domain band (log2(8) = 3). */                                          // | || [O.3.1] DOC_LG2 ||
#define OMNI_CAP_DOMAIN_LOG2_BITS OMNI_U_CONST(3)                                                                    // | || [PIN] LOG2=3    ||
/** @brief Total active cross-ISA hardware capability feature bits inside @-8 rights (48). */                        // | || [O.3.1] DOC_FBT ||
#define OMNI_CAP_FEATURE_BITS OMNI_U_CONST(48)                                                                     // ==| || [PIN] BITS=48   ||
/** @brief Reserved high bits [48..63] inside @-8 whose/rights strictly locked to zero (16). */                      // | || [O.3.1] DOC_RBT ||
#define OMNI_CAP_RESERVED_BITS OMNI_U_CONST(16)                                                                      // | || [PIN] RSV=16    ||
/** @brief Full carrier register width holding 48 active + 16 reserved capability bits (64). */                      // | || [O.3.1] DOC_WBT ||
#define OMNI_CAP_WORD_BITS OMNI_U_CONST(64)                                                                          // | || [PIN] WORD=64   ||
/** @brief Floor 4A empty capability DAG mask (0x00 = no leaves active). */                                          // | || [O.3.1] DOC_M00 ||
#define OMNI_CAP_MASK_NONE OMNI_U_CONST(0x00)                                                                        // | || [PIN] MSK_00    ||
/** @brief Floor 4A Leaf 0 bit: capabilities/types.h (0x01). */                                                      // | || [O.3.1] DOC_B01 ||
#define OMNI_CAP_BIT_TYPES OMNI_U_CONST(0x01)                                                                        // | || [PIN] BIT_01    ||
/** @brief Floor 4A Leaf 1 bit: capabilities/envelope.h (0x02). */                                                   // | || [O.3.1] DOC_B02 ||
#define OMNI_CAP_BIT_ENVELOPE OMNI_U_CONST(0x02)                                                                     // | || [PIN] BIT_02    ||
/** @brief Floor 4A cumulative mask through Leaf 1: types + envelope (0x03). */                                      // | || [O.3.1] DOC_M03 ||
#define OMNI_CAP_MASK_ENVELOPE OMNI_U_CONST(0x03)                                                                    // | || [PIN] MSK_03    ||
/** @brief Floor 4A Leaf 2 bit: capabilities/bus.h (0x04). */                                                        // | || [O.3.1] DOC_B04 ||
#define OMNI_CAP_BIT_BUS OMNI_U_CONST(0x04)                                                                          // | || [PIN] BIT_04    ||
/** @brief Floor 4A cumulative mask through Leaf 2: types + envelope + bus (0x07). */                                // | || [O.3.1] DOC_M07 ||
#define OMNI_CAP_MASK_BUS OMNI_U_CONST(0x07)                                                                         // | || [PIN] MSK_07    ||
/** @brief Floor 4A Leaf 3 bit: capabilities/probe.h (0x08). */                                                      // | || [O.3.1] DOC_B08 ||
#define OMNI_CAP_BIT_PROBE OMNI_U_CONST(0x08)                                                                        // | || [PIN] BIT_08    ||
/** @brief Floor 4A full 4-leaf active sub-hub mask: types|envelope|bus|probe (0x0F). */                             // | || [O.3.1] DOC_M0F ||
#define OMNI_CAP_MASK_ALL OMNI_U_CONST(0x0F)                                                                       // ==| || [PIN] MSK_0F    ||
/** @brief Total atomic leaves governed under Floor 4A capabilities.h sub-hub (4). */                                // | || [O.3.1] DOC_LCT ||
#define OMNI_CAP_LEAF_COUNT OMNI_U_CONST(4)                                                                          // | || [PIN] LEAVES=4  ||
/** @brief Distinct coherent Floor 4A DAG activation masks (0x00, 0x01, 0x03, 0x07, 0x0F = 5). */                    // | || [O.3.1] DOC_CST ||
#define OMNI_CAP_COHERENT_STATES OMNI_U_CONST(5)                                                                     // | || [PIN] COHER=5   ||
/** @brief Domain 0 ID: SIMD & Vector acceleration lane (bits 0..7). */                                              // | || [O.3.1] DOC_DM0 ||
#define OMNI_CAP_DOM_SIMD_VECTOR OMNI_U_CONST(0)                                                                     // | || [PIN] DOM0=0    ||
/** @brief Domain 1 ID: Bit-manipulation & ALU scalar acceleration lane (bits 8..15). */                             // | || [O.3.1] DOC_DM1 ||
#define OMNI_CAP_DOM_BIT_ALU OMNI_U_CONST(1)                                                                         // | || [PIN] DOM1=1    ||
/** @brief Domain 2 ID: Cryptographic & Integrity hashing lane (bits 16..23). */                                     // | || [O.3.1] DOC_DM2 ||
#define OMNI_CAP_DOM_CRYPTO_HASH OMNI_U_CONST(2)                                                                     // | || [PIN] DOM2=2    ||
/** @brief Domain 3 ID: Atomics, Ordering & Core Sync lane (bits 24..31). */                                         // | || [O.3.1] DOC_DM3 ||
#define OMNI_CAP_DOM_ATOMICS_SYNC OMNI_U_CONST(3)                                                                    // | || [PIN] DOM3=3    ||
/** @brief Domain 4 ID: Memory Security, W^X & Isolation Guard lane (bits 32..39). */                                // | || [O.3.1] DOC_DM4 ||
#define OMNI_CAP_DOM_SECURITY_MMU OMNI_U_CONST(4)                                                                    // | || [PIN] DOM4=4    ||
/** @brief Domain 5 ID: Platform, Timing & Boot Telemetry lane (bits 40..47). */                                     // | || [O.3.1] DOC_DM5 ||
#define OMNI_CAP_DOM_PLATFORM_BOOT OMNI_U_CONST(5)                                                                   // | || [PIN] DOM5=5    ||
/** @brief Bit shift for Domain 0 SIMD & Vector band (0). */                                                         // | || [O.3.1] DOC_SH0 ||
#define OMNI_CAP_DOM_SIMD_SHIFT OMNI_U_CONST(0)                                                                      // | || [PIN] SH0=0     ||
/** @brief Bit shift for Domain 1 Bit/ALU band (8). */                                                               // | || [O.3.1] DOC_SH1 ||
#define OMNI_CAP_DOM_ALU_SHIFT OMNI_U_CONST(8)                                                                       // | || [PIN] SH1=8     ||
/** @brief Bit shift for Domain 2 Crypto/Hash band (16). */                                                          // | || [O.3.1] DOC_SH2 ||
#define OMNI_CAP_DOM_CRYPTO_SHIFT OMNI_U_CONST(16)                                                                   // | || [PIN] SH2=16    ||
/** @brief Bit shift for Domain 3 Atomics/Sync band (24). */                                                         // | || [O.3.1] DOC_SH3 ||
#define OMNI_CAP_DOM_ATOMICS_SHIFT OMNI_U_CONST(24)                                                                  // | || [PIN] SH3=24    ||
/** @brief Bit shift for Domain 4 Security/MMU band (32). */                                                         // | || [O.3.1] DOC_SH4 ||
#define OMNI_CAP_DOM_SECURITY_SHIFT OMNI_U_CONST(32)                                                                 // | || [PIN] SH4=32    ||
/** @brief Bit shift for Domain 5 Platform/Boot band (40). */                                                        // | || [O.3.1] DOC_SH5 ||
#define OMNI_CAP_DOM_PLATFORM_SHIFT OMNI_U_CONST(40)                                                                 // | || [PIN] SH5=40    ||
/** @brief Bit 0 (Dom 0): Baseline 128-bit SIMD (SSE2 / NEON / WASM SIMD128 / RVV128). */                            // | || [D0] DOC_B00    ||
#define OMNI_CAP_BIT_SIMD_128 OMNI_U_CONST(0)                                                                        // | || [D0] BIT_00     ||
/** @brief Bit 1 (Dom 0): Extended 128-bit integer/shuffle SIMD (SSSE3..SSE4.2 / NEON+). */                          // | || [D0] DOC_B01    ||
#define OMNI_CAP_BIT_SIMD_128_EXT OMNI_U_CONST(1)                                                                    // | || [D0] BIT_01     ||
/** @brief Bit 2 (Dom 0): Wide 256-bit SIMD registers (AVX / AVX2; requires OS_SAVE_OK). */                          // | || [D0] DOC_B02    ||
#define OMNI_CAP_BIT_SIMD_256 OMNI_U_CONST(2)                                                                        // | || [D0] BIT_02     ||
/** @brief Bit 3 (Dom 0): Hardware FMA3 & FP16 vector conversion/arithmetic. */                                      // | || [D0] DOC_B03    ||
#define OMNI_CAP_BIT_SIMD_FMA_FP16 OMNI_U_CONST(3)                                                                   // | || [D0] BIT_03     ||
/** @brief Bit 4 (Dom 0): Wide 512-bit SIMD registers (AVX-512F/BW/VL; requires OS_SAVE_OK). */                      // | || [D0] DOC_B04    ||
#define OMNI_CAP_BIT_SIMD_512 OMNI_U_CONST(4)                                                                        // | || [D0] BIT_04     ||
/** @brief Bit 5 (Dom 0): Scalable vector length (ARM SVE/SVE2 / RISC-V RVV 1.0; OS_SAVE_OK). */                     // | || [D0] DOC_B05    ||
#define OMNI_CAP_BIT_SIMD_SCALABLE OMNI_U_CONST(5)                                                                   // | || [D0] BIT_05     ||
/** @brief Bit 6 (Dom 0): OS/Kernel vector-state save enabled (OSXSAVE / FPCSR / mstatus.VS). */                     // | || [D0] DOC_B06    ||
#define OMNI_CAP_BIT_SIMD_OS_SAVE_OK OMNI_U_CONST(6)                                                               // ==| || [D0] BIT_06     ||
/** @brief Bit 7 (Dom 0): Integer dot-product & VNNI matrix-accumulate instructions. */                              // | || [D0] DOC_B07    ||
#define OMNI_CAP_BIT_SIMD_DOTPROD_VNNI OMNI_U_CONST(7)                                                               // | || [D0] BIT_07     ||
/** @brief Bit 8 (Dom 1): Fast hardware leading/trailing zero count (LZCNT/TZCNT / CLZ / Zbb). */                    // | || [D1] DOC_B08    ||
#define OMNI_CAP_BIT_ALU_CLZ_CTZ OMNI_U_CONST(8)                                                                     // | || [D1] BIT_08     ||
/** @brief Bit 9 (Dom 1): Hardware population count instruction (POPCNT / CNT / Zbb CPOP). */                        // | || [D1] DOC_B09    ||
#define OMNI_CAP_BIT_ALU_POPCNT OMNI_U_CONST(9)                                                                      // | || [D1] BIT_09     ||
/** @brief Bit 10 (Dom 1): Bit-manipulation group 1 (BMI1 / Zbb bit-clear/extract). */                               // | || [D1] DOC_B10    ||
#define OMNI_CAP_BIT_ALU_BMI1 OMNI_U_CONST(10)                                                                       // | || [D1] BIT_10     ||
/** @brief Bit 11 (Dom 1): Bit-manipulation group 2 (BMI2 PDEP/PEXT / MULX / Zbs). */                                // | || [D1] DOC_B11    ||
#define OMNI_CAP_BIT_ALU_BMI2 OMNI_U_CONST(11)                                                                       // | || [D1] BIT_11     ||
/** @brief Bit 12 (Dom 1): Single-cycle byte-swap & bit-reverse (BSWAP / REV / Zbb REV8). */                         // | || [D1] DOC_B12    ||
#define OMNI_CAP_BIT_ALU_BSWAP_REV OMNI_U_CONST(12)                                                                  // | || [D1] BIT_12     ||
/** @brief Bit 13 (Dom 1): Carry-less polynomial multiply (PCLMULQDQ / PMULL / Zbc). */                              // | || [D1] DOC_B13    ||
#define OMNI_CAP_BIT_ALU_CLMUL OMNI_U_CONST(13)                                                                      // | || [D1] BIT_13     ||
/** @brief Bit 14 (Dom 1): Hardware bitfield extract/insert & rotate (RORX / UBFX / Zbb ROL). */                     // | || [D1] DOC_B14    ||
#define OMNI_CAP_BIT_ALU_BITFIELD_OPS OMNI_U_CONST(14)                                                               // | || [D1] BIT_14     ||
/** @brief Bit 15 (Dom 1): Native 64x64->128 widening multiply & carry-add (ADX / UMULH / MULHU). */                 // | || [D1] DOC_B15    ||
#define OMNI_CAP_BIT_ALU_MUL128 OMNI_U_CONST(15)                                                                     // | || [D1] BIT_15     ||
/** @brief Bit 16 (Dom 2): Hardware CRC32 / CRC32C checksum acceleration. */                                         // | || [D2] DOC_B16    ||
#define OMNI_CAP_BIT_CRYPTO_CRC32 OMNI_U_CONST(16)                                                                   // | || [D2] BIT_16     ||
/** @brief Bit 17 (Dom 2): Hardware AES block cipher rounds (AES-NI / ARMv8 AES / Zkn). */                           // | || [D2] DOC_B17    ||
#define OMNI_CAP_BIT_CRYPTO_AES OMNI_U_CONST(17)                                                                     // | || [D2] BIT_17     ||
/** @brief Bit 18 (Dom 2): Hardware SHA-256 compression instructions (SHA-NI / ARM SHA2 / Zknh). */                  // | || [D2] DOC_B18    ||
#define OMNI_CAP_BIT_CRYPTO_SHA256 OMNI_U_CONST(18)                                                                  // | || [D2] BIT_18     ||
/** @brief Bit 19 (Dom 2): Hardware SHA-512 / SHA-3 digest acceleration. */                                          // | || [D2] DOC_B19    ||
#define OMNI_CAP_BIT_CRYPTO_SHA512 OMNI_U_CONST(19)                                                                  // | || [D2] BIT_19     ||
/** @brief Bit 20 (Dom 2): Vectorized wide AES / multi-block VPCLMULQDQ acceleration. */                             // | || [D2] DOC_B20    ||
#define OMNI_CAP_BIT_CRYPTO_VAES_WIDE OMNI_U_CONST(20)                                                               // | || [D2] BIT_20     ||
/** @brief Bit 21 (Dom 2): Hardware GHASH / Poly1305 authenticated-encryption acceleration. */                       // | || [D2] DOC_B21    ||
#define OMNI_CAP_BIT_CRYPTO_GHASH_POLY OMNI_U_CONST(21)                                                              // | || [D2] BIT_21     ||
/** @brief Bit 22 (Dom 2): Data-Independent Timing mode (DOIT / ARM DIT / Zkt constant-time). */                     // | || [D2] DOC_B22    ||
#define OMNI_CAP_BIT_CRYPTO_CONST_TIME_DIT OMNI_U_CONST(22)                                                          // | || [D2] BIT_22     ||
/** @brief Bit 23 (Dom 2): Cryptographic entropy seed instruction (RDSEED / RNDRRS / Zkr). */                        // | || [D2] DOC_B23    ||
#define OMNI_CAP_BIT_CRYPTO_HW_SEED OMNI_U_CONST(23)                                                                 // | || [D2] BIT_23     ||
/** @brief Bit 24 (Dom 3): Native lock-free 64-bit compare-and-swap (CMPXCHG8B/64 / CAS / AMO). */                   // | || [D3] DOC_B24    ||
#define OMNI_CAP_BIT_ATOM_CAS64 OMNI_U_CONST(24)                                                                     // | || [D3] BIT_24     ||
/** @brief Bit 25 (Dom 3): Native double-width 128-bit CAS (CMPXCHG16B / CASP / Zacas). */                           // | || [D3] DOC_B25    ||
#define OMNI_CAP_BIT_ATOM_CAS128 OMNI_U_CONST(25)                                                                    // | || [D3] BIT_25     ||
/** @brief Bit 26 (Dom 3): Single-instruction atomic RMW (ARMv8.1 LSE / RISC-V Zaamo). */                            // | || [D3] DOC_B26    ||
#define OMNI_CAP_BIT_ATOM_FAST_LSE_AMO OMNI_U_CONST(26)                                                              // | || [D3] BIT_26     ||
/** @brief Bit 27 (Dom 3): Load-Linked / Store-Conditional reservation pairs (LDXR/STXR / LR/SC). */                 // | || [D3] DOC_B27    ||
#define OMNI_CAP_BIT_ATOM_LL_SC OMNI_U_CONST(27)                                                                     // | || [D3] BIT_27     ||
/** @brief Bit 28 (Dom 3): Low-power spin-wait pause/yield hint (PAUSE / YIELD / Zihintpause). */                    // | || [D3] DOC_B28    ||
#define OMNI_CAP_BIT_ATOM_PAUSE_YIELD OMNI_U_CONST(28)                                                               // | || [D3] BIT_28     ||
/** @brief Bit 29 (Dom 3): Hardware Total Store Ordering guarantee (x86 TSO / Ztso). */                              // | || [D3] DOC_B29    ||
#define OMNI_CAP_BIT_ATOM_TSO_ORDER OMNI_U_CONST(29)                                                                 // | || [D3] BIT_29     ||
/** @brief Bit 30 (Dom 3): Sequential-consistency memory fence (MFENCE / DMB ISH / FENCE RW). */                     // | || [D3] DOC_B30    ||
#define OMNI_CAP_BIT_ATOM_SEQ_FENCE OMNI_U_CONST(30)                                                                 // | || [D3] BIT_30     ||
/** @brief Bit 31 (Dom 3): User/supervisor address-wait monitor (WAITPKG / WFE / Zawrs). */                          // | || [D3] DOC_B31    ||
#define OMNI_CAP_BIT_ATOM_WAIT_PKG OMNI_U_CONST(31)                                                                  // | || [D3] BIT_31     ||
/** @brief Bit 32 (Dom 4): Hardware non-executable page bit enforcing W^X (NX/XD / XN / PTE.X). */                   // | || [D4] DOC_B32    ||
#define OMNI_CAP_BIT_SEC_WX_NX_PAGE OMNI_U_CONST(32)                                                               // ==| || [D4] BIT_32     ||
/** @brief Bit 33 (Dom 4): Supervisor user-page execution guard (SMEP / PXN / SUM). */                               // | || [D4] DOC_B33    ||
#define OMNI_CAP_BIT_SEC_SUP_EXEC_GUARD OMNI_U_CONST(33)                                                             // | || [D4] BIT_33     ||
/** @brief Bit 34 (Dom 4): Supervisor user-page access guard (SMAP / PAN / SUM). */                                  // | || [D4] DOC_B34    ||
#define OMNI_CAP_BIT_SEC_SUP_READ_GUARD OMNI_U_CONST(34)                                                             // | || [D4] BIT_34     ||
/** @brief Bit 35 (Dom 4): Return shadow stack or pointer auth (CET-SS / ARM PAC / Zicfiss). */                      // | || [D4] DOC_B35    ||
#define OMNI_CAP_BIT_SEC_SHADOW_PAC OMNI_U_CONST(35)                                                                 // | || [D4] BIT_35     ||
/** @brief Bit 36 (Dom 4): Indirect-branch landing-pad enforcement (CET-IBT / ARM BTI / Zicfilp). */                 // | || [D4] DOC_B36    ||
#define OMNI_CAP_BIT_SEC_BRANCH_BTI OMNI_U_CONST(36)                                                                 // | || [D4] BIT_36     ||
/** @brief Bit 37 (Dom 4): Hardware domain memory protection keys / PMP regions (PKU / PMP). */                      // | || [D4] DOC_B37    ||
#define OMNI_CAP_BIT_SEC_PMP_PKU OMNI_U_CONST(37)                                                                    // | || [D4] BIT_37     ||
/** @brief Bit 38 (Dom 4): Speculative execution barrier support (LFENCE / CSDB / IBRS / SSBS). */                   // | || [D4] DOC_B38    ||
#define OMNI_CAP_BIT_SEC_SPEC_BARRIER OMNI_U_CONST(38)                                                               // | || [D4] BIT_38     ||
/** @brief Bit 39 (Dom 4): Hardware memory tagging or inline ECC fault detection (MTE / ECC). */                     // | || [D4] DOC_B39    ||
#define OMNI_CAP_BIT_SEC_MEM_TAG_ECC OMNI_U_CONST(39)                                                                // | || [D4] BIT_39     ||
/** @brief Bit 40 (Dom 5): Hardware monotonic cycle/time counter (RDTSC / CNTVCT / rdtime). */                       // | || [D5] DOC_B40    ||
#define OMNI_CAP_BIT_BOOT_MONO_COUNTER OMNI_U_CONST(40)                                                              // | || [D5] BIT_40     ||
/** @brief Bit 41 (Dom 5): Constant-rate invariant timer across P-states (TSC / CNTFRQ). */                          // | || [D5] DOC_B41    ||
#define OMNI_CAP_BIT_BOOT_INVARIANT_FREQ OMNI_U_CONST(41)                                                            // | || [D5] BIT_41     ||
/** @brief Bit 42 (Dom 5): Hardware DRBG random instruction (RDRAND / RNDR). */                                      // | || [D5] DOC_B42    ||
#define OMNI_CAP_BIT_BOOT_HW_RAND OMNI_U_CONST(42)                                                                   // | || [D5] BIT_42     ||
/** @brief Bit 43 (Dom 5): Early firmware/UART serial diagnostic console available. */                               // | || [D5] DOC_B43    ||
#define OMNI_CAP_BIT_BOOT_SERIAL_EARLY OMNI_U_CONST(43)                                                              // | || [D5] BIT_43     ||
/** @brief Bit 44 (Dom 5): Linear boot framebuffer surface mapped for early display/Cornerstone. */                  // | || [D5] DOC_B44    ||
#define OMNI_CAP_BIT_BOOT_LINEAR_FB OMNI_U_CONST(44)                                                                 // | || [D5] BIT_44     ||
/** @brief Bit 45 (Dom 5): Running under a hypervisor guest environment (CPUID.1.ECX[31]). */                        // | || [D5] DOC_B45    ||
#define OMNI_CAP_BIT_BOOT_HYPERVISOR_GUEST OMNI_U_CONST(45)                                                          // | || [D5] BIT_45     ||
/** @brief Bit 46 (Dom 5): Virtualization host extensions present (VMX/SVM / EL2 / H-ext). */                        // | || [D5] DOC_B46    ||
#define OMNI_CAP_BIT_BOOT_VIRT_HOST OMNI_U_CONST(46)                                                                 // | || [D5] BIT_46     ||
/** @brief Bit 47 (Dom 5): Hardware debug/trace sink or semihosting channel attached. */                             // | || [D5] DOC_B47    ||
#define OMNI_CAP_BIT_BOOT_DEBUG_SINK OMNI_U_CONST(47)                                                                // | || [D5] BIT_47     ||
/** @brief Dom 0 wide-SIMD bits gated by bit 6 OS_SAVE_OK (bits 2|4|5 = 0x34). */                                    // | || [O.3.1] DOC_WSM ||
#define OMNI_CAP_WIDE_SIMD_DOM0_MASK OMNI_U_CONST(0x34)                                                              // | || [PIN] WSM_34    ||
/** @brief Scalar baseline vector width in bytes when no SIMD bit is active (8 B). */                                // | || [O.3.1] DOC_SW8 ||
#define OMNI_CAP_SIMD_SCALAR_BYTES OMNI_U_CONST(8)                                                                   // | || [PIN] SIMD_8B   ||
/** @brief 128-bit SIMD register width in bytes (16 B). */                                                           // | || [O.3.1] DOC_S16 ||
#define OMNI_CAP_SIMD_128_BYTES OMNI_U_CONST(16)                                                                     // | || [PIN] SIMD_16B  ||
/** @brief 256-bit SIMD register width in bytes (32 B). */                                                           // | || [O.3.1] DOC_S32 ||
#define OMNI_CAP_SIMD_256_BYTES OMNI_U_CONST(32)                                                                     // | || [PIN] SIMD_32B  ||
/** @brief 512-bit / scalable SIMD register width baseline in bytes (64 B). */                                       // | || [O.3.1] DOC_S64 ||
#define OMNI_CAP_SIMD_512_BYTES OMNI_U_CONST(64)                                                                     // | || [PIN] SIMD_64B  ||
/** @brief Mode lane bit 0: 48-bit vocabulary, 6-domain slice & query ops active (0x01). */                          // | || [O.3.1] DOC_M0  ||
#define OMNI_CAP_TYPES_MODE_VOCAB OMNI_U_CONST(0x01)                                                                 // | || [PIN] MODE_VCB  ||
/** @brief Mode lane bit 1: 24B CapSet triad build, coherence & ct_equal ops active (0x02). */                       // | || [O.3.1] DOC_M1  ||
#define OMNI_CAP_TYPES_MODE_CAPSET OMNI_U_CONST(0x02)                                                                // | || [PIN] MODE_SET  ||
/** @brief Mode lane bit 2: wide-SIMD OS_SAVE_OK bit 6 gating active (0x04). */                                      // | || [O.3.1] DOC_M2  ||
#define OMNI_CAP_TYPES_MODE_OS_SAVE OMNI_U_CONST(0x04)                                                               // | || [PIN] MODE_OSS  ||
/** @brief Mode lane bit 3: mandatory upper 16-bit [48..63] reserved-zero lock (0x08). */                            // | || [O.3.1] DOC_M3  ||
#define OMNI_CAP_TYPES_MODE_RSV_LOCK OMNI_U_CONST(0x08)                                                            // ==| || [PIN] RSV_LOCK  ||
/** @brief Full 4-lane Floor 4A Leaf 0 Capability Types mode mask (0x0F). */                                         // | || [O.3.1] DOC_MAL ||
#define OMNI_CAP_TYPES_MODE_ALL OMNI_U_CONST(0x0F)                                                                   // | || [PIN] MODE_0F   ||
/** @brief Total operational lanes governed by OMNI_CAP_TYPES_MODE_ALL (4). */                                       // | || [O.3.1] DOC_MCT ||
#define OMNI_CAP_TYPES_MODE_COUNT OMNI_U_CONST(4)                                                                    // | || [PIN] MODES=4   ||
/** @brief Required upstream Floor 0 prelude.h full Twin-Wing active mask (0xFF). */                                 // | || [O.3.1] DOC_UP0 ||
#define OMNI_CAP_TYPES_UPSTREAM_PRELUDE_MASK OMNI_U_CONST(0xFF)                                                      // | || [PIN] UP_PRE_FF ||
/** @brief Required upstream Floor 1 chassis/target.h baton bit (0x01). */                                           // | || [O.3.1] DOC_UPT ||
#define OMNI_CAP_TYPES_UPSTREAM_TARGET_BIT OMNI_U_CONST(0x01)                                                        // | || [PIN] UP_TGT_01 ||
/** @brief Required upstream Floor 1 chassis/cells.h baton bit (0x04). */                                            // | || [O.3.1] DOC_UPC ||
#define OMNI_CAP_TYPES_UPSTREAM_CELLS_BIT OMNI_U_CONST(0x04)                                                         // | || [PIN] UP_CEL_04 ||
/** @brief Required upstream Floor 2A sentinels/codes.h baton bit (0x01). */                                         // | || [O.3.1] DOC_UP2 ||
#define OMNI_CAP_TYPES_UPSTREAM_CODES_BIT OMNI_U_CONST(0x01)                                                         // | || [PIN] UP_CDS_01 ||
/** @brief Floor 4A Leaf 0 own DAG bit (0x01 = capabilities/types.h). */                                             // | || [O.3.1] DOC_LBT ||
#define OMNI_CAP_TYPES_LEAF_BIT OMNI_CAP_BIT_TYPES                                                                   // | || [PIN] LEAF_01   ||
/** @brief Floor 4A Leaf 0 baton bit handed forward to envelope/bus/probe/capabilities (0x01). */                    // | || [O.3.1] DOC_BTB ||
#define OMNI_CAP_TYPES_BATON_BIT OMNI_CAP_TYPES_LEAF_BIT                                                           // ==| || [PIN] BATON_01  ||
/** @brief Cumulative Floor 4A mask through Leaf 0 (types = 0x01). */                                                // | || [O.3.1] DOC_CMK ||
#define OMNI_CAP_TYPES_CUMULATIVE_MASK OMNI_CAP_TYPES_LEAF_BIT                                                       // | || [PIN] CUMUL_01  ||
/** @brief Uniform 4-macro baton alias matching cumulative mask (0x01). */                                           // | || [O.3.1] DOC_BMK ||
#define OMNI_CAP_TYPES_BATON_MASK OMNI_CAP_TYPES_CUMULATIVE_MASK                                                     // | || [PIN] BMASK_01  ||
/** @brief Exact ABI byte size of 3x64-bit omnicode_cap_set_t POD (24 B). */                                         // | || [O.3.1] DOC_CSB ||
#define OMNI_CAP_SET_BYTES OMNI_U_CONST(24)                                                                          // | || [PIN] SET_24B   ||
/** @brief Exact ABI byte size of Leaf 0 omnicode_cap_types_cfg_t POD (8 B). */                                      // | || [O.3.1] DOC_CFB ||
#define OMNI_CAP_TYPES_CFG_BYTES OMNI_U_CONST(8)                                                                     // | || [PIN] CFG_8B    ||
/** @brief Exact ABI byte size of Leaf 0 omnicode_cap_types_flight_card_t POD (20 B). */                             // | || [O.3.1] DOC_FCB ||
#define OMNI_CAP_TYPES_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                            // | || [PIN] FC_20B    ||
/** @brief Exact ABI byte size of Floor 5 hydration omnicode_cap_domain_spec_t POD (16 B). */                        // | || [O.3.1] DOC_DSB ||
#define OMNI_CAP_DOMAIN_SPEC_BYTES OMNI_U_CONST(16)                                                                  // | || [PIN] DSP_16B   ||
/** @brief Exact ABI byte size of Floor 5 hydration omnicode_cap_domain_table_t POD (104 B). */                      // | || [O.3.1] DOC_DTB ||
#define OMNI_CAP_DOMAIN_TABLE_BYTES OMNI_U_CONST(104)                                                                // | || [PIN] DTB_104B  ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors, 64-Bit Domain Masks, Feature Enums & Fault Probes (!__ASSEMBLER__) ]-----  | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 4A Leaf 0 axioms for IDE tooling. */                             // | || [O.3.2] DOC_AX  ||
enum omnicode_cap_types_axioms {                                                                                     // | || [O.3.2] EN_AX   ||
  OMNI_CAP_TYPES_AXIOM_REV = 5,         /**< Immutable Rev 5 Leaf 0 ABI version pin. */                              // | || [AX] REV=5      ||
  OMNI_CAP_TYPES_AXIOM_DOMAINS = 6,     /**< Six 8-bit hardware capability domains. */                               // | || [AX] DOMS=6     ||
  OMNI_CAP_TYPES_AXIOM_BITS = 48,       /**< Canonical 48 active cross-ISA capability bits. */                       // | || [AX] BITS=48    ||
  OMNI_CAP_TYPES_AXIOM_SET_BYTES = 24,  /**< Fixed 24-byte CapSet triad POD size. */                                 // | || [AX] SET=24     ||
  OMNI_CAP_TYPES_AXIOM_CFG_BYTES = 8,   /**< Fixed 8-byte Leaf 0 policy POD size. */                                 // | || [AX] CFG=8      ||
  OMNI_CAP_TYPES_AXIOM_FC_BYTES = 20,   /**< Fixed 20-byte Leaf 0 Flight Card POD size. */                           // | || [AX] FC=20      ||
  OMNI_CAP_TYPES_AXIOM_BATON = 0x01     /**< Floor 4A Leaf 0 baton bit handed to envelope.h. */                      // | || [AX] BATON=0X01 ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Active low 48-bit capability mask inside @-8 whose/rights (bits 0..47). */                                // | || [O.3.2] DOC_V48 ||
#define OMNI_CAP_VALID_MASK48 ((uint64_t)0x0000FFFFFFFFFFFFULL)                                                    // ==| || [PIN] VALID_48  ||
/** @brief Reserved high 16-bit zero-enforced mask inside @-8 whose/rights (bits 48..63). */                         // | || [O.3.2] DOC_R16 ||
#define OMNI_CAP_RESERVED_MASK16 ((uint64_t)0xFFFF000000000000ULL)                                                 // ==| || [PIN] RSV_16    ||
/** @brief Full 64-bit all-ones reference mask (~0ULL) verifying 48+16 partition. */                                 // | || [O.3.2] DOC_F64 ||
#define OMNI_CAP_FULL_WORD64 (~((uint64_t)0U))                                                                       // | || [PIN] FULL_64   ||
/** @brief Domain 0 (SIMD/Vector) 64-bit mask covering bits 0..7. */                                                 // | || [O.3.2] DOC_D0M ||
#define OMNI_CAP_DOM0_MASK64 ((uint64_t)0x00000000000000FFULL)                                                       // | || [PIN] DOM0_M64  ||
/** @brief Domain 1 (Bit/ALU) 64-bit mask covering bits 8..15. */                                                    // | || [O.3.2] DOC_D1M ||
#define OMNI_CAP_DOM1_MASK64 ((uint64_t)0x000000000000FF00ULL)                                                       // | || [PIN] DOM1_M64  ||
/** @brief Domain 2 (Crypto/Hash) 64-bit mask covering bits 16..23. */                                               // | || [O.3.2] DOC_D2M ||
#define OMNI_CAP_DOM2_MASK64 ((uint64_t)0x0000000000FF0000ULL)                                                       // | || [PIN] DOM2_M64  ||
/** @brief Domain 3 (Atomics/Sync) 64-bit mask covering bits 24..31. */                                              // | || [O.3.2] DOC_D3M ||
#define OMNI_CAP_DOM3_MASK64 ((uint64_t)0x00000000FF000000ULL)                                                       // | || [PIN] DOM3_M64  ||
/** @brief Domain 4 (Security/MMU) 64-bit mask covering bits 32..39. */                                              // | || [O.3.2] DOC_D4M ||
#define OMNI_CAP_DOM4_MASK64 ((uint64_t)0x000000FF00000000ULL)                                                       // | || [PIN] DOM4_M64  ||
/** @brief Domain 5 (Platform/Boot) 64-bit mask covering bits 40..47. */                                             // | || [O.3.2] DOC_D5M ||
#define OMNI_CAP_DOM5_MASK64 ((uint64_t)0x0000FF0000000000ULL)                                                       // | || [PIN] DOM5_M64  ||
/** @brief Wide-SIMD 64-bit mask (bits 2|4|5) inside Domain 0 (0x34). */                                             // | || [O.3.2] DOC_W64 ||
#define OMNI_CAP_WIDE_SIMD_MASK64 ((uint64_t)0x0000000000000034ULL)                                                  // | || [PIN] WIDE_M64  ||
/** @brief Cross-domain wide-vec OS gate mask (bits 2|4|5 + bit 20 VAES_WIDE = 0x100034). */                         // | || [O.3.2] DOC_WVO ||
#define OMNI_CAP_WIDE_VEC_OS_GATE_MASK64 ((uint64_t)0x0000000000100034ULL)                                         // ==| || [PIN] WVEC_OS   ||
/** @brief Single-domain 8-bit extraction mask (0xFFULL). */                                                         // | || [O.3.2] DOC_B8M ||
#define OMNI_CAP_DOMAIN_BYTE_MASK64 ((uint64_t)0xFFULL)                                                              // | || [PIN] BYTE_M64  ||
/** @brief Construct 64-bit single-bit flag mask for a verified bit index in [0..47]. */                             // | || [O.3.2] DOC_FLG ||
#define OMNI_CAP_FLAG_MASK64(bit_idx) (((uint64_t)1ULL) << ((uint8_t)(bit_idx)))                                     // | || [PIN] FLAG_M64  ||
/** @brief Hoverable enum of all 6 hardware capability domains partitioning bits 0..47. */                           // | || [O.3.2] DOC_DMN ||
typedef enum omnicode_cap_domain {                                                                                   // | || [O.3.2] EN_DMN  ||
  OMNI_CAP_DOMAIN_SIMD_VECTOR = 0,   /**< Dom 0 (bits 0..7): SIMD & Vector widths + OS save. */                      // | || [DM] DOM0_SIMD  ||
  OMNI_CAP_DOMAIN_BIT_ALU = 1,       /**< Dom 1 (bits 8..15): Bit-manip & ALU scalar ops. */                         // | || [DM] DOM1_ALU   ||
  OMNI_CAP_DOMAIN_CRYPTO_HASH = 2,   /**< Dom 2 (bits 16..23): Crypto, CRC, AES, SHA & DIT. */                       // | || [DM] DOM2_CRYP  ||
  OMNI_CAP_DOMAIN_ATOMICS_SYNC = 3,  /**< Dom 3 (bits 24..31): CAS, LSE/AMO, LL/SC & fences. */                      // | || [DM] DOM3_ATOM  ||
  OMNI_CAP_DOMAIN_SECURITY_MMU = 4,  /**< Dom 4 (bits 32..39): W^X/NX, SMEP/SMAP, PAC & BTI. */                      // | || [DM] DOM4_SEC   ||
  OMNI_CAP_DOMAIN_PLATFORM_BOOT = 5  /**< Dom 5 (bits 40..47): Timers, UART, FB & virt. */                           // | || [DM] DOM5_BOOT  ||
} omnicode_cap_domain_t;                                                                                             // | || [O.3.2] END_DMN ||
/** @brief Hoverable enum pinning all 48 canonical cross-ISA capability bit indices (0..47). */                      // | || [O.3.2] DOC_FTR ||
typedef enum omnicode_cap_feature_bit {                                                                              // | || [O.3.2] EN_FTR  ||
  OMNI_CAP_FEAT_SIMD_128 = 0,              /**< Bit 0: Baseline 128-bit SIMD. */                                     // | || [F] B00_S128    ||
  OMNI_CAP_FEAT_SIMD_128_EXT = 1,          /**< Bit 1: Extended 128-bit SIMD shuffles. */                            // | || [F] B01_S128E   ||
  OMNI_CAP_FEAT_SIMD_256 = 2,              /**< Bit 2: Wide 256-bit SIMD (OS_SAVE_OK). */                            // | || [F] B02_S256    ||
  OMNI_CAP_FEAT_SIMD_FMA_FP16 = 3,         /**< Bit 3: Hardware FMA3 & FP16 vector ops. */                           // | || [F] B03_FMA16   ||
  OMNI_CAP_FEAT_SIMD_512 = 4,              /**< Bit 4: Wide 512-bit SIMD (OS_SAVE_OK). */                            // | || [F] B04_S512    ||
  OMNI_CAP_FEAT_SIMD_SCALABLE = 5,         /**< Bit 5: Scalable SVE/RVV (OS_SAVE_OK). */                             // | || [F] B05_SCAL    ||
  OMNI_CAP_FEAT_SIMD_OS_SAVE_OK = 6,       /**< Bit 6: OS vector context save enabled. */                            // | || [F] B06_OSSV    ||
  OMNI_CAP_FEAT_SIMD_DOTPROD_VNNI = 7,     /**< Bit 7: Integer dot-product / VNNI. */                                // | || [F] B07_DOTP    ||
  OMNI_CAP_FEAT_ALU_CLZ_CTZ = 8,           /**< Bit 8: Hardware CLZ/CTZ bit scan. */                                 // | || [F] B08_CLZ     ||
  OMNI_CAP_FEAT_ALU_POPCNT = 9,            /**< Bit 9: Hardware population count. */                                 // | || [F] B09_POPC    ||
  OMNI_CAP_FEAT_ALU_BMI1 = 10,             /**< Bit 10: Bit-manipulation group 1. */                                 // | || [F] B10_BMI1    ||
  OMNI_CAP_FEAT_ALU_BMI2 = 11,             /**< Bit 11: Bit-manipulation group 2. */                                 // | || [F] B11_BMI2    ||
  OMNI_CAP_FEAT_ALU_BSWAP_REV = 12,        /**< Bit 12: Single-cycle bswap/bit-reverse. */                           // | || [F] B12_BSWP    ||
  OMNI_CAP_FEAT_ALU_CLMUL = 13,            /**< Bit 13: Carry-less polynomial multiply. */                           // | || [F] B13_CLML    ||
  OMNI_CAP_FEAT_ALU_BITFIELD_OPS = 14,     /**< Bit 14: Bitfield extract/insert & rotate. */                         // | || [F] B14_BFLD    ||
  OMNI_CAP_FEAT_ALU_MUL128 = 15,           /**< Bit 15: Native 64x64->128 multiply. */                               // | || [F] B15_M128    ||
  OMNI_CAP_FEAT_CRYPTO_CRC32 = 16,         /**< Bit 16: Hardware CRC32/CRC32C. */                                    // | || [F] B16_CRC     ||
  OMNI_CAP_FEAT_CRYPTO_AES = 17,           /**< Bit 17: Hardware AES block cipher. */                                // | || [F] B17_AES     ||
  OMNI_CAP_FEAT_CRYPTO_SHA256 = 18,        /**< Bit 18: Hardware SHA-256 rounds. */                                  // | || [F] B18_SHA2    ||
  OMNI_CAP_FEAT_CRYPTO_SHA512 = 19,        /**< Bit 19: Hardware SHA-512 / SHA-3. */                                 // | || [F] B19_SHA5    ||
  OMNI_CAP_FEAT_CRYPTO_VAES_WIDE = 20,     /**< Bit 20: Vectorized wide AES / VPCLMUL. */                            // | || [F] B20_VAES    ||
  OMNI_CAP_FEAT_CRYPTO_GHASH_POLY = 21,    /**< Bit 21: Hardware GHASH / Poly1305. */                                // | || [F] B21_GHSH    ||
  OMNI_CAP_FEAT_CRYPTO_CONST_TIME_DIT = 22,/**< Bit 22: Data-independent timing (DIT). */                            // | || [F] B22_DIT     ||
  OMNI_CAP_FEAT_CRYPTO_HW_SEED = 23,       /**< Bit 23: Hardware entropy seed source. */                             // | || [F] B23_SEED    ||
  OMNI_CAP_FEAT_ATOM_CAS64 = 24,           /**< Bit 24: Lock-free 64-bit CAS. */                                     // | || [F] B24_CA64    ||
  OMNI_CAP_FEAT_ATOM_CAS128 = 25,          /**< Bit 25: Double-width 128-bit CAS. */                                 // | || [F] B25_C128    ||
  OMNI_CAP_FEAT_ATOM_FAST_LSE_AMO = 26,    /**< Bit 26: Single-instruction LSE/AMO RMW. */                           // | || [F] B26_LSE     ||
  OMNI_CAP_FEAT_ATOM_LL_SC = 27,           /**< Bit 27: Load-Linked/Store-Conditional. */                            // | || [F] B27_LLSC    ||
  OMNI_CAP_FEAT_ATOM_PAUSE_YIELD = 28,     /**< Bit 28: Low-power spin pause/yield. */                               // | || [F] B28_PAUS    ||
  OMNI_CAP_FEAT_ATOM_TSO_ORDER = 29,       /**< Bit 29: Hardware Total Store Ordering. */                            // | || [F] B29_TSO     ||
  OMNI_CAP_FEAT_ATOM_SEQ_FENCE = 30,       /**< Bit 30: Full sequential memory fence. */                             // | || [F] B30_FENC    ||
  OMNI_CAP_FEAT_ATOM_WAIT_PKG = 31,        /**< Bit 31: Address-wait monitor/WFE. */                                 // | || [F] B31_WPKG    ||
  OMNI_CAP_FEAT_SEC_WX_NX_PAGE = 32,       /**< Bit 32: Hardware NX/XN W^X page bit. */                              // | || [F] B32_WXNX    ||
  OMNI_CAP_FEAT_SEC_SUP_EXEC_GUARD = 33,   /**< Bit 33: Supervisor user-exec guard. */                               // | || [F] B33_SMEP    ||
  OMNI_CAP_FEAT_SEC_SUP_READ_GUARD = 34,   /**< Bit 34: Supervisor user-access guard. */                             // | || [F] B34_SMAP    ||
  OMNI_CAP_FEAT_SEC_SHADOW_PAC = 35,       /**< Bit 35: Shadow stack / pointer auth. */                              // | || [F] B35_PAC     ||
  OMNI_CAP_FEAT_SEC_BRANCH_BTI = 36,       /**< Bit 36: Indirect branch target guard. */                             // | || [F] B36_BTI     ||
  OMNI_CAP_FEAT_SEC_PMP_PKU = 37,          /**< Bit 37: Domain protection keys / PMP. */                             // | || [F] B37_PKU     ||
  OMNI_CAP_FEAT_SEC_SPEC_BARRIER = 38,     /**< Bit 38: Speculation barrier support. */                              // | || [F] B38_SPEC    ||
  OMNI_CAP_FEAT_SEC_MEM_TAG_ECC = 39,      /**< Bit 39: Memory tagging / inline ECC. */                              // | || [F] B39_MTE     ||
  OMNI_CAP_FEAT_BOOT_MONO_COUNTER = 40,    /**< Bit 40: Monotonic hardware counter. */                               // | || [F] B40_MONO    ||
  OMNI_CAP_FEAT_BOOT_INVARIANT_FREQ = 41,  /**< Bit 41: Invariant timer frequency. */                                // | || [F] B41_FREQ    ||
  OMNI_CAP_FEAT_BOOT_HW_RAND = 42,         /**< Bit 42: Hardware DRBG instruction. */                                // | || [F] B42_RAND    ||
  OMNI_CAP_FEAT_BOOT_SERIAL_EARLY = 43,    /**< Bit 43: Early firmware/UART console. */                              // | || [F] B43_UART    ||
  OMNI_CAP_FEAT_BOOT_LINEAR_FB = 44,       /**< Bit 44: Linear boot framebuffer. */                                  // | || [F] B44_LFB     ||
  OMNI_CAP_FEAT_BOOT_HYPERVISOR_GUEST = 45,/**< Bit 45: Guest inside hypervisor. */                                  // | || [F] B45_HYP     ||
  OMNI_CAP_FEAT_BOOT_VIRT_HOST = 46,       /**< Bit 46: Virtualization host support. */                              // | || [F] B46_VIRT    ||
  OMNI_CAP_FEAT_BOOT_DEBUG_SINK = 47       /**< Bit 47: Hardware debug/trace sink. */                                // | || [F] B47_DBG     ||
} omnicode_cap_feature_bit_t;                                                                                        // | || [O.3.2] END_FTR ||
/** @brief Void 16-bit revision poison sentinel (0xFFFF) tripping NULL:HALT (0xF3). */                               // | || [O.3.2] DOC_V16 ||
#define OMNI_CAP_TYPES_VOID_U16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                     // | || [PIN] VOID_U16  ||
/** @brief Void 32-bit table revision poison sentinel (0xFFFFFFFF) tripping NULL:HALT (0xF3). */                     // | || [O.3.2] DOC_V32 ||
#define OMNI_CAP_TYPES_VOID_U32 ((uint32_t)OMNI_U_CONST(0xFFFFFFFF))                                                 // | || [PIN] VOID_U32  ||
/** @brief Void 8-bit poison sentinel (0xFF) tripping NULL:HALT (0xF3). */                                           // | || [O.3.2] DOC_V8  ||
#define OMNI_CAP_TYPES_VOID_U8 ((uint8_t)OMNI_U_CONST(0xFF))                                                         // | || [PIN] VOID_U8   ||
/** @brief Stale Rev 4 version probe verifying -1:ROLLBACK on revision skew. */                                      // | || [O.3.2] DOC_ST4 ||
#define OMNI_CAP_TYPES_STALE_REV4 ((uint16_t)OMNI_U_CONST(4))                                                        // | || [PIN] STALE_R4  ||
/** @brief Disarmed RSV_LOCK mode mask (0x07) proving fail-closed NULL:HALT (-2). */                                 // | || [O.3.2] DOC_NRL ||
#define OMNI_CAP_TYPES_POISON_NO_RSV_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                              // | || [PIN] NO_RSV_07 ||
/** @brief Out-of-ceiling mode mask (0x1F) proving -1:ROLLBACK on high mode bits. */                                 // | || [O.3.2] DOC_HMD ||
#define OMNI_CAP_TYPES_POISON_HIGH_MODE ((uint8_t)OMNI_U_CONST(0x1F))                                                // | || [PIN] HI_MD_1F  ||
/** @brief Narrowed valid mode mask (0x0B = VOCAB|CAPSET|RSV_LOCK) yielding 0:AWAIT. */                              // | || [O.3.2] DOC_NRW ||
#define OMNI_CAP_TYPES_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                   // | || [PIN] NRW_0B    ||
/** @brief Invalid boolean flag probe (2) proving -1:ROLLBACK on non-binary flags. */                                // | || [O.3.2] DOC_BFL ||
#define OMNI_CAP_TYPES_BAD_BOOL_FLAG ((uint8_t)OMNI_U_CONST(2))                                                      // | || [PIN] BAD_BL2   ||
/** @brief Invalid domain count probe (5) proving -1:ROLLBACK when domain_count != 6. */                             // | || [O.3.2] DOC_BDM ||
#define OMNI_CAP_TYPES_BAD_DOM_COUNT ((uint8_t)OMNI_U_CONST(5))                                                      // | || [PIN] BAD_DM5   ||
/** @brief Non-zero reserved pad byte probe (1) proving -1:ROLLBACK on pad drift. */                                 // | || [O.3.2] DOC_BPD ||
#define OMNI_CAP_TYPES_BAD_PAD_BYTE ((uint8_t)OMNI_U_CONST(1))                                                       // | || [PIN] BAD_PD1   ||
/** @brief Dirty 64-bit capability word with bit 48 set proving reserved-zero rejection. */                          // | || [O.3.2] DOC_DRT ||
#define OMNI_CAP_TYPES_PROBE_RSV_DIRTY ((uint64_t)0x0001000000000001ULL)                                             // | || [PIN] RSV_DRTY  ||
/** @brief Clean 48-bit capability word with SIMD128+OS_SAVE+ALU+CRYPTO+ATOM+WX+BOOT set. */                         // | || [O.3.2] DOC_CLN ||
#define OMNI_CAP_TYPES_PROBE_CLEAN48 ((uint64_t)0x0000010101010155ULL)                                               // | || [PIN] CLN_48    ||
/** @brief Probe word claiming SIMD_128 + SIMD_256 + SIMD_512 WITHOUT bit 6 OS_SAVE_OK. */                           // | || [O.3.2] DOC_NOS ||
#define OMNI_CAP_TYPES_PROBE_NO_OSSAVE ((uint64_t)0x0000000000000015ULL)                                             // | || [PIN] NO_OSSV   ||
/** @brief Cross-domain probe: SIMD_128|256 + CRYPTO_AES|VAES_WIDE without OS_SAVE_OK. */                            // | || [O.3.2] DOC_VNO ||
#define OMNI_CAP_TYPES_PROBE_VAES_NO_OS ((uint64_t)0x0000000000120005ULL)                                            // | || [PIN] VAES_NOOS ||
/** @brief Expected mask after OS gate strips SIMD_256 + VAES_WIDE (keeps SIMD_128 + AES). */                        // | || [O.3.2] DOC_VSF ||
#define OMNI_CAP_TYPES_PROBE_VAES_SAFE ((uint64_t)0x0000000000020001ULL)                                             // | || [PIN] VAES_SAFE ||
/** @brief Probe word claiming SIMD_128 + SIMD_256 + SIMD_512 WITH bit 6 OS_SAVE_OK. */                              // | || [O.3.2] DOC_WOS ||
#define OMNI_CAP_TYPES_PROBE_WITH_OSSAVE ((uint64_t)0x0000000000000055ULL)                                           // | || [PIN] WT_OSSV   ||
/** @brief Canary 16-bit rev sentinel (0xC0DE) proving zero mutation on faulted cfg sinks. */                        // | || [O.3.2] DOC_CNR ||
#define OMNI_CAP_TYPES_CANARY_REV ((uint16_t)0xC0DEU)                                                                // | || [PIN] CNY_REV   ||
/** @brief Canary 64-bit mask sentinel proving zero mutation on faulted CapSet sinks. */                             // | || [O.3.2] DOC_CN6 ||
#define OMNI_CAP_TYPES_CANARY_U64 ((uint64_t)0xC0DEC0DE5A5AA5A5ULL)                                                  // | || [PIN] CNY_U64   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Capability Policy Clamps, 24B CapSet & 8B/20B Twin-Rail PODs | Z=0 FALLBACK ]-------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 4 valves & defines 24B CapSet, 8B cfg & 20B Flight Card PODs.   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Leaf 0 policy tunable inside O.3 rails while locking 48-bit/6-domain ABI & zero padding.      | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps 4 Floor 4A valves; O.4.3 defines statuses & 24B/8B/20B PODs.      | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 0 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_CAP_TYPES_HAS_GEN_CONFIG 1                                                                              // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_CAP_TYPES_HAS_GEN_CONFIG                                                                                // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_CAP_TYPES_HAS_GEN_CONFIG 0                                                                              // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 4A Leaf 0 O.4.1 intake seam. */                             // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_CAP_TYPES_HAS_GEN_CONFIG                                                    // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if (OMNI_CAP_TYPES_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                         // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_CAP_TYPES_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_CAP_TYPES_DEF_MODE_MASK) || defined(OMNI_CAP_TYPES_STRICT_RESERVED_ZERO)                          // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or STRICT_RESERVED_ZERO set. */                          // | || [O.4.1] DOC_IN2 ||
#define OMNI_CAP_TYPES_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_CAP_TYPES_REQUIRE_WX_BIT) || defined(OMNI_CAP_PROBE_REQUIRE_OS_VEC_SAVE)                          // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D REQUIRE_WX_BIT or REQUIRE_OS_VEC_SAVE set. */                          // | || [O.4.1] DOC_IN3 ||
#define OMNI_CAP_TYPES_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 capability types fallback applies. */                  // | || [O.4.1] DOC_IN0 ||
#define OMNI_CAP_TYPES_CFG_INJECTED 0                                                                                // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
#ifndef OMNI_CAP_PROBE_OS_VEC_SAVE_INJECTED_                                                                         // | || [O.4.1] CHK_OVI ||
#ifdef OMNI_CAP_PROBE_REQUIRE_OS_VEC_SAVE                                                                            // | || [O.4.1] IF_OVI1 ||
/** @brief Upstream -D latch preserving REQUIRE_OS_VEC_SAVE provenance for Leaf 3 probe.h. */                        // | || [O.4.1] DOC_OV1 ||
#define OMNI_CAP_PROBE_OS_VEC_SAVE_INJECTED_ 1                                                                       // | || [O.4.1] OVI_ON  ||
#else                                                                                                                // | || [O.4.1] EL_OVI0 ||
/** @brief Upstream -D latch preserving REQUIRE_OS_VEC_SAVE provenance (0 = pure fallback). */                       // | || [O.4.1] DOC_OV0 ||
#define OMNI_CAP_PROBE_OS_VEC_SAVE_INJECTED_ 0                                                                       // | || [O.4.1] OVI_OFF ||
#endif                                                                                                               // | || [O.4.1] END_OV1 ||
#endif /* OMNI_CAP_PROBE_OS_VEC_SAVE_INJECTED_ */                                                                    // | || [O.4.1] END_OVI ||
// || | ---[ O.4.2: Quarantined Capability Types Policy Valves & Immutable O.3 Axiom Clamps ]-------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_CAP_TYPES_DEF_MODE_MASK                                                                                 // | || [O.4.2] IF_MOD  ||
/** @brief Quarantined default Leaf 0 mode mask (default 0x0F; bit 3 RSV_LOCK mandatory). */                         // | || [O.4.2] DOC_MOD ||
#define OMNI_CAP_TYPES_DEF_MODE_MASK OMNI_CAP_TYPES_MODE_ALL                                                         // | || [DFLT] MOD=0X0F ||
#endif /* OMNI_CAP_TYPES_DEF_MODE_MASK */                                                                            // | || [O.4.2] END_MOD ||
#ifndef OMNI_CAP_TYPES_STRICT_RESERVED_ZERO                                                                          // | || [O.4.2] IF_RSV  ||
/** @brief Strict zero enforcement on bits 48..63 during CapSet builds (default 1, [0..1]). */                       // | || [O.4.2] DOC_RSV ||
#define OMNI_CAP_TYPES_STRICT_RESERVED_ZERO OMNI_U_CONST(1)                                                          // | || [DFLT] RSV=1    ||
#endif /* OMNI_CAP_TYPES_STRICT_RESERVED_ZERO */                                                                     // | || [O.4.2] END_RSV ||
#ifndef OMNI_CAP_TYPES_REQUIRE_WX_BIT                                                                                // | || [O.4.2] IF_WXB  ||
/** @brief Optional W^X bit 32 requirement in CapSet builds (default 0, [0..1]). */                                  // | || [O.4.2] DOC_WXB ||
#define OMNI_CAP_TYPES_REQUIRE_WX_BIT OMNI_U_CONST(0)                                                                // | || [DFLT] WXB=0    ||
#endif /* OMNI_CAP_TYPES_REQUIRE_WX_BIT */                                                                           // | || [O.4.2] END_WXB ||
#ifndef OMNI_CAP_PROBE_REQUIRE_OS_VEC_SAVE                                                                           // | || [O.4.2] IF_OSS  ||
/** @brief Gate wide SIMD bits 2|4|5 off unless bit 6 OS_SAVE_OK is set (default 1, [0..1]). */                      // | || [O.4.2] DOC_OSS ||
#define OMNI_CAP_PROBE_REQUIRE_OS_VEC_SAVE OMNI_U_CONST(1)                                                           // | || [DFLT] OSS=1    ||
#endif /* OMNI_CAP_PROBE_REQUIRE_OS_VEC_SAVE */                                                                      // | || [O.4.2] END_OSS ||
#if (((OMNI_CAP_TYPES_DEF_MODE_MASK) & OMNI_CAP_TYPES_MODE_RSV_LOCK) == OMNI_U_CONST(0))                             // | || [O.4.2] CLM_RSV ||
#error "O.4 OMNI_CAP_TYPES_DEF_MODE_MASK must keep bit 3 (0x08 RSV_LOCK) armed"                                      // | || [O.4.2] ERR_RSV ||
#endif                                                                                                               // | || [O.4.2] END_CRS ||
#if ((OMNI_CAP_TYPES_DEF_MODE_MASK) > OMNI_CAP_TYPES_MODE_ALL)                                                       // | || [O.4.2] CLM_MMX ||
#error "O.4 OMNI_CAP_TYPES_DEF_MODE_MASK exceeded O.3 4-bit ceiling (0x0F)"                                          // | || [O.4.2] ERR_MMX ||
#endif                                                                                                               // | || [O.4.2] END_CMX ||
#if ((OMNI_CAP_TYPES_STRICT_RESERVED_ZERO) > OMNI_U_CONST(1))                                                        // | || [O.4.2] CLM_SRZ ||
#error "O.4 OMNI_CAP_TYPES_STRICT_RESERVED_ZERO must lie in [0..1]"                                                  // | || [O.4.2] ERR_SRZ ||
#endif                                                                                                               // | || [O.4.2] END_CSZ ||
#if ((OMNI_CAP_TYPES_REQUIRE_WX_BIT) > OMNI_U_CONST(1))                                                              // | || [O.4.2] CLM_WXB ||
#error "O.4 OMNI_CAP_TYPES_REQUIRE_WX_BIT must lie in [0..1]"                                                        // | || [O.4.2] ERR_WXB ||
#endif                                                                                                               // | || [O.4.2] END_CWX ||
#if ((OMNI_CAP_PROBE_REQUIRE_OS_VEC_SAVE) > OMNI_U_CONST(1))                                                         // | || [O.4.2] CLM_OSS ||
#error "O.4 OMNI_CAP_PROBE_REQUIRE_OS_VEC_SAVE must lie in [0..1]"                                                   // | || [O.4.2] ERR_OSS ||
#endif                                                                                                               // | || [O.4.2] END_COS ||
// || | ---[ O.4.3: Quad-State Enums, 24B CapSet POD, 8B Policy Card & 20B Flight Card (!__ASSEMBLER__) ]-------------  | || [O.4.3] ONTOLOGY||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Two-bit orthogonal provenance mask (0=FALLBACK, 1=CONFIG, 2=DATA, 3=CONFIG|DATA). */                      // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_cap_types_source {                                                                             // | || [O.4.3] SRC_ENM ||
  OMNI_CAP_TYPES_SRC_FALLBACK = 0,   /**< 0b00: Pure Block 2 O.4.2 fallback (0:AWAIT baseline). */                   // | || [O.4.3] SRC_FLB ||
  OMNI_CAP_TYPES_SRC_CONFIG = 1,     /**< 0b01: Compile-time config via O.4.1 header or -D. */                       // | || [O.4.3] SRC_CFG ||
  OMNI_CAP_TYPES_SRC_DATA = 2,       /**< 0b10: Verified data/ or caller Leaf 0 policy card. */                      // | || [O.4.3] SRC_DAT ||
  OMNI_CAP_TYPES_SRC_CONFIG_DATA = 3 /**< 0b11: Combined config (1) | data (2) provenance mask. */                   // | || [O.4.3] SRC_CDT ||
} omnicode_cap_types_source_t;                                                                                       // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI control status for Leaf 0 Capability Types resolution & gates (+1..-2). */                 // | || [O.4.3] DOC_T4S ||
typedef enum omnicode_cap_types_status {                                                                             // | || [O.4.3] ST_ENUM ||
  OMNI_CAP_TYPES_PROCEED = 1,   /**< Nominal +1:PROCEED: 0x0F mode, RSV_LOCK & 48b masks ok. */                      // | || [+1] PROCEED    ||
  OMNI_CAP_TYPES_AWAIT = 0,     /**< Balanced 0:AWAIT: fallback, narrowed mode or W^X hold. */                       // | || [0] AWAIT       ||
  OMNI_CAP_TYPES_ROLLBACK = -1, /**< Reject -1:ROLLBACK: stale rev, dirty hi16 or bad cfg. */                        // | || [-1] ROLLBACK   ||
  OMNI_CAP_TYPES_HALT = -2      /**< Fail-closed NULL:HALT (-2): RSV_LOCK off, void or 0xF3. */                      // | || [NULL] HALT     ||
} omnicode_cap_types_status_t;                                                                                       // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_cap_types_cpi_signal {                                                                         // | || [O.4.3] CPI_ENM ||
  OMNI_CAP_TYPES_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed 0xFF/target/cells/codes & 48b ABI. */                   // | || [+1] CPI_CLEAR  ||
  OMNI_CAP_TYPES_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on injected override or narrow. */                     // | || [0] CPI_CATCH   ||
  OMNI_CAP_TYPES_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary signal on corridor/hi16 drift. */                   // | || [-1] CPI_THROW  ||
  OMNI_CAP_TYPES_CPI_TRIP = -2   /**< NULL:TRIP (-2): Mandatory breaker on void or RSV_LOCK off. */                  // | || [NULL] CPI_TRIP ||
} omnicode_cap_types_cpi_signal_t;                                                                                   // | || [O.4.3] CPI_END ||
/** @brief Stack-only 24B POD tracking compiled, live-probed & effective 48-bit capability masks. */                 // | || [O.4.3] DOC_SET ||
typedef struct omnicode_cap_set {                                                                                    // | || [O.4.3] SET_STR ||
  uint64_t compiled_mask48;  /**< Features enabled by target/compiler ISA baseline (bytes 0..7). */                  // | || [POD] COMPILED  ||
  uint64_t probed_mask48;    /**< Features verified live on physical silicon (bytes 8..15). */                       // | || [POD] PROBED    ||
  uint64_t effective_mask48; /**< Safe subset compiled & probed after OS gate (bytes 16..23). */                     // | || [POD] EFFECT    ||
} omnicode_cap_set_t;                                                                                              // ==| || [POD] END_SET   ||
/** @brief Stack-only 16B POD describing one capability domain slice for Floor 5 hydration. */                       // | || [O.4.3] DOC_DSP ||
typedef struct omnicode_cap_domain_spec {                                                                            // | || [O.4.3] DSP_STR ||
  uint64_t mask64;         /**< Canonical 64-bit domain mask 0xFFULL << shift (bytes 0..7). */                       // | || [POD] DM_MSK64  ||
  uint8_t domain_id;       /**< Domain index in [0..5] matching omnicode_cap_domain_t (byte 8). */                   // | || [POD] DM_ID     ||
  uint8_t shift;           /**< Bit shift (0, 8, 16, 24, 32, 40) inside @-8 rights (byte 9). */                      // | || [POD] DM_SHFT   ||
  uint8_t bit_count;       /**< Exact feature bits in band == 8 (byte 10). */                                        // | || [POD] DM_BITS   ||
  uint8_t reserved_pad[5]; /**< Mandatory explicit zero padding bytes locked == 0 (bytes 11..15). */                 // | || [POD] DM_PAD    ||
} omnicode_cap_domain_spec_t;                                                                                      // ==| || [POD] END_DSP   ||
/** @brief Stack-only 104B POD holding all 6 hydrated capability domain descriptors (0 heap). */                     // | || [O.4.3] DOC_DTB ||
typedef struct omnicode_cap_domain_table {                                                                           // | || [O.4.3] DTB_STR ||
  uint32_t interface_rev;                                /**< Rev 5 ABI pin (bytes 0..3). */                         // | || [POD] DT_REV    ||
  uint8_t domain_count;                                  /**< Domain count == 6 (byte 4). */                         // | || [POD] DT_CNT    ||
  uint8_t source;                                        /**< 2-bit provenance 0..3 (byte 5). */                     // | || [POD] DT_SRC    ||
  uint8_t reserved_pad[2];                               /**< Explicit zero pad (bytes 6..7). */                     // | || [POD] DT_PAD    ||
  omnicode_cap_domain_spec_t domains[OMNI_CAP_DOMAIN_COUNT]; /**< 6x16B bands (bytes 8..103). */                     // | || [POD] DT_ARR    ||
} omnicode_cap_domain_table_t;                                                                                     // ==| || [POD] END_DTB   ||
/** @brief Stack-only 8B POD Leaf 0 Capability Types policy card (2B align, 0 pad, #[repr(C)]). */                   // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_cap_types_cfg {                                                                              // | || [O.4.3] CFG_STR ||
  uint16_t interface_rev;         /**< Interface rev matching CAP_TYPES_INTERFACE_REV (0..1). */                     // | || [POD] REV       ||
  uint8_t mode_mask;              /**< Active Leaf 0 mode mask in [0x08..0x0F] (byte 2). */                          // | || [POD] MODE_MSK  ||
  uint8_t strict_reserved_zero;   /**< Reject non-zero hi16 on CapSet build [0..1] (byte 3). */                      // | || [POD] RSV_ZERO  ||
  uint8_t require_wx_bit;         /**< Hold 0:AWAIT when bit 32 W^X/NX is absent [0..1] (byte 4). */                 // | || [POD] REQ_WX    ||
  uint8_t gate_wide_simd_os_save; /**< Strip bits 2|4|5 when bit 6 OS_SAVE is 0 [0..1] (byte 5). */                  // | || [POD] OS_SAVE   ||
  uint8_t domain_count;           /**< Architectural domain count pinned == 6 (byte 6). */                           // | || [POD] DOM_CNT   ||
  uint8_t reserved_pad;           /**< Mandatory zero padding byte locked == 0 (byte 7). */                          // | || [POD] RSV_PAD   ||
} omnicode_cap_types_cfg_t;                                                                                        // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying 48b/6-domain pins, T4 & 0x01 baton. */                            // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_cap_types_flight_card {                                                                      // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev; /**< Interface rev matching OMNI_CAP_TYPES_INTERFACE_REV (0..3). */                        // | || [FC] INTF_REV   ||
  uint16_t feature_bits;  /**< Canonical active capability bit count == 48 (bytes 4..5). */                          // | || [FC] BITS_48    ||
  uint8_t domain_count;   /**< Hardware capability domain count == 6 (byte 6). */                                    // | || [FC] DOMS_6     ||
  uint8_t cap_set_bytes;  /**< Fixed omnicode_cap_set_t POD size == 24 (byte 7). */                                  // | || [FC] SET_24     ||
  uint8_t mode_mask;      /**< Resolved Leaf 0 mode mask in [0x08..0x0F] (byte 8). */                                // | || [FC] MODE_MSK   ||
  uint8_t upstream_mask;  /**< Active upstream Floor 0 prelude mask 0xFF (byte 9). */                                // | || [FC] UP_MASK    ||
  uint8_t source;         /**< Provenance omnicode_cap_types_source_t (0..3, byte 10). */                            // | || [FC] SOURCE     ||
  uint8_t commit_ok;      /**< Closing commit latch (1=pass_on/rest, 0=locked, byte 11). */                          // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;     /**< Block 4 A.1 static/geometry caliber verdict (byte 12). */                             // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;   /**< Block 4 A.2 fault-inversion & CapSet guard verdict (byte 13). */                      // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;      /**< Block 4 A.3 live 4-Signal Quad triad_gate verdict (byte 14). */                       // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;     /**< Block 4 A.4 48-bit/domain/SIMD emergence verdict (byte 15). */                        // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;       /**< Macro CPI- perceptual ground clarity (+1/0/-1/-2, byte 16). */                        // | || [FC] MACRO_CPI  ||
  int8_t micro_si;        /**< Micro -SI execution control state (+1/0/-1/-2, byte 17). */                           // | || [FC] MICRO_SI   ||
  int8_t final_t4;        /**< Twin-rail composite gate meet(macro_cpi, micro_si) (byte 18). */                      // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;     /**< Floor 4A Leaf 0 baton (0x01 on commit_ok=1, else 0, byte 19). */                      // | || [FC] BATON_MSK  ||
} omnicode_cap_types_flight_card_t;                                                                                // ==| || [FC] END_FC     ||
/** @brief Internal narrowing-safe aliases for single-line default POD initializers. */                              // | || [O.4.3] DOC_SH  ||
#define OMNI_CT_R ((uint16_t)OMNI_CAP_TYPES_AXIOM_REV)                                                               // | || [O.4.3] SH_REV  ||
#define OMNI_CT_M ((uint8_t)OMNI_CAP_TYPES_DEF_MODE_MASK)                                                            // | || [O.4.3] SH_MOD  ||
#define OMNI_CT_S ((uint8_t)OMNI_CAP_TYPES_STRICT_RESERVED_ZERO)                                                     // | || [O.4.3] SH_SRZ  ||
#define OMNI_CT_W ((uint8_t)OMNI_CAP_TYPES_REQUIRE_WX_BIT)                                                           // | || [O.4.3] SH_WXB  ||
#define OMNI_CT_O ((uint8_t)OMNI_CAP_PROBE_REQUIRE_OS_VEC_SAVE)                                                      // | || [O.4.3] SH_OSS  ||
#define OMNI_CT_D ((uint8_t)OMNI_CAP_TYPES_AXIOM_DOMAINS)                                                            // | || [O.4.3] SH_DOM  ||
#define OMNI_CT_Z ((uint8_t)OMNI_U_CONST(0))                                                                         // | || [O.4.3] SH_PAD  ||
#define OMNI_CT_DTAIL OMNI_CT_W, OMNI_CT_O, OMNI_CT_D, OMNI_CT_Z                                                     // | || [O.4.3] SH_DTL  ||
/** @brief Compiled active POD initializer built from O.3 rev & O.4 capability types valves. */                      // | || [O.4.3] DOC_INI ||
#define OMNI_CAP_TYPES_DEFAULT_CFG {OMNI_CT_R, OMNI_CT_M, OMNI_CT_S, OMNI_CT_DTAIL}                                  // | || [O.4.3] DFLT_CF ||
/** @brief Internal baseline aliases for un-overridden survival fallback policy card. */                             // | || [O.4.3] DOC_FB  ||
#define OMNI_CT_FM ((uint8_t)OMNI_CAP_TYPES_MODE_ALL)                                                                // | || [O.4.3] FB_MOD  ||
#define OMNI_CT_FS ((uint8_t)OMNI_U_CONST(1))                                                                        // | || [O.4.3] FB_SRZ  ||
#define OMNI_CT_FW ((uint8_t)OMNI_U_CONST(0))                                                                        // | || [O.4.3] FB_WXB  ||
#define OMNI_CT_FO ((uint8_t)OMNI_U_CONST(1))                                                                        // | || [O.4.3] FB_OSS  ||
#define OMNI_CT_FTAIL OMNI_CT_FW, OMNI_CT_FO, OMNI_CT_D, OMNI_CT_Z                                                   // | || [O.4.3] FB_FTL  ||
/** @brief Pure baseline survival fallback POD initializer pinned directly to O.3 ideal rails. */                    // | || [O.4.3] DOC_FBC ||
#define OMNI_CAP_TYPES_FALLBACK_CFG {OMNI_CT_R, OMNI_CT_FM, OMNI_CT_FS, OMNI_CT_FTAIL}                               // | || [O.4.3] FLBK_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Divides hardware capabilities into six clean 8-bit switches (48 bits total), keeps     : || [O.5] HUMAN     ||
// ||   :   reserved bits strictly zero, and makes sure wide vectors only turn on when the OS actually saves them.      : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Completes Static Hemisphere X for Floor 4A Leaf 0 over prelude (0xFF),  : || [O.5] ENGINE    ||
// ||   :   target (0x01), cells (0x04) & codes (0x01): 48 cross-ISA pins, 4 clamped valves, 24B CapSet & 8B/20B Cards. : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : 48 cross-ISA bits, 6 domains, 24B CapSet & 4 clamped valves verified; yielding across OPENING --> BODY.       : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | 48b Hygiene, Policy & 24B CapSet Ops      | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] 48b/6-Dom | [B.2] Policy/DAR | [B.3] CapSet/OS-Save/SIMD | [B.4] WHY & Contract     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Operational Leaf 0 Cogs (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-+ || [B.0] ORG_CHART ||
// || | - [B.1] [Square]   48-Bit & 6-Domain Ops  : clean/scrub, domain/bit/shift/mask, byte slice, query & popcount.   | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> Policy, Meet & DAR     : t4_meet, default/fallback_cfg, validate/resolve & fault_sentinel.   | || [B.0] COG_2     ||
// || | - [B.3] {Circle}   24B CapSet & SIMD Gate : volatile clear, OS_SAVE_OK gate, build, coherent, ct_eq & SIMD B.   | || [B.0] COG_3     ||
// || | - [B.4] {Circle}   Dual WHY & Contract    : Z=-1 stewardship summary & 6-key @body_contract (subsystems=3).     | || [B.0] COG_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] O(1) 48-Bit Mask Hygiene, 6-Domain Byte Slices & Feature Queries | Z=0 COGS ]-----------------+ || [B.1] VOCAB     ||
// || | DOC: WHAT - Enforces bits 48..63==0 hygiene, maps 48 bits across 6 8-bit domains & queries feature flags O(1).  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Dogfoods Floor 0 bits.h popcount64 and guarantees zero UB shifts or reserved-bit leakage into @-8.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 exposes hygiene/domain/slice ops; B.1.2 exposes single/subset queries & active bit counting.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: 48-Bit Reserved-Zero Hygiene & Six-Domain Byte Partition Mappers ]--------------------------------- | || [B.1.1] HYGIENE ||
/** @brief Return true iff a 64-bit capability word leaves reserved bits [48..63] strictly zero. */                  // | || [B.1.1] DOC_CLN ||
OMNI_NODISCARD static inline bool omni_cap_mask48_is_clean(uint64_t mask) OMNI_NOEXCEPT {                            // | || [B.1.1] FN_CLN  ||
  return (mask & OMNI_CAP_RESERVED_MASK16) == (uint64_t)0U;                                                        // ==| || [B.1.1] CLN_RET ||
}                                                                                                                    // | || [B.1.1] END_CLN ||
/** @brief Mask away reserved bits [48..63] returning only active low 48 capability bits. */                         // | || [B.1.1] DOC_SCR ||
OMNI_NODISCARD static inline uint64_t omni_cap_mask48_scrub(uint64_t mask) OMNI_NOEXCEPT {                           // | || [B.1.1] FN_SCR  ||
  return mask & OMNI_CAP_VALID_MASK48;                                                                             // ==| || [B.1.1] SCR_RET ||
}                                                                                                                    // | || [B.1.1] END_SCR ||
/** @brief Return true iff domain index lies strictly inside the 6 hardware domains [0..5]. */                       // | || [B.1.1] DOC_DMV ||
OMNI_NODISCARD static inline bool omni_cap_domain_is_valid(uint8_t domain) OMNI_NOEXCEPT {                           // | || [B.1.1] FN_DMV  ||
  return domain < (uint8_t)OMNI_CAP_DOMAIN_COUNT;                                                                  // ==| || [B.1.1] DMV_RET ||
}                                                                                                                    // | || [B.1.1] END_DMV ||
/** @brief Return true iff feature bit index lies strictly inside active 48-bit range [0..47]. */                    // | || [B.1.1] DOC_BTV ||
OMNI_NODISCARD static inline bool omni_cap_bit_is_valid(uint8_t bit_index) OMNI_NOEXCEPT {                           // | || [B.1.1] FN_BTV  ||
  return bit_index < (uint8_t)OMNI_CAP_FEATURE_BITS;                                                               // ==| || [B.1.1] BTV_RET ||
}                                                                                                                    // | || [B.1.1] END_BTV ||
/** @brief Map valid bit index [0..47] to owning domain [0..5], or OMNI_CAP_DOMAIN_COUNT (6). */                     // | || [B.1.1] DOC_DFB ||
OMNI_NODISCARD static inline uint8_t omni_cap_domain_for_bit(uint8_t bit_index) OMNI_NOEXCEPT {                      // | || [B.1.1] FN_DFB  ||
  if (!omni_cap_bit_is_valid(bit_index)) {                                                                           // | || [B.1.1] DFB_BAD ||
    return (uint8_t)OMNI_CAP_DOMAIN_COUNT;                                                                           // | || [B.1.1] DFB_R6  ||
  }                                                                                                                  // | || [B.1.1] DFB_END ||
  return (uint8_t)(bit_index >> (uint8_t)OMNI_CAP_DOMAIN_LOG2_BITS);                                               // ==| || [B.1.1] DFB_RET ||
}                                                                                                                    // | || [B.1.1] END_DFB ||
/** @brief Return bit shift (0, 8, 16, 24, 32, 40) for valid domain [0..5], else 0 safely. */                        // | || [B.1.1] DOC_DSH ||
OMNI_NODISCARD static inline uint8_t omni_cap_domain_shift(uint8_t domain) OMNI_NOEXCEPT {                           // | || [B.1.1] FN_DSH  ||
  if (!omni_cap_domain_is_valid(domain)) {                                                                           // | || [B.1.1] DSH_BAD ||
    return (uint8_t)0U;                                                                                              // | || [B.1.1] DSH_R0  ||
  }                                                                                                                  // | || [B.1.1] DSH_END ||
  return (uint8_t)(domain << (uint8_t)OMNI_CAP_DOMAIN_LOG2_BITS);                                                  // ==| || [B.1.1] DSH_RET ||
}                                                                                                                    // | || [B.1.1] END_DSH ||
/** @brief Return 64-bit domain byte mask (0xFFULL << shift) for domain [0..5], else 0ULL. */                        // | || [B.1.1] DOC_DMK ||
OMNI_NODISCARD static inline uint64_t omni_cap_domain_mask64(uint8_t domain) OMNI_NOEXCEPT {                         // | || [B.1.1] FN_DMK  ||
  if (!omni_cap_domain_is_valid(domain)) {                                                                           // | || [B.1.1] DMK_BAD ||
    return (uint64_t)0U;                                                                                             // | || [B.1.1] DMK_R0  ||
  }                                                                                                                  // | || [B.1.1] DMK_END ||
  return OMNI_CAP_DOMAIN_BYTE_MASK64 << omni_cap_domain_shift(domain);                                             // ==| || [B.1.1] DMK_RET ||
}                                                                                                                    // | || [B.1.1] END_DMK ||
/** @brief Extract the 8-bit capability byte for domain [0..5] from mask48 (0 on invalid domain). */                 // | || [B.1.1] DOC_EXB ||
OMNI_NODISCARD static inline uint8_t omni_cap_extract_domain_byte(                                                   // | || [B.1.1] FN_EXB1 ||
    uint64_t mask48, uint8_t domain                                                                                  // | || [B.1.1] FN_EXB2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.1] FN_EXB3 ||
  if (!omni_cap_domain_is_valid(domain)) {                                                                           // | || [B.1.1] EXB_BAD ||
    return (uint8_t)0U;                                                                                              // | || [B.1.1] EXB_R0  ||
  }                                                                                                                  // | || [B.1.1] EXB_END ||
  return (uint8_t)((omni_cap_mask48_scrub(mask48) >> omni_cap_domain_shift(domain))                                  // | || [B.1.1] EXB_SH  ||
                   & OMNI_CAP_DOMAIN_BYTE_MASK64);                                                                 // ==| || [B.1.1] EXB_RET ||
}                                                                                                                    // | || [B.1.1] END_EXB ||
/** @brief Replace the 8-bit band for domain [0..5] inside scrubbed mask48 (no-op on OOB domain). */                 // | || [B.1.1] DOC_RPB ||
OMNI_NODISCARD static inline uint64_t omni_cap_replace_domain_byte(                                                  // | || [B.1.1] FN_RPB1 ||
    uint64_t mask48, uint8_t domain, uint8_t band_byte                                                               // | || [B.1.1] FN_RPB2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.1] FN_RPB3 ||
  const uint64_t clean = omni_cap_mask48_scrub(mask48);                                                              // | || [B.1.1] RPB_CLN ||
  uint8_t shift;                                                                                                     // | || [B.1.1] RPB_SH  ||
  uint64_t band_mask;                                                                                                // | || [B.1.1] RPB_MK  ||
  if (!omni_cap_domain_is_valid(domain)) {                                                                           // | || [B.1.1] RPB_BAD ||
    return clean;                                                                                                    // | || [B.1.1] RPB_RC  ||
  }                                                                                                                  // | || [B.1.1] RPB_END ||
  shift = omni_cap_domain_shift(domain);                                                                             // | || [B.1.1] RPB_GS  ||
  band_mask = OMNI_CAP_DOMAIN_BYTE_MASK64 << shift;                                                                  // | || [B.1.1] RPB_GM  ||
  return (clean & (~band_mask)) | (((uint64_t)band_byte) << shift);                                                // ==| || [B.1.1] RPB_RET ||
}                                                                                                                    // | || [B.1.1] END_RPB ||
// || | ---[ B.1.2: Fail-Closed Single-Bit, Subset-Mask & Active Feature-Count Queries ]------------------------------- | || [B.1.2] QUERIES ||
/** @brief Return true iff mask48 is clean (hi16==0), bit_index<48 & that feature bit is 1. */                       // | || [B.1.2] DOC_HAS ||
OMNI_NODISCARD static inline bool omni_cap_has_feature(                                                              // | || [B.1.2] FN_HAS1 ||
    uint64_t mask48, uint8_t bit_index                                                                               // | || [B.1.2] FN_HAS2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_HAS3 ||
  if (!omni_cap_mask48_is_clean(mask48) || !omni_cap_bit_is_valid(bit_index)) {                                      // | || [B.1.2] HAS_BAD ||
    return false;                                                                                                    // | || [B.1.2] HAS_RF  ||
  }                                                                                                                  // | || [B.1.2] HAS_END ||
  return (mask48 & OMNI_CAP_FLAG_MASK64(bit_index)) != (uint64_t)0U;                                               // ==| || [B.1.2] HAS_RET ||
}                                                                                                                    // | || [B.1.2] END_HAS ||
/** @brief Return true iff both masks are clean and mask48 satisfies every bit in req_mask48. */                     // | || [B.1.2] DOC_ALL ||
OMNI_NODISCARD static inline bool omni_cap_has_all_features(                                                         // | || [B.1.2] FN_ALL1 ||
    uint64_t mask48, uint64_t req_mask48                                                                             // | || [B.1.2] FN_ALL2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_ALL3 ||
  if (!omni_cap_mask48_is_clean(mask48) || !omni_cap_mask48_is_clean(req_mask48)) {                                  // | || [B.1.2] ALL_BAD ||
    return false;                                                                                                    // | || [B.1.2] ALL_RF  ||
  }                                                                                                                  // | || [B.1.2] ALL_END ||
  return (mask48 & req_mask48) == req_mask48;                                                                      // ==| || [B.1.2] ALL_RET ||
}                                                                                                                    // | || [B.1.2] END_ALL ||
/** @brief Count active capability bits inside low 48 lanes via Floor 0 bits.h omni_popcount64. */                   // | || [B.1.2] DOC_CNT ||
OMNI_NODISCARD static inline uint8_t omni_cap_feature_count(uint64_t mask48) OMNI_NOEXCEPT {                         // | || [B.1.2] FN_CNT  ||
  return omni_popcount64(omni_cap_mask48_scrub(mask48));                                                           // ==| || [B.1.2] CNT_RET ||
}                                                                                                                    // | || [B.1.2] END_CNT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> T4 Meet Lattice, Policy Resolution & DAR Fault Sentinel Map | Z=0 POLICY ]------------------+ || [B.2] POLICY    ||
// || | DOC: WHAT - Implements T4 meet lattice, default/fallback cfg, Null-Sink-Dominant resolve & Tryte5 DAR codes.    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures poison RSV_LOCK/void cfg halts (-2) before null-sink checks and maps faults to 0xF3/0xF9.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 provides T4 meet & policy validation/resolution; B.2.2 maps status to Tryte5 sentinel bytes.  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Monotone T4 Meet Lattice, Default/Fallback Accessors & Null-Sink-Dominant Policy Resolution ]------ | || [B.2.1] GATE    ||
/** @brief Monotone T4 meet-lattice returning the more severe of two -SI capability statuses. */                     // | || [B.2.1] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_cap_types_status omni_cap_types_t4_meet(                                  // | || [B.2.1] FN_MT1  ||
    enum omnicode_cap_types_status a, enum omnicode_cap_types_status b                                               // | || [B.2.1] FN_MT2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_MT3  ||
  return ((int)a < (int)b) ? a : b;                                                                                // ==| || [B.2.1] MT_RET  ||
}                                                                                                                    // | || [B.2.1] END_MT  ||
/** @brief Return active compiled default Leaf 0 policy card reflecting O.4.1/O.4.2 valves. */                       // | || [B.2.1] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_cap_types_cfg_t                                                                // | || [B.2.1] RET_DCF ||
omni_cap_types_default_cfg(void) OMNI_NOEXCEPT {                                                                     // | || [B.2.1] FN_DCF  ||
  const omnicode_cap_types_cfg_t cfg = OMNI_CAP_TYPES_DEFAULT_CFG;                                                   // | || [B.2.1] DCF_VAL ||
  return cfg;                                                                                                      // ==| || [B.2.1] DCF_RET ||
}                                                                                                                    // | || [B.2.1] END_DCF ||
/** @brief Return pure un-overridden O.3 survival fallback policy card (0x0F, strict=1, os=1). */                    // | || [B.2.1] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_cap_types_cfg_t                                                                // | || [B.2.1] RET_FCF ||
omni_cap_types_fallback_cfg(void) OMNI_NOEXCEPT {                                                                    // | || [B.2.1] FN_FCF  ||
  const omnicode_cap_types_cfg_t cfg = OMNI_CAP_TYPES_FALLBACK_CFG;                                                  // | || [B.2.1] FCF_VAL ||
  return cfg;                                                                                                      // ==| || [B.2.1] FCF_RET ||
}                                                                                                                    // | || [B.2.1] END_FCF ||
/** @brief Validate caller Leaf 0 policy card (+1 nominal, 0 narrow/relax, -1 skew, -2 poison). */                   // | || [B.2.1] DOC_VLC ||
OMNI_NODISCARD static inline enum omnicode_cap_types_status                                                          // | || [B.2.1] RET_VLC ||
omni_cap_types_validate_cfg(const omnicode_cap_types_cfg_t *cfg) OMNI_NOEXCEPT {                                     // | || [B.2.1] FN_VLC  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.2.1] VL_NUL  ||
    return OMNI_CAP_TYPES_ROLLBACK;                                                                                  // | || [B.2.1] VL_RNUL ||
  }                                                                                                                  // | || [B.2.1] VL_ENUL ||
  if ((cfg->interface_rev == OMNI_CAP_TYPES_VOID_U16)                                                                // | || [B.2.1] VL_PS1  ||
      || ((cfg->mode_mask & (uint8_t)OMNI_CAP_TYPES_MODE_RSV_LOCK) == (uint8_t)0U)) {                                // | || [B.2.1] VL_PS2  ||
    return OMNI_CAP_TYPES_HALT;                                                                                      // | || [B.2.1] VL_RHLT ||
  }                                                                                                                  // | || [B.2.1] VL_EPS  ||
  if ((cfg->interface_rev != (uint16_t)OMNI_CAP_TYPES_INTERFACE_REV)                                                 // | || [B.2.1] VL_SK1  ||
      || (cfg->mode_mask > (uint8_t)OMNI_CAP_TYPES_MODE_ALL)                                                         // | || [B.2.1] VL_SK2  ||
      || (cfg->strict_reserved_zero > (uint8_t)1U) || (cfg->require_wx_bit > (uint8_t)1U)                            // | || [B.2.1] VL_SK3  ||
      || (cfg->gate_wide_simd_os_save > (uint8_t)1U)                                                                 // | || [B.2.1] VL_SK4  ||
      || (cfg->domain_count != (uint8_t)OMNI_CAP_DOMAIN_COUNT)                                                       // | || [B.2.1] VL_SK5A ||
      || (cfg->reserved_pad != (uint8_t)0U)) {                                                                       // | || [B.2.1] VL_SK5B ||
    return OMNI_CAP_TYPES_ROLLBACK;                                                                                  // | || [B.2.1] VL_RRBK ||
  }                                                                                                                  // | || [B.2.1] VL_ESK  ||
  if ((cfg->mode_mask != (uint8_t)OMNI_CAP_TYPES_MODE_ALL)                                                           // | || [B.2.1] VL_AW1A ||
      || (cfg->strict_reserved_zero == (uint8_t)0U)                                                                  // | || [B.2.1] VL_AW1B ||
      || (cfg->gate_wide_simd_os_save == (uint8_t)0U)) {                                                             // | || [B.2.1] VL_AW2  ||
    return OMNI_CAP_TYPES_AWAIT;                                                                                     // | || [B.2.1] VL_RAWT ||
  }                                                                                                                  // | || [B.2.1] VL_EAW  ||
  return OMNI_CAP_TYPES_PROCEED;                                                                                   // ==| || [B.2.1] VL_RPRD ||
}                                                                                                                    // | || [B.2.1] END_VLC ||
/** @brief Return true iff src lies inside the valid 2-bit provenance range [0..3]. */                               // | || [B.2.1] DOC_SV  ||
OMNI_NODISCARD static inline bool omni_cap_types_source_is_valid(                                                    // | || [B.2.1] FN_SV1  ||
    omnicode_cap_types_source_t src                                                                                  // | || [B.2.1] FN_SV2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_SV3  ||
  return ((int)src >= (int)OMNI_CAP_TYPES_SRC_FALLBACK)                                                              // | || [B.2.1] SV_LO   ||
      && ((int)src <= (int)OMNI_CAP_TYPES_SRC_CONFIG_DATA);                                                        // ==| || [B.2.1] SV_HI   ||
}                                                                                                                    // | || [B.2.1] END_SV  ||
/** @brief Return true iff provenance tag represents pure survival fallback (0b00). */                               // | || [B.2.1] DOC_SF  ||
OMNI_NODISCARD static inline bool omni_cap_types_source_is_fallback(                                                 // | || [B.2.1] FN_SF1  ||
    omnicode_cap_types_source_t src                                                                                  // | || [B.2.1] FN_SF2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_SF3  ||
  return src == OMNI_CAP_TYPES_SRC_FALLBACK;                                                                       // ==| || [B.2.1] SF_RET  ||
}                                                                                                                    // | || [B.2.1] END_SF  ||
/** @brief Return true iff valid provenance carries the config bit (0b01 or 0b11). */                                // | || [B.2.1] DOC_SC  ||
OMNI_NODISCARD static inline bool omni_cap_types_source_has_config(                                                  // | || [B.2.1] FN_SC1  ||
    omnicode_cap_types_source_t src                                                                                  // | || [B.2.1] FN_SC2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_SC3  ||
  return omni_cap_types_source_is_valid(src)                                                                         // | || [B.2.1] SC_VLD  ||
      && ((((unsigned)src) & (unsigned)OMNI_CAP_TYPES_SRC_CONFIG) != 0U);                                          // ==| || [B.2.1] SC_BIT  ||
}                                                                                                                    // | || [B.2.1] END_SC  ||
/** @brief Return true iff valid provenance carries the data bit (0b10 or 0b11). */                                  // | || [B.2.1] DOC_SD  ||
OMNI_NODISCARD static inline bool omni_cap_types_source_has_data(                                                    // | || [B.2.1] FN_SD1  ||
    omnicode_cap_types_source_t src                                                                                  // | || [B.2.1] FN_SD2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_SD3  ||
  return omni_cap_types_source_is_valid(src)                                                                         // | || [B.2.1] SD_VLD  ||
      && ((((unsigned)src) & (unsigned)OMNI_CAP_TYPES_SRC_DATA) != 0U);                                            // ==| || [B.2.1] SD_BIT  ||
}                                                                                                                    // | || [B.2.1] END_SD  ||
/** @brief Provenance-aware Null-Sink-Dominant resolver (HALT beats NULL sink or bad src). */                        // | || [B.2.1] DOC_RF  ||
OMNI_NODISCARD static inline enum omnicode_cap_types_status omni_cap_types_resolve_cfg_from(                         // | || [B.2.1] FN_RF1  ||
    const omnicode_cap_types_cfg_t *cfg,                                                                             // | || [B.2.1] FN_RF2  ||
    omnicode_cap_types_source_t caller_src,                                                                          // | || [B.2.1] FN_RF3  ||
    omnicode_cap_types_cfg_t *OMNI_RESTRICT out_cfg,                                                                 // | || [B.2.1] FN_RF4  ||
    omnicode_cap_types_source_t *OMNI_RESTRICT out_src                                                               // | || [B.2.1] FN_RF5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_RF6  ||
  omnicode_cap_types_cfg_t chosen = OMNI_CAP_TYPES_DEFAULT_CFG;                                                      // | || [B.2.1] RS_DEF  ||
  omnicode_cap_types_source_t src = (OMNI_CAP_TYPES_CFG_INJECTED > 0)                                                // | || [B.2.1] RS_SR1  ||
      ? OMNI_CAP_TYPES_SRC_CONFIG : OMNI_CAP_TYPES_SRC_FALLBACK;                                                     // | || [B.2.1] RS_SR2  ||
  enum omnicode_cap_types_status st;                                                                                 // | || [B.2.1] RS_ST   ||
  if (cfg != OMNI_NULL) {                                                                                            // | || [B.2.1] RS_HAS  ||
    chosen = *cfg;                                                                                                   // | || [B.2.1] RS_CPY  ||
  }                                                                                                                  // | || [B.2.1] RS_EHAS ||
  st = omni_cap_types_validate_cfg(&chosen);                                                                         // | || [B.2.1] RS_VAL  ||
  if (st == OMNI_CAP_TYPES_HALT) {                                                                                   // | || [B.2.1] RS_HLT  ||
    return OMNI_CAP_TYPES_HALT;                                                                                      // | || [B.2.1] RS_RHL  ||
  }                                                                                                                  // | || [B.2.1] RS_EHL  ||
  if ((out_cfg == OMNI_NULL) || (st == OMNI_CAP_TYPES_ROLLBACK)                                                      // | || [B.2.1] RS_RB1  ||
      || !omni_cap_types_source_is_valid(caller_src)) {                                                              // | || [B.2.1] RS_RB2  ||
    return OMNI_CAP_TYPES_ROLLBACK;                                                                                  // | || [B.2.1] RS_RRB  ||
  }                                                                                                                  // | || [B.2.1] RS_ERB  ||
  if (cfg != OMNI_NULL) {                                                                                            // | || [B.2.1] RS_CS1  ||
    src = omni_cap_types_source_is_fallback(caller_src)                                                              // | || [B.2.1] RS_CS2  ||
        ? OMNI_CAP_TYPES_SRC_DATA : caller_src;                                                                      // | || [B.2.1] RS_CS3  ||
  }                                                                                                                  // | || [B.2.1] RS_ECS  ||
  *out_cfg = chosen;                                                                                                 // | || [B.2.1] RS_WCF  ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [B.2.1] RS_WS1  ||
    *out_src = src;                                                                                                  // | || [B.2.1] RS_WS2  ||
  }                                                                                                                  // | || [B.2.1] RS_WSE  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.2.1] RS_NUL  ||
    return OMNI_CAP_TYPES_AWAIT;                                                                                     // | || [B.2.1] RS_RAW  ||
  }                                                                                                                  // | || [B.2.1] RS_ENL  ||
  if (omni_cap_types_source_has_config(src)) {                                                                       // | || [B.2.1] RS_CF1  ||
    return omni_cap_types_t4_meet(st, OMNI_CAP_TYPES_AWAIT);                                                         // | || [B.2.1] RS_CF2  ||
  }                                                                                                                  // | || [B.2.1] RS_ECF  ||
  return st;                                                                                                       // ==| || [B.2.1] RS_RET  ||
}                                                                                                                    // | || [B.2.1] END_RF  ||
/** @brief Null-Sink-Dominant policy resolver delegating with SRC_DATA provenance cleanly. */                        // | || [B.2.1] DOC_RES ||
OMNI_NODISCARD static inline enum omnicode_cap_types_status omni_cap_types_resolve_cfg(                              // | || [B.2.1] FN_RES1 ||
    const omnicode_cap_types_cfg_t *cfg,                                                                             // | || [B.2.1] FN_RES2 ||
    omnicode_cap_types_cfg_t *OMNI_RESTRICT out_cfg,                                                                 // | || [B.2.1] FN_RES3 ||
    omnicode_cap_types_source_t *OMNI_RESTRICT out_src                                                               // | || [B.2.1] FN_RES4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_RES5 ||
  return omni_cap_types_resolve_cfg_from(cfg, OMNI_CAP_TYPES_SRC_DATA, out_cfg, out_src);                          // ==| || [B.2.1] RS_DLG  ||
}                                                                                                                    // | || [B.2.1] END_RES ||
// || | ---[ B.2.2: Tryte5 DAR Fault-Sentinel Translator (0xF6 / 0xF5 / 0xF9 / 0xF3) ]--------------------------------- | || [B.2.2] DAR_MAP ||
/** @brief Map Leaf 0 -SI status onto Floor 2A Tryte5 sentinel code (0xF6/0xF5/0xF9/0xF3). */                        // | || [B.2.2] DOC_FSN ||
OMNI_NODISCARD static inline uint8_t omni_cap_types_fault_sentinel(                                                  // | || [B.2.2] FN_FSN1 ||
    enum omnicode_cap_types_status st                                                                                // | || [B.2.2] FN_FSN2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_FSN3 ||
  if (st == OMNI_CAP_TYPES_PROCEED) {                                                                                // | || [B.2.2] FS_PRD  ||
    return (uint8_t)OMNI_SENTINEL_PROCEED;                                                                           // | || [B.2.2] FS_RF6  ||
  }                                                                                                                  // | || [B.2.2] FS_EPR  ||
  if (st == OMNI_CAP_TYPES_AWAIT) {                                                                                  // | || [B.2.2] FS_AWT  ||
    return (uint8_t)OMNI_SENTINEL_AWAIT;                                                                             // | || [B.2.2] FS_RF5  ||
  }                                                                                                                  // | || [B.2.2] FS_EAW  ||
  if (st == OMNI_CAP_TYPES_ROLLBACK) {                                                                               // | || [B.2.2] FS_RBK  ||
    return (uint8_t)OMNI_TRAP_BOUNDS;                                                                                // | || [B.2.2] FS_RF9  ||
  }                                                                                                                  // | || [B.2.2] FS_ERB  ||
  return (uint8_t)OMNI_SENTINEL_HALT;                                                                              // ==| || [B.2.2] FS_RF3  ||
}                                                                                                                    // | || [B.2.2] END_FSN ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} 24B CapSet Lifecycle, OS Vector-Save Gate & SIMD Width Ladder | Z=0 CAPSET ]------------------+ || [B.3] CAPSET    ||
// || | DOC: WHAT - Scrubs 24B CapSet via bytes.h, gates wide SIMD on OS_SAVE_OK, builds/checks CapSet & resolves SIMD. | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Prevents #UD crashes on wide vectors without OS save and enforces effective <= compiled & probed.   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 runs volatile clear, OS gate, Validate-Before-Write build, coherence, ct_equal & width ladder.| || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Volatile CapSet Scrub, OS_SAVE_OK Gate, Triad Build, Coherence, CT-Eq & Max SIMD Width ]----------- | || [B.3.1] OPS     ||
/** @brief Volatile-scrub all 24 bytes of a CapSet via Floor 0 bytes.h omni_memzero_fixed. */                        // | || [B.3.1] DOC_CLR ||
static inline void omni_cap_set_clear(omnicode_cap_set_t *set) OMNI_NOEXCEPT {                                       // | || [B.3.1] FN_CLR  ||
  if (set == OMNI_NULL) {                                                                                            // | || [B.3.1] CL_NUL  ||
    return;                                                                                                          // | || [B.3.1] CL_RET  ||
  }                                                                                                                  // | || [B.3.1] CL_ENL  ||
  omni_memzero_fixed((void *)set, sizeof(omnicode_cap_set_t));                                                     // ==| || [B.3.1] CL_ZRO  ||
}                                                                                                                    // | || [B.3.1] END_CLR ||
/** @brief Strip wide SIMD (2|4|5) & VAES_WIDE (20) when require_os_save && !OS_SAVE_OK. */                          // | || [B.3.1] DOC_OSG ||
OMNI_NODISCARD static inline uint64_t omni_cap_mask48_apply_os_vec_gate(                                             // | || [B.3.1] FN_OSG1 ||
    uint64_t mask48, bool require_os_save                                                                            // | || [B.3.1] FN_OSG2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_OSG3 ||
  const uint64_t clean = omni_cap_mask48_scrub(mask48);                                                              // | || [B.3.1] OS_CLN  ||
  if (require_os_save && !omni_cap_has_feature(clean, (uint8_t)OMNI_CAP_BIT_SIMD_OS_SAVE_OK)) {                      // | || [B.3.1] OS_CHK  ||
    return clean & (~OMNI_CAP_WIDE_VEC_OS_GATE_MASK64);                                                              // | || [B.3.1] OS_STP  ||
  }                                                                                                                  // | || [B.3.1] OS_END  ||
  return clean;                                                                                                    // ==| || [B.3.1] OS_RET  ||
}                                                                                                                    // | || [B.3.1] END_OSG ||
/** @brief Validate-Before-Write 24B CapSet builder enforcing hi16==0, intersection & OS gate. */                    // | || [B.3.1] DOC_BLD ||
OMNI_NODISCARD static inline enum omnicode_cap_types_status omni_cap_set_build(                                      // | || [B.3.1] FN_BLD1 ||
    uint64_t compiled_mask,                                                                                          // | || [B.3.1] FN_BLD2 ||
    uint64_t probed_mask,                                                                                            // | || [B.3.1] FN_BLD3 ||
    const omnicode_cap_types_cfg_t *cfg,                                                                             // | || [B.3.1] FN_BLD4 ||
    omnicode_cap_set_t *OMNI_RESTRICT out_set                                                                        // | || [B.3.1] FN_BLD5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_BLD6 ||
  omnicode_cap_types_cfg_t res_cfg = OMNI_CAP_TYPES_DEFAULT_CFG;                                                     // | || [B.3.1] BL_CFG  ||
  omnicode_cap_types_source_t res_src = OMNI_CAP_TYPES_SRC_FALLBACK;                                                 // | || [B.3.1] BL_SRC  ||
  const enum omnicode_cap_types_status cfg_st = omni_cap_types_resolve_cfg(cfg, &res_cfg, &res_src);                 // | || [B.3.1] BL_RES  ||
  uint64_t c48;                                                                                                      // | || [B.3.1] BL_C48  ||
  uint64_t p48;                                                                                                      // | || [B.3.1] BL_P48  ||
  uint64_t eff;                                                                                                      // | || [B.3.1] BL_EFF  ||
  bool use_os_gate;                                                                                                  // | || [B.3.1] BL_OSG  ||
  if (cfg_st == OMNI_CAP_TYPES_HALT) {                                                                               // | || [B.3.1] BL_HLT  ||
    return OMNI_CAP_TYPES_HALT;                                                                                      // | || [B.3.1] BL_RHL  ||
  }                                                                                                                  // | || [B.3.1] BL_EHL  ||
  if ((cfg_st == OMNI_CAP_TYPES_ROLLBACK) || (out_set == OMNI_NULL)) {                                               // | || [B.3.1] BL_RBK  ||
    return OMNI_CAP_TYPES_ROLLBACK;                                                                                  // | || [B.3.1] BL_RRB  ||
  }                                                                                                                  // | || [B.3.1] BL_ERB  ||
  if ((res_cfg.strict_reserved_zero != (uint8_t)0U)                                                                  // | || [B.3.1] BL_RZ1  ||
      && (!omni_cap_mask48_is_clean(compiled_mask) || !omni_cap_mask48_is_clean(probed_mask))) {                     // | || [B.3.1] BL_RZ2  ||
    return OMNI_CAP_TYPES_ROLLBACK;                                                                                  // | || [B.3.1] BL_RRZ  ||
  }                                                                                                                  // | || [B.3.1] BL_ERZ  ||
  c48 = omni_cap_mask48_scrub(compiled_mask);                                                                        // | || [B.3.1] BL_SC1  ||
  p48 = omni_cap_mask48_scrub(probed_mask);                                                                          // | || [B.3.1] BL_SC2  ||
  use_os_gate = (res_cfg.gate_wide_simd_os_save != (uint8_t)0U)                                                      // | || [B.3.1] BL_OG1  ||
      && ((res_cfg.mode_mask & (uint8_t)OMNI_CAP_TYPES_MODE_OS_SAVE) != (uint8_t)0U);                                // | || [B.3.1] BL_OG2  ||
  eff = omni_cap_mask48_apply_os_vec_gate(c48 & p48, use_os_gate);                                                   // | || [B.3.1] BL_INT  ||
  omni_cap_set_clear(out_set);                                                                                       // | || [B.3.1] BL_ZRO  ||
  out_set->compiled_mask48 = c48;                                                                                    // | || [B.3.1] BL_W1   ||
  out_set->probed_mask48 = p48;                                                                                      // | || [B.3.1] BL_W2   ||
  out_set->effective_mask48 = eff;                                                                                   // | || [B.3.1] BL_W3   ||
  if ((res_cfg.require_wx_bit != (uint8_t)0U)                                                                        // | || [B.3.1] BL_WX1  ||
      && !omni_cap_has_feature(eff, (uint8_t)OMNI_CAP_BIT_SEC_WX_NX_PAGE)) {                                         // | || [B.3.1] BL_WX2  ||
    return omni_cap_types_t4_meet(cfg_st, OMNI_CAP_TYPES_AWAIT);                                                     // | || [B.3.1] BL_RWX  ||
  }                                                                                                                  // | || [B.3.1] BL_EWX  ||
  return cfg_st;                                                                                                   // ==| || [B.3.1] BL_RET  ||
}                                                                                                                    // | || [B.3.1] END_BLD ||
/** @brief Return true iff set is non-null, all 3 masks clean & effective <= (compiled & probed). */                 // | || [B.3.1] DOC_COH ||
OMNI_NODISCARD static inline bool omni_cap_set_is_coherent(                                                          // | || [B.3.1] FN_COH1 ||
    const omnicode_cap_set_t *set                                                                                    // | || [B.3.1] FN_COH2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_COH3 ||
  uint64_t allowed;                                                                                                  // | || [B.3.1] CH_ALW  ||
  if (set == OMNI_NULL) {                                                                                            // | || [B.3.1] CH_NUL  ||
    return false;                                                                                                    // | || [B.3.1] CH_RF1  ||
  }                                                                                                                  // | || [B.3.1] CH_ENL  ||
  if (!omni_cap_mask48_is_clean(set->compiled_mask48)                                                                // | || [B.3.1] CH_CL1A ||
      || !omni_cap_mask48_is_clean(set->probed_mask48)                                                               // | || [B.3.1] CH_CL1B ||
      || !omni_cap_mask48_is_clean(set->effective_mask48)) {                                                         // | || [B.3.1] CH_CL2  ||
    return false;                                                                                                    // | || [B.3.1] CH_RF2  ||
  }                                                                                                                  // | || [B.3.1] CH_ECL  ||
  allowed = set->compiled_mask48 & set->probed_mask48;                                                               // | || [B.3.1] CH_AND  ||
  return (set->effective_mask48 & (~allowed)) == (uint64_t)0U;                                                     // ==| || [B.3.1] CH_RET  ||
}                                                                                                                    // | || [B.3.1] END_COH ||
/** @brief Constant-time 24B CapSet equality check dogfooding Floor 0 bytes.h omni_ct_bytes_eq. */                   // | || [B.3.1] DOC_CEQ ||
OMNI_NODISCARD static inline bool omni_cap_set_ct_equal(                                                             // | || [B.3.1] FN_CEQ1 ||
    const omnicode_cap_set_t *a, const omnicode_cap_set_t *b                                                         // | || [B.3.1] FN_CEQ2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_CEQ3 ||
  if ((a == OMNI_NULL) || (b == OMNI_NULL)) {                                                                        // | || [B.3.1] EQ_NUL  ||
    return false;                                                                                                    // | || [B.3.1] EQ_RF   ||
  }                                                                                                                  // | || [B.3.1] EQ_ENL  ||
  return omni_ct_bytes_eq(                                                                                           // | || [B.3.1] EQ_CT1  ||
      (const uint8_t *)(const void *)a,                                                                              // | || [B.3.1] EQ_CT2A ||
      (const uint8_t *)(const void *)b, sizeof(omnicode_cap_set_t));                                               // ==| || [B.3.1] EQ_CT2B ||
}                                                                                                                    // | || [B.3.1] END_CEQ ||
/** @brief Return max safe vector width in bytes (64/32/16/8, or 0 fail-closed on dirty hi16). */                    // | || [B.3.1] DOC_SWD ||
OMNI_NODISCARD static inline uint8_t omni_cap_max_simd_bytes_for_mask(                                               // | || [B.3.1] FN_SWD1 ||
    uint64_t effective_mask48                                                                                        // | || [B.3.1] FN_SWD2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_SWD3 ||
  if (!omni_cap_mask48_is_clean(effective_mask48)) {                                                                 // | || [B.3.1] SW_DRT  ||
    return (uint8_t)0U;                                                                                              // | || [B.3.1] SW_R0   ||
  }                                                                                                                  // | || [B.3.1] SW_EDR  ||
  if (omni_cap_has_feature(effective_mask48, (uint8_t)OMNI_CAP_BIT_SIMD_512)                                         // | || [B.3.1] SW_512A ||
      || omni_cap_has_feature(effective_mask48, (uint8_t)OMNI_CAP_BIT_SIMD_SCALABLE)) {                              // | || [B.3.1] SW_512B ||
    return (uint8_t)OMNI_CAP_SIMD_512_BYTES;                                                                         // | || [B.3.1] SW_R64  ||
  }                                                                                                                  // | || [B.3.1] SW_E512 ||
  if (omni_cap_has_feature(effective_mask48, (uint8_t)OMNI_CAP_BIT_SIMD_256)) {                                      // | || [B.3.1] SW_256  ||
    return (uint8_t)OMNI_CAP_SIMD_256_BYTES;                                                                         // | || [B.3.1] SW_R32  ||
  }                                                                                                                  // | || [B.3.1] SW_E256 ||
  if (omni_cap_has_feature(effective_mask48, (uint8_t)OMNI_CAP_BIT_SIMD_128)                                         // | || [B.3.1] SW_128A ||
      || omni_cap_has_feature(effective_mask48, (uint8_t)OMNI_CAP_BIT_SIMD_128_EXT)) {                               // | || [B.3.1] SW_128B ||
    return (uint8_t)OMNI_CAP_SIMD_128_BYTES;                                                                         // | || [B.3.1] SW_R16  ||
  }                                                                                                                  // | || [B.3.1] SW_E128 ||
  return (uint8_t)OMNI_CAP_SIMD_SCALAR_BYTES;                                                                      // ==| || [B.3.1] SW_R8   ||
}                                                                                                                    // | || [B.3.1] END_SWD ||
/** @brief Populate stack 104B capability domain table from O.3 fallback rails (0:AWAIT). */                         // | || [B.3.1] DOC_DTF ||
OMNI_NODISCARD static inline enum omnicode_cap_types_status omni_cap_domain_table_fallback(                          // | || [B.3.1] FN_DTF1 ||
    omnicode_cap_domain_table_t *OMNI_RESTRICT out_tbl,                                                              // | || [B.3.1] FN_DTF2 ||
    omnicode_cap_types_source_t *OMNI_RESTRICT out_src                                                               // | || [B.3.1] FN_DTF3 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_DTF4 ||
  uint8_t dom;                                                                                                       // | || [B.3.1] DTF_DM  ||
  if (out_tbl == OMNI_NULL) {                                                                                        // | || [B.3.1] DTF_NUL ||
    return OMNI_CAP_TYPES_ROLLBACK;                                                                                  // | || [B.3.1] DTF_RRB ||
  }                                                                                                                  // | || [B.3.1] DTF_ENL ||
  omni_memzero_fixed((void *)out_tbl, sizeof(omnicode_cap_domain_table_t));                                          // | || [B.3.1] DTF_ZRO ||
  out_tbl->interface_rev = (uint32_t)OMNI_CAP_TYPES_INTERFACE_REV;                                                   // | || [B.3.1] DTF_REV ||
  out_tbl->domain_count = (uint8_t)OMNI_CAP_DOMAIN_COUNT;                                                            // | || [B.3.1] DTF_CNT ||
  out_tbl->source = (uint8_t)OMNI_CAP_TYPES_SRC_FALLBACK;                                                            // | || [B.3.1] DTF_SRC ||
  for (dom = (uint8_t)0U; dom < (uint8_t)OMNI_CAP_DOMAIN_COUNT; ++dom) {                                             // | || [B.3.1] DTF_LP  ||
    const size_t di = omni_index_nospec((size_t)dom, (size_t)OMNI_CAP_DOMAIN_COUNT);                                 // | || [B.3.1] DTF_DI  ||
    out_tbl->domains[di].mask64 = omni_cap_domain_mask64(dom);                                                       // | || [B.3.1] DTF_MK  ||
    out_tbl->domains[di].domain_id = dom;                                                                            // | || [B.3.1] DTF_ID  ||
    out_tbl->domains[di].shift = omni_cap_domain_shift(dom);                                                         // | || [B.3.1] DTF_SH  ||
    out_tbl->domains[di].bit_count = (uint8_t)OMNI_CAP_BITS_PER_DOMAIN;                                              // | || [B.3.1] DTF_BC  ||
  }                                                                                                                  // | || [B.3.1] DTF_ELP ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [B.3.1] DTF_OS1 ||
    *out_src = OMNI_CAP_TYPES_SRC_FALLBACK;                                                                          // | || [B.3.1] DTF_OS2 ||
  }                                                                                                                  // | || [B.3.1] DTF_OSE ||
  return OMNI_CAP_TYPES_AWAIT;                                                                                     // ==| || [B.3.1] DTF_RET ||
}                                                                                                                    // | || [B.3.1] END_DTF ||
/** @brief Return true iff hydrated 104B capability domain table matches O.3 6x8=48b invariants. */                  // | || [B.3.1] DOC_DTV ||
OMNI_NODISCARD static inline bool omni_cap_domain_table_is_valid(                                                    // | || [B.3.1] FN_DTV1 ||
    const omnicode_cap_domain_table_t *tbl                                                                           // | || [B.3.1] FN_DTV2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_DTV3 ||
  uint64_t cover = (uint64_t)0U;                                                                                     // | || [B.3.1] DTV_CV  ||
  uint8_t dom;                                                                                                       // | || [B.3.1] DTV_DM  ||
  if ((tbl == OMNI_NULL) || (tbl->interface_rev != (uint32_t)OMNI_CAP_TYPES_INTERFACE_REV)                           // | || [B.3.1] DTV_H1  ||
      || (tbl->domain_count != (uint8_t)OMNI_CAP_DOMAIN_COUNT)                                                       // | || [B.3.1] DTV_H2  ||
      || !omni_cap_types_source_is_valid((omnicode_cap_types_source_t)tbl->source)                                   // | || [B.3.1] DTV_H3  ||
      || !omni_ct_is_zero(tbl->reserved_pad, sizeof(tbl->reserved_pad))) {                                           // | || [B.3.1] DTV_H4  ||
    return false;                                                                                                    // | || [B.3.1] DTV_RF1 ||
  }                                                                                                                  // | || [B.3.1] DTV_EH  ||
  for (dom = (uint8_t)0U; dom < (uint8_t)OMNI_CAP_DOMAIN_COUNT; ++dom) {                                             // | || [B.3.1] DTV_LP  ||
    const size_t di = omni_index_nospec((size_t)dom, (size_t)OMNI_CAP_DOMAIN_COUNT);                                 // | || [B.3.1] DTV_DI  ||
    const omnicode_cap_domain_spec_t *sp = &tbl->domains[di];                                                        // | || [B.3.1] DTV_SP  ||
    if ((sp->domain_id != dom) || (sp->shift != omni_cap_domain_shift(dom))                                          // | || [B.3.1] DTV_C1  ||
        || (sp->bit_count != (uint8_t)OMNI_CAP_BITS_PER_DOMAIN)                                                      // | || [B.3.1] DTV_C2  ||
        || (sp->mask64 != omni_cap_domain_mask64(dom))                                                               // | || [B.3.1] DTV_C3  ||
        || !omni_ct_is_zero(sp->reserved_pad, sizeof(sp->reserved_pad))) {                                           // | || [B.3.1] DTV_C4  ||
      return false;                                                                                                  // | || [B.3.1] DTV_RF2 ||
    }                                                                                                                // | || [B.3.1] DTV_EC  ||
    cover |= sp->mask64;                                                                                             // | || [B.3.1] DTV_OR  ||
  }                                                                                                                  // | || [B.3.1] DTV_ELP ||
  return cover == OMNI_CAP_VALID_MASK48;                                                                           // ==| || [B.3.1] DTV_RET ||
}                                                                                                                    // | || [B.3.1] END_DTV ||
/** @brief Canonical LE FNV-1a-64 attestation over a validated 104B capability domain table. */                      // | || [B.3.1] DOC_DFN ||
OMNI_NODISCARD static inline uint64_t omni_cap_domain_table_fnv1a64(                                                 // | || [B.3.1] FN_DFN1 ||
    const omnicode_cap_domain_table_t *tbl                                                                           // | || [B.3.1] FN_DFN2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_DFN3 ||
  uint64_t h;                                                                                                        // | || [B.3.1] DFN_H   ||
  uint8_t dom;                                                                                                       // | || [B.3.1] DFN_D   ||
  if (!omni_cap_domain_table_is_valid(tbl)) { return (uint64_t)0U; }                                                 // | || [B.3.1] DFN_BAD ||
  h = omni_fnv1a64_init();                                                                                           // | || [B.3.1] DFN_INI ||
  h = omni_fnv1a64_u32_le(h, tbl->interface_rev);                                                                    // | || [B.3.1] DFN_RV  ||
  h = omni_fnv1a64_u8(h, tbl->domain_count);                                                                         // | || [B.3.1] DFN_CNT ||
  h = omni_fnv1a64_u8(h, tbl->source);                                                                               // | || [B.3.1] DFN_SRC ||
  for (dom = (uint8_t)0U; dom < (uint8_t)OMNI_CAP_DOMAIN_COUNT; ++dom) {                                             // | || [B.3.1] DFN_LP  ||
    const size_t di = omni_index_nospec((size_t)dom, (size_t)OMNI_CAP_DOMAIN_COUNT);                                 // | || [B.3.1] DFN_DI  ||
    const omnicode_cap_domain_spec_t *sp = &tbl->domains[di];                                                        // | || [B.3.1] DFN_SP  ||
    h = omni_fnv1a64_u64_le(h, sp->mask64);                                                                          // | || [B.3.1] DFN_MK  ||
    h = omni_fnv1a64_u8(h, sp->domain_id);                                                                           // | || [B.3.1] DFN_ID  ||
    h = omni_fnv1a64_u8(h, sp->shift);                                                                               // | || [B.3.1] DFN_SH  ||
    h = omni_fnv1a64_u8(h, sp->bit_count);                                                                           // | || [B.3.1] DFN_BC  ||
  }                                                                                                                  // | || [B.3.1] DFN_ELP ||
  return h;                                                                                                        // ==| || [B.3.1] DFN_RET ||
}                                                                                                                    // | || [B.3.1] END_DFN ||
/** @brief Canonical LE FNV-1a-64 attestation over a coherent 24B CapSet POD (0 if invalid). */                      // | || [B.3.1] DOC_SFN ||
OMNI_NODISCARD static inline uint64_t omni_cap_set_fnv1a64(                                                          // | || [B.3.1] FN_SFN1 ||
    const omnicode_cap_set_t *set                                                                                    // | || [B.3.1] FN_SFN2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_SFN3 ||
  uint64_t h;                                                                                                        // | || [B.3.1] SFN_H   ||
  if ((set == OMNI_NULL) || !omni_cap_set_is_coherent(set)) { return (uint64_t)0U; }                                 // | || [B.3.1] SFN_BAD ||
  h = omni_fnv1a64_init();                                                                                           // | || [B.3.1] SFN_INI ||
  h = omni_fnv1a64_u64_le(h, set->compiled_mask48);                                                                  // | || [B.3.1] SFN_CMP ||
  h = omni_fnv1a64_u64_le(h, set->probed_mask48);                                                                    // | || [B.3.1] SFN_PRB ||
  h = omni_fnv1a64_u64_le(h, set->effective_mask48);                                                                 // | || [B.3.1] SFN_EFF ||
  return h;                                                                                                        // ==| || [B.3.1] SFN_RET ||
}                                                                                                                    // | || [B.3.1] END_SFN ||
/** @brief Evaluate hydrated 104B domain table & compose 2-bit provenance (tbl|cfg). */                              // | || [B.3.1] DOC_DEF ||
OMNI_NODISCARD static inline enum omnicode_cap_types_status omni_cap_domain_table_eval_from(                         // | || [B.3.1] FN_DEF1 ||
    const omnicode_cap_domain_table_t *tbl,                                                                          // | || [B.3.1] FN_DEF2 ||
    const omnicode_cap_types_cfg_t *cfg,                                                                             // | || [B.3.1] FN_DEF3 ||
    omnicode_cap_types_source_t caller_src,                                                                          // | || [B.3.1] FN_DEF4 ||
    omnicode_cap_types_source_t *OMNI_RESTRICT out_combined_src                                                      // | || [B.3.1] FN_DEF5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_DEF6 ||
  omnicode_cap_types_cfg_t res_cfg = OMNI_CAP_TYPES_DEFAULT_CFG;                                                     // | || [B.3.1] DEF_CFG ||
  omnicode_cap_types_source_t chk_src = OMNI_CAP_TYPES_SRC_FALLBACK;                                                 // | || [B.3.1] DEF_SRC ||
  const enum omnicode_cap_types_status cfg_st =                                                                      // | || [B.3.1] DEF_CS1 ||
      omni_cap_types_resolve_cfg_from(cfg, caller_src, &res_cfg, &chk_src);                                          // | || [B.3.1] DEF_CS2 ||
  const bool tbl_void = (tbl != OMNI_NULL)                                                                           // | || [B.3.1] DEF_V1  ||
      && ((tbl->interface_rev == (uint32_t)0U) || (tbl->interface_rev == OMNI_CAP_TYPES_VOID_U32)                    // | || [B.3.1] DEF_V2  ||
          || (tbl->domain_count == (uint8_t)0U) || (tbl->domain_count == OMNI_CAP_TYPES_VOID_U8));                   // | || [B.3.1] DEF_V3  ||
  omnicode_cap_types_source_t tbl_src;                                                                               // | || [B.3.1] DEF_TSR ||
  omnicode_cap_types_source_t comb_src;                                                                              // | || [B.3.1] DEF_CSR ||
  enum omnicode_cap_types_status st;                                                                                 // | || [B.3.1] DEF_ST  ||
  OMNI_TRIPWIRE_GATE((cfg_st != OMNI_CAP_TYPES_HALT) && !tbl_void, OMNI_CAP_TYPES_HALT);                             // | || [B.3.1] DEF_HLT ||
  OMNI_THROW_IF(                                                                                                     // | || [B.3.1] DEF_R1  ||
      (cfg_st < OMNI_CAP_TYPES_AWAIT) || !omni_cap_domain_table_is_valid(tbl),                                       // | || [B.3.1] DEF_R2  ||
      OMNI_CAP_TYPES_ROLLBACK);                                                                                      // | || [B.3.1] DEF_R3  ||
  tbl_src = (omnicode_cap_types_source_t)tbl->source;                                                                // | || [B.3.1] DEF_GTS ||
  comb_src = (omnicode_cap_types_source_t)((unsigned int)tbl_src | (unsigned int)chk_src);                           // | || [B.3.1] DEF_OR  ||
  st = cfg_st;                                                                                                       // | || [B.3.1] DEF_ST0 ||
  if (omni_cap_types_source_is_fallback(tbl_src) || omni_cap_types_source_has_config(comb_src)) {                    // | || [B.3.1] DEF_AW1 ||
    st = omni_cap_types_t4_meet(st, OMNI_CAP_TYPES_AWAIT);                                                           // | || [B.3.1] DEF_AW2 ||
  }                                                                                                                  // | || [B.3.1] DEF_EAW ||
  if (out_combined_src != OMNI_NULL) { *out_combined_src = comb_src; }                                               // | || [B.3.1] DEF_WSR ||
  return st;                                                                                                       // ==| || [B.3.1] DEF_RET ||
}                                                                                                                    // | || [B.3.1] END_DEF ||
/** @brief Evaluate non-mutating Leaf 0 protocol status for caller or default policy card. */                        // | || [B.3.1] DOC_PST ||
OMNI_NODISCARD static inline enum omnicode_cap_types_status                                                          // | || [B.3.1] RET_PST ||
omni_cap_types_protocol_status(const omnicode_cap_types_cfg_t *probe_cfg) OMNI_NOEXCEPT {                            // | || [B.3.1] FN_PST  ||
  omnicode_cap_types_cfg_t resolved = OMNI_CAP_TYPES_DEFAULT_CFG;                                                    // | || [B.3.1] PST_CFG ||
  omnicode_cap_types_source_t src = OMNI_CAP_TYPES_SRC_FALLBACK;                                                     // | || [B.3.1] PST_SRC ||
  return omni_cap_types_resolve_cfg(probe_cfg, &resolved, &src);                                                   // ==| || [B.3.1] PST_RET ||
}                                                                                                                    // | || [B.3.1] END_PST ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Keeps all 48 hardware capability flags cleanly grouped across six 8-bit families,      : || [B.4] HUMAN     ||
// ||   :   checks compiled vs live-probed truth, strips unsafe wide SIMD without OS save, and picks safe vector bytes. : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Operational Floor 4A Leaf 0 unifying 48-bit hygiene, 6-domain slices,   : || [B.4] ENGINE    ||
// ||   :   Null-Sink-Dominant policy gating, Tryte5 DAR mapping, bytes.h/bits.h dogfooding & 24B CapSet coherence.     : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | archetype=operational | subsystems=3 | zero_heap=true | omni_null=true        : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 0 4x4 Bench        | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: Capability Types 4x4 Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ]--------------+ || [A.0] QA_INDEX  ||
// || | - [class]  c_header : Floor 4A Leaf 0 freestanding 4x4 state-machine bench (48 bits, 6 domains, 24B CapSet).    | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   Always Pass  : 10 OMNI_STATIC_ASSERT pins + O(1) sec1_always_pass() over Floors 0/1/2A.   | || [A.0] STEP_1    ||
// || | - [A.2]    [VALIDATE] Never Fail   : Non-destructive fault inversion, CapSet, OS_SAVE_OK & Null-Sink dominance. | || [A.0] STEP_2    ||
// || | - [A.3]    [TRIAD]    Live Gate    : 1 OMNI_TRIPWIRE + 1x triad_gate_core_ + cfg & mask48 triad gates.          | || [A.0] STEP_3    ||
// || | - [A.4]    [EMERGE]   1-Layer Up   : edge_probe() over 48b, W^X hold, t4_meet & DAR_MAP (0x0401..0x0407).       | || [A.0] STEP_4    ||
// || | - [A.5]    [PROOF]    Proof Sheet  : Pure macro_from_ground(), live macro_clarity(), audit_verdict & VALID/SND. | || [A.0] STEP_5    ||
// || | - [A.6]    [WHY]      WHY/Contract : Z=-1 dual WHY & 22-key @audit_contract (domain=capabilities, asserts=11).  | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (10 Static Calipers & O(1) Upstream Gate) | Z=0 ALWAYS_PASS ]---------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Pins Rev 5, 0x01 baton, 48+16=64, 6 disjoint domains, wide SIMD, 24B/8B/20B PODs & Floors 0/1/2A.   | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops capability bit drift, domain overlap, POD padding, or upstream skew before compile passes.    | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 fires 10 OMNI_STATIC_ASSERT pins + O(1) sec1_always_pass(allow_injected_proceed).             | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all 10 pins & Floors 0/1/2A ok | 0:AWAIT -D inject | -1:ROLLBACK skew | NULL:HALT breach.   | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Ten Compile-Time ABI Calipers & O(1) Section 1 Always-Pass Evaluator ]----------------------------- | || [A.1.1] PINS    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA1_OP  ||
    (OMNI_CAP_TYPES_INTERFACE_REV == OMNI_U_CONST(5))                                                                // | || [A.1.1] SA1_C1  ||
        && (OMNI_CAPABILITIES_INTERFACE_REV == OMNI_U_CONST(5))                                                      // | || [A.1.1] SA1_C2  ||
        && (OMNI_CAP_TYPES_BATON_BIT == OMNI_U_CONST(0x01))                                                          // | || [A.1.1] SA1_C3  ||
        && (OMNI_CAP_TYPES_BATON_MASK == OMNI_U_CONST(0x01))                                                         // | || [A.1.1] SA1_C4  ||
        && (OMNI_PRELUDE_ACTIVE_MASK == OMNI_CAP_TYPES_UPSTREAM_PRELUDE_MASK)                                        // | || [A.1.1] SA1_C5  ||
        && (OMNI_TARGET_BATON_BIT == OMNI_CAP_TYPES_UPSTREAM_TARGET_BIT)                                             // | || [A.1.1] SA1_C6  ||
        && (OMNI_CELLS_BATON_BIT == OMNI_CAP_TYPES_UPSTREAM_CELLS_BIT)                                               // | || [A.1.1] SA1_C7  ||
        && (OMNI_CODES_BATON_BIT == OMNI_CAP_TYPES_UPSTREAM_CODES_BIT),                                              // | || [A.1.1] SA1_C8  ||
    cap_types_rev5_baton_upstream_pin,                                                                               // | || [A.1.1] SA1_NM  ||
    "Leaf 0 must lock Rev 5, baton 0x01, prelude 0xFF, target 0x01, cells 0x04 and codes 0x01");                     // | || [A.1.1] SA1_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA2_OP  ||
    (OMNI_CAP_TYPES_MODE_ALL == OMNI_U_CONST(0x0F))                                                                  // | || [A.1.1] SA2_C1  ||
        && (OMNI_CAP_TYPES_MODE_RSV_LOCK == OMNI_U_CONST(0x08))                                                      // | || [A.1.1] SA2_C2  ||
        && ((OMNI_CAP_TYPES_DEF_MODE_MASK & OMNI_CAP_TYPES_MODE_RSV_LOCK) != OMNI_U_CONST(0))                        // | || [A.1.1] SA2_C3  ||
        && (OMNI_CAP_TYPES_MODE_COUNT == OMNI_U_CONST(4))                                                            // | || [A.1.1] SA2_C4  ||
        && (OMNI_CAP_MASK_ALL == OMNI_U_CONST(0x0F))                                                                 // | || [A.1.1] SA2_C5  ||
        && (OMNI_CAP_LEAF_COUNT == OMNI_U_CONST(4))                                                                  // | || [A.1.1] SA2_C6  ||
        && (OMNI_CAP_COHERENT_STATES == OMNI_U_CONST(5)),                                                            // | || [A.1.1] SA2_C7  ||
    cap_types_mode_rsv_lock_pin,                                                                                     // | || [A.1.1] SA2_NM  ||
    "Leaf 0 mode mask and Floor 4A DAG must keep 4 lanes with mandatory 0x08 RSV_LOCK armed");                       // | || [A.1.1] SA2_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA3_OP  ||
    ((OMNI_CAP_DOMAIN_COUNT * OMNI_CAP_BITS_PER_DOMAIN) == OMNI_CAP_FEATURE_BITS)                                    // | || [A.1.1] SA3_C1  ||
        && ((OMNI_CAP_FEATURE_BITS + OMNI_CAP_RESERVED_BITS) == OMNI_CAP_WORD_BITS)                                  // | || [A.1.1] SA3_C2  ||
        && ((OMNI_CAP_VALID_MASK48 & OMNI_CAP_RESERVED_MASK16) == (uint64_t)0U)                                      // | || [A.1.1] SA3_C3  ||
        && ((OMNI_CAP_VALID_MASK48 ^ OMNI_CAP_RESERVED_MASK16) == OMNI_CAP_FULL_WORD64)                              // | || [A.1.1] SA3_C4  ||
        && (OMNI_CAP_CSR_RIGHTS_SLOT == (-8)) && (OMNI_CAP_CSR_BUS_SLOT == (-7)),                                    // | || [A.1.1] SA3_C5  ||
    cap_types_48b_partition_pin,                                                                                     // | || [A.1.1] SA3_NM  ||
    "6x8=48 active bits + 16 reserved bits must partition @-8 rights alongside @-7 bus");                            // | || [A.1.1] SA3_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA4_OP  ||
    ((OMNI_CAP_DOM0_MASK64 | OMNI_CAP_DOM1_MASK64 | OMNI_CAP_DOM2_MASK64 | OMNI_CAP_DOM3_MASK64                      // | || [A.1.1] SA4_C1A ||
      | OMNI_CAP_DOM4_MASK64 | OMNI_CAP_DOM5_MASK64) == OMNI_CAP_VALID_MASK48)                                       // | || [A.1.1] SA4_C1B ||
        && (((OMNI_CAP_DOM0_MASK64 | OMNI_CAP_DOM1_MASK64 | OMNI_CAP_DOM2_MASK64)                                    // | || [A.1.1] SA4_C2A ||
             & (OMNI_CAP_DOM3_MASK64 | OMNI_CAP_DOM4_MASK64 | OMNI_CAP_DOM5_MASK64))                                 // | || [A.1.1] SA4_C2B ||
            == (uint64_t)0U)                                                                                         // | || [A.1.1] SA4_C2C ||
        && (OMNI_CAP_DOM_SIMD_SHIFT == OMNI_U_CONST(0))                                                              // | || [A.1.1] SA4_C3A ||
        && (OMNI_CAP_DOM_ALU_SHIFT == OMNI_U_CONST(8))                                                               // | || [A.1.1] SA4_C3B ||
        && (OMNI_CAP_DOM_CRYPTO_SHIFT == OMNI_U_CONST(16))                                                           // | || [A.1.1] SA4_C4A ||
        && (OMNI_CAP_DOM_ATOMICS_SHIFT == OMNI_U_CONST(24))                                                          // | || [A.1.1] SA4_C4B ||
        && (OMNI_CAP_DOM_SECURITY_SHIFT == OMNI_U_CONST(32))                                                         // | || [A.1.1] SA4_C5A ||
        && (OMNI_CAP_DOM_PLATFORM_SHIFT == OMNI_U_CONST(40)),                                                        // | || [A.1.1] SA4_C5B ||
    cap_types_six_domain_disjoint_pin,                                                                               // | || [A.1.1] SA4_NM  ||
    "All six 8-bit domain masks must stay disjoint and cover OMNI_CAP_VALID_MASK48 exactly");                        // | || [A.1.1] SA4_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA5_OP  ||
    (OMNI_CAP_WIDE_SIMD_MASK64                                                                                       // | || [A.1.1] SA5_C1A ||
     == (OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_SIMD_256) | OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_SIMD_512)                   // | || [A.1.1] SA5_C1B ||
         | OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_SIMD_SCALABLE)))                                                        // | || [A.1.1] SA5_C1C ||
        && (OMNI_CAP_WIDE_SIMD_DOM0_MASK == OMNI_U_CONST(0x34))                                                      // | || [A.1.1] SA5_C2  ||
        && (OMNI_CAP_WIDE_VEC_OS_GATE_MASK64                                                                         // | || [A.1.1] SA5_VA  ||
            == (OMNI_CAP_WIDE_SIMD_MASK64 | OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_CRYPTO_VAES_WIDE)))                    // | || [A.1.1] SA5_VB  ||
        && ((OMNI_CAP_WIDE_VEC_OS_GATE_MASK64 & OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_CRYPTO_AES))                       // | || [A.1.1] SA5_VC  ||
            == (uint64_t)0U)                                                                                         // | || [A.1.1] SA5_VD  ||
        && ((OMNI_CAP_WIDE_SIMD_MASK64 & OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_SIMD_OS_SAVE_OK))                         // | || [A.1.1] SA5_C3A ||
            == (uint64_t)0U)                                                                                         // | || [A.1.1] SA5_C3B ||
        && (OMNI_CAP_SIMD_SCALAR_BYTES == OMNI_U_CONST(8))                                                           // | || [A.1.1] SA5_C4A ||
        && (OMNI_CAP_SIMD_128_BYTES == OMNI_U_CONST(16))                                                             // | || [A.1.1] SA5_C4B ||
        && (OMNI_CAP_SIMD_256_BYTES == OMNI_U_CONST(32))                                                             // | || [A.1.1] SA5_C5A ||
        && (OMNI_CAP_SIMD_512_BYTES == OMNI_U_CONST(64)),                                                            // | || [A.1.1] SA5_C5B ||
    cap_types_dom0_wide_simd_pin,                                                                                    // | || [A.1.1] SA5_NM  ||
    "Wide SIMD mask (0x34) must stay disjoint from bit 6 OS_SAVE_OK with 8/16/32/64B rungs");                        // | || [A.1.1] SA5_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA6_OP  ||
    ((int)OMNI_CAP_FEAT_SIMD_128 == (int)OMNI_CAP_BIT_SIMD_128)                                                      // | || [A.1.1] SA6_00  ||
        && ((int)OMNI_CAP_FEAT_SIMD_OS_SAVE_OK == (int)OMNI_CAP_BIT_SIMD_OS_SAVE_OK)                                 // | || [A.1.1] SA6_06  ||
        && ((int)OMNI_CAP_FEAT_SIMD_DOTPROD_VNNI == (int)OMNI_CAP_BIT_SIMD_DOTPROD_VNNI)                             // | || [A.1.1] SA6_07  ||
        && ((int)OMNI_CAP_FEAT_ALU_CLZ_CTZ == (int)OMNI_CAP_BIT_ALU_CLZ_CTZ)                                         // | || [A.1.1] SA6_08  ||
        && ((int)OMNI_CAP_FEAT_ALU_MUL128 == (int)OMNI_CAP_BIT_ALU_MUL128)                                           // | || [A.1.1] SA6_15  ||
        && ((int)OMNI_CAP_FEAT_CRYPTO_CRC32 == (int)OMNI_CAP_BIT_CRYPTO_CRC32)                                       // | || [A.1.1] SA6_16  ||
        && ((int)OMNI_CAP_FEAT_CRYPTO_HW_SEED == (int)OMNI_CAP_BIT_CRYPTO_HW_SEED)                                   // | || [A.1.1] SA6_23  ||
        && ((int)OMNI_CAP_FEAT_ATOM_CAS64 == (int)OMNI_CAP_BIT_ATOM_CAS64)                                           // | || [A.1.1] SA6_24  ||
        && ((int)OMNI_CAP_FEAT_ATOM_WAIT_PKG == (int)OMNI_CAP_BIT_ATOM_WAIT_PKG)                                     // | || [A.1.1] SA6_31  ||
        && ((int)OMNI_CAP_FEAT_SEC_WX_NX_PAGE == (int)OMNI_CAP_BIT_SEC_WX_NX_PAGE)                                   // | || [A.1.1] SA6_32  ||
        && ((int)OMNI_CAP_FEAT_SEC_MEM_TAG_ECC == (int)OMNI_CAP_BIT_SEC_MEM_TAG_ECC)                                 // | || [A.1.1] SA6_39  ||
        && ((int)OMNI_CAP_FEAT_BOOT_MONO_COUNTER == (int)OMNI_CAP_BIT_BOOT_MONO_COUNTER)                             // | || [A.1.1] SA6_40  ||
        && ((int)OMNI_CAP_FEAT_BOOT_DEBUG_SINK == (int)OMNI_CAP_BIT_BOOT_DEBUG_SINK)                                 // | || [A.1.1] SA6_47  ||
        && ((int)OMNI_CAP_BIT_BOOT_DEBUG_SINK == 47),                                                                // | || [A.1.1] SA6_MX  ||
    cap_types_48_bit_bounds_pin,                                                                                     // | || [A.1.1] SA6_NM  ||
    "All 6 domain boundary feature enums and bit macros must stay locked 1:1 across 0..47");                         // | || [A.1.1] SA6_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA7_OP  ||
    (sizeof(omnicode_cap_set_t) == (size_t)OMNI_CAP_SET_BYTES)                                                       // | || [A.1.1] SA7_C1  ||
        && (sizeof(omnicode_cap_domain_spec_t) == (size_t)OMNI_CAP_DOMAIN_SPEC_BYTES)                                // | || [A.1.1] SA7_C2  ||
        && (sizeof(omnicode_cap_domain_table_t) == (size_t)OMNI_CAP_DOMAIN_TABLE_BYTES),                             // | || [A.1.1] SA7_C3  ||
    cap_types_cap_set_size_24b_pin,                                                                                  // | || [A.1.1] SA7_NM  ||
    "CapSet (24B), domain_spec (16B) and domain_table (104B) must pack with zero implicit pad");                     // | || [A.1.1] SA7_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA8_OP  ||
    sizeof(omnicode_cap_types_cfg_t) == (size_t)OMNI_CAP_TYPES_CFG_BYTES,                                            // | || [A.1.1] SA8_C1  ||
    cap_types_cfg_size_8b_pin,                                                                                       // | || [A.1.1] SA8_NM  ||
    "omnicode_cap_types_cfg_t must occupy exactly 8 bytes with zero padding");                                       // | || [A.1.1] SA8_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA9_OP  ||
    sizeof(omnicode_cap_types_flight_card_t) == (size_t)OMNI_CAP_TYPES_FLIGHT_CARD_BYTES,                            // | || [A.1.1] SA9_C1  ||
    cap_types_flight_card_size_20b_pin,                                                                              // | || [A.1.1] SA9_NM  ||
    "omnicode_cap_types_flight_card_t must occupy exactly 20 bytes with zero padding");                              // | || [A.1.1] SA9_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA10_OP ||
    ((int)OMNI_CAP_TYPES_HALT < (int)OMNI_CAP_TYPES_ROLLBACK)                                                        // | || [A.1.1] SA10_C1 ||
        && ((int)OMNI_CAP_TYPES_ROLLBACK < (int)OMNI_CAP_TYPES_AWAIT)                                                // | || [A.1.1] SA10_C2 ||
        && ((int)OMNI_CAP_TYPES_AWAIT < (int)OMNI_CAP_TYPES_PROCEED)                                                 // | || [A.1.1] SA10_C3 ||
        && ((int)OMNI_CAP_TYPES_CPI_TRIP < (int)OMNI_CAP_TYPES_CPI_THROW)                                            // | || [A.1.1] SA10_C4 ||
        && ((int)OMNI_CAP_TYPES_CPI_THROW < (int)OMNI_CAP_TYPES_CPI_CATCH)                                           // | || [A.1.1] SA10_C5 ||
        && ((int)OMNI_CAP_TYPES_CPI_CATCH < (int)OMNI_CAP_TYPES_CPI_CLEAR)                                           // | || [A.1.1] SA10_C6 ||
        && ((int)OMNI_CAP_TYPES_SRC_FALLBACK == 0)                                                                   // | || [A.1.1] SA10_C7 ||
        && ((int)OMNI_CAP_TYPES_SRC_CONFIG == 1)                                                                     // | || [A.1.1] SA10_C8 ||
        && ((int)OMNI_CAP_TYPES_SRC_DATA == 2)                                                                       // | || [A.1.1] SA10_C9 ||
        && ((int)OMNI_CAP_TYPES_SRC_CONFIG_DATA == 3)                                                                // | || [A.1.1] SA10_C0 ||
        && ((((unsigned)OMNI_CAP_TYPES_SRC_CONFIG | (unsigned)OMNI_CAP_TYPES_SRC_DATA)                               // | || [A.1.1] SA10_M1 ||
             == (unsigned)OMNI_CAP_TYPES_SRC_CONFIG_DATA))                                                           // | || [A.1.1] SA10_M2 ||
        && (OMNI_CAP_BEDROCK_LIMB_BIT == OMNI_U_CONST(0x40)),                                                        // | || [A.1.1] SA10_CA ||
    cap_types_twin_rail_lattice_pin,                                                                                 // | || [A.1.1] SA10_NM ||
    "Twin-Rail -SI/CPI- lattices, provenance tags and 0x40 Floor 6 limb bit must stay monotone");                    // | || [A.1.1] SA10_MS ||
/** @brief O(1) Section 1 Always-Pass geometry, upstream seal & injected-config posture check. */                    // | || [A.1.1] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_cap_types_status                                                          // | || [A.1.1] RET_S1  ||
omni_cap_types_sec1_always_pass(bool allow_injected_proceed) OMNI_NOEXCEPT {                                         // | || [A.1.1] FN_S1   ||
  const omnicode_cap_types_cfg_t def_c = OMNI_CAP_TYPES_DEFAULT_CFG;                                                 // | || [A.1.1] S1_DEF  ||
  const bool up_ok = ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                           // | || [A.1.1] S1_UP1  ||
      && ((uint32_t)OMNI_PRELUDE_ACTIVE_MASK == (uint32_t)OMNI_CAP_TYPES_UPSTREAM_PRELUDE_MASK)                      // | || [A.1.1] S1_UP2  ||
      && ((uint32_t)OMNI_CHASSIS_TARGET_SEALED != 0U)                                                                // | || [A.1.1] S1_UP3  ||
      && ((uint32_t)OMNI_TARGET_BATON_BIT == (uint32_t)OMNI_CAP_TYPES_UPSTREAM_TARGET_BIT)                           // | || [A.1.1] S1_UP4  ||
      && ((uint32_t)OMNI_CHASSIS_CELLS_SEALED != 0U)                                                                 // | || [A.1.1] S1_UP5  ||
      && ((uint32_t)OMNI_CELLS_BATON_BIT == (uint32_t)OMNI_CAP_TYPES_UPSTREAM_CELLS_BIT)                             // | || [A.1.1] S1_UP6  ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.1.1] S1_UP7  ||
      && ((uint32_t)OMNI_CODES_BATON_BIT == (uint32_t)OMNI_CAP_TYPES_UPSTREAM_CODES_BIT)                             // | || [A.1.1] S1_UP8  ||
      && ((uint32_t)OMNI_INTEGRITY_SEALED != 0U);                                                                    // | || [A.1.1] S1_UP9  ||
  const bool pod_ok = (sizeof(omnicode_cap_set_t) == (size_t)OMNI_CAP_SET_BYTES)                                     // | || [A.1.1] S1_PD1  ||
      && (sizeof(omnicode_cap_types_cfg_t) == (size_t)OMNI_CAP_TYPES_CFG_BYTES)                                      // | || [A.1.1] S1_PD2  ||
      && (sizeof(omnicode_cap_types_flight_card_t) == (size_t)OMNI_CAP_TYPES_FLIGHT_CARD_BYTES);                     // | || [A.1.1] S1_PD3  ||
  const enum omnicode_cap_types_status v_st = omni_cap_types_validate_cfg(&def_c);                                   // | || [A.1.1] S1_DOK  ||
  OMNI_TRIPWIRE_GATE(up_ok && pod_ok && (v_st >= OMNI_CAP_TYPES_AWAIT), OMNI_CAP_TYPES_HALT);                        // | || [A.1.1] S1_TRP  ||
  if (!allow_injected_proceed && (OMNI_CAP_TYPES_CFG_INJECTED > 0)) {                                                // | || [A.1.1] S1_INJ  ||
    return OMNI_CAP_TYPES_AWAIT;                                                                                     // | || [A.1.1] S1_AWT  ||
  }                                                                                                                  // | || [A.1.1] S1_EIN  ||
  return v_st;                                                                                                     // ==| || [A.1.1] S1_RET  ||
}                                                                                                                    // | || [A.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Fault Inversion, CapSet & OS Save Audit) | Z=0 NEVER_FAIL ]---------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Inverts void/disarmed RSV_LOCK (-2), stale/dirty/pad (-1), narrow (0) & checks CapSet + SIMD bytes. | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves Null-Sink Dominance, canary non-mutation, OS_SAVE_OK stripping & constant-time eq on stack.  | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 runs sec2_never_fail() strictly 1x & exposes bool omni_cap_types_self_audit().                | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all faults invert | 0:AWAIT narrow/fallback | -1:ROLLBACK dirty/skew | NULL:HALT breach.    | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Non-Destructive Fault-Inversion Bench & Self-Audit Entrypoint ]------------------------------------ | || [A.2.1] FAULTS  ||
/** @brief Section 2 Never-Fail fault inversion, CapSet & OS vector-save integrity sweep. */                         // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_cap_types_status                                                          // | || [A.2.1] RET_S2  ||
omni_cap_types_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                 // | || [A.2.1] FN_S2   ||
  const omnicode_cap_types_cfg_t nom = OMNI_CAP_TYPES_FALLBACK_CFG;                                                  // | || [A.2.1] S2_NOM  ||
  omnicode_cap_types_cfg_t void_c = nom;                                                                             // | || [A.2.1] S2_VDC  ||
  omnicode_cap_types_cfg_t norsv_c = nom;                                                                            // | || [A.2.1] S2_NRS  ||
  omnicode_cap_types_cfg_t stl_c = nom;                                                                              // | || [A.2.1] S2_STL  ||
  omnicode_cap_types_cfg_t him_c = nom;                                                                              // | || [A.2.1] S2_HIM  ||
  omnicode_cap_types_cfg_t bbl_c = nom;                                                                              // | || [A.2.1] S2_BBL  ||
  omnicode_cap_types_cfg_t bdm_c = nom;                                                                              // | || [A.2.1] S2_BDM  ||
  omnicode_cap_types_cfg_t bpd_c = nom;                                                                              // | || [A.2.1] S2_BPD  ||
  omnicode_cap_types_cfg_t nrw_c = nom;                                                                              // | || [A.2.1] S2_NRW  ||
  omnicode_cap_types_cfg_t sink = nom;                                                                               // | || [A.2.1] S2_SNK  ||
  omnicode_cap_types_source_t src = OMNI_CAP_TYPES_SRC_DATA;                                                         // | || [A.2.1] S2_SRC  ||
  const omnicode_cap_types_source_t exp_src = (OMNI_CAP_TYPES_CFG_INJECTED > 0)                                      // | || [A.2.1] S2_ES1  ||
      ? OMNI_CAP_TYPES_SRC_CONFIG : OMNI_CAP_TYPES_SRC_FALLBACK;                                                     // | || [A.2.1] S2_ES2  ||
  omnicode_cap_set_t set_a;                                                                                          // | || [A.2.1] S2_STA  ||
  omnicode_cap_set_t set_b;                                                                                          // | || [A.2.1] S2_STB  ||
  omnicode_cap_set_t set_cny;                                                                                        // | || [A.2.1] S2_STC  ||
  uint64_t rep_m;                                                                                                    // | || [A.2.1] S2_RPM  ||
  bool cfg_ok;                                                                                                       // | || [A.2.1] S2_CFOK ||
  bool snk_ok;                                                                                                       // | || [A.2.1] S2_SKOK ||
  bool cap_ok;                                                                                                       // | || [A.2.1] S2_CPOK ||
  bool simd_ok;                                                                                                      // | || [A.2.1] S2_SMOK ||
  void_c.interface_rev = OMNI_CAP_TYPES_VOID_U16;                                                                    // | || [A.2.1] MK_VDC  ||
  norsv_c.mode_mask = OMNI_CAP_TYPES_POISON_NO_RSV_LOCK;                                                             // | || [A.2.1] MK_NRS  ||
  stl_c.interface_rev = OMNI_CAP_TYPES_STALE_REV4;                                                                   // | || [A.2.1] MK_STL  ||
  him_c.mode_mask = OMNI_CAP_TYPES_POISON_HIGH_MODE;                                                                 // | || [A.2.1] MK_HIM  ||
  bbl_c.strict_reserved_zero = OMNI_CAP_TYPES_BAD_BOOL_FLAG;                                                         // | || [A.2.1] MK_BBL  ||
  bdm_c.domain_count = OMNI_CAP_TYPES_BAD_DOM_COUNT;                                                                 // | || [A.2.1] MK_BDM  ||
  bpd_c.reserved_pad = OMNI_CAP_TYPES_BAD_PAD_BYTE;                                                                  // | || [A.2.1] MK_BPD  ||
  nrw_c.mode_mask = OMNI_CAP_TYPES_NARROWED_MODE;                                                                    // | || [A.2.1] MK_NRW  ||
  cfg_ok = (omni_cap_types_validate_cfg((const omnicode_cap_types_cfg_t *)OMNI_NULL)                                 // | || [A.2.1] C_NP1   ||
            == OMNI_CAP_TYPES_ROLLBACK)                                                                              // | || [A.2.1] C_NP2   ||
      && (omni_cap_types_validate_cfg(&nom) == OMNI_CAP_TYPES_PROCEED)                                               // | || [A.2.1] C_NOM   ||
      && (omni_cap_types_validate_cfg(&void_c) == OMNI_CAP_TYPES_HALT)                                               // | || [A.2.1] C_VDC   ||
      && (omni_cap_types_validate_cfg(&norsv_c) == OMNI_CAP_TYPES_HALT)                                              // | || [A.2.1] C_NRS   ||
      && (omni_cap_types_validate_cfg(&stl_c) == OMNI_CAP_TYPES_ROLLBACK)                                            // | || [A.2.1] C_STL   ||
      && (omni_cap_types_validate_cfg(&him_c) == OMNI_CAP_TYPES_ROLLBACK)                                            // | || [A.2.1] C_HIM   ||
      && (omni_cap_types_validate_cfg(&bbl_c) == OMNI_CAP_TYPES_ROLLBACK)                                            // | || [A.2.1] C_BBL   ||
      && (omni_cap_types_validate_cfg(&bdm_c) == OMNI_CAP_TYPES_ROLLBACK)                                            // | || [A.2.1] C_BDM   ||
      && (omni_cap_types_validate_cfg(&bpd_c) == OMNI_CAP_TYPES_ROLLBACK)                                            // | || [A.2.1] C_BPD   ||
      && (omni_cap_types_validate_cfg(&nrw_c) == OMNI_CAP_TYPES_AWAIT)                                               // | || [A.2.1] C_NRW   ||
      && (omni_cap_types_fault_sentinel(OMNI_CAP_TYPES_PROCEED) == (uint8_t)OMNI_SENTINEL_PROCEED)                   // | || [A.2.1] C_SF6   ||
      && (omni_cap_types_fault_sentinel(OMNI_CAP_TYPES_AWAIT) == (uint8_t)OMNI_SENTINEL_AWAIT)                       // | || [A.2.1] C_SF5   ||
      && (omni_cap_types_fault_sentinel(OMNI_CAP_TYPES_ROLLBACK) == (uint8_t)OMNI_TRAP_BOUNDS)                       // | || [A.2.1] C_SF9   ||
      && (omni_cap_types_fault_sentinel(OMNI_CAP_TYPES_HALT) == (uint8_t)OMNI_SENTINEL_HALT);                        // | || [A.2.1] C_SF3   ||
  sink.interface_rev = OMNI_CAP_TYPES_CANARY_REV;                                                                    // | || [A.2.1] MK_CNY  ||
  snk_ok = (omni_cap_types_resolve_cfg(                                                                              // | || [A.2.1] S_DM1   ||
                &norsv_c, (omnicode_cap_types_cfg_t *)OMNI_NULL, &src) == OMNI_CAP_TYPES_HALT)                       // | || [A.2.1] S_DM2   ||
      && (src == OMNI_CAP_TYPES_SRC_DATA)                                                                            // | || [A.2.1] S_DM3   ||
      && (omni_cap_types_resolve_cfg(                                                                                // | || [A.2.1] S_NR1   ||
              &nom, (omnicode_cap_types_cfg_t *)OMNI_NULL, &src) == OMNI_CAP_TYPES_ROLLBACK)                         // | || [A.2.1] S_NR2   ||
      && (omni_cap_types_resolve_cfg(&stl_c, &sink, &src) == OMNI_CAP_TYPES_ROLLBACK)                                // | || [A.2.1] S_RBK   ||
      && (sink.interface_rev == OMNI_CAP_TYPES_CANARY_REV)                                                           // | || [A.2.1] S_CNY   ||
      && (omni_cap_types_resolve_cfg(                                                                                // | || [A.2.1] S_FB1   ||
              (const omnicode_cap_types_cfg_t *)OMNI_NULL, &sink, &src) == OMNI_CAP_TYPES_AWAIT)                     // | || [A.2.1] S_FB2   ||
      && (src == exp_src);                                                                                           // | || [A.2.1] S_FB3   ||
  omni_cap_set_clear(&set_a);                                                                                        // | || [A.2.1] CL_STA  ||
  omni_cap_set_clear(&set_b);                                                                                        // | || [A.2.1] CL_STB  ||
  set_cny.compiled_mask48 = OMNI_CAP_TYPES_CANARY_U64;                                                               // | || [A.2.1] ST_CN1  ||
  set_cny.probed_mask48 = OMNI_CAP_TYPES_CANARY_U64;                                                                 // | || [A.2.1] ST_CN2  ||
  set_cny.effective_mask48 = OMNI_CAP_TYPES_CANARY_U64;                                                              // | || [A.2.1] ST_CN3  ||
  rep_m = omni_cap_replace_domain_byte(                                                                              // | || [A.2.1] RP_D2A  ||
      OMNI_CAP_TYPES_PROBE_CLEAN48, (uint8_t)OMNI_CAP_DOM_CRYPTO_HASH, 0xA5U);                                       // | || [A.2.1] RP_D2B  ||
  cap_ok = omni_cap_mask48_is_clean(OMNI_CAP_TYPES_PROBE_CLEAN48)                                                    // | || [A.2.1] CP_CLN  ||
      && !omni_cap_mask48_is_clean(OMNI_CAP_TYPES_PROBE_RSV_DIRTY)                                                   // | || [A.2.1] CP_DRT  ||
      && (omni_cap_mask48_scrub(OMNI_CAP_TYPES_PROBE_RSV_DIRTY) == (uint64_t)1U)                                     // | || [A.2.1] CP_SCR  ||
      && !omni_cap_has_feature(OMNI_CAP_TYPES_PROBE_RSV_DIRTY, (uint8_t)OMNI_CAP_BIT_SIMD_128)                       // | || [A.2.1] CP_HFD  ||
      && !omni_cap_has_feature(OMNI_CAP_TYPES_PROBE_CLEAN48, (uint8_t)OMNI_CAP_FEATURE_BITS)                         // | || [A.2.1] CP_HFO  ||
      && (omni_cap_extract_domain_byte(rep_m, (uint8_t)OMNI_CAP_DOM_CRYPTO_HASH) == (uint8_t)0xA5U)                  // | || [A.2.1] CP_EX2  ||
      && (omni_cap_extract_domain_byte(rep_m, (uint8_t)OMNI_CAP_DOMAIN_COUNT) == (uint8_t)0U)                        // | || [A.2.1] CP_EXO  ||
      && (omni_cap_set_build(                                                                                        // | || [A.2.1] CP_BD0  ||
              OMNI_CAP_TYPES_PROBE_RSV_DIRTY, OMNI_CAP_TYPES_PROBE_CLEAN48, &nom, &set_cny)                          // | || [A.2.1] CP_BD1  ||
          == OMNI_CAP_TYPES_ROLLBACK)                                                                                // | || [A.2.1] CP_BD2  ||
      && (set_cny.effective_mask48 == OMNI_CAP_TYPES_CANARY_U64)                                                     // | || [A.2.1] CP_CNY  ||
      && (omni_cap_set_build(OMNI_CAP_TYPES_PROBE_CLEAN48, OMNI_CAP_TYPES_PROBE_CLEAN48, &norsv_c,                   // | || [A.2.1] CP_HL1  ||
                             (omnicode_cap_set_t *)OMNI_NULL) == OMNI_CAP_TYPES_HALT)                                // | || [A.2.1] CP_HL2  ||
      && (omni_cap_set_build(                                                                                        // | || [A.2.1] CP_OS0  ||
              OMNI_CAP_TYPES_PROBE_NO_OSSAVE, OMNI_CAP_TYPES_PROBE_NO_OSSAVE, &nom, &set_a)                          // | || [A.2.1] CP_OS1  ||
          == OMNI_CAP_TYPES_PROCEED)                                                                                 // | || [A.2.1] CP_OS2  ||
      && (set_a.effective_mask48 == OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_SIMD_128))                                     // | || [A.2.1] CP_OS3  ||
      && (omni_cap_mask48_apply_os_vec_gate(OMNI_CAP_TYPES_PROBE_VAES_NO_OS, true)                                   // | || [A.2.1] CP_VS1  ||
          == OMNI_CAP_TYPES_PROBE_VAES_SAFE)                                                                         // | || [A.2.1] CP_VS2  ||
      && omni_cap_set_is_coherent(&set_a)                                                                            // | || [A.2.1] CP_COH  ||
      && (omni_cap_set_build(                                                                                        // | || [A.2.1] CP_WO0  ||
              OMNI_CAP_TYPES_PROBE_WITH_OSSAVE, OMNI_CAP_TYPES_PROBE_WITH_OSSAVE, &nom, &set_b)                      // | || [A.2.1] CP_WO1  ||
          == OMNI_CAP_TYPES_PROCEED)                                                                                 // | || [A.2.1] CP_WO2  ||
      && (set_b.effective_mask48 == OMNI_CAP_TYPES_PROBE_WITH_OSSAVE)                                                // | || [A.2.1] CP_WO3  ||
      && omni_cap_set_ct_equal(&set_a, &set_a) && !omni_cap_set_ct_equal(&set_a, &set_b)                             // | || [A.2.1] CP_CTQ  ||
      && (omni_cap_set_fnv1a64(&set_a) != (uint64_t)0U)                                                              // | || [A.2.1] CP_FN1  ||
      && (omni_cap_set_fnv1a64(&set_a) != omni_cap_set_fnv1a64(&set_b))                                              // | || [A.2.1] CP_FN2  ||
      && (omni_cap_set_fnv1a64((const omnicode_cap_set_t *)OMNI_NULL) == (uint64_t)0U)                               // | || [A.2.1] CP_FNL  ||
      && !omni_cap_set_is_coherent((const omnicode_cap_set_t *)OMNI_NULL);                                           // | || [A.2.1] CP_CNL  ||
  omni_cap_set_clear(&set_a);                                                                                        // | || [A.2.1] CP_CLR  ||
  set_b.effective_mask48 = set_b.compiled_mask48 | OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_ALU_POPCNT);                    // | || [A.2.1] CP_INF  ||
  simd_ok = (set_a.compiled_mask48 == (uint64_t)0U) && (set_a.probed_mask48 == (uint64_t)0U)                         // | || [A.2.1] SM_ZR1  ||
      && (set_a.effective_mask48 == (uint64_t)0U) && !omni_cap_set_is_coherent(&set_b)                               // | || [A.2.1] SM_ZR2  ||
      && (omni_cap_max_simd_bytes_for_mask((uint64_t)0U) == (uint8_t)OMNI_CAP_SIMD_SCALAR_BYTES)                     // | || [A.2.1] SM_8B   ||
      && (omni_cap_max_simd_bytes_for_mask(OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_SIMD_128))                              // | || [A.2.1] SM_16A  ||
          == (uint8_t)OMNI_CAP_SIMD_128_BYTES)                                                                       // | || [A.2.1] SM_16B  ||
      && (omni_cap_max_simd_bytes_for_mask(OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_SIMD_256))                              // | || [A.2.1] SM_32A  ||
          == (uint8_t)OMNI_CAP_SIMD_256_BYTES)                                                                       // | || [A.2.1] SM_32B  ||
      && (omni_cap_max_simd_bytes_for_mask(OMNI_CAP_TYPES_PROBE_WITH_OSSAVE)                                         // | || [A.2.1] SM_64A  ||
          == (uint8_t)OMNI_CAP_SIMD_512_BYTES)                                                                       // | || [A.2.1] SM_64B  ||
      && (omni_cap_max_simd_bytes_for_mask(OMNI_CAP_TYPES_PROBE_RSV_DIRTY) == (uint8_t)0U);                          // | || [A.2.1] SM_DRT  ||
  OMNI_TRIPWIRE_GATE(cfg_ok && snk_ok && cap_ok && simd_ok, OMNI_CAP_TYPES_HALT);                                    // | || [A.2.1] S2_TRP  ||
  return OMNI_CAP_TYPES_PROCEED;                                                                                   // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Leaf 0 self-audit wrapper delegating cleanly to Section 2 Never-Fail bench. */                            // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_cap_types_self_audit(void) OMNI_NOEXCEPT {                                    // | || [A.2.1] FN_SA   ||
  return omni_cap_types_sec2_never_fail() == OMNI_CAP_TYPES_PROCEED;                                               // ==| || [A.2.1] SA_RET  ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live 4-Signal Quad & Tripwire Interlock | Z=0 TRIAD ]------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Binds compile-time OMNI_TRIPWIRE, 1x triad_gate_core_, cfg_triad_gate & mask48 triad_gate.          | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Release-safe 4-Signal Quad checks active while avoiding redundant 2x Section 2 self-audits.   | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 pins OMNI_TRIPWIRE + internal 1x core + public policy and 48-bit mask triad gates.            | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED nominal | 0:AWAIT fallback/narrow | -1:ROLLBACK skew/dirty | NULL:HALT poison/audit drift.  | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Compile-Time Tripwire, Single-Pass Policy Gate Core & 48-Bit Mask Triad Gate ]--------------------- | || [A.3.1] GATE    ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (OMNI_CAPABILITIES_INTERFACE_REV == OMNI_U_CONST(5))                                                             // | || [A.3.1] WIRE_2  ||
        && (OMNI_CAP_FEATURE_BITS == OMNI_U_CONST(48))                                                               // | || [A.3.1] WIRE_3  ||
        && (OMNI_CAP_DOMAIN_COUNT == OMNI_U_CONST(6)),                                                               // | || [A.3.1] WIRE_4  ||
    cap_types_rev5_wire,                                                                                             // | || [A.3.1] WIRE_5  ||
    "Tripwire: capabilities/types.h must lock Rev 5, 48 active bits and 6 hardware domains");                      // ==| || [A.3.1] WIRE_6  ||
/** @brief Single-pass internal Section 3 Triad Gate reusing pre-computed sec2_ok cleanly. */                        // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_cap_types_status omni_cap_types_triad_gate_core_(                         // | || [A.3.1] FN_TGC1 ||
    const omnicode_cap_types_cfg_t *cfg,                                                                             // | || [A.3.1] FN_TGC2 ||
    omnicode_cap_types_source_t caller_src,                                                                          // | || [A.3.1] FN_TGCS ||
    bool sec2_ok,                                                                                                    // | || [A.3.1] FN_TGC3 ||
    omnicode_cap_types_cfg_t *OMNI_RESTRICT out_res,                                                                 // | || [A.3.1] FN_TGC4 ||
    omnicode_cap_types_source_t *OMNI_RESTRICT out_src                                                               // | || [A.3.1] FN_TGC5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGC6 ||
  omnicode_cap_types_cfg_t local_cfg = OMNI_CAP_TYPES_DEFAULT_CFG;                                                   // | || [A.3.1] TGC_CF  ||
  omnicode_cap_types_source_t local_src = OMNI_CAP_TYPES_SRC_FALLBACK;                                               // | || [A.3.1] TGC_SR  ||
  enum omnicode_cap_types_status st;                                                                                 // | || [A.3.1] TGC_ST  ||
  OMNI_TRIPWIRE_GATE(sec2_ok, OMNI_CAP_TYPES_HALT);                                                                  // | || [A.3.1] TGC_WIR ||
  st = omni_cap_types_resolve_cfg_from(cfg, caller_src, &local_cfg, &local_src);                                     // | || [A.3.1] TGC_RES ||
  OMNI_TRIPWIRE_GATE(st != OMNI_CAP_TYPES_HALT, OMNI_CAP_TYPES_HALT);                                                // | || [A.3.1] TGC_HLT ||
  OMNI_THROW_IF(st == OMNI_CAP_TYPES_ROLLBACK, OMNI_CAP_TYPES_ROLLBACK);                                             // | || [A.3.1] TGC_RBK ||
  if (out_res != OMNI_NULL) {                                                                                        // | || [A.3.1] TGC_W1  ||
    *out_res = local_cfg;                                                                                            // | || [A.3.1] TGC_W2  ||
  }                                                                                                                  // | || [A.3.1] TGC_WE  ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [A.3.1] TGC_S1  ||
    *out_src = local_src;                                                                                            // | || [A.3.1] TGC_S2  ||
  }                                                                                                                  // | || [A.3.1] TGC_SE  ||
  OMNI_CLEAR_IF(st == OMNI_CAP_TYPES_PROCEED, OMNI_CAP_TYPES_PROCEED);                                               // | || [A.3.1] TGC_CLR ||
  return OMNI_CATCH_OR(st == OMNI_CAP_TYPES_AWAIT, OMNI_CAP_TYPES_AWAIT, OMNI_CAP_TYPES_HALT);                     // ==| || [A.3.1] TGC_RET ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Public Section 3 policy Triad Gate routing caller card through live 4-Signal Quad. */                     // | || [A.3.1] DOC_CTG ||
OMNI_NODISCARD static inline enum omnicode_cap_types_status                                                          // | || [A.3.1] RET_CTG ||
omni_cap_types_cfg_triad_gate(const omnicode_cap_types_cfg_t *cfg) OMNI_NOEXCEPT {                                   // | || [A.3.1] FN_CTG  ||
  return omni_cap_types_triad_gate_core_(                                                                            // | || [A.3.1] CTG_1   ||
      cfg, OMNI_CAP_TYPES_SRC_DATA,                                                                                  // | || [A.3.1] CTG_2A  ||
      omni_cap_types_sec2_never_fail() == OMNI_CAP_TYPES_PROCEED,                                                    // | || [A.3.1] CTG_2B  ||
      (omnicode_cap_types_cfg_t *)OMNI_NULL, (omnicode_cap_types_source_t *)OMNI_NULL);                            // ==| || [A.3.1] CTG_3   ||
}                                                                                                                    // | || [A.3.1] END_CTG ||
/** @brief 48-bit capability mask Triad Gate (+1 non-zero, 0 zero, -1 hi16 dirty, -2). */                            // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline int omni_cap_types_triad_gate(uint64_t mask48) OMNI_NOEXCEPT {                          // | || [A.3.1] FN_TG   ||
  OMNI_TRIPWIRE_GATE(omni_cap_types_self_audit(), -2);                                                               // | || [A.3.1] TG_WIRE ||
  OMNI_THROW_IF(!omni_cap_mask48_is_clean(mask48), -1);                                                              // | || [A.3.1] TG_THRW ||
  return OMNI_CATCH_OR(mask48 != (uint64_t)0U, 1, 0);                                                              // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence Sweep & DAR Map | Z=0 EMERGENCE ]----------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Sweeps all 48 bit indices (0..47), 6 domains, W^X policy hold, t4_meet & DAR error cards.           | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 0 feeds envelope/bus/probe/capabilities cleanly without 2x self-audit overhead.       | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 runs edge_probe() on stack; A.4.2 maps every section to error_codes/capabilities 0x0401..07.  | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED 48 bits & gates ok | 0:AWAIT W^X/narrow hold | -1:ROLLBACK dirty | NULL:HALT drift.         | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up 48-Bit Manifold, W^X Policy Hold & Core Gate Emergence Probe ]------------------------ | || [A.4.1] PROBE   ||
/** @brief Section 4 1-layer-up emergence sweep across all 48 bits, 6 domains, W^X & core gates. */                  // | || [A.4.1] DOC_EP  ||
OMNI_NODISCARD static inline enum omnicode_cap_types_status                                                          // | || [A.4.1] RET_EP  ||
omni_cap_types_edge_probe(void) OMNI_NOEXCEPT {                                                                      // | || [A.4.1] FN_EP   ||
  const omnicode_cap_types_cfg_t def_c = omni_cap_types_default_cfg();                                               // | || [A.4.1] EP_DEF  ||
  const omnicode_cap_types_cfg_t flb_c = omni_cap_types_fallback_cfg();                                              // | || [A.4.1] EP_FLB  ||
  omnicode_cap_types_cfg_t wx_c = flb_c;                                                                             // | || [A.4.1] EP_WXC  ||
  omnicode_cap_types_cfg_t nrw_c = flb_c;                                                                            // | || [A.4.1] EP_NRW  ||
  omnicode_cap_types_cfg_t bad_c = flb_c;                                                                            // | || [A.4.1] EP_BAD  ||
  omnicode_cap_types_cfg_t psn_c = flb_c;                                                                            // | || [A.4.1] EP_PSN  ||
  omnicode_cap_set_t wx_set;                                                                                         // | || [A.4.1] EP_WXS  ||
  uint64_t accum48 = (uint64_t)0U;                                                                                   // | || [A.4.1] EP_ACC  ||
  uint8_t bit_i;                                                                                                     // | || [A.4.1] EP_BI   ||
  bool bits_ok = true;                                                                                               // | || [A.4.1] EP_BOK  ||
  bool alg_ok;                                                                                                       // | || [A.4.1] EP_ALOK ||
  bool gate_ok;                                                                                                      // | || [A.4.1] EP_GTOK ||
  wx_c.require_wx_bit = (uint8_t)1U;                                                                                 // | || [A.4.1] MK_WXC  ||
  nrw_c.mode_mask = OMNI_CAP_TYPES_NARROWED_MODE;                                                                    // | || [A.4.1] MK_NRW  ||
  bad_c.domain_count = OMNI_CAP_TYPES_BAD_DOM_COUNT;                                                                 // | || [A.4.1] MK_BAD  ||
  psn_c.mode_mask = OMNI_CAP_TYPES_POISON_NO_RSV_LOCK;                                                               // | || [A.4.1] MK_PSN  ||
  omni_cap_set_clear(&wx_set);                                                                                       // | || [A.4.1] CL_WXS  ||
  for (bit_i = (uint8_t)0U; bit_i < (uint8_t)OMNI_CAP_FEATURE_BITS; ++bit_i) {                                       // | || [A.4.1] LP_48   ||
    const uint8_t dom = omni_cap_domain_for_bit(bit_i);                                                              // | || [A.4.1] LP_DM   ||
    const uint64_t fmask = OMNI_CAP_FLAG_MASK64(bit_i);                                                              // | || [A.4.1] LP_FM   ||
    if (!omni_cap_domain_is_valid(dom) || ((fmask & omni_cap_domain_mask64(dom)) != fmask)                           // | || [A.4.1] LP_C1   ||
        || !omni_cap_has_feature(fmask, bit_i)                                                                       // | || [A.4.1] LP_C2A  ||
        || !omni_cap_has_all_features(OMNI_CAP_VALID_MASK48, fmask)) {                                               // | || [A.4.1] LP_C2B  ||
      bits_ok = false;                                                                                               // | || [A.4.1] LP_BAD  ||
    }                                                                                                                // | || [A.4.1] LP_EC   ||
    accum48 |= fmask;                                                                                                // | || [A.4.1] LP_OR   ||
  }                                                                                                                  // | || [A.4.1] LP_END  ||
  bits_ok = bits_ok && (accum48 == OMNI_CAP_VALID_MASK48)                                                            // | || [A.4.1] B_ACC   ||
      && (omni_cap_feature_count(accum48) == (uint8_t)OMNI_CAP_FEATURE_BITS)                                         // | || [A.4.1] B_CNT   ||
      && (omni_cap_domain_for_bit((uint8_t)OMNI_CAP_FEATURE_BITS) == (uint8_t)OMNI_CAP_DOMAIN_COUNT)                 // | || [A.4.1] B_OOB   ||
      && (omni_cap_set_build(                                                                                        // | || [A.4.1] B_WX0   ||
              OMNI_CAP_TYPES_PROBE_WITH_OSSAVE, OMNI_CAP_TYPES_PROBE_WITH_OSSAVE, &wx_c, &wx_set)                    // | || [A.4.1] B_WX1   ||
          == OMNI_CAP_TYPES_AWAIT)                                                                                   // | || [A.4.1] B_WX2   ||
      && (omni_cap_set_build(                                                                                        // | || [A.4.1] B_WX3A  ||
              OMNI_CAP_TYPES_PROBE_CLEAN48, OMNI_CAP_TYPES_PROBE_CLEAN48, &wx_c, &wx_set)                            // | || [A.4.1] B_WX3B  ||
          == OMNI_CAP_TYPES_PROCEED);                                                                                // | || [A.4.1] B_WX4   ||
  alg_ok = (omni_popcount32((uint32_t)OMNI_CAP_TYPES_MODE_ALL)                                                       // | || [A.4.1] AL_1A   ||
            == (uint8_t)OMNI_CAP_TYPES_MODE_COUNT)                                                                   // | || [A.4.1] AL_1B   ||
      && (omni_cap_types_t4_meet(OMNI_CAP_TYPES_PROCEED, OMNI_CAP_TYPES_HALT)                                        // | || [A.4.1] AL_2A   ||
          == OMNI_CAP_TYPES_HALT)                                                                                    // | || [A.4.1] AL_2B   ||
      && (omni_cap_types_t4_meet(OMNI_CAP_TYPES_AWAIT, OMNI_CAP_TYPES_ROLLBACK)                                      // | || [A.4.1] AL_3A   ||
          == OMNI_CAP_TYPES_ROLLBACK)                                                                                // | || [A.4.1] AL_3B   ||
      && (omni_cap_types_protocol_status(&def_c) >= OMNI_CAP_TYPES_AWAIT)                                            // | || [A.4.1] AL_4    ||
      && (omni_cap_types_protocol_status((const omnicode_cap_types_cfg_t *)OMNI_NULL)                                // | || [A.4.1] AL_5A   ||
          == OMNI_CAP_TYPES_AWAIT);                                                                                  // | || [A.4.1] AL_5B   ||
  {                                                                                                                  // | || [A.4.1] GT_BLK  ||
    omnicode_cap_types_cfg_t *const n_cfg = (omnicode_cap_types_cfg_t *)OMNI_NULL;                                   // | || [A.4.1] N_CFG   ||
    omnicode_cap_types_source_t *const n_src = (omnicode_cap_types_source_t *)OMNI_NULL;                             // | || [A.4.1] N_SRC   ||
    omnicode_cap_domain_table_t d_tbl;                                                                               // | || [A.4.1] D_TBL   ||
    omnicode_cap_types_source_t d_src = OMNI_CAP_TYPES_SRC_DATA;                                                     // | || [A.4.1] D_SRC   ||
    const enum omnicode_cap_types_status s_nom =                                                                     // | || [A.4.1] RUN_NM1 ||
        omni_cap_types_triad_gate_core_(                                                                             // | || [A.4.1] RUN_NM2 ||
            &flb_c, OMNI_CAP_TYPES_SRC_DATA, true, n_cfg, n_src);                                                    // | || [A.4.1] RUN_NM3 ||
    const enum omnicode_cap_types_status s_nrw =                                                                     // | || [A.4.1] RUN_NW1 ||
        omni_cap_types_triad_gate_core_(                                                                             // | || [A.4.1] RUN_NW2 ||
            &nrw_c, OMNI_CAP_TYPES_SRC_DATA, true, n_cfg, n_src);                                                    // | || [A.4.1] RUN_NW3 ||
    const enum omnicode_cap_types_status s_bad =                                                                     // | || [A.4.1] RUN_BD1 ||
        omni_cap_types_triad_gate_core_(                                                                             // | || [A.4.1] RUN_BD2 ||
            &bad_c, OMNI_CAP_TYPES_SRC_DATA, true, n_cfg, n_src);                                                    // | || [A.4.1] RUN_BD3 ||
    const enum omnicode_cap_types_status s_psn =                                                                     // | || [A.4.1] RUN_PS1 ||
        omni_cap_types_triad_gate_core_(                                                                             // | || [A.4.1] RUN_PS2 ||
            &psn_c, OMNI_CAP_TYPES_SRC_DATA, true, n_cfg, n_src);                                                    // | || [A.4.1] RUN_PS3 ||
    enum omnicode_cap_types_status s_dtf;                                                                            // | || [A.4.1] RUN_DT0 ||
    omni_zero_bytes(&d_tbl, sizeof(d_tbl));                                                                          // | || [A.4.1] CL_DTB  ||
    s_dtf = omni_cap_domain_table_fallback(&d_tbl, &d_src);                                                          // | || [A.4.1] RUN_DT2 ||
    gate_ok = (s_nom == OMNI_CAP_TYPES_PROCEED) && (s_nrw == OMNI_CAP_TYPES_AWAIT)                                   // | || [A.4.1] GT_OK1  ||
        && (s_bad == OMNI_CAP_TYPES_ROLLBACK) && (s_psn == OMNI_CAP_TYPES_HALT)                                      // | || [A.4.1] GT_OK2  ||
        && (s_dtf == OMNI_CAP_TYPES_AWAIT)                                                                           // | || [A.4.1] GT_OK3  ||
        && omni_cap_types_source_is_fallback(d_src)                                                                  // | || [A.4.1] GT_OK4  ||
        && omni_cap_domain_table_is_valid(&d_tbl)                                                                    // | || [A.4.1] GT_OK5  ||
        && (omni_cap_domain_table_fnv1a64(&d_tbl) != (uint64_t)0U)                                                   // | || [A.4.1] GT_OK6  ||
        && (omni_cap_domain_table_fnv1a64((const omnicode_cap_domain_table_t *)OMNI_NULL)                            // | || [A.4.1] GT_OK7A ||
            == (uint64_t)0U);                                                                                        // | || [A.4.1] GT_OK7B ||
  }                                                                                                                  // | || [A.4.1] GT_END  ||
  OMNI_TRIPWIRE_GATE(bits_ok && alg_ok && gate_ok, OMNI_CAP_TYPES_HALT);                                             // | || [A.4.1] EP_TRP  ||
  return OMNI_CAP_TYPES_PROCEED;                                                                                   // ==| || [A.4.1] EP_RET  ||
}                                                                                                                    // | || [A.4.1] END_EP  ||
// || | ---[ A.4.2: DAR Fault-Localization Map (data/abi/error_codes/capabilities.toml 0x0401..0x0407) ]--------------- | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 | target=types.h:O.3..O.4  | res=R20 | code=T0.F4A.TYPES.ERR_DISARMED_RSV_LOCK        | 0xF3 | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=types.h:B.1..B.3  | res=R10 | code=T0.F4A.TYPES.ERR_RESERVED_UPPER16         | 0xF9 | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=types.h:resolve   | res=R15 | code=T0.F4A.TYPES.ERR_SUBSET_OR_OS_VEC         | 0xFB | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=env+bus+probe+cap | res=R5  | code=T0.F4A.TYPES.ERR_NULL_CAPSET_SINK         | 0xF4 | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Twin-Rail Clarity & Composite Arbiter (AUDIT --> CLOSING) | Z=0 PROOF ]-+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes sec1..sec4 via t4_meet(), CPI- Macro clarity (Floors 0/1/2A) & live VALID/SOUND sheet.  | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Macro CPI- ground clarity (CLEAR/CATCH/THROW/TRIP) decoupled from Micro -SI request control.  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exposes si<->cpi transducers, pure macro_from_ground, live macro_clarity & audit_verdict().   | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Twin-Rail Transducers, Macro CPI- Clarity Evaluator & Composite Four-Section T4 Arbiter ]---------- | || [A.5.1] ARBITER ||
/** @brief Translate a -SI capability types status into its corresponding CPI- clarity signal. */                    // | || [A.5.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_cap_types_cpi_signal                                                      // | || [A.5.1] RET_S2C ||
omni_cap_types_si_to_cpi(enum omnicode_cap_types_status st) OMNI_NOEXCEPT {                                          // | || [A.5.1] FN_S2C  ||
  OMNI_CLEAR_IF(st == OMNI_CAP_TYPES_PROCEED, OMNI_CAP_TYPES_CPI_CLEAR);                                             // | || [A.5.1] S2C_CLR ||
  if (st == OMNI_CAP_TYPES_AWAIT) {                                                                                  // | || [A.5.1] S2C_A   ||
    return OMNI_CAP_TYPES_CPI_CATCH;                                                                                 // | || [A.5.1] S2C_CAT ||
  }                                                                                                                  // | || [A.5.1] S2C_EA  ||
  OMNI_THROW_IF(st == OMNI_CAP_TYPES_ROLLBACK, OMNI_CAP_TYPES_CPI_THROW);                                            // | || [A.5.1] S2C_THW ||
  return OMNI_CAP_TYPES_CPI_TRIP;                                                                                  // ==| || [A.5.1] S2C_TRP ||
}                                                                                                                    // | || [A.5.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI capability types control value. */                  // | || [A.5.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_cap_types_status                                                          // | || [A.5.1] RET_C2S ||
omni_cap_types_cpi_to_si(enum omnicode_cap_types_cpi_signal sig) OMNI_NOEXCEPT {                                     // | || [A.5.1] FN_C2S  ||
  OMNI_CLEAR_IF(sig == OMNI_CAP_TYPES_CPI_CLEAR, OMNI_CAP_TYPES_PROCEED);                                            // | || [A.5.1] C2S_PRD ||
  if (sig == OMNI_CAP_TYPES_CPI_CATCH) {                                                                             // | || [A.5.1] C2S_K   ||
    return OMNI_CAP_TYPES_AWAIT;                                                                                     // | || [A.5.1] C2S_AWT ||
  }                                                                                                                  // | || [A.5.1] C2S_EK  ||
  OMNI_THROW_IF(sig == OMNI_CAP_TYPES_CPI_THROW, OMNI_CAP_TYPES_ROLLBACK);                                           // | || [A.5.1] C2S_RBK ||
  return OMNI_CAP_TYPES_HALT;                                                                                      // ==| || [A.5.1] C2S_HLT ||
}                                                                                                                    // | || [A.5.1] END_C2S ||
/** @brief Project precomputed ground meet (s1 & s2 & s4) onto Macro CPI- clarity rail cleanly. */                   // | || [A.5.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_cap_types_cpi_signal                                                      // | || [A.5.1] RET_MFG ||
omni_cap_types_macro_from_ground(enum omnicode_cap_types_status s_ground) OMNI_NOEXCEPT {                            // | || [A.5.1] FN_MFG  ||
  const bool injected = (OMNI_CAP_TYPES_CFG_INJECTED > 0);                                                           // | || [A.5.1] MFG_INJ ||
  if ((s_ground == OMNI_CAP_TYPES_PROCEED) && injected) {                                                            // | || [A.5.1] MFG_IF  ||
    return OMNI_CAP_TYPES_CPI_CATCH;                                                                                 // | || [A.5.1] MFG_CAT ||
  }                                                                                                                  // | || [A.5.1] MFG_EIF ||
  return omni_cap_types_si_to_cpi(s_ground);                                                                       // ==| || [A.5.1] MFG_RET ||
}                                                                                                                    // | || [A.5.1] END_MFG ||
/** @brief Internal O(1) cross-ladder baton gate covering Floors 0 (0xFF), 1, 2A & 2D (0x07). */                     // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_cap_types_upstreams_ready_(void) OMNI_NOEXCEPT {                              // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                                       // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_PRELUDE_ACTIVE_MASK == (uint32_t)OMNI_CAP_TYPES_UPSTREAM_PRELUDE_MASK)                      // | || [A.5.1] UPR_2   ||
      && ((uint32_t)OMNI_CHASSIS_TARGET_SEALED != 0U)                                                                // | || [A.5.1] UPR_3   ||
      && ((uint32_t)OMNI_TARGET_BATON_BIT == (uint32_t)OMNI_CAP_TYPES_UPSTREAM_TARGET_BIT)                           // | || [A.5.1] UPR_4   ||
      && ((uint32_t)OMNI_CHASSIS_CELLS_SEALED != 0U)                                                                 // | || [A.5.1] UPR_5   ||
      && ((uint32_t)OMNI_CELLS_BATON_BIT == (uint32_t)OMNI_CAP_TYPES_UPSTREAM_CELLS_BIT)                             // | || [A.5.1] UPR_6   ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.5.1] UPR_7   ||
      && ((uint32_t)OMNI_CODES_BATON_BIT == (uint32_t)OMNI_CAP_TYPES_UPSTREAM_CODES_BIT)                             // | || [A.5.1] UPR_8   ||
      && ((uint32_t)OMNI_INTEGRITY_SEALED != 0U)                                                                     // | || [A.5.1] UPR_8B  ||
      && ((uint32_t)OMNI_INTEGRITY_ACTIVE_MASK == (uint32_t)OMNI_INTEGRITY_MASK_ALL);                              // ==| || [A.5.1] UPR_8C  ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/sec4 & Floors 0/1/2A live upstreams. */                      // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_cap_types_cpi_signal                                                      // | || [A.5.1] RET_MAC ||
omni_cap_types_macro_clarity(void) OMNI_NOEXCEPT {                                                                   // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_cap_types_upstreams_ready_();                                                              // | || [A.5.1] MAC_UP  ||
  enum omnicode_cap_types_status s24;                                                                                // | || [A.5.1] MAC_24  ||
  enum omnicode_cap_types_status s_ground;                                                                           // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_CAP_TYPES_CPI_TRIP);                                                                // | || [A.5.1] MAC_TRP ||
  s24 = omni_cap_types_t4_meet(omni_cap_types_sec2_never_fail(), omni_cap_types_edge_probe());                       // | || [A.5.1] MAC_C1  ||
  s_ground = omni_cap_types_t4_meet(omni_cap_types_sec1_always_pass(true), s24);                                     // | || [A.5.1] MAC_CGN ||
  return omni_cap_types_macro_from_ground(s_ground);                                                               // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 capability types proof sections & Twin-Rail ground via T4 meet-lattice. */                  // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_cap_types_status                                                          // | || [A.5.1] RET_VRD ||
omni_cap_types_audit_verdict(const omnicode_cap_types_cfg_t *cfg) OMNI_NOEXCEPT {                                    // | || [A.5.1] FN_VRD  ||
  const bool up_ok = omni_cap_types_upstreams_ready_();                                                              // | || [A.5.1] VRD_UP  ||
  const enum omnicode_cap_types_status s1 = OMNI_CATCH_OR(                                                           // | || [A.5.1] RUN_S1A ||
      up_ok, omni_cap_types_sec1_always_pass(true), OMNI_CAP_TYPES_HALT);                                            // | || [A.5.1] RUN_S1B ||
  const enum omnicode_cap_types_status s2 = omni_cap_types_sec2_never_fail();                                        // | || [A.5.1] RUN_S2  ||
  const enum omnicode_cap_types_status s3 = omni_cap_types_triad_gate_core_(                                         // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_CAP_TYPES_SRC_DATA, s2 == OMNI_CAP_TYPES_PROCEED,                                                    // | || [A.5.1] RUN_S3B ||
      (omnicode_cap_types_cfg_t *)OMNI_NULL, (omnicode_cap_types_source_t *)OMNI_NULL);                              // | || [A.5.1] RUN_S3C ||
  const enum omnicode_cap_types_status s4 = omni_cap_types_edge_probe();                                             // | || [A.5.1] RUN_S4  ||
  const enum omnicode_cap_types_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                // | || [A.5.1] VRD_M1  ||
      up_ok,                                                                                                         // | || [A.5.1] VRD_M2  ||
      omni_cap_types_macro_from_ground(                                                                              // | || [A.5.1] VRD_M3  ||
          omni_cap_types_t4_meet(s1, omni_cap_types_t4_meet(s2, s4))),                                               // | || [A.5.1] VRD_M4  ||
      OMNI_CAP_TYPES_CPI_TRIP);                                                                                      // | || [A.5.1] VRD_M5  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] MEET_1  ||
      up_ok, omni_cap_types_t4_meet(omni_cap_types_cpi_to_si(macro_cpi), s3),                                        // | || [A.5.1] MEET_2  ||
      OMNI_CAP_TYPES_HALT);                                                                                        // ==| || [A.5.1] MEET_3  ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Sweeps all 48 hardware capability bits, six 8-bit domains, OS vector-save gating,      : || [A.6] HUMAN     ||
// ||   :   and 24B CapSet coherence so no dirty upper bit or unsafe wide SIMD claim ever slips into runtime probes.    : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 0 [CAPABILITIES] 4x4 state-machine bench pinning 10 static    : || [A.6] ENGINE    ||
// ||   :   asserts, 1 OMNI_TRIPWIRE, 1x sec2 core, Macro CPI- clarity & DAR_MAP pointers (0x0401..0x0407).             : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=capabilities | subsystems=3 | archetype=c_header_abi                  : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=11 | self_audit=true            : || [A.6] CONTRACT+ ||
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
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 0 closing port (baton 0x01 -> envelope.h).   | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Capability Types Execution & 20B Flight Card | Z=0 EXECUTION ]-----------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes the 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x01 passes only after 48 bits, 6 domains, 24B CapSet & Floors 0/1/2A clear cleanly.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 checks prelude+target+cells+codes live, runs sec1..sec4 strictly 1x & projects Macro CPI-.    | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 0 Flight Card synthesizer returning resolved cfg/src (1x resolve). */                    // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_cap_types_status omni_cap_types_flight_card_resolved_(                    // | || [C.1.1] FN_FCR1 ||
    const omnicode_cap_types_cfg_t *cfg,                                                                             // | || [C.1.1] FN_FCR2 ||
    omnicode_cap_types_source_t caller_src,                                                                          // | || [C.1.1] FN_FCRS ||
    omnicode_cap_types_flight_card_t *OMNI_RESTRICT out_card,                                                        // | || [C.1.1] FN_FCR3 ||
    omnicode_cap_types_cfg_t *OMNI_RESTRICT out_res,                                                                 // | || [C.1.1] FN_FCR4 ||
    omnicode_cap_types_source_t *OMNI_RESTRICT out_src                                                               // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_cap_types_cfg_t res_cfg = OMNI_CAP_TYPES_DEFAULT_CFG;                                                     // | || [C.1.1] RES_CF  ||
  omnicode_cap_types_source_t res_src = OMNI_CAP_TYPES_SRC_FALLBACK;                                                 // | || [C.1.1] RES_SR  ||
  const bool up_ok = omni_cap_types_upstreams_ready_();                                                              // | || [C.1.1] UP_OK   ||
  enum omnicode_cap_types_status s1;                                                                                 // | || [C.1.1] VAR_S1  ||
  enum omnicode_cap_types_status s2;                                                                                 // | || [C.1.1] VAR_S2  ||
  enum omnicode_cap_types_status s3;                                                                                 // | || [C.1.1] VAR_S3  ||
  enum omnicode_cap_types_status s4;                                                                                 // | || [C.1.1] VAR_S4  ||
  enum omnicode_cap_types_cpi_signal macro_cpi;                                                                      // | || [C.1.1] VAR_MC  ||
  enum omnicode_cap_types_status macro_st;                                                                           // | || [C.1.1] VAR_MS  ||
  enum omnicode_cap_types_status final_st;                                                                           // | || [C.1.1] VAR_FN  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  s1 = OMNI_CATCH_OR(up_ok, omni_cap_types_sec1_always_pass(true), OMNI_CAP_TYPES_HALT);                             // | || [C.1.1] RUN_S1  ||
  s2 = omni_cap_types_sec2_never_fail();                                                                             // | || [C.1.1] RUN_S2  ||
  s3 = omni_cap_types_triad_gate_core_(                                                                              // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_CAP_TYPES_PROCEED, &res_cfg, &res_src);                                            // | || [C.1.1] RUN_S3B ||
  s4 = omni_cap_types_edge_probe();                                                                                  // | || [C.1.1] RUN_S4  ||
  macro_cpi = OMNI_CATCH_OR(                                                                                         // | || [C.1.1] RUN_MC1 ||
      up_ok,                                                                                                         // | || [C.1.1] RUN_MC2 ||
      omni_cap_types_macro_from_ground(                                                                              // | || [C.1.1] RUN_MC3 ||
          omni_cap_types_t4_meet(s1, omni_cap_types_t4_meet(s2, s4))),                                               // | || [C.1.1] RUN_MC4 ||
      OMNI_CAP_TYPES_CPI_TRIP);                                                                                      // | || [C.1.1] RUN_MC5 ||
  macro_st = omni_cap_types_cpi_to_si(macro_cpi);                                                                    // | || [C.1.1] C2S_MC  ||
  final_st = OMNI_CATCH_OR(                                                                                          // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_cap_types_t4_meet(macro_st, s3), OMNI_CAP_TYPES_HALT);                                             // | || [C.1.1] TWIN_M2 ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_cap_types_t4_meet(final_st, OMNI_CAP_TYPES_ROLLBACK);                                                // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_CAP_TYPES_AWAIT)) {                                                                 // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_CAP_TYPES_BATON_BIT;                                                                  // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) {                                                                                      // | || [C.1.1] WR_R1   ||
      *out_res = res_cfg;                                                                                            // | || [C.1.1] WR_R2   ||
    }                                                                                                                // | || [C.1.1] WR_RE   ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [C.1.1] WR_S1   ||
      *out_src = res_src;                                                                                            // | || [C.1.1] WR_S2   ||
    }                                                                                                                // | || [C.1.1] WR_SE   ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_CAP_TYPES_INTERFACE_REV;                                                  // | || [C.1.1] ST_REV  ||
  out_card->feature_bits = (uint16_t)OMNI_CAP_FEATURE_BITS;                                                          // | || [C.1.1] ST_BTS  ||
  out_card->domain_count = (uint8_t)OMNI_CAP_DOMAIN_COUNT;                                                           // | || [C.1.1] ST_DOM  ||
  out_card->cap_set_bytes = (uint8_t)OMNI_CAP_SET_BYTES;                                                             // | || [C.1.1] ST_SET  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->upstream_mask = (uint8_t)OMNI_PRELUDE_ACTIVE_MASK;                                                       // | || [C.1.1] ST_UPM  ||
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
/** @brief Populate provenance-aware Leaf 0 20B Flight Card joining Macro CPI-, Micro -SI & 0x01. */                 // | || [C.1.1] DOC_FCF ||
OMNI_NODISCARD static inline enum omnicode_cap_types_status omni_cap_types_flight_card_from(                         // | || [C.1.1] FN_FCF1 ||
    const omnicode_cap_types_cfg_t *cfg,                                                                             // | || [C.1.1] FN_FCF2 ||
    omnicode_cap_types_source_t caller_src,                                                                          // | || [C.1.1] FN_FCF3 ||
    omnicode_cap_types_flight_card_t *OMNI_RESTRICT out_card                                                         // | || [C.1.1] FN_FCF4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCF5 ||
  return omni_cap_types_flight_card_resolved_(                                                                       // | || [C.1.1] FCF_DL1 ||
      cfg, caller_src, out_card, (omnicode_cap_types_cfg_t *)OMNI_NULL,                                              // | || [C.1.1] FCF_DL2 ||
      (omnicode_cap_types_source_t *)OMNI_NULL);                                                                   // ==| || [C.1.1] FCF_DL3 ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Populate Leaf 0 20B Flight Card delegating with SRC_DATA provenance cleanly. */                           // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_cap_types_status omni_cap_types_flight_card(                              // | || [C.1.1] FN_FC1  ||
    const omnicode_cap_types_cfg_t *cfg,                                                                             // | || [C.1.1] FN_FC2  ||
    omnicode_cap_types_flight_card_t *OMNI_RESTRICT out_card                                                         // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_cap_types_flight_card_from(cfg, OMNI_CAP_TYPES_SRC_DATA, out_card);                                  // ==| || [C.1.1] FC_DL1  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Provenance-aware Sandwich-Effect closing gate routing through Block 4 Flight Card. */                     // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_cap_types_status omni_cap_types_execute_from(                             // | || [C.1.1] FN_EXF1 ||
    const omnicode_cap_types_cfg_t *cfg,                                                                             // | || [C.1.1] FN_EXF2 ||
    omnicode_cap_types_source_t caller_src,                                                                          // | || [C.1.1] FN_EXFS ||
    omnicode_cap_types_cfg_t *OMNI_RESTRICT out_cfg,                                                                 // | || [C.1.1] FN_EXF3 ||
    omnicode_cap_types_source_t *OMNI_RESTRICT out_src,                                                              // | || [C.1.1] FN_EXF4 ||
    omnicode_cap_types_flight_card_t *OMNI_RESTRICT out_card                                                         // | || [C.1.1] FN_EXF5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EXF6 ||
  omnicode_cap_types_flight_card_t card;                                                                             // | || [C.1.1] EX_CRD  ||
  omnicode_cap_types_cfg_t res_cfg = OMNI_CAP_TYPES_DEFAULT_CFG;                                                     // | || [C.1.1] EX_RCF  ||
  omnicode_cap_types_source_t res_src = OMNI_CAP_TYPES_SRC_FALLBACK;                                                 // | || [C.1.1] EX_RSR  ||
  const enum omnicode_cap_types_status card_st =                                                                     // | || [C.1.1] EX_BL1  ||
      omni_cap_types_flight_card_resolved_(cfg, caller_src, &card, &res_cfg, &res_src);                              // | || [C.1.1] EX_BL2  ||
  enum omnicode_cap_types_status final_st;                                                                           // | || [C.1.1] EX_FST  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_CAP_TYPES_HALT);                                            // | || [C.1.1] EX_WHL  ||
    final_st = omni_cap_types_t4_meet(card_st, OMNI_CAP_TYPES_ROLLBACK);                                             // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(                                                                           // | || [C.1.1] EX_NM1  ||
        was_halt, OMNI_CAP_TYPES_HALT, OMNI_CAP_TYPES_ROLLBACK);                                                     // | || [C.1.1] EX_NM2  ||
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
OMNI_NODISCARD static inline enum omnicode_cap_types_status omni_cap_types_execute(                                  // | || [C.1.1] FN_EX1  ||
    const omnicode_cap_types_cfg_t *cfg,                                                                             // | || [C.1.1] FN_EX2  ||
    omnicode_cap_types_cfg_t *OMNI_RESTRICT out_cfg,                                                                 // | || [C.1.1] FN_EX3  ||
    omnicode_cap_types_source_t *OMNI_RESTRICT out_src,                                                              // | || [C.1.1] FN_EX4  ||
    omnicode_cap_types_flight_card_t *OMNI_RESTRICT out_card                                                         // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_cap_types_execute_from(                                                                                // | || [C.1.1] EX_DL1  ||
      cfg, OMNI_CAP_TYPES_SRC_DATA, out_cfg, out_src, out_card);                                                   // ==| || [C.1.1] EX_DL2  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 0 Flight Card commits baton 0x01 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_cap_types_is_ready(void) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_RDY  ||
  const omnicode_cap_types_cfg_t act_cfg = OMNI_CAP_TYPES_DEFAULT_CFG;                                               // | || [C.1.1] RDY_CF  ||
  omnicode_cap_types_flight_card_t card;                                                                             // | || [C.1.1] RDY_CD  ||
  const enum omnicode_cap_types_status st = omni_cap_types_flight_card(&act_cfg, &card);                             // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_CAP_TYPES_AWAIT)                                                                                // | || [C.1.1] RDY_OK1 ||
      && (card.feature_bits == (uint16_t)OMNI_CAP_FEATURE_BITS)                                                      // | || [C.1.1] RDY_OK2 ||
      && (card.domain_count == (uint8_t)OMNI_CAP_DOMAIN_COUNT)                                                       // | || [C.1.1] RDY_OK3 ||
      && (card.cap_set_bytes == (uint8_t)OMNI_CAP_SET_BYTES)                                                         // | || [C.1.1] RDY_OK4 ||
      && (card.commit_ok != 0U)                                                                                      // | || [C.1.1] RDY_OK5 ||
      && (card.baton_mask == (uint8_t)OMNI_CAP_TYPES_BATON_BIT);                                                   // ==| || [C.1.1] RDY_OK6 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
/** @brief Floor 4A capabilities readiness alias delegating cleanly to omni_cap_types_is_ready(). */                 // | || [C.1.1] DOC_CRD ||
OMNI_NODISCARD static inline bool omni_capabilities_types_is_ready(void) OMNI_NOEXCEPT {                             // | || [C.1.1] FN_CRD  ||
  return omni_cap_types_is_ready();                                                                                // ==| || [C.1.1] CRD_RET ||
}                                                                                                                    // | || [C.1.1] END_CRD ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 0 ABI) ]--------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 0x0F mode, 48 bits, 6 domains & upstreams; b=0x01 )    | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback, narrow or W^X hold; baton 0x01 )      | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> stale rev, dirty hi16 or bad cfg; b=0 )    | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> RSV_LOCK off, 0xF3/void or Floors 0/1/2A upstream breach ) | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 0 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives envelope.h, bus.h, probe.h, capabilities.h & ASM TUs verifiable identity and clean C++ exit.  | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[envelope.h, bus.h, probe.h, capabilities.h]         | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 4A Leaf 0 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_CAP_TYPES_HEADER_ID "omnicode.track0.bedrock.capabilities.types.h"                                      // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 4A Leaf 0 Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_CAPABILITIES_TYPES_SEALED OMNI_U_CONST(1)                                                             // ==| || [C.3.1] SEALED  ||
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
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving all 48 hardware capability bits, six 8-bit domains,: || [C.5] HUMAN     ||
// ||   :   OS vector-save gating & 24B CapSet coherence hold true before passing baton 0x01 forward to envelope.h.     : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating (Closing -> Audit -> Body) across   : || [C.5] ENGINE    ||
// ||   :   Floors 0/1/2A live readiness, exporting HEADER_ID/SEALED and closing extern "C" cleanly at EOF.             : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F mode, 48 bits/6 domains & upstreams ok, baton 0x01 out. : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback, narrow or W^X hold rests safely.      : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; stale rev, dirty hi16 or null sink refused cleanly.   : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; RSV_LOCK off, 0xF3/void or Floors 0/1/2A upstream breach locked. : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key 2 Chronicles 5:6 (open:WEB) [C46.98[0-0++]]                                              : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_CAPABILITIES_TYPES_H */
