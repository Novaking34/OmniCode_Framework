// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 1 Target ISA & OS        | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, stratum, width ladder, seams & laws.     | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect target ISA/POD brief.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/chassis/target.h                   | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.chassis.target.h                                                         | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 1 Chassis Leaf 0 (Host ISA, OS, Endian & Crypto Flags)                   | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_chassis_leaf_0                                                           | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-27                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-16                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation                                                   | || [M.4] SYSTEM    ||
// || | @role          ASM-Safe Target ISA/OS/Endian/Crypto Pins, 2:1 Host Width Latch & 8B/20B Target PODs             | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 1 Leaf 0 Target ISA/OS Manifold)                        | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | c99..c23 + c++11..23 | asm_safe                     | || [M.5] PROFILE   ||
// || | @scale         O(1) compile-time ISA/OS/endian resolution, capability mask & quad-state T4 target gates         | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       OMNICODE_ENHANCEMENT                                                                             | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | asm_safe_pins | target_corridor                                                  | || [EXT] FORMAT    ||
// || | @width_ladder  32-bit..64-bit <=> 16-trit..32-trit <=> 32-bit..64-bit (2:1 Floor 0 latch)                       | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT | MIN=32b/16t | IDEAL=64b/32t | MAX=64b/32t (ARCH 0..6, PLAT 0..4)                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:chassis subsystem:target subsystems:3 class:c_header floor:1 leaf:0                       | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: bedrock/prelude.h | out: bedrock/chassis/probe.h, bedrock/chassis/chassis.h                  | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Depends strictly on Floor 0 prelude.h (0xFF); zero <stdio.h>, <stdlib.h>, or <string.h>.      | || [M.6] INVAR 2   ||
// || |                3. Every OMNI_ARCH_* / OMNI_PLAT_* / OMNI_ISA_* constant is clean in GAS .S & C/C++.             | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Exodus 23:31                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "And I will set thy bounds from the Red sea even unto the sea of the Philistines, and from the desert unto  : || [Z:-1] ANCHOR   ||
// ||   :    the river: for I will deliver the inhabitants of the land into your hand;" [C8.231]                        : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Numbers 20:23                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "Yahweh spoke to Moses and Aaron in Mount Hor, by the border of the land of Edom, saying,"                  : || [Z:-1] LIGHT    ||
// ||   :   Coordinates: [C8.231[++0+-]] (Exodus 23:31) | [C17.203[+000+]] (Numbers 20:23)                              : || [Z:-1] COORDS   ||
// ||   : @principle     Host CPU ISA, OS environment, and memory bounds are pinned cleanly before execution begins     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:37a0b3de46c423ba25cd4097:d3be437ba3c79fa7dcbe24bb40159ccf7ed9ffe288876918      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Detects which CPU family, OS or bare-metal mode, pointer width, and byte order are   : || [M.8] HUMAN     ||
// ||   :     building right now without asking the operating system for memory or libraries.                           : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 1 Leaf 0 extracting ISA/OS/endian/crypto-ISA pins and    : || [M.8] ENGINE    ||
// ||   :     8B/20B Twin-Rail Target POD cards over x86_64, AArch64, RV64, UEFI, bare-metal & hosted OS targets.       : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, target ISA/OS bounds, W^X/zero-heap safety & V2 witness locked; yielding Static Hemisphere X->B2.   : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Target ISA/OS Axioms & PODs      | [Z:+1] THRESHOLD|| [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 1 Leaf 0 Target Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..C++23 + ASM Floor 1 Leaf 0 target leaf.| || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Floor 0 Intake & Extern-C    : Includes bedrock/prelude.h (0xFF) & opens C++ extern "C" under !ASM.  | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, ARCH 0..6, PLAT 0..4, 32/64b ptr, endian, ISA caps & sentinels.| || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Latch & PODs    : Config seam, target policy clamps, host latch & 8B/20B Target PODs.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience target model + verified class=c_header intake posture.  | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 1 Leaf 0 once-guard matched at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents re-entry loops across staged chassis.h loads while giving clangd a clean document root.    | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_CHASSIS_TARGET_H cleanly outside !__ASSEMBLER__ for GAS .S parity.    | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 1 Leaf 0 host ISA, OS, endian, crypto & 8B/20B Target PODs. */                        // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_CHASSIS_TARGET_H                                                                     // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_CHASSIS_TARGET_H                                                                   // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0 Prelude Intake & Polyglot Extern-C Baton | Z=0 FIREWALL ]--------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls Floor 0 bedrock/prelude.h (0xFF baton) and opens C++ extern "C" cleanly inside !__ASSEMBLER__.| || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (Floor 1 Leaf 0 -> Floor 0 prelude.h) while keeping GAS .S pure.       | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes prelude.h before !__ASSEMBLER__ so ASM inherits Rev 5, OMNI_U_CONST & 0xFF prelude seal.   | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, Arch/Plat/Ptr/Endian/ISA Axioms & Fault Sentinels | Z=0 AXIOMS ]-----------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, ARCH 0..6, PLAT 0..4, 32/64b ptr, endian, AVX2/AES/SHA caps, baton 0x01 & sentinels.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees host silicon & OS invariants with zero magic literals or silent 32/64-bit misdetection.  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe ISA/OS/ptr/cap axioms; O.3.2 mirrors axioms as hoverable enums + T4 sentinels.  | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Arch/Plat IDs, Pointer/Endian/ISA Caps & Baton Pins ]----------------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 1 Leaf 0 Target ABI interface revision pin (Rev 5). */                                    // | || [O.3.1] DOC_TRV ||
#define OMNI_TARGET_INTERFACE_REV OMNI_U_CONST(5)                                                                  // ==| || [PIN] T_REV=5   ||
#ifndef OMNI_CHASSIS_INTERFACE_REV                                                                                   // | || [O.3.1] CRV_IF  ||
/** @brief Track 0 Floor 1 silicon chassis interface revision clamped strictly to Rev 5. */                          // | || [O.3.1] DOC_CRV ||
#define OMNI_CHASSIS_INTERFACE_REV OMNI_U_CONST(5)                                                                 // ==| || [PIN] CHAS_REV5 ||
#endif /* OMNI_CHASSIS_INTERFACE_REV */                                                                              // | || [O.3.1] CRV_END ||
#if (OMNI_CHASSIS_INTERFACE_REV != OMNI_TARGET_INTERFACE_REV)                                                        // | || [O.3.1] CHK_REV ||
#error "O.3 OMNI_CHASSIS_INTERFACE_REV diverged from Rev 5 target pin"                                               // | || [O.3.1] ERR_REV ||
#endif                                                                                                               // | || [O.3.1] END_CHK ||
/** @brief Architecture identifier when host CPU ISA is unrecognized at compile time (0). */                         // | || [O.3.1] DOC_A0  ||
#define OMNI_ARCH_UNKNOWN OMNI_U_CONST(0)                                                                            // | || [PIN] ARCH_UNK  ||
/** @brief Architecture identifier for 64-bit x86_64 / amd64 silicon targets (1). */                                 // | || [O.3.1] DOC_A1  ||
#define OMNI_ARCH_X86_64 OMNI_U_CONST(1)                                                                             // | || [PIN] ARCH_X64  ||
/** @brief Architecture identifier for 64-bit ARM AArch64 targets (2). */                                            // | || [O.3.1] DOC_A2  ||
#define OMNI_ARCH_AARCH64 OMNI_U_CONST(2)                                                                            // | || [PIN] ARCH_A64  ||
/** @brief Architecture identifier for 64-bit RISC-V RV64 targets (3). */                                            // | || [O.3.1] DOC_A3  ||
#define OMNI_ARCH_RISCV64 OMNI_U_CONST(3)                                                                            // | || [PIN] ARCH_RV64 ||
/** @brief Architecture identifier for 32-bit x86 / i386 silicon targets (4). */                                     // | || [O.3.1] DOC_A4  ||
#define OMNI_ARCH_X86_32 OMNI_U_CONST(4)                                                                             // | || [PIN] ARCH_X32  ||
/** @brief Architecture identifier for 32-bit ARM / ARMv7 silicon targets (5). */                                    // | || [O.3.1] DOC_A5  ||
#define OMNI_ARCH_ARM32 OMNI_U_CONST(5)                                                                              // | || [PIN] ARCH_A32  ||
/** @brief Architecture identifier for 32-bit RISC-V RV32I/RV32E silicon targets (6). */                             // | || [O.3.1] DOC_A6  ||
#define OMNI_ARCH_RISCV32 OMNI_U_CONST(6)                                                                            // | || [PIN] ARCH_RV32 ||
/** @brief Unoverrideable upper inclusive bound for Floor 1 Leaf 0 runtime architecture IDs (6). */                  // | || [O.3.1] DOC_AMX ||
#define OMNI_ARCH_MAX OMNI_ARCH_RISCV32                                                                              // | || [PIN] ARCH<=6   ||
/** @brief 16-bit x86 real-mode boot survival architecture ID (7; [BITS 16] floppy bridge). */                       // | || [O.3.1] DOC_A7  ||
#define OMNI_ARCH_X86_16 OMNI_U_CONST(7)                                                                             // | || [PIN] ARCH_X16  ||
/** @brief Inclusive upper bound spanning runtime ISAs (0..6) plus 16-bit boot survival (7). */                      // | || [O.3.1] DOC_BMX ||
#define OMNI_ARCH_BOOT_MAX OMNI_ARCH_X86_16                                                                          // | || [PIN] BARCH<=7  ||
/** @brief Real-mode 16-bit boot-sector pointer width constant for Stage-0 floppy bridge (16b). */                   // | || [O.3.1] DOC_B16 ||
#define OMNI_TARGET_BOOT_PTR16 OMNI_U_CONST(16)                                                                      // | || [PIN] BOOT_16B  ||
#if defined(__riscv_32e)                                                                                             // | || [O.3.1] IF_R32E ||
/** @brief Compile-time flag (1/0) marking RISC-V RV32E 16-register embedded sub-tier. */                            // | || [O.3.1] DOC_RE1 ||
#define OMNI_TARGET_IS_RV32E OMNI_U_CONST(1)                                                                         // | || [PIN] RV32E_1   ||
#else                                                                                                                // | || [O.3.1] EL_R32E ||
/** @brief Compile-time flag (1/0) marking RISC-V RV32E 16-register embedded sub-tier. */                            // | || [O.3.1] DOC_RE0 ||
#define OMNI_TARGET_IS_RV32E OMNI_U_CONST(0)                                                                         // | || [PIN] RV32E_0   ||
#endif                                                                                                               // | || [O.3.1] EN_R32E ||
#if defined(__x86_64__) || defined(_M_X64) || defined(__amd64__)                                                     // | || [O.3.1] IF_X64  ||
/** @brief Active compile-time host architecture identifier (x86_64 = 1). */                                         // | || [O.3.1] DOC_IX4 ||
#define OMNI_ARCH_ID OMNI_ARCH_X86_64                                                                                // | || [PIN] IS_X64    ||
/** @brief Raw string literal naming the active host architecture ("x86_64"). */                                     // | || [O.3.1] DOC_NX4 ||
#define OMNI_ARCH_NAME_RAW "x86_64"                                                                                  // | || [O.3.1] NM_X64  ||
#elif defined(__aarch64__) || defined(_M_ARM64)                                                                      // | || [O.3.1] IF_A64  ||
/** @brief Active compile-time host architecture identifier (AArch64 = 2). */                                        // | || [O.3.1] DOC_IA4 ||
#define OMNI_ARCH_ID OMNI_ARCH_AARCH64                                                                               // | || [PIN] IS_A64    ||
/** @brief Raw string literal naming the active host architecture ("aarch64"). */                                    // | || [O.3.1] DOC_NA4 ||
#define OMNI_ARCH_NAME_RAW "aarch64"                                                                                 // | || [O.3.1] NM_A64  ||
#elif defined(__riscv) && (__riscv_xlen == 64)                                                                       // | || [O.3.1] IF_RV64 ||
/** @brief Active compile-time host architecture identifier (RISC-V RV64 = 3). */                                    // | || [O.3.1] DOC_IR4 ||
#define OMNI_ARCH_ID OMNI_ARCH_RISCV64                                                                               // | || [PIN] IS_RV64   ||
/** @brief Raw string literal naming the active host architecture ("riscv64"). */                                    // | || [O.3.1] DOC_NR4 ||
#define OMNI_ARCH_NAME_RAW "riscv64"                                                                                 // | || [O.3.1] NM_RV64 ||
#elif defined(__i386__) || defined(_M_IX86)                                                                          // | || [O.3.1] IF_X32  ||
/** @brief Active compile-time host architecture identifier (x86_32 = 4). */                                         // | || [O.3.1] DOC_IX3 ||
#define OMNI_ARCH_ID OMNI_ARCH_X86_32                                                                                // | || [PIN] IS_X32    ||
/** @brief Raw string literal naming the active host architecture ("x86_32"). */                                     // | || [O.3.1] DOC_NX3 ||
#define OMNI_ARCH_NAME_RAW "x86_32"                                                                                  // | || [O.3.1] NM_X32  ||
#elif defined(__arm__) || defined(_M_ARM)                                                                            // | || [O.3.1] IF_A32  ||
/** @brief Active compile-time host architecture identifier (arm32 = 5). */                                          // | || [O.3.1] DOC_IA3 ||
#define OMNI_ARCH_ID OMNI_ARCH_ARM32                                                                                 // | || [PIN] IS_A32    ||
/** @brief Raw string literal naming the active host architecture ("arm32"). */                                      // | || [O.3.1] DOC_NA3 ||
#define OMNI_ARCH_NAME_RAW "arm32"                                                                                   // | || [O.3.1] NM_A32  ||
#elif defined(__riscv) && (__riscv_xlen == 32)                                                                       // | || [O.3.1] IF_RV32 ||
/** @brief Active compile-time host architecture identifier (RISC-V RV32 = 6). */                                    // | || [O.3.1] DOC_IR3 ||
#define OMNI_ARCH_ID OMNI_ARCH_RISCV32                                                                               // | || [PIN] IS_RV32   ||
/** @brief Raw string literal naming the active host architecture ("riscv32"). */                                    // | || [O.3.1] DOC_NR3 ||
#define OMNI_ARCH_NAME_RAW "riscv32"                                                                                 // | || [O.3.1] NM_RV32 ||
#else                                                                                                                // | || [O.3.1] EL_ARCH ||
/** @brief Active compile-time host architecture identifier (unknown = 0). */                                        // | || [O.3.1] DOC_IUN ||
#define OMNI_ARCH_ID OMNI_ARCH_UNKNOWN                                                                               // | || [PIN] IS_UNK    ||
/** @brief Raw string literal naming the active host architecture ("unknown"). */                                    // | || [O.3.1] DOC_NUN ||
#define OMNI_ARCH_NAME_RAW "unknown"                                                                                 // | || [O.3.1] NM_UNK  ||
#endif                                                                                                               // | || [O.3.1] END_ARC ||
/** @brief Platform identifier for freestanding bare-metal kernel/BIOS execution (0). */                             // | || [O.3.1] DOC_P0  ||
#define OMNI_PLAT_BARE_METAL OMNI_U_CONST(0)                                                                         // | || [PIN] PLAT_BARE ||
/** @brief Platform identifier for hosted Linux workstation/server targets (1). */                                   // | || [O.3.1] DOC_P1  ||
#define OMNI_PLAT_LINUX OMNI_U_CONST(1)                                                                              // | || [PIN] PLAT_LIN  ||
/** @brief Platform identifier for hosted Windows desktop targets (2). */                                            // | || [O.3.1] DOC_P2  ||
#define OMNI_PLAT_WINDOWS OMNI_U_CONST(2)                                                                            // | || [PIN] PLAT_WIN  ||
/** @brief Platform identifier for hosted Apple Darwin/macOS targets (3). */                                         // | || [O.3.1] DOC_P3  ||
#define OMNI_PLAT_MACOS OMNI_U_CONST(3)                                                                              // | || [PIN] PLAT_MAC  ||
/** @brief Platform identifier for freestanding UEFI firmware environment (4). */                                    // | || [O.3.1] DOC_P4  ||
#define OMNI_PLAT_UEFI OMNI_U_CONST(4)                                                                               // | || [PIN] PLAT_UEFI ||
/** @brief Unoverrideable upper inclusive bound for Floor 1 Leaf 0 platform IDs (4). */                              // | || [O.3.1] DOC_PMX ||
#define OMNI_PLAT_MAX OMNI_PLAT_UEFI                                                                                 // | || [PIN] PLAT<=4   ||
#if defined(OMNI_TARGET_UEFI) || defined(__EFI__)                                                                    // | || [O.3.1] IF_UEFI ||
/** @brief Active compile-time target platform identifier (UEFI = 4). */                                             // | || [O.3.1] DOC_PUF ||
#define OMNI_PLAT_ID OMNI_PLAT_UEFI                                                                                  // | || [PIN] IS_UEFI   ||
/** @brief Hosted OS flag (0 = freestanding UEFI firmware target). */                                                // | || [O.3.1] DOC_H0A ||
#define OMNI_HOSTED OMNI_U_CONST(0)                                                                                  // | || [PIN] HOST_0A   ||
/** @brief Raw string literal naming the active target platform ("uefi"). */                                         // | || [O.3.1] DOC_NUF ||
#define OMNI_PLAT_NAME_RAW "uefi"                                                                                    // | || [O.3.1] NM_UEFI ||
#elif defined(__STDC_HOSTED__) && (__STDC_HOSTED__ == 0)                                                             // | || [O.3.1] IF_BARE ||
/** @brief Active compile-time target platform identifier (bare_metal = 0). */                                       // | || [O.3.1] DOC_PBM ||
#define OMNI_PLAT_ID OMNI_PLAT_BARE_METAL                                                                            // | || [PIN] IS_BARE   ||
/** @brief Hosted OS flag (0 = freestanding bare-metal target). */                                                   // | || [O.3.1] DOC_H0B ||
#define OMNI_HOSTED OMNI_U_CONST(0)                                                                                  // | || [PIN] HOST_0B   ||
/** @brief Raw string literal naming the active target platform ("bare_metal"). */                                   // | || [O.3.1] DOC_NBM ||
#define OMNI_PLAT_NAME_RAW "bare_metal"                                                                              // | || [O.3.1] NM_BARE ||
#elif defined(_WIN32) || defined(_WIN64)                                                                             // | || [O.3.1] IF_WIN  ||
/** @brief Active compile-time target platform identifier (windows = 2). */                                          // | || [O.3.1] DOC_PWN ||
#define OMNI_PLAT_ID OMNI_PLAT_WINDOWS                                                                               // | || [PIN] IS_WIN    ||
/** @brief Hosted OS flag (1 = hosted Windows target). */                                                            // | || [O.3.1] DOC_H1A ||
#define OMNI_HOSTED OMNI_U_CONST(1)                                                                                  // | || [PIN] HOST_1A   ||
/** @brief Raw string literal naming the active target platform ("windows"). */                                      // | || [O.3.1] DOC_NWN ||
#define OMNI_PLAT_NAME_RAW "windows"                                                                                 // | || [O.3.1] NM_WIN  ||
#elif defined(__linux__)                                                                                             // | || [O.3.1] IF_LIN  ||
/** @brief Active compile-time target platform identifier (linux = 1). */                                            // | || [O.3.1] DOC_PLN ||
#define OMNI_PLAT_ID OMNI_PLAT_LINUX                                                                                 // | || [PIN] IS_LIN    ||
/** @brief Hosted OS flag (1 = hosted Linux target). */                                                              // | || [O.3.1] DOC_H1B ||
#define OMNI_HOSTED OMNI_U_CONST(1)                                                                                  // | || [PIN] HOST_1B   ||
/** @brief Raw string literal naming the active target platform ("linux"). */                                        // | || [O.3.1] DOC_NLN ||
#define OMNI_PLAT_NAME_RAW "linux"                                                                                   // | || [O.3.1] NM_LIN  ||
#elif defined(__APPLE__)                                                                                             // | || [O.3.1] IF_MAC  ||
/** @brief Active compile-time target platform identifier (darwin = 3). */                                           // | || [O.3.1] DOC_PMC ||
#define OMNI_PLAT_ID OMNI_PLAT_MACOS                                                                                 // | || [PIN] IS_MAC    ||
/** @brief Hosted OS flag (1 = hosted Apple Darwin/macOS target). */                                                 // | || [O.3.1] DOC_H1C ||
#define OMNI_HOSTED OMNI_U_CONST(1)                                                                                  // | || [PIN] HOST_1C   ||
/** @brief Raw string literal naming the active target platform ("darwin"). */                                       // | || [O.3.1] DOC_NMC ||
#define OMNI_PLAT_NAME_RAW "darwin"                                                                                  // | || [O.3.1] NM_MAC  ||
#else                                                                                                                // | || [O.3.1] EL_PLAT ||
/** @brief Active compile-time target platform identifier fallback (bare_metal = 0). */                              // | || [O.3.1] DOC_PB2 ||
#define OMNI_PLAT_ID OMNI_PLAT_BARE_METAL                                                                            // | || [PIN] IS_BARE2  ||
/** @brief Hosted OS flag fallback (0 = freestanding bare-metal target). */                                          // | || [O.3.1] DOC_H0C ||
#define OMNI_HOSTED OMNI_U_CONST(0)                                                                                  // | || [PIN] HOST_0C   ||
/** @brief Raw string literal naming fallback target platform ("bare_metal"). */                                     // | || [O.3.1] DOC_NB2 ||
#define OMNI_PLAT_NAME_RAW "bare_metal"                                                                              // | || [O.3.1] NM_BAR2 ||
#endif                                                                                                               // | || [O.3.1] END_PLT ||
/** @brief Unoverrideable Floor 1 chassis minimum pointer bit rung (32 bits). */                                     // | || [O.3.1] DOC_PMN ||
#define OMNI_TARGET_PTR_ABS_MIN OMNI_U_CONST(32)                                                                     // | || [PIN] PTR>=32b  ||
/** @brief Unoverrideable Floor 1 chassis maximum pointer bit rung (64 bits). */                                     // | || [O.3.1] DOC_P64 ||
#define OMNI_TARGET_PTR_ABS_MAX OMNI_U_CONST(64)                                                                     // | || [PIN] PTR<=64b  ||
/** @brief Compile-time predicate matching canonical Floor 1 pointer bit rungs {32, 64}. */                          // | || [O.3.1] DOC_PRG ||
#define OMNI_TARGET_IS_RUNG_PTR_BITS(b) (((b) == OMNI_U_CONST(32)) || ((b) == OMNI_U_CONST(64)))                     // | || [PIN] PTR_RUNG  ||
#ifndef OMNI_PTR_BITS                                                                                                // | || [O.3.1] IF_PTR  ||
#if defined(__SIZEOF_POINTER__) && (__SIZEOF_POINTER__ == 4)                                                         // | || [O.3.1] PTR_SP4 ||
/** @brief Native target pointer bit width (32-bit latched via __SIZEOF_POINTER__). */                               // | || [O.3.1] DOC_P3A ||
#define OMNI_PTR_BITS OMNI_U_CONST(32)                                                                               // | || [PIN] PTR_32A   ||
#elif defined(__SIZEOF_POINTER__) && (__SIZEOF_POINTER__ >= 8)                                                       // | || [O.3.1] PTR_SP8 ||
/** @brief Native target pointer bit width (64-bit latched via __SIZEOF_POINTER__). */                               // | || [O.3.1] DOC_P6A ||
#define OMNI_PTR_BITS OMNI_U_CONST(64)                                                                               // | || [PIN] PTR_64A   ||
#elif defined(_WIN64) || defined(_M_X64) || defined(__x86_64__) || defined(__aarch64__)                              // | || [O.3.1] PTR_M64 ||
/** @brief Native target pointer bit width (64-bit latched via x64/AArch64 ABI macro). */                            // | || [O.3.1] DOC_P6B ||
#define OMNI_PTR_BITS OMNI_U_CONST(64)                                                                               // | || [PIN] PTR_64B   ||
#elif defined(_M_ARM64) || (defined(__riscv) && (__riscv_xlen == 64))                                                // | || [O.3.1] PTR_R64 ||
/** @brief Native target pointer bit width (64-bit latched via ARM64/RV64 ABI macro). */                             // | || [O.3.1] DOC_P6C ||
#define OMNI_PTR_BITS OMNI_U_CONST(64)                                                                               // | || [PIN] PTR_64C   ||
#elif defined(_WIN32) || defined(__i386__) || defined(_M_IX86) || defined(__arm__)                                   // | || [O.3.1] PTR_M32 ||
/** @brief Native target pointer bit width (32-bit latched via Win32/x86/ARM32 ABI macro). */                        // | || [O.3.1] DOC_P3B ||
#define OMNI_PTR_BITS OMNI_U_CONST(32)                                                                               // | || [PIN] PTR_32B   ||
#elif defined(__riscv) && (__riscv_xlen == 32)                                                                       // | || [O.3.1] PTR_R32 ||
/** @brief Native target pointer bit width (32-bit latched via RV32 ABI macro). */                                   // | || [O.3.1] DOC_P3C ||
#define OMNI_PTR_BITS OMNI_U_CONST(32)                                                                               // | || [PIN] PTR_32C   ||
#else                                                                                                                // | || [O.3.1] EL_PTR  ||
/** @brief Native target pointer bit width defaulted cleanly to 64-bit workstation rung. */                          // | || [O.3.1] DOC_P6D ||
#define OMNI_PTR_BITS OMNI_U_CONST(64)                                                                               // | || [PIN] PTR_64D   ||
#endif                                                                                                               // | || [O.3.1] END_PTD ||
#endif /* OMNI_PTR_BITS */                                                                                           // | || [O.3.1] END_PTR ||
/** @brief Canonical 32-bit virtual-address width rung (x86_32 / ARM32 / RV32 Sv32). */                              // | || [O.3.1] DOC_V32 ||
#define OMNI_TARGET_VA_BITS_32 OMNI_U_CONST(32)                                                                      // | || [PIN] VA_32     ||
/** @brief Canonical 39-bit virtual-address width rung (RISC-V Sv39 / AArch64 3-level). */                           // | || [O.3.1] DOC_V39 ||
#define OMNI_TARGET_VA_BITS_39 OMNI_U_CONST(39)                                                                      // | || [PIN] VA_39     ||
/** @brief Canonical 48-bit virtual-address width rung (x86_64 4-level / AArch64 / RV64 Sv48). */                    // | || [O.3.1] DOC_V48 ||
#define OMNI_TARGET_VA_BITS_48 OMNI_U_CONST(48)                                                                      // | || [PIN] VA_48     ||
/** @brief Canonical 57-bit virtual-address width rung (x86_64 LA57 / RV64 Sv57). */                                 // | || [O.3.1] DOC_V57 ||
#define OMNI_TARGET_VA_BITS_57 OMNI_U_CONST(57)                                                                      // | || [PIN] VA_57     ||
/** @brief Internal helper matching lower VA rungs {32, 39}. */                                                      // | || [O.3.1] DOC_VLO ||
#define OMNI_TARGET_IS_VA_LO(b) (((b) == OMNI_TARGET_VA_BITS_32) || ((b) == OMNI_TARGET_VA_BITS_39))                 // | || [PIN] VA_LO     ||
/** @brief Internal helper matching upper VA rungs {48, 57}. */                                                      // | || [O.3.1] DOC_VHI ||
#define OMNI_TARGET_IS_VA_HI(b) (((b) == OMNI_TARGET_VA_BITS_48) || ((b) == OMNI_TARGET_VA_BITS_57))                 // | || [PIN] VA_HI     ||
/** @brief Compile-time predicate matching canonical VA width rungs {32, 39, 48, 57}. */                             // | || [O.3.1] DOC_VRG ||
#define OMNI_TARGET_IS_VA_RUNG(b) (OMNI_TARGET_IS_VA_LO(b) || OMNI_TARGET_IS_VA_HI(b))                               // | || [PIN] VA_RUNG   ||
/** @brief Canonical 32-bit physical-address width rung (non-PAE 32-bit targets). */                                 // | || [O.3.1] DOC_PA3 ||
#define OMNI_TARGET_PA_BITS_32 OMNI_U_CONST(32)                                                                      // | || [PIN] PA_32     ||
/** @brief Canonical 48-bit physical-address width rung (standard x86_64 / ARMv8.0). */                              // | || [O.3.1] DOC_PA4 ||
#define OMNI_TARGET_PA_BITS_48 OMNI_U_CONST(48)                                                                      // | || [PIN] PA_48     ||
/** @brief Canonical 52-bit physical-address width rung (x86_64 LA57 / ARMv8.2 LPA). */                              // | || [O.3.1] DOC_PA5 ||
#define OMNI_TARGET_PA_BITS_52 OMNI_U_CONST(52)                                                                      // | || [PIN] PA_52     ||
/** @brief Canonical 56-bit physical-address width rung (RISC-V Sv39/Sv48/Sv57 PPN). */                              // | || [O.3.1] DOC_PA6 ||
#define OMNI_TARGET_PA_BITS_56 OMNI_U_CONST(56)                                                                      // | || [PIN] PA_56     ||
#ifndef OMNI_HOST_VA_BITS                                                                                            // | || [O.3.1] IF_HVA  ||
#if (OMNI_PTR_BITS == OMNI_TARGET_PTR_ABS_MIN)                                                                       // | || [O.3.1] HVA_32  ||
/** @brief Compile-time default host virtual-address width (32-bit target = 32 bits). */                             // | || [O.3.1] DOC_HV3 ||
#define OMNI_HOST_VA_BITS OMNI_TARGET_VA_BITS_32                                                                     // | || [PIN] HVA_32    ||
#elif (OMNI_ARCH_ID == OMNI_ARCH_RISCV64)                                                                            // | || [O.3.1] HVA_RV  ||
/** @brief Compile-time default host virtual-address width (RISC-V RV64 Sv39 = 39 bits). */                          // | || [O.3.1] DOC_HVR ||
#define OMNI_HOST_VA_BITS OMNI_TARGET_VA_BITS_39                                                                     // | || [PIN] HVA_39    ||
#elif defined(OMNI_TARGET_LA57)                                                                                      // | || [O.3.1] HVA_57  ||
/** @brief Compile-time default host virtual-address width (x86_64 LA57 = 57 bits). */                               // | || [O.3.1] DOC_HV5 ||
#define OMNI_HOST_VA_BITS OMNI_TARGET_VA_BITS_57                                                                     // | || [PIN] HVA_57    ||
#else                                                                                                                // | || [O.3.1] HVA_EL  ||
/** @brief Compile-time default host virtual-address width (x86_64/AArch64 4-level = 48 bits). */                    // | || [O.3.1] DOC_HV4 ||
#define OMNI_HOST_VA_BITS OMNI_TARGET_VA_BITS_48                                                                     // | || [PIN] HVA_48    ||
#endif                                                                                                               // | || [O.3.1] EN_HVA  ||
#endif /* OMNI_HOST_VA_BITS */                                                                                       // | || [O.3.1] FN_HVA  ||
#ifndef OMNI_HOST_PA_BITS                                                                                            // | || [O.3.1] IF_HPA  ||
#if (OMNI_PTR_BITS == OMNI_TARGET_PTR_ABS_MIN)                                                                       // | || [O.3.1] HPA_32  ||
/** @brief Compile-time default host physical-address width (32-bit target = 32 bits). */                            // | || [O.3.1] DOC_HP3 ||
#define OMNI_HOST_PA_BITS OMNI_TARGET_PA_BITS_32                                                                     // | || [PIN] HPA_32    ||
#elif (OMNI_ARCH_ID == OMNI_ARCH_RISCV64)                                                                            // | || [O.3.1] HPA_RV  ||
/** @brief Compile-time default host physical-address width (RISC-V Sv39/Sv48 = 56 bits). */                         // | || [O.3.1] DOC_HPR ||
#define OMNI_HOST_PA_BITS OMNI_TARGET_PA_BITS_56                                                                     // | || [PIN] HPA_56    ||
#elif defined(OMNI_TARGET_LA57)                                                                                      // | || [O.3.1] HPA_52  ||
/** @brief Compile-time default host physical-address width (LA57/LPA = 52 bits). */                                 // | || [O.3.1] DOC_HP5 ||
#define OMNI_HOST_PA_BITS OMNI_TARGET_PA_BITS_52                                                                     // | || [PIN] HPA_52    ||
#else                                                                                                                // | || [O.3.1] HPA_EL  ||
/** @brief Compile-time default host physical-address width (x86_64/AArch64 = 48 bits). */                           // | || [O.3.1] DOC_HP4 ||
#define OMNI_HOST_PA_BITS OMNI_TARGET_PA_BITS_48                                                                     // | || [PIN] HPA_48    ||
#endif                                                                                                               // | || [O.3.1] EN_HPA  ||
#endif /* OMNI_HOST_PA_BITS */                                                                                       // | || [O.3.1] FN_HPA  ||
/** @brief Calling-convention ID: unrecognized / freestanding custom ABI (0). */                                     // | || [O.3.1] DOC_CC0 ||
#define OMNI_CALLCONV_UNKNOWN OMNI_U_CONST(0)                                                                        // | || [PIN] CC_UNK    ||
/** @brief Calling-convention ID: System V AMD64 ABI (Linux/BSD/macOS/bare-metal x86_64, 1). */                      // | || [O.3.1] DOC_CC1 ||
#define OMNI_CALLCONV_SYSV_AMD64 OMNI_U_CONST(1)                                                                     // | || [PIN] CC_SYSV   ||
/** @brief Calling-convention ID: Microsoft x64 / UEFI EFIAPI calling convention (2). */                             // | || [O.3.1] DOC_CC2 ||
#define OMNI_CALLCONV_MS_EFIAPI OMNI_U_CONST(2)                                                                      // | || [PIN] CC_MSEFI  ||
/** @brief Calling-convention ID: ARM 64-bit AAPCS64 calling convention (3). */                                      // | || [O.3.1] DOC_CC3 ||
#define OMNI_CALLCONV_AAPCS64 OMNI_U_CONST(3)                                                                        // | || [PIN] CC_AAP64  ||
/** @brief Calling-convention ID: RISC-V 64-bit LP64 / LP64D calling convention (4). */                              // | || [O.3.1] DOC_CC4 ||
#define OMNI_CALLCONV_RISCV_LP64 OMNI_U_CONST(4)                                                                     // | || [PIN] CC_RV64   ||
/** @brief Calling-convention ID: 32-bit x86 cdecl / System V i386 calling convention (5). */                        // | || [O.3.1] DOC_CC5 ||
#define OMNI_CALLCONV_X86_CDECL OMNI_U_CONST(5)                                                                      // | || [PIN] CC_X86    ||
/** @brief Calling-convention ID: 32-bit ARM AAPCS / EABI calling convention (6). */                                 // | || [O.3.1] DOC_CC6 ||
#define OMNI_CALLCONV_AAPCS32 OMNI_U_CONST(6)                                                                        // | || [PIN] CC_AAP32  ||
/** @brief Calling-convention ID: 32-bit RISC-V ILP32 / ILP32E calling convention (7). */                            // | || [O.3.1] DOC_CC7 ||
#define OMNI_CALLCONV_RISCV_ILP32 OMNI_U_CONST(7)                                                                    // | || [PIN] CC_RV32   ||
/** @brief Inclusive upper bound for canonical Floor 1 calling-convention IDs (7). */                                // | || [O.3.1] DOC_CCM ||
#define OMNI_CALLCONV_MAX OMNI_CALLCONV_RISCV_ILP32                                                                  // | || [PIN] CC<=7     ||
#ifndef OMNI_HOST_CALLCONV                                                                                           // | || [O.3.1] IF_HCC  ||
#if (OMNI_ARCH_ID == OMNI_ARCH_X86_64) && (OMNI_PLAT_ID == OMNI_PLAT_WINDOWS)                                        // | || [O.3.1] HCC_WIN ||
/** @brief Active compile-time host calling convention (Microsoft x64 = 2). */                                       // | || [O.3.1] DOC_HMW ||
#define OMNI_HOST_CALLCONV OMNI_CALLCONV_MS_EFIAPI                                                                   // | || [PIN] HCC_MSWIN ||
#elif (OMNI_ARCH_ID == OMNI_ARCH_X86_64) && (OMNI_PLAT_ID == OMNI_PLAT_UEFI)                                         // | || [O.3.1] HCC_EFI ||
/** @brief Active compile-time host calling convention (UEFI EFIAPI = 2). */                                         // | || [O.3.1] DOC_HME ||
#define OMNI_HOST_CALLCONV OMNI_CALLCONV_MS_EFIAPI                                                                   // | || [PIN] HCC_MSEFI ||
#elif (OMNI_ARCH_ID == OMNI_ARCH_X86_64)                                                                             // | || [O.3.1] HCC_SV  ||
/** @brief Active compile-time host calling convention (System V AMD64 ABI = 1). */                                  // | || [O.3.1] DOC_HS  ||
#define OMNI_HOST_CALLCONV OMNI_CALLCONV_SYSV_AMD64                                                                  // | || [PIN] HCC_SYSV  ||
#elif (OMNI_ARCH_ID == OMNI_ARCH_AARCH64)                                                                            // | || [O.3.1] HCC_A6  ||
/** @brief Active compile-time host calling convention (ARM64 AAPCS64 = 3). */                                       // | || [O.3.1] DOC_HA6 ||
#define OMNI_HOST_CALLCONV OMNI_CALLCONV_AAPCS64                                                                     // | || [PIN] HCC_AAP64 ||
#elif (OMNI_ARCH_ID == OMNI_ARCH_RISCV64)                                                                            // | || [O.3.1] HCC_R6  ||
/** @brief Active compile-time host calling convention (RISC-V LP64 = 4). */                                         // | || [O.3.1] DOC_HR6 ||
#define OMNI_HOST_CALLCONV OMNI_CALLCONV_RISCV_LP64                                                                  // | || [PIN] HCC_RV64  ||
#elif (OMNI_ARCH_ID == OMNI_ARCH_X86_32)                                                                             // | || [O.3.1] HCC_X3  ||
/** @brief Active compile-time host calling convention (x86 32-bit cdecl = 5). */                                    // | || [O.3.1] DOC_HX3 ||
#define OMNI_HOST_CALLCONV OMNI_CALLCONV_X86_CDECL                                                                   // | || [PIN] HCC_X32   ||
#elif (OMNI_ARCH_ID == OMNI_ARCH_ARM32)                                                                              // | || [O.3.1] HCC_A3  ||
/** @brief Active compile-time host calling convention (ARM32 AAPCS = 6). */                                         // | || [O.3.1] DOC_HA3 ||
#define OMNI_HOST_CALLCONV OMNI_CALLCONV_AAPCS32                                                                     // | || [PIN] HCC_AAP32 ||
#elif (OMNI_ARCH_ID == OMNI_ARCH_RISCV32)                                                                            // | || [O.3.1] HCC_R3  ||
/** @brief Active compile-time host calling convention (RISC-V ILP32 = 7). */                                        // | || [O.3.1] DOC_HR3 ||
#define OMNI_HOST_CALLCONV OMNI_CALLCONV_RISCV_ILP32                                                                 // | || [PIN] HCC_RV32  ||
#else                                                                                                                // | || [O.3.1] HCC_EL  ||
/** @brief Active compile-time host calling convention (unknown = 0). */                                             // | || [O.3.1] DOC_HU  ||
#define OMNI_HOST_CALLCONV OMNI_CALLCONV_UNKNOWN                                                                     // | || [PIN] HCC_UNK   ||
#endif                                                                                                               // | || [O.3.1] EN_HCC  ||
#endif /* OMNI_HOST_CALLCONV */                                                                                      // | || [O.3.1] FN_HCC  ||
/* OMNI_ENDIAN_LITTLE / OMNI_ENDIAN_BIG are canonically owned by Floor 0 prelude/dialect.h. */                       // | || [O.3.1] END_FL0 ||
#ifndef OMNI_ISA_HAS_AVX2                                                                                            // | || [O.3.1] IF_AVX2 ||
#if defined(__AVX2__)                                                                                                // | || [O.3.1] HAS_AX2 ||
/** @brief Compile-time flag (1/0) indicating AVX2 256-bit SIMD instruction availability. */                         // | || [O.3.1] DOC_AX1 ||
#define OMNI_ISA_HAS_AVX2 OMNI_U_CONST(1)                                                                            // | || [PIN] AVX2_1    ||
#else                                                                                                                // | || [O.3.1] EL_AX2  ||
/** @brief Compile-time flag (1/0) indicating AVX2 256-bit SIMD instruction availability. */                         // | || [O.3.1] DOC_AX0 ||
#define OMNI_ISA_HAS_AVX2 OMNI_U_CONST(0)                                                                            // | || [PIN] AVX2_0    ||
#endif                                                                                                               // | || [O.3.1] END_AX2 ||
#endif /* OMNI_ISA_HAS_AVX2 */                                                                                       // | || [O.3.1] FIN_AX2 ||
#ifndef OMNI_ISA_HAS_AES                                                                                             // | || [O.3.1] IF_AES  ||
#if defined(__AES__) || defined(__ARM_FEATURE_AES) || defined(__ARM_FEATURE_CRYPTO)                                  // | || [O.3.1] HAS_AES ||
/** @brief Compile-time flag (1/0) indicating hardware AES acceleration availability. */                             // | || [O.3.1] DOC_AE1 ||
#define OMNI_ISA_HAS_AES OMNI_U_CONST(1)                                                                             // | || [PIN] AES_1     ||
#else                                                                                                                // | || [O.3.1] EL_AES  ||
/** @brief Compile-time flag (1/0) indicating hardware AES acceleration availability. */                             // | || [O.3.1] DOC_AE0 ||
#define OMNI_ISA_HAS_AES OMNI_U_CONST(0)                                                                             // | || [PIN] AES_0     ||
#endif                                                                                                               // | || [O.3.1] END_AES ||
#endif /* OMNI_ISA_HAS_AES */                                                                                        // | || [O.3.1] FIN_AES ||
#ifndef OMNI_ISA_HAS_SHA                                                                                             // | || [O.3.1] IF_SHA  ||
#if defined(__SHA__) || defined(__ARM_FEATURE_SHA2)                                                                  // | || [O.3.1] HAS_SHA ||
/** @brief Compile-time flag (1/0) indicating hardware SHA-256 silicon instruction availability. */                  // | || [O.3.1] DOC_SH1 ||
#define OMNI_ISA_HAS_SHA OMNI_U_CONST(1)                                                                             // | || [PIN] SHA_1     ||
#else                                                                                                                // | || [O.3.1] EL_SHA  ||
/** @brief Compile-time flag (1/0) indicating hardware SHA-256 silicon instruction availability. */                  // | || [O.3.1] DOC_SH0 ||
#define OMNI_ISA_HAS_SHA OMNI_U_CONST(0)                                                                             // | || [PIN] SHA_0     ||
#endif                                                                                                               // | || [O.3.1] END_SHA ||
#endif /* OMNI_ISA_HAS_SHA */                                                                                        // | || [O.3.1] FIN_SHA ||
#ifndef OMNI_ISA_HAS_AVX512F                                                                                         // | || [O.3.1] IF_A512 ||
#if defined(__AVX512F__)                                                                                             // | || [O.3.1] HS_A512 ||
/** @brief Compile-time flag (1/0) indicating AVX-512F 512-bit SIMD availability. */                                 // | || [O.3.1] DC_5121 ||
#define OMNI_ISA_HAS_AVX512F OMNI_U_CONST(1)                                                                         // | || [PIN] A512_1    ||
#else                                                                                                                // | || [O.3.1] EL_A512 ||
/** @brief Compile-time flag (1/0) indicating AVX-512F 512-bit SIMD availability. */                                 // | || [O.3.1] DC_5120 ||
#define OMNI_ISA_HAS_AVX512F OMNI_U_CONST(0)                                                                         // | || [PIN] A512_0    ||
#endif                                                                                                               // | || [O.3.1] EN_A512 ||
#endif /* OMNI_ISA_HAS_AVX512F */                                                                                    // | || [O.3.1] FN_A512 ||
#ifndef OMNI_ISA_HAS_FMA                                                                                             // | || [O.3.1] IF_FMA  ||
#if defined(__FMA__) || defined(__ARM_FEATURE_FMA)                                                                   // | || [O.3.1] HS_FMA  ||
/** @brief Compile-time flag (1/0) indicating hardware fused multiply-add availability. */                           // | || [O.3.1] DC_FMA1 ||
#define OMNI_ISA_HAS_FMA OMNI_U_CONST(1)                                                                             // | || [PIN] FMA_1     ||
#else                                                                                                                // | || [O.3.1] EL_FMA  ||
/** @brief Compile-time flag (1/0) indicating hardware fused multiply-add availability. */                           // | || [O.3.1] DC_FMA0 ||
#define OMNI_ISA_HAS_FMA OMNI_U_CONST(0)                                                                             // | || [PIN] FMA_0     ||
#endif                                                                                                               // | || [O.3.1] EN_FMA  ||
#endif /* OMNI_ISA_HAS_FMA */                                                                                        // | || [O.3.1] FN_FMA  ||
#ifndef OMNI_ISA_HAS_SCALABLE                                                                                        // | || [O.3.1] IF_SCL  ||
#if defined(__ARM_FEATURE_SVE) || defined(__riscv_vector)                                                            // | || [O.3.1] HS_SCL  ||
/** @brief Compile-time flag (1/0) indicating scalable vector ISA (ARM SVE / RISC-V RVV). */                         // | || [O.3.1] DC_SCL1 ||
#define OMNI_ISA_HAS_SCALABLE OMNI_U_CONST(1)                                                                        // | || [PIN] SCL_1     ||
#else                                                                                                                // | || [O.3.1] EL_SCL  ||
/** @brief Compile-time flag (1/0) indicating scalable vector ISA (ARM SVE / RISC-V RVV). */                         // | || [O.3.1] DC_SCL0 ||
#define OMNI_ISA_HAS_SCALABLE OMNI_U_CONST(0)                                                                        // | || [PIN] SCL_0     ||
#endif                                                                                                               // | || [O.3.1] EN_SCL  ||
#endif /* OMNI_ISA_HAS_SCALABLE */                                                                                   // | || [O.3.1] FN_SCL  ||
#ifndef OMNI_ISA_HAS_CRC32                                                                                           // | || [O.3.1] IF_CRC  ||
#if defined(__SSE4_2__) || defined(__ARM_FEATURE_CRC32)                                                              // | || [O.3.1] HS_CRC  ||
/** @brief Compile-time flag (1/0) indicating hardware CRC32 / SSE4.2 availability. */                               // | || [O.3.1] DC_CRC1 ||
#define OMNI_ISA_HAS_CRC32 OMNI_U_CONST(1)                                                                           // | || [PIN] CRC_1     ||
#else                                                                                                                // | || [O.3.1] EL_CRC  ||
/** @brief Compile-time flag (1/0) indicating hardware CRC32 / SSE4.2 availability. */                               // | || [O.3.1] DC_CRC0 ||
#define OMNI_ISA_HAS_CRC32 OMNI_U_CONST(0)                                                                           // | || [PIN] CRC_0     ||
#endif                                                                                                               // | || [O.3.1] EN_CRC  ||
#endif /* OMNI_ISA_HAS_CRC32 */                                                                                      // | || [O.3.1] FN_CRC  ||
#ifndef OMNI_ISA_HAS_POPCNT                                                                                          // | || [O.3.1] IF_POP  ||
#if defined(__POPCNT__)                                                                                              // | || [O.3.1] HS_POP  ||
/** @brief Compile-time flag (1/0) indicating hardware POPCNT instruction availability. */                           // | || [O.3.1] DC_POP1 ||
#define OMNI_ISA_HAS_POPCNT OMNI_U_CONST(1)                                                                          // | || [PIN] POP_1     ||
#else                                                                                                                // | || [O.3.1] EL_POP  ||
/** @brief Compile-time flag (1/0) indicating hardware POPCNT instruction availability. */                           // | || [O.3.1] DC_POP0 ||
#define OMNI_ISA_HAS_POPCNT OMNI_U_CONST(0)                                                                          // | || [PIN] POP_0     ||
#endif                                                                                                               // | || [O.3.1] EN_POP  ||
#endif /* OMNI_ISA_HAS_POPCNT */                                                                                     // | || [O.3.1] FN_POP  ||
#ifndef OMNI_ISA_HAS_BMI1                                                                                            // | || [O.3.1] IF_BM1  ||
#if defined(__BMI__)                                                                                                 // | || [O.3.1] HS_BM1  ||
/** @brief Compile-time flag (1/0) indicating x86 BMI1 bit-manipulation availability. */                             // | || [O.3.1] DC_BM11 ||
#define OMNI_ISA_HAS_BMI1 OMNI_U_CONST(1)                                                                            // | || [PIN] BM1_1     ||
#else                                                                                                                // | || [O.3.1] EL_BM1  ||
/** @brief Compile-time flag (1/0) indicating x86 BMI1 bit-manipulation availability. */                             // | || [O.3.1] DC_BM10 ||
#define OMNI_ISA_HAS_BMI1 OMNI_U_CONST(0)                                                                            // | || [PIN] BM1_0     ||
#endif                                                                                                               // | || [O.3.1] EN_BM1  ||
#endif /* OMNI_ISA_HAS_BMI1 */                                                                                       // | || [O.3.1] FN_BM1  ||
#ifndef OMNI_ISA_HAS_BMI2                                                                                            // | || [O.3.1] IF_BM2  ||
#if defined(__BMI2__)                                                                                                // | || [O.3.1] HS_BM2  ||
/** @brief Compile-time flag (1/0) indicating x86 BMI2 bit-manipulation availability. */                             // | || [O.3.1] DC_BM21 ||
#define OMNI_ISA_HAS_BMI2 OMNI_U_CONST(1)                                                                            // | || [PIN] BM2_1     ||
#else                                                                                                                // | || [O.3.1] EL_BM2  ||
/** @brief Compile-time flag (1/0) indicating x86 BMI2 bit-manipulation availability. */                             // | || [O.3.1] DC_BM20 ||
#define OMNI_ISA_HAS_BMI2 OMNI_U_CONST(0)                                                                            // | || [PIN] BM2_0     ||
#endif                                                                                                               // | || [O.3.1] EN_BM2  ||
#endif /* OMNI_ISA_HAS_BMI2 */                                                                                       // | || [O.3.1] FN_BM2  ||
#ifndef OMNI_ISA_HAS_CLMUL                                                                                           // | || [O.3.1] IF_CLM  ||
#if defined(__PCLMUL__) || defined(__ARM_FEATURE_CRYPTO)                                                             // | || [O.3.1] HS_CLM  ||
/** @brief Compile-time flag (1/0) indicating carry-less multiply (PCLMUL/PMULL) availability. */                    // | || [O.3.1] DC_CLM1 ||
#define OMNI_ISA_HAS_CLMUL OMNI_U_CONST(1)                                                                           // | || [PIN] CLM_1     ||
#else                                                                                                                // | || [O.3.1] EL_CLM  ||
/** @brief Compile-time flag (1/0) indicating carry-less multiply (PCLMUL/PMULL) availability. */                    // | || [O.3.1] DC_CLM0 ||
#define OMNI_ISA_HAS_CLMUL OMNI_U_CONST(0)                                                                           // | || [PIN] CLM_0     ||
#endif                                                                                                               // | || [O.3.1] EN_CLM  ||
#endif /* OMNI_ISA_HAS_CLMUL */                                                                                      // | || [O.3.1] FN_CLM  ||
#ifndef OMNI_ISA_HAS_DOTPROD                                                                                         // | || [O.3.1] IF_DOT  ||
#if defined(__ARM_FEATURE_DOTPROD)                                                                                   // | || [O.3.1] HS_DOT  ||
/** @brief Compile-time flag (1/0) indicating SIMD dot-product instruction availability. */                          // | || [O.3.1] DC_DOT1 ||
#define OMNI_ISA_HAS_DOTPROD OMNI_U_CONST(1)                                                                         // | || [PIN] DOT_1     ||
#else                                                                                                                // | || [O.3.1] EL_DOT  ||
/** @brief Compile-time flag (1/0) indicating SIMD dot-product instruction availability. */                          // | || [O.3.1] DC_DOT0 ||
#define OMNI_ISA_HAS_DOTPROD OMNI_U_CONST(0)                                                                         // | || [PIN] DOT_0     ||
#endif                                                                                                               // | || [O.3.1] EN_DOT  ||
#endif /* OMNI_ISA_HAS_DOTPROD */                                                                                    // | || [O.3.1] FN_DOT  ||
/** @brief Packed ISA capability bitmask: zero optional SIMD/crypto extensions (0x00). */                            // | || [O.3.1] DOC_CN0 ||
#define OMNI_ISA_CAP_NONE OMNI_U_CONST(0)                                                                            // | || [PIN] CAP_NONE  ||
/** @brief Packed ISA capability bit 0: AVX2 256-bit SIMD availability (0x01). */                                    // | || [O.3.1] DOC_CAX ||
#define OMNI_ISA_CAP_AVX2 OMNI_U_CONST(1)                                                                            // | || [PIN] CAP_AVX2  ||
/** @brief Packed ISA capability bit 1: hardware AES instruction availability (0x02). */                             // | || [O.3.1] DOC_CAE ||
#define OMNI_ISA_CAP_AES OMNI_U_CONST(2)                                                                             // | || [PIN] CAP_AES   ||
/** @brief Packed ISA capability bit 2: hardware SHA-256 instruction availability (0x04). */                         // | || [O.3.1] DOC_CSH ||
#define OMNI_ISA_CAP_SHA OMNI_U_CONST(4)                                                                             // | || [PIN] CAP_SHA   ||
/** @brief Packed ISA capability ceiling across AVX2 | AES | SHA bits (0x07). */                                     // | || [O.3.1] DOC_CAL ||
#define OMNI_ISA_CAP_ALL OMNI_U_CONST(7)                                                                             // | || [PIN] CAP_ALL   ||
/** @brief Packed active crypto capability nibble ((AES << 1) | (SHA << 2)) for O(1) queries. */                     // | || [O.3.1] DOC_CCR ||
#define OMNI_ISA_CAP_CRYPTO (((OMNI_ISA_HAS_AES) << 1) | ((OMNI_ISA_HAS_SHA) << 2))                                  // | || [PIN] CAP_CRYPT ||
/** @brief Packed active ISA capability mask (AVX2 | AES | SHA) bounded inside [0x00..0x07]. */                      // | || [O.3.1] DOC_CMK ||
#define OMNI_ISA_CAP_MASK ((OMNI_ISA_HAS_AVX2) | OMNI_ISA_CAP_CRYPTO)                                                // | || [PIN] CAP_MASK  ||
/** @brief Extended 12-bit ISA cap bit 3: AVX-512F availability (0x0008). */                                         // | || [O.3.1] DC_EX3  ||
#define OMNI_ISA_EXT_CAP_AVX512F OMNI_U_CONST(0x0008)                                                                // | || [PIN] EX_A512   ||
/** @brief Extended 12-bit ISA cap bit 4: FMA availability (0x0010). */                                              // | || [O.3.1] DC_EX4  ||
#define OMNI_ISA_EXT_CAP_FMA OMNI_U_CONST(0x0010)                                                                    // | || [PIN] EX_FMA    ||
/** @brief Extended 12-bit ISA cap bit 5: ARM SVE / RISC-V RVV availability (0x0020). */                             // | || [O.3.1] DC_EX5  ||
#define OMNI_ISA_EXT_CAP_SCALABLE OMNI_U_CONST(0x0020)                                                               // | || [PIN] EX_SCL    ||
/** @brief Extended 12-bit ISA cap bit 6: CRC32 / SSE4.2 availability (0x0040). */                                   // | || [O.3.1] DC_EX6  ||
#define OMNI_ISA_EXT_CAP_CRC32 OMNI_U_CONST(0x0040)                                                                  // | || [PIN] EX_CRC    ||
/** @brief Extended 12-bit ISA cap bit 7: POPCNT availability (0x0080). */                                           // | || [O.3.1] DC_EX7  ||
#define OMNI_ISA_EXT_CAP_POPCNT OMNI_U_CONST(0x0080)                                                                 // | || [PIN] EX_POP    ||
/** @brief Extended 12-bit ISA cap bit 8: BMI1 availability (0x0100). */                                             // | || [O.3.1] DC_EX8  ||
#define OMNI_ISA_EXT_CAP_BMI1 OMNI_U_CONST(0x0100)                                                                   // | || [PIN] EX_BM1    ||
/** @brief Extended 12-bit ISA cap bit 9: BMI2 availability (0x0200). */                                             // | || [O.3.1] DC_EX9  ||
#define OMNI_ISA_EXT_CAP_BMI2 OMNI_U_CONST(0x0200)                                                                   // | || [PIN] EX_BM2    ||
/** @brief Extended 12-bit ISA cap bit 10: PCLMUL/PMULL availability (0x0400). */                                    // | || [O.3.1] DC_EX10 ||
#define OMNI_ISA_EXT_CAP_CLMUL OMNI_U_CONST(0x0400)                                                                  // | || [PIN] EX_CLM    ||
/** @brief Extended 12-bit ISA cap bit 11: SIMD DOTPROD availability (0x0800). */                                    // | || [O.3.1] DC_EX11 ||
#define OMNI_ISA_EXT_CAP_DOTPROD OMNI_U_CONST(0x0800)                                                                // | || [PIN] EX_DOT    ||
/** @brief Full 12-bit extended ISA capability mask ceiling (0x0FFF; low 3b == CAP_ALL). */                          // | || [O.3.1] DC_EXAL ||
#define OMNI_ISA_EXT_CAP_ALL OMNI_U_CONST(0x0FFF)                                                                    // | || [PIN] EX_ALL    ||
/** @brief Internal packed extended SIMD bits 3..4 (AVX512F | FMA). */                                               // | || [O.3.1] DC_EXS1 ||
#define OMNI_ISA_EXT_S2 (((OMNI_ISA_HAS_AVX512F) << 3) | ((OMNI_ISA_HAS_FMA) << 4))                                  // | || [PIN] EX_S2     ||
/** @brief Internal packed extended SIMD bits 3..5 (AVX512F | FMA | SCALABLE). */                                    // | || [O.3.1] DC_EXS  ||
#define OMNI_ISA_EXT_S3 (OMNI_ISA_EXT_S2 | ((OMNI_ISA_HAS_SCALABLE) << 5))                                           // | || [PIN] EX_S3     ||
/** @brief Internal packed extended ALU bits 6..7 (CRC32 | POPCNT). */                                               // | || [O.3.1] DC_EXA1 ||
#define OMNI_ISA_EXT_A2 (((OMNI_ISA_HAS_CRC32) << 6) | ((OMNI_ISA_HAS_POPCNT) << 7))                                 // | || [PIN] EX_A2     ||
/** @brief Internal packed extended ALU bits 6..8 (CRC32 | POPCNT | BMI1). */                                        // | || [O.3.1] DC_EXA  ||
#define OMNI_ISA_EXT_A3 (OMNI_ISA_EXT_A2 | ((OMNI_ISA_HAS_BMI1) << 8))                                               // | || [PIN] EX_A3     ||
/** @brief Internal packed extended ALU bits 9..10 (BMI2 | CLMUL). */                                                // | || [O.3.1] DC_EXB1 ||
#define OMNI_ISA_EXT_B2 (((OMNI_ISA_HAS_BMI2) << 9) | ((OMNI_ISA_HAS_CLMUL) << 10))                                  // | || [PIN] EX_B2     ||
/** @brief Internal packed extended ALU/SIMD bits 9..11 (BMI2 | CLMUL | DOTPROD). */                                 // | || [O.3.1] DC_EXB  ||
#define OMNI_ISA_EXT_B3 (OMNI_ISA_EXT_B2 | ((OMNI_ISA_HAS_DOTPROD) << 11))                                           // | || [PIN] EX_B3     ||
/** @brief Internal lower 9 bits of extended ISA capability mask (0..8). */                                          // | || [O.3.1] DC_EXL  ||
#define OMNI_ISA_EXT_LO (OMNI_ISA_CAP_MASK | OMNI_ISA_EXT_S3 | OMNI_ISA_EXT_A3)                                      // | || [PIN] EX_LO     ||
/** @brief Packed 12-bit active compile-time ISA capability mask [0x0000..0x0FFF]. */                                // | || [O.3.1] DC_EXMK ||
#define OMNI_ISA_EXT_CAP_MASK (OMNI_ISA_EXT_LO | OMNI_ISA_EXT_B3)                                                    // | || [PIN] EX_MASK   ||
/** @brief Exact stack-only byte footprint of omnicode_target_cfg_t (8 bytes, 0 padding). */                         // | || [O.3.1] DOC_CFB ||
#define OMNI_TARGET_CFG_BYTES OMNI_U_CONST(8)                                                                        // | || [PIN] CFG_8B    ||
/** @brief Exact stack-only byte footprint of omnicode_target_flight_card_t (20 bytes, 0 pad). */                    // | || [O.3.1] DOC_FCB ||
#define OMNI_TARGET_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                               // | || [PIN] FC_20B    ||
/** @brief Canonical Floor 1 Leaf 0 baton bit (0x01 = Target ISA/OS foundation). */                                  // | || [O.3.1] DOC_BTN ||
#define OMNI_TARGET_BATON_BIT OMNI_U_CONST(1)                                                                        // | || [PIN] BATON_01  ||
/** @brief Required upstream Floor 0 prelude.h frontier mask beneath Floor 1 (0xFF = 255). */                        // | || [O.3.1] DOC_UPM ||
#define OMNI_TARGET_UPSTREAM_PRELUDE_MASK OMNI_U_CONST(255)                                                          // | || [PIN] UP_0XFF   ||
// || | ---[ O.3.2: Hoverable Target Axiom Enum Mirrors & Fault-Probe Sentinels ]-------------------------------------- | || [O.3.2] AX_MIR  ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Typed compile-time mirror of O.3.1 target pins, cap bounds & batons for clangd. */                        // | || [O.3.2] DOC_AXE ||
enum omnicode_chassis_target_axioms {                                                                                // | || [O.3.2] AX_ENUM ||
  OMNI_TARGET_AXIOM_REV = 5,           /**< Immutable Rev 5 ABI pin (OMNI_TARGET_INTERFACE_REV). */                  // | || [O.3.2] AX_REV  ||
  OMNI_TARGET_AXIOM_ARCH_MAX = 6,      /**< Upper ARCH_ID bound (OMNI_ARCH_RISCV32 = 6). */                          // | || [O.3.2] AX_AMX  ||
  OMNI_TARGET_AXIOM_PLAT_MAX = 4,      /**< Upper inclusive PLAT_ID bound (OMNI_PLAT_UEFI = 4). */                   // | || [O.3.2] AX_PMX  ||
  OMNI_TARGET_AXIOM_PTR_MIN = 32,      /**< Minimum Floor 1 pointer bit rung (32 bits). */                           // | || [O.3.2] AX_PMN  ||
  OMNI_TARGET_AXIOM_PTR_MAX = 64,      /**< Maximum Floor 1 pointer bit rung (64 bits). */                           // | || [O.3.2] AX_P64  ||
  OMNI_TARGET_AXIOM_CAP_ALL = 7,       /**< Full ISA cap bitmask ceiling (AVX2|AES|SHA = 7). */                      // | || [O.3.2] AX_CAP7 ||
  OMNI_TARGET_AXIOM_CAP_BITS = 3,      /**< Bit-width of Floor 1 ISA capability mask (3 bits). */                    // | || [O.3.2] AX_CAPB ||
  OMNI_TARGET_AXIOM_EXT_CAP_BITS = 12, /**< Bit-width of extended ISA capability mask (12 bits). */                  // | || [O.3.2] AX_EXCB ||
  OMNI_TARGET_AXIOM_CFG_BYTES = 8,     /**< Stack-only target cfg POD byte size (8B, 0 pad). */                      // | || [O.3.2] AX_CFG8 ||
  OMNI_TARGET_AXIOM_FC_BYTES = 20,     /**< Stack-only target Flight Card byte size (20B, 0 pad). */                 // | || [O.3.2] AX_FC20 ||
  OMNI_TARGET_AXIOM_BATON_BIT = 1,     /**< Floor 1 Leaf 0 DAG baton bit (0x01 = TARGET). */                         // | || [O.3.2] AX_BTN1 ||
  OMNI_TARGET_AXIOM_PRELUDE_MASK = 255 /**< Required upstream Floor 0 mask (0xFF = 255). */                          // | || [O.3.2] AX_UPFF ||
};                                                                                                                   // | || [O.3.2] AX_END  ||
/** @brief 8-bit void/poison sentinel (0xFF = OMNI_TRYTE_SENTINEL_CEIL). */                                          // | || [O.3.2] DOC_V8  ||
#define OMNI_TARGET_VOID_U8 ((uint8_t)OMNI_TRYTE_SENTINEL_CEIL)                                                      // | || [PIN] VOID8     ||
/** @brief 16-bit void/poison sentinel (0xFFFF = paired 0xFF TRIT_NULL_SENTINEL). */                                 // | || [O.3.2] DOC_V16 ||
#define OMNI_TARGET_VOID_U16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                        // | || [PIN] VOID16    ||
/** @brief 32-bit void/poison ABI revision tag sentinel (0xFFFFFFFF). */                                             // | || [O.3.2] DOC_V32 ||
#define OMNI_TARGET_VOID_REV32 ((uint32_t)OMNI_U_CONST(0xFFFFFFFF))                                                  // | || [PIN] VOID32    ||
/** @brief Canonical stale ABI revision probe constant (Rev 4 != Rev 5) for fault tests. */                          // | || [O.3.2] DOC_RV4 ||
#define OMNI_TARGET_STALE_REV4 ((uint32_t)OMNI_U_CONST(4))                                                           // | || [PIN] STALE_RV4 ||
/** @brief Canonical under-floor pointer bit probe constant (16b < 32b Floor 1 wall). */                             // | || [O.3.2] DOC_P16 ||
#define OMNI_TARGET_SUB_PTR16 ((uint16_t)OMNI_U_CONST(16))                                                           // | || [PIN] SUB_P16   ||
/** @brief Canonical non-rung pointer bit probe constant (48b not in {32, 64}). */                                   // | || [O.3.2] DOC_P48 ||
#define OMNI_TARGET_BAD_PTR48 ((uint16_t)OMNI_U_CONST(48))                                                           // | || [PIN] BAD_P48   ||
/** @brief Canonical over-ceiling pointer bit probe constant (128b > 64b Floor 1 wall). */                           // | || [O.3.2] DOC_128 ||
#define OMNI_TARGET_OVER_PTR128 ((uint16_t)OMNI_U_CONST(128))                                                        // | || [PIN] OVR_P128  ||
/** @brief Canonical out-of-corridor ARCH_ID probe constant (7 > OMNI_ARCH_MAX). */                                  // | || [O.3.2] DOC_BA7 ||
#define OMNI_TARGET_BAD_ARCH7 ((uint8_t)OMNI_U_CONST(7))                                                             // | || [PIN] BAD_ARC7  ||
/** @brief Canonical out-of-corridor PLAT_ID probe constant (5 > OMNI_PLAT_MAX). */                                  // | || [O.3.2] DOC_BP5 ||
#define OMNI_TARGET_BAD_PLAT5 ((uint8_t)OMNI_U_CONST(5))                                                             // | || [PIN] BAD_PLT5  ||
/** @brief Canonical non-boolean flag probe constant (2 > 1) for policy fault tests. */                              // | || [O.3.2] DOC_BB2 ||
#define OMNI_TARGET_BAD_BOOL2 ((uint8_t)OMNI_U_CONST(2))                                                             // | || [PIN] BAD_BL2   ||
/** @brief Canonical out-of-corridor ISA capability mask probe constant (0x08 > 0x07). */                            // | || [O.3.2] DOC_BC8 ||
#define OMNI_TARGET_BAD_CAP8 ((uint8_t)OMNI_U_CONST(8))                                                              // | || [PIN] BAD_CAP8  ||
/** @brief Canonical out-of-corridor extended ISA cap mask probe constant (0x1000 > 0x0FFF). */                      // | || [O.3.2] DOC_ECX ||
#define OMNI_TARGET_BAD_EXT_CAP12 ((uint16_t)OMNI_U_CONST(0x1000))                                                   // | || [PIN] BAD_EX12  ||
/** @brief Canonical out-of-corridor calling-convention probe constant (8 > OMNI_CALLCONV_MAX). */                   // | || [O.3.2] DOC_CC8 ||
#define OMNI_TARGET_BAD_CC8 ((uint8_t)OMNI_U_CONST(8))                                                               // | || [PIN] BAD_CC8   ||
/** @brief Canonical non-rung virtual-address width probe constant (40b not in {32,39,48,57}). */                    // | || [O.3.2] DOC_V40 ||
#define OMNI_TARGET_BAD_VA40 ((uint8_t)OMNI_U_CONST(40))                                                             // | || [PIN] BAD_VA40  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Target Policy Clamps, Host Latch & Target POD Ontology | Z=0 FALLBACK ]-------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes config, clamps target policy/ISA flags, latches host widths & defines 8B/20B Target PODs.    | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Anchors ARCH/PLAT/ptr/endian/crypto bounds cleanly before Block 3 target gates & policy math run.   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps ASM-safe policy valves; O.4.3 binds names, host latch & PODs.     | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Target Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_TARGET_HAS_GEN_CONFIG 1                                                                                 // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_TARGET_HAS_GEN_CONFIG                                                                                   // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_TARGET_HAS_GEN_CONFIG 0                                                                                 // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 1 Leaf 0 O.4.1 intake seam. */                              // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_TARGET_HAS_GEN_CONFIG                                                       // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if (OMNI_TARGET_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                            // | || [O.4.1] CHK_IN0 ||
/** @brief Compile-time provenance: 1 when generated config header override applied. */                              // | || [O.4.1] DOC_IN0 ||
#define OMNI_TARGET_CFG_INJECTED 1                                                                                   // | || [O.4.1] INJ_ON0 ||
#elif defined(OMNI_TARGET_IDEAL_PTR_BITS)                                                                            // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated config or IDEAL_PTR_BITS override applied. */                   // | || [O.4.1] DOC_IN1 ||
#define OMNI_TARGET_CFG_INJECTED 1                                                                                   // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_TARGET_ALLOW_UNKNOWN_ARCH) || defined(OMNI_TARGET_IS_64BIT)                                       // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when ALLOW_UNKNOWN_ARCH or IS_64BIT override applied. */                       // | || [O.4.1] DOC_IN2 ||
#define OMNI_TARGET_CFG_INJECTED 1                                                                                   // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_TARGET_IS_FREESTANDING)                                                                           // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when IS_FREESTANDING override applied via -D flag. */                          // | || [O.4.1] DOC_IN3 ||
#define OMNI_TARGET_CFG_INJECTED 1                                                                                   // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 target fallback defaults apply. */                     // | || [O.4.1] DOC_IN0 ||
#define OMNI_TARGET_CFG_INJECTED 0                                                                                   // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Target Policy Valves, Derived Predicates & O.3 Axiom Clamps ]-------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_TARGET_IDEAL_PTR_BITS                                                                                   // | || [O.4.2] IF_IPTR ||
/** @brief Quarantined ideal Floor 1 pointer bit rung (default 64b; tunable to 32b via -D). */                       // | || [O.4.2] DOC_IPT ||
#define OMNI_TARGET_IDEAL_PTR_BITS OMNI_U_CONST(64)                                                                  // | || [DFLT] IPTR=64  ||
#endif /* OMNI_TARGET_IDEAL_PTR_BITS */                                                                              // | || [O.4.2] END_IPT ||
#ifndef OMNI_TARGET_ALLOW_UNKNOWN_ARCH                                                                               // | || [O.4.2] IF_UOK  ||
/** @brief Quarantined unknown-ISA permit flag (0 = reject ARCH_UNKNOWN; 1 = 0:AWAIT permit). */                     // | || [O.4.2] DOC_UOK ||
#define OMNI_TARGET_ALLOW_UNKNOWN_ARCH OMNI_U_CONST(0)                                                               // | || [DFLT] UNK_OK=0 ||
#endif /* OMNI_TARGET_ALLOW_UNKNOWN_ARCH */                                                                          // | || [O.4.2] END_UOK ||
#ifndef OMNI_TARGET_IS_64BIT                                                                                         // | || [O.4.2] CHK_64  ||
#if (OMNI_PTR_BITS == OMNI_TARGET_PTR_ABS_MAX)                                                                       // | || [O.4.2] IF_64   ||
/** @brief Compile-time predicate (1 = 64-bit target pointers; 0 = 32-bit target pointers). */                       // | || [O.4.2] DOC_64A ||
#define OMNI_TARGET_IS_64BIT OMNI_U_CONST(1)                                                                         // | || [PIN] SET_64    ||
#else                                                                                                                // | || [O.4.2] ELSE_32 ||
/** @brief Compile-time predicate (1 = 64-bit target pointers; 0 = 32-bit target pointers). */                       // | || [O.4.2] DOC_64B ||
#define OMNI_TARGET_IS_64BIT OMNI_U_CONST(0)                                                                         // | || [PIN] SET_32    ||
#endif                                                                                                               // | || [O.4.2] END_64  ||
#endif /* OMNI_TARGET_IS_64BIT */                                                                                    // | || [O.4.2] FIN_64  ||
#ifndef OMNI_TARGET_IS_FREESTANDING                                                                                  // | || [O.4.2] CHK_FS  ||
#if (OMNI_HOSTED == OMNI_U_CONST(0))                                                                                 // | || [O.4.2] IF_FS   ||
/** @brief Compile-time predicate (1 = freestanding bare-metal/UEFI; 0 = hosted OS target). */                       // | || [O.4.2] DOC_FSA ||
#define OMNI_TARGET_IS_FREESTANDING OMNI_U_CONST(1)                                                                  // | || [PIN] SET_FS    ||
#else                                                                                                                // | || [O.4.2] ELSE_HS ||
/** @brief Compile-time predicate (1 = freestanding bare-metal/UEFI; 0 = hosted OS target). */                       // | || [O.4.2] DOC_FSB ||
#define OMNI_TARGET_IS_FREESTANDING OMNI_U_CONST(0)                                                                  // | || [PIN] SET_HS    ||
#endif                                                                                                               // | || [O.4.2] END_FS  ||
#endif /* OMNI_TARGET_IS_FREESTANDING */                                                                             // | || [O.4.2] FIN_FS  ||
#if (OMNI_ARCH_ID > OMNI_ARCH_MAX)                                                                                   // | || [O.4.2] CLM_ARC ||
#error "O.4 OMNI_ARCH_ID exceeded OMNI_ARCH_MAX (6)"                                                                 // | || [O.4.2] ERR_ARC ||
#endif                                                                                                               // | || [O.4.2] END_CAR ||
#if (OMNI_PLAT_ID > OMNI_PLAT_MAX)                                                                                   // | || [O.4.2] CLM_PLT ||
#error "O.4 OMNI_PLAT_ID exceeded OMNI_PLAT_MAX (4)"                                                                 // | || [O.4.2] ERR_PLT ||
#endif                                                                                                               // | || [O.4.2] END_CPL ||
#if !OMNI_TARGET_IS_RUNG_PTR_BITS(OMNI_PTR_BITS)                                                                     // | || [O.4.2] CLM_PTR ||
#error "O.4 OMNI_PTR_BITS must sit on a valid Floor 1 pointer rung in {32, 64}"                                      // | || [O.4.2] ERR_PTR ||
#endif                                                                                                               // | || [O.4.2] END_CPT ||
#if !OMNI_TARGET_IS_RUNG_PTR_BITS(OMNI_TARGET_IDEAL_PTR_BITS)                                                        // | || [O.4.2] CLM_IPT ||
#error "O.4 OMNI_TARGET_IDEAL_PTR_BITS must sit on a valid Floor 1 pointer rung in {32, 64}"                         // | || [O.4.2] ERR_IPT ||
#endif                                                                                                               // | || [O.4.2] END_CIP ||
#if (OMNI_TARGET_ALLOW_UNKNOWN_ARCH > OMNI_U_CONST(1))                                                               // | || [O.4.2] CLM_UOK ||
#error "O.4 OMNI_TARGET_ALLOW_UNKNOWN_ARCH must stay within boolean corridor [0, 1]"                                 // | || [O.4.2] ERR_UOK ||
#endif                                                                                                               // | || [O.4.2] END_CUK ||
#if (OMNI_ENDIAN_LITTLE > OMNI_U_CONST(1)) || (OMNI_HOSTED > OMNI_U_CONST(1))                                        // | || [O.4.2] CLM_EHS ||
#error "O.4 OMNI_ENDIAN_LITTLE and OMNI_HOSTED must stay within boolean corridor [0, 1]"                             // | || [O.4.2] ERR_EHS ||
#endif                                                                                                               // | || [O.4.2] END_CEH ||
#if (OMNI_TARGET_IS_64BIT > OMNI_U_CONST(1)) || (OMNI_TARGET_IS_FREESTANDING > OMNI_U_CONST(1))                      // | || [O.4.2] CLM_64F ||
#error "O.4 OMNI_TARGET_IS_64BIT and OMNI_TARGET_IS_FREESTANDING must stay within [0, 1]"                            // | || [O.4.2] ERR_64F ||
#endif                                                                                                               // | || [O.4.2] END_C6F ||
#if (OMNI_TARGET_IS_FREESTANDING == OMNI_HOSTED)                                                                     // | || [O.4.2] CLM_POL ||
#error "O.4 OMNI_TARGET_IS_FREESTANDING must invert OMNI_HOSTED strictly"                                            // | || [O.4.2] ERR_POL ||
#endif                                                                                                               // | || [O.4.2] END_CPO ||
#if (OMNI_TARGET_IS_64BIT != (OMNI_PTR_BITS == OMNI_TARGET_PTR_ABS_MAX))                                             // | || [O.4.2] CLM_64P ||
#error "O.4 OMNI_TARGET_IS_64BIT diverged from (OMNI_PTR_BITS == 64)"                                                // | || [O.4.2] ERR_64P ||
#endif                                                                                                               // | || [O.4.2] END_C6P ||
#if (OMNI_ISA_HAS_AVX2 > OMNI_U_CONST(1)) || (OMNI_ISA_HAS_AES > OMNI_U_CONST(1))                                    // | || [O.4.2] CLM_IS1 ||
#error "O.4 OMNI_ISA_HAS_AVX2 and OMNI_ISA_HAS_AES must stay within boolean corridor [0, 1]"                         // | || [O.4.2] ERR_IS1 ||
#endif                                                                                                               // | || [O.4.2] END_CI1 ||
#if (OMNI_ISA_HAS_SHA > OMNI_U_CONST(1)) || (OMNI_ISA_CAP_MASK > OMNI_ISA_CAP_ALL)                                   // | || [O.4.2] CLM_IS2 ||
#error "O.4 OMNI_ISA_HAS_SHA and OMNI_ISA_CAP_MASK breached [0..1] / [0x00..0x07] corridor"                          // | || [O.4.2] ERR_IS2 ||
#endif                                                                                                               // | || [O.4.2] END_CI2 ||
#if !OMNI_TARGET_IS_VA_RUNG(OMNI_HOST_VA_BITS) || (OMNI_HOST_CALLCONV > OMNI_CALLCONV_MAX)                           // | || [O.4.2] CLM_VHC ||
#error "O.4 OMNI_HOST_VA_BITS must sit in {32,39,48,57} & OMNI_HOST_CALLCONV <= 7"                                   // | || [O.4.2] ERR_VHC ||
#endif                                                                                                               // | || [O.4.2] END_VHC ||
#if (OMNI_ISA_EXT_CAP_MASK > OMNI_ISA_EXT_CAP_ALL)                                                                   // | || [O.4.2] CLM_EXM ||
#error "O.4 OMNI_ISA_EXT_CAP_MASK exceeded 12-bit ceiling (0x0FFF)"                                                  // | || [O.4.2] ERR_EXM ||
#endif                                                                                                               // | || [O.4.2] END_EXM ||
// || | ---[ O.4.3: Target Labels, Prelude Host Latch, Provenance, Twin-Rail & 8B/20B Target POD Ontology ]-----------  | || [O.4.3] ONTOLOGY||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Human-readable architecture label resolved at compile time. */                                            // | || [O.4.3] DOC_ANM ||
#define OMNI_ARCH_NAME OMNI_ARCH_NAME_RAW                                                                            // | || [PIN] ARCH_NAME ||
/** @brief Human-readable platform label resolved at compile time. */                                                // | || [O.4.3] DOC_PNM ||
#define OMNI_PLAT_NAME OMNI_PLAT_NAME_RAW                                                                            // | || [PIN] PLAT_NAME ||
/** @brief Static host binary word width latched cleanly from Floor 0 prelude. */                                    // | || [O.4.3] DOC_HB  ||
#define OMNI_CHASSIS_HOST_BITS OMNI_HOST_WORD_BITS                                                                   // | || [HOST] BITS     ||
/** @brief Static host dual-rail trit lane count (bits / 2) inherited from Floor 0. */                               // | || [O.4.3] DOC_HT  ||
#define OMNI_CHASSIS_HOST_TRITS OMNI_HOST_TRIT_LANES                                                                 // | || [HOST] TRITS    ||
/** @brief Provenance tag distinguishing survival fallback (0:AWAIT) from config or live data. */                    // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_target_source {                                                                                // | || [O.4.3] SRC_ENM ||
  OMNI_TARGET_SRC_FALLBACK = 0, /**< Block 2 O.4.2 host target fallback (0:AWAIT baseline). */                       // | || [O.4.3] SRC_FLB ||
  OMNI_TARGET_SRC_CONFIG = 1,      /**< Compile-time config via O.4.1 header or -D flag. */                          // | || [O.4.3] SRC_CFG ||
  OMNI_TARGET_SRC_DATA = 2,        /**< Explicit caller target policy card verified cleanly (+1). */                 // | || [O.4.3] SRC_DAT ||
  OMNI_TARGET_SRC_CONFIG_DATA = 3  /**< Config-seeded + data-hydrated (SRC_CONFIG|SRC_DATA). */                      // | || [O.4.3] SRC_CD  ||
} omnicode_target_source_t;                                                                                          // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI control status for Target resolution and gates (+1/0/-1/-2). */                            // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_target_status {                                                                                // | || [O.4.3] ST_ENUM ||
  OMNI_TARGET_PROCEED = 1,   /**< Nominal +1:PROCEED: known ISA & ideal 64b target verified. */                      // | || [+1] PROCEED    ||
  OMNI_TARGET_AWAIT = 0,     /**< Balanced 0:AWAIT: fallback, 32b step-down or allowed unk ISA. */                   // | || [0] AWAIT       ||
  OMNI_TARGET_ROLLBACK = -1, /**< Reject -1:ROLLBACK: stale rev, bad arch/plat/ptr or denied unk. */                 // | || [-1] ROLLBACK   ||
  OMNI_TARGET_HALT = -2      /**< Fail-closed NULL:HALT (-2): 0/0xFF/0xFFFF void or seal breach. */                  // | || [NULL] HALT     ||
} omnicode_target_status_t;                                                                                          // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_target_cpi_signal {                                                                            // | || [O.4.3] CPI_ENM ||
  OMNI_TARGET_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed target ground & upstream 0xFF clear. */                    // | || [+1] CPI_CLEAR  ||
  OMNI_TARGET_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on injected override, 32b or unk ISA. */                  // | || [0] CPI_CATCH   ||
  OMNI_TARGET_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary signal on invalid target/ISA probe. */                 // | || [-1] CPI_THROW  ||
  OMNI_TARGET_CPI_TRIP = -2   /**< NULL:TRIP (-2): Mandatory fail-closed breaker or void breach. */                  // | || [NULL] CPI_TRIP ||
} omnicode_target_cpi_signal_t;                                                                                      // | || [O.4.3] CPI_END ||
/** @brief Stack-only 8B POD Target policy card (4B align, 0 pad, #[repr(C)] ABI ready). */                          // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_target_cfg {                                                                                 // | || [O.4.3] CFG_STR ||
  uint32_t version_tag;       /**< Interface rev matching OMNI_TARGET_INTERFACE_REV (bytes 0..3). */                 // | || [POD] VERSION   ||
  uint16_t ideal_ptr_bits;    /**< Ideal pointer bit rung in {32, 64} (bytes 4..5). */                               // | || [POD] IDLPTR    ||
  uint8_t arch_id;            /**< Target architecture ID in [0..6] (byte 6). */                                     // | || [POD] ARCH_ID   ||
  uint8_t allow_unknown_arch; /**< Policy permit for ARCH_UNKNOWN in [0..1] (byte 7). */                             // | || [POD] UNK_OK    ||
} omnicode_target_cfg_t;                                                                                           // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 0 ISA/OS/cap pins, T4 & 0x01 baton. */                       // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_target_flight_card {                                                                         // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev; /**< Interface rev matching OMNI_TARGET_INTERFACE_REV (bytes 0..3). */                     // | || [FC] INTF_REV   ||
  uint16_t ptr_bits;      /**< Active host pointer bit width in {32, 64} (bytes 4..5). */                            // | || [FC] PTR_BITS   ||
  uint8_t arch_id;        /**< Resolved architecture ID in [0..6] (byte 6). */                                       // | || [FC] ARCH_ID    ||
  uint8_t plat_id;        /**< Active platform ID in [0..4] (byte 7). */                                             // | || [FC] PLAT_ID    ||
  uint8_t trit_lanes;     /**< Dual-rail T4 trit lanes matching ptr_bits {16, 32} (byte 8). */                       // | || [FC] TRIT_LANES ||
  uint8_t isa_caps;       /**< Packed ISA capability mask AVX2|AES|SHA in [0x00..0x07] (byte 9). */                  // | || [FC] ISA_CAPS   ||
  uint8_t source;         /**< Provenance omnicode_target_source_t (0..3, byte 10). */                               // | || [FC] SOURCE     ||
  uint8_t commit_ok;      /**< Closing commit latch (1=pass_on/rest, 0=refused/locked, byte 11). */                  // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;     /**< Block 4 A.1 static/target caliber verdict in {-2,+1} (byte 12). */                    // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;   /**< Block 4 A.2 fault-inversion & sink-guard verdict (byte 13). */                        // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;      /**< Block 4 A.3 live 4-Signal Quad triad_gate verdict (byte 14). */                       // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;     /**< Block 4 A.4 boundary-edge & ISA/tuple emergence (byte 15). */                         // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;       /**< Macro CPI- perceptual ground clarity (+1/0/-1/-2, byte 16). */                        // | || [FC] MACRO_CPI  ||
  int8_t micro_si;        /**< Micro -SI execution control state (+1/0/-1/-2, byte 17). */                           // | || [FC] MICRO_SI   ||
  int8_t final_t4;        /**< Twin-rail composite gate meet(macro_cpi, micro_si) (byte 18). */                      // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;     /**< Floor 1 Leaf 0 baton (0x01 on commit_ok=1, else 0, byte 19). */                       // | || [FC] BATON_MSK  ||
} omnicode_target_flight_card_t;                                                                                   // ==| || [FC] END_FC     ||
/** @brief Internal short alias for Rev 5 axiom inside single-line default POD initializer. */                       // | || [O.4.3] DOC_SR1 ||
#define OMNI_TGT_REV OMNI_TARGET_AXIOM_REV                                                                           // | || [O.4.3] SH_REV  ||
/** @brief Internal narrowing-safe u16 alias for OMNI_TARGET_IDEAL_PTR_BITS. */                                      // | || [O.4.3] DOC_SR2 ||
#define OMNI_TGT_PTR ((uint16_t)OMNI_TARGET_IDEAL_PTR_BITS)                                                          // | || [O.4.3] SH_PTR  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_ARCH_ID. */                                                     // | || [O.4.3] DOC_SR3 ||
#define OMNI_TGT_ARC ((uint8_t)OMNI_ARCH_ID)                                                                         // | || [O.4.3] SH_ARC  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_TARGET_ALLOW_UNKNOWN_ARCH. */                                   // | || [O.4.3] DOC_SR4 ||
#define OMNI_TGT_UNK ((uint8_t)OMNI_TARGET_ALLOW_UNKNOWN_ARCH)                                                       // | || [O.4.3] SH_UNK  ||
/** @brief Compiled active POD initializer built from O.3 rev & O.4 target policy valves. */                         // | || [O.4.3] DOC_INI ||
#define OMNI_TARGET_DEFAULT_CFG {OMNI_TGT_REV, OMNI_TGT_PTR, OMNI_TGT_ARC, OMNI_TGT_UNK}                             // | || [O.4.3] DFLT_CF ||
/** @brief Internal short alias for fallback 64b ptr rung inside OMNI_TARGET_FALLBACK_CFG. */                        // | || [O.4.3] DOC_FP  ||
#define OMNI_TGT_FB_PTR ((uint16_t)OMNI_TARGET_PTR_ABS_MAX)                                                          // | || [O.4.3] FB_PTR  ||
/** @brief Internal short alias for fallback unknown-arch deny (0) inside FALLBACK_CFG. */                           // | || [O.4.3] DOC_FU  ||
#define OMNI_TGT_FB_UNK ((uint8_t)0U)                                                                                // | || [O.4.3] FB_UNK  ||
/** @brief Immutable in-file fallback POD baseline (Rev 5, 64b ptr, host arch, deny unk). */                         // | || [O.4.3] DOC_FLB ||
#define OMNI_TARGET_FALLBACK_CFG {OMNI_TGT_REV, OMNI_TGT_FB_PTR, OMNI_TGT_ARC, OMNI_TGT_FB_UNK}                      // | || [O.4.3] FLBK_CF ||
/** @brief Return true iff src is a valid 2-bit target provenance tag (0..3). */                                     // | || [O.4.3] DOC_SVL ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.4.3] RT_SVL  ||
omni_target_source_is_valid(omnicode_target_source_t src) OMNI_NOEXCEPT {                                            // | || [O.4.3] FN_SVL  ||
  return (unsigned int)src <= (unsigned int)OMNI_TARGET_SRC_CONFIG_DATA;                                           // ==| || [O.4.3] SVL_RET ||
}                                                                                                                    // | || [O.4.3] END_SVL ||
/** @brief Return true iff src is pure in-file fallback (neither config nor data bit set). */                        // | || [O.4.3] DOC_SFB ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.4.3] RT_SFB  ||
omni_target_source_is_fallback(omnicode_target_source_t src) OMNI_NOEXCEPT {                                         // | || [O.4.3] FN_SFB  ||
  return src == OMNI_TARGET_SRC_FALLBACK;                                                                          // ==| || [O.4.3] SFB_RET ||
}                                                                                                                    // | || [O.4.3] END_SFB ||
/** @brief Return true iff src carries config bit (SRC_CONFIG or SRC_CONFIG_DATA). */                                // | || [O.4.3] DOC_SCG ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.4.3] RT_SCG  ||
omni_target_source_has_config(omnicode_target_source_t src) OMNI_NOEXCEPT {                                          // | || [O.4.3] FN_SCG  ||
  return omni_target_source_is_valid(src)                                                                            // | || [O.4.3] SCG_VLD ||
      && ((((unsigned int)src) & ((unsigned int)OMNI_TARGET_SRC_CONFIG)) != 0U);                                   // ==| || [O.4.3] SCG_RET ||
}                                                                                                                    // | || [O.4.3] END_SCG ||
/** @brief Return true iff src carries data bit (SRC_DATA or SRC_CONFIG_DATA). */                                    // | || [O.4.3] DOC_SDT ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.4.3] RT_SDT  ||
omni_target_source_has_data(omnicode_target_source_t src) OMNI_NOEXCEPT {                                            // | || [O.4.3] FN_SDT  ||
  return omni_target_source_is_valid(src)                                                                            // | || [O.4.3] SDT_VLD ||
      && ((((unsigned int)src) & ((unsigned int)OMNI_TARGET_SRC_DATA)) != 0U);                                     // ==| || [O.4.3] SDT_RET ||
}                                                                                                                    // | || [O.4.3] END_SDT ||
/** @brief Return compiled active target policy card (config-injected or fallback). */                               // | || [O.4.3] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_target_cfg_t                                                                   // | || [O.4.3] RT_DCF  ||
omni_target_default_cfg(void) OMNI_NOEXCEPT {                                                                        // | || [O.4.3] FN_DCF  ||
  const omnicode_target_cfg_t cfg = OMNI_TARGET_DEFAULT_CFG;                                                         // | || [O.4.3] DCF_VAL ||
  return cfg;                                                                                                      // ==| || [O.4.3] DCF_RET ||
}                                                                                                                    // | || [O.4.3] END_DCF ||
/** @brief Return immutable in-file fallback target policy card (ignores O.4.1 valves). */                           // | || [O.4.3] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_target_cfg_t                                                                   // | || [O.4.3] RT_FCF  ||
omni_target_fallback_cfg(void) OMNI_NOEXCEPT {                                                                       // | || [O.4.3] FN_FCF  ||
  const omnicode_target_cfg_t cfg = OMNI_TARGET_FALLBACK_CFG;                                                        // | || [O.4.3] FCF_VAL ||
  return cfg;                                                                                                      // ==| || [O.4.3] FCF_RET ||
}                                                                                                                    // | || [O.4.3] END_FCF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Sets one clear target compass identifying CPU family, OS or bare-metal mode, 32/64-bit : || [O.5] HUMAN     ||
// ||   :   pointer width, byte order, and hardware SIMD/crypto extensions before any memory or higher code executes.   : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Completes Static Hemisphere X for Floor 1 Leaf 0 over prelude.h (0xFF): : || [O.5] ENGINE    ||
// ||   :   ASM-safe ISA/OS/ptr/endian/cap clamps, provenance latches, quad-state Twin-Rail enums & 8B/20B Target PODs. : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Static Hemisphere X settled (Floor 1 Leaf 0); yielding across OPENING --> BODY to target query/policy cogs.   : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Target Query, Policy & T4 Cogs            | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Queries & Caps | [B.2] Policy & Resolve | [B.3] Meet & Gates | [B.4] Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cognitive Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4) | Z=0 NAVIGATION ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header : Freestanding Floor 1 Leaf 0 host ISA/OS classifiers, cap queries & T4 policy cogs.        | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Queries & Caps     : Host/64b/rung/arch/plat predicates (B.1.1) & ISA cap/trit map (B.1.2).  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Guard & Resolver   : 8B target cfg validator (B.2.1) & atomic OMNI_RESTRICT resolver (B.2.2).| || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Meet & T4 Gates    : Monotone t4_meet, ptr/tuple evaluators & protocol_status (B.3.1).       | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY & Contract: Pure Y-Space boundary yielding cleanly to Block 4 live Target QA bench. | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Target Classification Predicates & O(1) ISA Capability Queries | Z=0 TARGET QUERY ]-----------+ || [B.1] TARGET_FN ||
// || | DOC: WHAT - Exposes host/64b/rung/arch/plat predicates (B.1.1) plus packed ISA cap & trit-lane queries (B.1.2). | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps target detection pure, branchless & zero-magic across hosted, UEFI & bare-metal C99..C++23.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 lifts O.3..O.4 pins; B.1.2 tests O.3.1 packed cap nibble & Floor 0 OMNI_BITS_TO_TRITS ratio.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Host Mode, Pointer Rung, Architecture & Platform Classification Predicates ]----------------------- | || [B.1.1] CLASSIF ||
/**
 * @brief Return true when the compiled target uses 64-bit pointers.
 * @note Everyday: Checks whether the active target uses modern 64-bit memory addressing.
 * @note Systems: Evaluates OMNI_TARGET_IS_64BIT != 0 without runtime syscalls or branching.
 * @return True on 64-bit targets, false on 32-bit targets.
 */                                                                                                                  // | || [B.1.1] DOC_64  ||
OMNI_NODISCARD static inline bool omni_chassis_target_is_64bit(void) OMNI_NOEXCEPT {                                 // | || [B.1.1] FN_64   ||
  return (OMNI_TARGET_IS_64BIT != OMNI_U_CONST(0));                                                                // ==| || [B.1.1] RET_64  ||
}                                                                                                                    // | || [B.1.1] END_64  ||
/**
 * @brief Return true when the target runs inside a hosted operating system (Linux/Win/macOS).
 * @note Everyday: Reports false under bare-metal or UEFI firmware and true on desktop/server OSes.
 * @note Systems: Evaluates OMNI_HOSTED != 0 matching OMNI_TARGET_IS_FREESTANDING == 0.
 * @return True for hosted OS targets, false for freestanding bare-metal or UEFI builds.
 */                                                                                                                  // | || [B.1.1] DOC_HS  ||
OMNI_NODISCARD static inline bool omni_chassis_target_is_hosted(void) OMNI_NOEXCEPT {                                // | || [B.1.1] FN_HS   ||
  return (OMNI_HOSTED != OMNI_U_CONST(0));                                                                         // ==| || [B.1.1] RET_HS  ||
}                                                                                                                    // | || [B.1.1] END_HS  ||
/** @brief Return true iff ptr_bits sits on a canonical Floor 1 pointer rung {32, 64}. */                            // | || [B.1.1] DOC_PRG ||
OMNI_NODISCARD static inline bool omni_target_is_ptr_rung(uint16_t ptr_bits) OMNI_NOEXCEPT {                         // | || [B.1.1] FN_PRG  ||
  const unsigned int u = (unsigned int)ptr_bits;                                                                     // | || [B.1.1] PRG_U   ||
  return OMNI_TARGET_IS_RUNG_PTR_BITS(u);                                                                          // ==| || [B.1.1] PRG_RET ||
}                                                                                                                    // | || [B.1.1] END_PRG ||
/** @brief Return true iff arch_id sits within declared Floor 1 runtime arch bounds [0..6]. */                       // | || [B.1.1] DOC_ARC ||
OMNI_NODISCARD static inline bool omni_target_is_valid_arch(uint8_t arch_id) OMNI_NOEXCEPT {                         // | || [B.1.1] FN_ARC  ||
  return ((unsigned int)arch_id <= OMNI_ARCH_MAX);                                                                 // ==| || [B.1.1] ARC_RET ||
}                                                                                                                    // | || [B.1.1] END_ARC ||
/** @brief Return true iff arch_id lies in runtime [0..6] or 16-bit x86 boot survival [7]. */                        // | || [B.1.1] DOC_BAR ||
OMNI_NODISCARD static inline bool omni_target_is_boot_arch(uint8_t arch_id) OMNI_NOEXCEPT {                          // | || [B.1.1] FN_BAR  ||
  return ((unsigned int)arch_id <= OMNI_ARCH_BOOT_MAX);                                                            // ==| || [B.1.1] BAR_RET ||
}                                                                                                                    // | || [B.1.1] END_BAR ||
/** @brief Map numeric ARCH_ID [0..7] to canonical lowercase ASCII ISA name ("unknown" on OOB). */                   // | || [B.1.1] DOC_ANM ||
OMNI_NODISCARD static inline const char *omni_target_arch_name(uint8_t arch_id) OMNI_NOEXCEPT {                      // | || [B.1.1] FN_ANM  ||
  switch ((unsigned int)arch_id) {                                                                                   // | || [B.1.1] ANM_SW  ||
    case OMNI_ARCH_X86_64: return "x86_64";                                                                          // | || [B.1.1] ANM_X64 ||
    case OMNI_ARCH_AARCH64: return "aarch64";                                                                        // | || [B.1.1] ANM_A64 ||
    case OMNI_ARCH_RISCV64: return "riscv64";                                                                        // | || [B.1.1] ANM_R64 ||
    case OMNI_ARCH_X86_32: return "x86_32";                                                                          // | || [B.1.1] ANM_X32 ||
    case OMNI_ARCH_ARM32: return "arm32";                                                                            // | || [B.1.1] ANM_A32 ||
    case OMNI_ARCH_RISCV32: return "riscv32";                                                                        // | || [B.1.1] ANM_R32 ||
    case OMNI_ARCH_X86_16: return "x86_16";                                                                          // | || [B.1.1] ANM_X16 ||
    default: return "unknown";                                                                                     // ==| || [B.1.1] ANM_UNK ||
  }                                                                                                                  // | || [B.1.1] ANM_END ||
}                                                                                                                    // | || [B.1.1] END_ANM ||
/** @brief Return true iff cc sits within declared Floor 1 calling-convention bounds [0..7]. */                      // | || [B.1.1] DOC_CCV ||
OMNI_NODISCARD static inline bool omni_target_is_valid_callconv(uint8_t cc) OMNI_NOEXCEPT {                          // | || [B.1.1] FN_CCV  ||
  return ((unsigned int)cc <= OMNI_CALLCONV_MAX);                                                                  // ==| || [B.1.1] CCV_RET ||
}                                                                                                                    // | || [B.1.1] END_CCV ||
/** @brief Map numeric CALLCONV [0..7] to canonical ASCII ABI label ("unknown" on OOB). */                           // | || [B.1.1] DOC_CCN ||
OMNI_NODISCARD static inline const char *omni_target_callconv_name(uint8_t cc) OMNI_NOEXCEPT {                       // | || [B.1.1] FN_CCN  ||
  switch ((unsigned int)cc) {                                                                                        // | || [B.1.1] CCN_SW  ||
    case OMNI_CALLCONV_SYSV_AMD64: return "sysv_amd64";                                                              // | || [B.1.1] CCN_SV  ||
    case OMNI_CALLCONV_MS_EFIAPI: return "ms_efiapi";                                                                // | || [B.1.1] CCN_MS  ||
    case OMNI_CALLCONV_AAPCS64: return "aapcs64";                                                                    // | || [B.1.1] CCN_A64 ||
    case OMNI_CALLCONV_RISCV_LP64: return "riscv_lp64";                                                              // | || [B.1.1] CCN_R64 ||
    case OMNI_CALLCONV_X86_CDECL: return "x86_cdecl";                                                                // | || [B.1.1] CCN_X32 ||
    case OMNI_CALLCONV_AAPCS32: return "aapcs32";                                                                    // | || [B.1.1] CCN_A32 ||
    case OMNI_CALLCONV_RISCV_ILP32: return "riscv_ilp32";                                                            // | || [B.1.1] CCN_R32 ||
    default: return "unknown";                                                                                     // ==| || [B.1.1] CCN_UNK ||
  }                                                                                                                  // | || [B.1.1] CCN_END ||
}                                                                                                                    // | || [B.1.1] END_CCN ||
/** @brief Return true iff va_bits sits on a canonical VA width rung {32, 39, 48, 57}. */                            // | || [B.1.1] DOC_VAV ||
OMNI_NODISCARD static inline bool omni_target_is_va_rung(uint8_t va_bits) OMNI_NOEXCEPT {                            // | || [B.1.1] FN_VAV  ||
  const unsigned int u = (unsigned int)va_bits;                                                                      // | || [B.1.1] VAV_U   ||
  return OMNI_TARGET_IS_VA_RUNG(u);                                                                                // ==| || [B.1.1] VAV_RET ||
}                                                                                                                    // | || [B.1.1] END_VAV ||
/** @brief Return true iff plat_id sits within declared Floor 1 platform bounds [0..4]. */                           // | || [B.1.1] DOC_PLT ||
OMNI_NODISCARD static inline bool omni_target_is_valid_plat(uint8_t plat_id) OMNI_NOEXCEPT {                         // | || [B.1.1] FN_PLT  ||
  return ((unsigned int)plat_id <= OMNI_PLAT_MAX);                                                                 // ==| || [B.1.1] PLT_RET ||
}                                                                                                                    // | || [B.1.1] END_PLT ||
// || | ---[ B.1.2: O(1) Packed ISA Capability Mask & Dual-Rail Trit-Lane Queries ]------------------------------------ | || [B.1.2] ISACAPS ||
/** @brief Return packed active ISA capability bitmask (AVX2|AES|SHA in [0x00..0x07]). */                            // | || [B.1.2] DOC_CAP ||
OMNI_NODISCARD static inline uint8_t omni_target_isa_caps(void) OMNI_NOEXCEPT {                                      // | || [B.1.2] FN_CAP  ||
  return (uint8_t)OMNI_ISA_CAP_MASK;                                                                               // ==| || [B.1.2] CAP_RET ||
}                                                                                                                    // | || [B.1.2] END_CAP ||
/** @brief Return count of active host ISA capability bits via bits.h omni_popcount32 [0..3]. */                     // | || [B.1.2] DOC_CPC ||
OMNI_NODISCARD static inline uint8_t omni_target_isa_cap_count(void) OMNI_NOEXCEPT {                                 // | || [B.1.2] FN_CPC  ||
  return omni_popcount32((uint32_t)omni_target_isa_caps());                                                        // ==| || [B.1.2] CPC_RET ||
}                                                                                                                    // | || [B.1.2] END_CPC ||
/** @brief Return true iff non-empty valid cap_mask bits (subset of 0x07) are all active on host. */                 // | || [B.1.2] DOC_HCP ||
OMNI_NODISCARD static inline bool omni_target_has_isa_cap(uint8_t cap_mask) OMNI_NOEXCEPT {                          // | || [B.1.2] FN_HCP  ||
  const unsigned int req = (unsigned int)cap_mask;                                                                   // | || [B.1.2] HCP_REQ ||
  const unsigned int bad = req & ~((unsigned int)OMNI_ISA_CAP_ALL);                                                  // | || [B.1.2] HCP_BAD ||
  OMNI_THROW_IF((req == 0U) || (bad != 0U), false);                                                                  // | || [B.1.2] HCP_THW ||
  return ((((unsigned int)omni_target_isa_caps()) & req) == req);                                                  // ==| || [B.1.2] HCP_RET ||
}                                                                                                                    // | || [B.1.2] END_HCP ||
/** @brief Return packed 12-bit extended ISA capability bitmask in [0x0000..0x0FFF]. */                              // | || [B.1.2] DOC_ECP ||
OMNI_NODISCARD static inline uint16_t omni_target_isa_ext_caps(void) OMNI_NOEXCEPT {                                 // | || [B.1.2] FN_ECP  ||
  return (uint16_t)OMNI_ISA_EXT_CAP_MASK;                                                                          // ==| || [B.1.2] ECP_RET ||
}                                                                                                                    // | || [B.1.2] END_ECP ||
/** @brief Return count of active extended host ISA capability bits [0..12] via omni_popcount32. */                  // | || [B.1.2] DOC_ECC ||
OMNI_NODISCARD static inline uint8_t omni_target_isa_ext_cap_count(void) OMNI_NOEXCEPT {                             // | || [B.1.2] FN_ECC  ||
  return omni_popcount32((uint32_t)omni_target_isa_ext_caps());                                                    // ==| || [B.1.2] ECC_RET ||
}                                                                                                                    // | || [B.1.2] END_ECC ||
/** @brief Return true iff non-empty valid ext cap_mask bits (subset of 0x0FFF) are active. */                       // | || [B.1.2] DOC_HEC ||
OMNI_NODISCARD static inline bool omni_target_has_isa_ext_cap(uint16_t cap_mask) OMNI_NOEXCEPT {                     // | || [B.1.2] FN_HEC  ||
  const unsigned int req = (unsigned int)cap_mask;                                                                   // | || [B.1.2] HEC_REQ ||
  const unsigned int bad = req & ~((unsigned int)OMNI_ISA_EXT_CAP_ALL);                                              // | || [B.1.2] HEC_BAD ||
  OMNI_THROW_IF((req == 0U) || (bad != 0U), false);                                                                  // | || [B.1.2] HEC_THW ||
  return ((((unsigned int)omni_target_isa_ext_caps()) & req) == req);                                              // ==| || [B.1.2] HEC_RET ||
}                                                                                                                    // | || [B.1.2] END_HEC ||
/** @brief Map valid Floor 1 pointer rung {32, 64} to dual-rail trit lanes {16, 32}, else 0. */                      // | || [B.1.2] DOC_TLN ||
OMNI_NODISCARD static inline uint8_t                                                                                 // | || [B.1.2] RET_TLN ||
omni_target_trit_lanes_for_ptr(uint16_t ptr_bits) OMNI_NOEXCEPT {                                                    // | || [B.1.2] FN_TLN  ||
  const unsigned int u = (unsigned int)ptr_bits;                                                                     // | || [B.1.2] TLN_U   ||
  const uint8_t lanes = (uint8_t)OMNI_BITS_TO_TRITS(u);                                                              // | || [B.1.2] TLN_MAP ||
  return OMNI_CATCH_OR(omni_target_is_ptr_rung(ptr_bits), lanes, (uint8_t)0U);                                     // ==| || [B.1.2] TLN_RET ||
}                                                                                                                    // | || [B.1.2] END_TLN ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Target Policy Validator & Atomic Non-Mutating Resolver | Z=0 RESOLVE SURFACE ]--------------+ || [B.2] RESOLVE   ||
// || | DOC: WHAT - Validates 8B target policy cards (B.2.1) and resolves stack sinks atomically (B.2.2).               | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Separates 0/0xFF/0xFFFF poison (-2 HALT) from corridor misfires (-1 ROLLBACK) without mutating out. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 checks Rev 5, ptr rungs, arch corridor & unk policy; B.2.2 writes OMNI_RESTRICT sinks last.   | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Stack-Only 8B Target Policy Card Validator ]------------------------------------------------------- | || [B.2.1] VALID   ||
/** @brief Validate 8B target cfg card: +1 PROCEED, -1 ROLLBACK (skew/range), -2 HALT (poison). */                   // | || [B.2.1] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_target_status                                                             // | || [B.2.1] RET_VAL ||
omni_target_validate_cfg(const omnicode_target_cfg_t *cfg) OMNI_NOEXCEPT {                                           // | || [B.2.1] FN_VAL  ||
  bool healthy;                                                                                                      // | || [B.2.1] VAR_HL  ||
  bool denied_unk;                                                                                                   // | || [B.2.1] VAR_DU  ||
  OMNI_THROW_IF(cfg == OMNI_NULL, OMNI_TARGET_ROLLBACK);                                                             // | || [B.2.1] NUL_THW ||
  healthy = (cfg->version_tag != 0U) && (cfg->version_tag != OMNI_TARGET_VOID_REV32)                                 // | || [B.2.1] HL_1    ||
      && (cfg->ideal_ptr_bits != 0U) && (cfg->ideal_ptr_bits != OMNI_TARGET_VOID_U16)                                // | || [B.2.1] HL_2    ||
      && (cfg->arch_id != OMNI_TARGET_VOID_U8)                                                                       // | || [B.2.1] HL_3    ||
      && (cfg->allow_unknown_arch != OMNI_TARGET_VOID_U8);                                                           // | || [B.2.1] HL_4    ||
  OMNI_TRIPWIRE_GATE(healthy, OMNI_TARGET_HALT);                                                                     // | || [B.2.1] HLT_GT  ||
  denied_unk = (cfg->arch_id == (uint8_t)OMNI_ARCH_UNKNOWN)                                                          // | || [B.2.1] UNK_A   ||
      && (cfg->allow_unknown_arch == (uint8_t)OMNI_U_CONST(0));                                                      // | || [B.2.1] UNK_B   ||
  OMNI_THROW_IF(                                                                                                     // | || [B.2.1] BAD_OPN ||
      (cfg->version_tag != (uint32_t)OMNI_TARGET_INTERFACE_REV)                                                      // | || [B.2.1] REV_CHK ||
          || !omni_target_is_ptr_rung(cfg->ideal_ptr_bits)                                                           // | || [B.2.1] PRG_CHK ||
          || !omni_target_is_valid_arch(cfg->arch_id)                                                                // | || [B.2.1] ARC_CHK ||
          || (cfg->allow_unknown_arch > (uint8_t)OMNI_U_CONST(1)) || denied_unk,                                     // | || [B.2.1] FLG_CHK ||
      OMNI_TARGET_ROLLBACK);                                                                                         // | || [B.2.1] BAD_THW ||
  return OMNI_TARGET_PROCEED;                                                                                      // ==| || [B.2.1] OK_RET  ||
}                                                                                                                    // | || [B.2.1] END_VAL ||
// || | ---[ B.2.2: Validate-Before-Write Target Policy & Provenance Resolver ]---------------------------------------- | || [B.2.2] RESOLVE ||
/**
 * @brief Resolve Leaf 0 target policy card with explicit 2-bit caller provenance into sinks.
 * @param[in] raw_cfg Optional caller policy card (OMNI_NULL selects Block 2 fallback/config).
 * @param[in] caller_src Provenance tag (0..3) stamped verbatim when raw_cfg is non-NULL.
 * @param[out] out_cfg Non-null, non-aliasing sink written ONLY after validation clears.
 * @param[out] out_src Optional non-aliasing sink for 2-bit provenance (0..3).
 * @return PROCEED (+1) known ISA & ideal ptr, AWAIT (0) fallback/32b/allowed unk, -1, or -2.
 */                                                                                                                  // | || [B.2.2] DOC_RSF ||
OMNI_NODISCARD static inline enum omnicode_target_status omni_target_resolve_cfg_from(                               // | || [B.2.2] FN_RF1  ||
    const omnicode_target_cfg_t *raw_cfg,                                                                            // | || [B.2.2] PF_RAW  ||
    omnicode_target_source_t caller_src,                                                                             // | || [B.2.2] PF_CSR  ||
    omnicode_target_cfg_t *OMNI_RESTRICT out_cfg,                                                                    // | || [B.2.2] PF_OUT  ||
    omnicode_target_source_t *OMNI_RESTRICT out_src                                                                  // | || [B.2.2] PF_SRC  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FNF_BDY ||
  const omnicode_target_cfg_t def_cfg = OMNI_TARGET_DEFAULT_CFG;                                                     // | || [B.2.2] DEF_CFG ||
  const bool injected = (OMNI_TARGET_CFG_INJECTED > 0);                                                              // | || [B.2.2] INJ_FLG ||
  enum omnicode_target_status v_st;                                                                                  // | || [B.2.2] VAR_VST ||
  bool known_isa;                                                                                                    // | || [B.2.2] VAR_KIS ||
  bool ideal_p;                                                                                                      // | || [B.2.2] VAR_IP  ||
  if ((out_cfg == OMNI_NULL) || !omni_target_source_is_valid(caller_src)) {                                          // | || [B.2.2] SINK_IF ||
    OMNI_TRIPWIRE_GATE(                                                                                              // | || [B.2.2] SNK_W1  ||
        (raw_cfg == OMNI_NULL) || (omni_target_validate_cfg(raw_cfg) != OMNI_TARGET_HALT),                           // | || [B.2.2] SNK_W2  ||
        OMNI_TARGET_HALT);                                                                                           // | || [B.2.2] SNK_W3  ||
    return OMNI_TARGET_ROLLBACK;                                                                                     // | || [B.2.2] SINK_RB ||
  }                                                                                                                  // | || [B.2.2] SINK_EN ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.2.2] FLB_IF  ||
    v_st = omni_target_validate_cfg(&def_cfg);                                                                       // | || [B.2.2] FLB_VAL ||
    OMNI_TRIPWIRE_GATE(v_st != OMNI_TARGET_HALT, OMNI_TARGET_HALT);                                                  // | || [B.2.2] FLB_HLT ||
    OMNI_THROW_IF(v_st != OMNI_TARGET_PROCEED, v_st);                                                                // | || [B.2.2] FLB_THW ||
    *out_cfg = def_cfg;                                                                                              // | || [B.2.2] FLB_WR  ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [B.2.2] FLB_SR1 ||
      *out_src = OMNI_CATCH_OR(injected, OMNI_TARGET_SRC_CONFIG, OMNI_TARGET_SRC_FALLBACK);                          // | || [B.2.2] FLB_SR2 ||
    }                                                                                                                // | || [B.2.2] FLB_SR3 ||
    return OMNI_TARGET_AWAIT;                                                                                      // ==| || [B.2.2] FLB_AWT ||
  }                                                                                                                  // | || [B.2.2] FLB_EN  ||
  v_st = omni_target_validate_cfg(raw_cfg);                                                                          // | || [B.2.2] RUN_VAL ||
  OMNI_TRIPWIRE_GATE(v_st != OMNI_TARGET_HALT, OMNI_TARGET_HALT);                                                    // | || [B.2.2] VAL_HLT ||
  OMNI_THROW_IF(v_st != OMNI_TARGET_PROCEED, v_st);                                                                  // | || [B.2.2] VAL_THW ||
  {                                                                                                                  // | || [B.2.2] EFF_BLK ||
    const omnicode_target_source_t eff_src = OMNI_CATCH_OR(                                                          // | || [B.2.2] EFF_1   ||
        caller_src == OMNI_TARGET_SRC_FALLBACK, OMNI_TARGET_SRC_DATA, caller_src);                                   // | || [B.2.2] EFF_2   ||
    *out_cfg = *raw_cfg;                                                                                             // | || [B.2.2] WRT_CFG ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [B.2.2] SRC_IF  ||
      *out_src = eff_src;                                                                                            // | || [B.2.2] SRC_DAT ||
    }                                                                                                                // | || [B.2.2] SRC_EN  ||
    known_isa = (raw_cfg->arch_id != (uint8_t)OMNI_ARCH_UNKNOWN);                                                    // | || [B.2.2] CHK_KIS ||
    ideal_p = ((uint16_t)OMNI_PTR_BITS >= raw_cfg->ideal_ptr_bits)                                                   // | || [B.2.2] CHK_IP1 ||
        && (raw_cfg->ideal_ptr_bits >= (uint16_t)OMNI_TARGET_IDEAL_PTR_BITS)                                         // | || [B.2.2] CHK_IP2 ||
        && !omni_target_source_has_config(eff_src);                                                                  // | || [B.2.2] CHK_CFG ||
    OMNI_CLEAR_IF(known_isa && ideal_p, OMNI_TARGET_PROCEED);                                                        // | || [B.2.2] CLR_OUT ||
  }                                                                                                                  // | || [B.2.2] EFF_END ||
  return OMNI_TARGET_AWAIT;                                                                                        // ==| || [B.2.2] T4_AWT  ||
}                                                                                                                    // | || [B.2.2] END_RSF ||
/**
 * @brief Resolve Leaf 0 target policy card and provenance atomically into stack sinks.
 * @param[in] raw_cfg Optional caller policy card (OMNI_NULL selects Block 2 host fallback card).
 * @param[out] out_cfg Non-null, non-aliasing sink written ONLY after validation clears.
 * @param[out] out_src Optional non-aliasing sink for fallback/config/data provenance.
 * @return PROCEED (+1) known ISA & ideal ptr, AWAIT (0) fallback/32b/allowed unk, -1, or -2.
 */                                                                                                                  // | || [B.2.2] DOC_RES ||
OMNI_NODISCARD static inline enum omnicode_target_status omni_target_resolve_cfg(                                    // | || [B.2.2] FN_RES1 ||
    const omnicode_target_cfg_t *raw_cfg,                                                                            // | || [B.2.2] P_RAW   ||
    omnicode_target_cfg_t *OMNI_RESTRICT out_cfg,                                                                    // | || [B.2.2] P_OUT   ||
    omnicode_target_source_t *OMNI_RESTRICT out_src                                                                  // | || [B.2.2] P_SRC   ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_BODY ||
  return omni_target_resolve_cfg_from(raw_cfg, OMNI_TARGET_SRC_DATA, out_cfg, out_src);                            // ==| || [B.2.2] RES_DL  ||
}                                                                                                                    // | || [B.2.2] END_RES ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Monotone T4 Meet, Pointer/Host-Tuple Evaluators & Protocol Selector | Z=0 DISPATCH ]----------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Exposes monotone t4_meet, ptr/host-tuple T4 evaluators & pure stack-only protocol_status selector.  | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Covers all 4 T4 states (+1/0/-1/-2) so every misfire or void sentinel is caught instead of binary.  | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 composes B.1 classifiers & B.2 resolver into pure header-only gates for Block 4..Floor 7.     | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: T4 Meet Semilattice, Pointer/Tuple Evaluators & Pure Protocol Selector ]--------------------------- | || [B.3.1] SELECT  ||
/** @brief Combine two T4 target states via meet-semilattice (-2 < -1 < 0 < +1). */                                  // | || [B.3.1] DOC_MET ||
OMNI_NODISCARD static inline enum omnicode_target_status                                                             // | || [B.3.1] RET_MET ||
omni_target_t4_meet(enum omnicode_target_status a, enum omnicode_target_status b) OMNI_NOEXCEPT {                    // | || [B.3.1] FN_MET  ||
  if (((int)a <= (int)OMNI_TARGET_HALT) || ((int)b <= (int)OMNI_TARGET_HALT)) {                                      // | || [B.3.1] MT_HLT  ||
    return OMNI_TARGET_HALT;                                                                                         // | || [B.3.1] MT_RH   ||
  }                                                                                                                  // | || [B.3.1] MT_EH   ||
  if (((int)a == (int)OMNI_TARGET_ROLLBACK) || ((int)b == (int)OMNI_TARGET_ROLLBACK)) {                              // | || [B.3.1] MT_RBK  ||
    return OMNI_TARGET_ROLLBACK;                                                                                     // | || [B.3.1] MT_RR   ||
  }                                                                                                                  // | || [B.3.1] MT_ER   ||
  if (((int)a == (int)OMNI_TARGET_AWAIT) || ((int)b == (int)OMNI_TARGET_AWAIT)) {                                    // | || [B.3.1] MT_AWT  ||
    return OMNI_TARGET_AWAIT;                                                                                        // | || [B.3.1] MT_RA   ||
  }                                                                                                                  // | || [B.3.1] MT_EA   ||
  return OMNI_TARGET_PROCEED;                                                                                      // ==| || [B.3.1] MET_MIN ||
}                                                                                                                    // | || [B.3.1] END_MET ||
/** @brief Classify ptr_bits: +1 ideal 64b, 0 32b step-down, -1 bad rung, -2 (0/0xFF/0xFFFF). */                     // | || [B.3.1] DOC_EVL ||
OMNI_NODISCARD static inline enum omnicode_target_status                                                             // | || [B.3.1] RET_EVL ||
omni_target_eval_ptr_bits(uint16_t ptr_bits) OMNI_NOEXCEPT {                                                         // | || [B.3.1] FN_EVL  ||
  const bool healthy = (ptr_bits != 0U) && (ptr_bits != (uint16_t)OMNI_TARGET_VOID_U8)                               // | || [B.3.1] EVL_HL1 ||
      && (ptr_bits != OMNI_TARGET_VOID_U16);                                                                         // | || [B.3.1] EVL_HL2 ||
  OMNI_TRIPWIRE_GATE(healthy, OMNI_TARGET_HALT);                                                                     // | || [B.3.1] EVL_HLT ||
  OMNI_THROW_IF(!omni_target_is_ptr_rung(ptr_bits), OMNI_TARGET_ROLLBACK);                                           // | || [B.3.1] EVL_THW ||
  OMNI_CLEAR_IF(ptr_bits >= (uint16_t)OMNI_TARGET_IDEAL_PTR_BITS, OMNI_TARGET_PROCEED);                              // | || [B.3.1] EVL_CLR ||
  return OMNI_TARGET_AWAIT;                                                                                        // ==| || [B.3.1] EVL_AWT ||
}                                                                                                                    // | || [B.3.1] END_EVL ||
/**
 * @brief Classify host tuple (arch, plat, ptr_bits, allow_unk) across full quad-state T4 lattice.
 * @param[in] arch_id Candidate architecture identifier in [0..6].
 * @param[in] plat_id Candidate platform identifier in [0..4].
 * @param[in] ptr_bits Candidate pointer bit width in {32, 64}.
 * @param[in] allow_unknown_arch Policy permit flag for ARCH_UNKNOWN in [0..1].
 * @return +1 PROCEED, 0 AWAIT (32b or allowed unk), -1 ROLLBACK (corridor/denied), or -2 HALT.
 */                                                                                                                  // | || [B.3.1] DOC_TUP ||
OMNI_NODISCARD static inline enum omnicode_target_status omni_target_eval_host_tuple(                                // | || [B.3.1] FN_TUP  ||
    uint8_t arch_id, uint8_t plat_id, uint16_t ptr_bits, uint8_t allow_unknown_arch                                  // | || [B.3.1] TUP_ARG ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] TUP_OPN ||
  const bool clean_ids = (arch_id != OMNI_TARGET_VOID_U8) && (plat_id != OMNI_TARGET_VOID_U8)                        // | || [B.3.1] TUP_CL1 ||
      && (allow_unknown_arch != OMNI_TARGET_VOID_U8);                                                                // | || [B.3.1] TUP_CL2 ||
  const enum omnicode_target_status ptr_st = omni_target_eval_ptr_bits(ptr_bits);                                    // | || [B.3.1] TUP_PST ||
  enum omnicode_target_status isa_st;                                                                                // | || [B.3.1] TUP_IST ||
  bool denied_unk;                                                                                                   // | || [B.3.1] TUP_DU  ||
  OMNI_TRIPWIRE_GATE(clean_ids && (ptr_st != OMNI_TARGET_HALT), OMNI_TARGET_HALT);                                   // | || [B.3.1] TUP_HLT ||
  denied_unk = (arch_id == (uint8_t)OMNI_ARCH_UNKNOWN)                                                               // | || [B.3.1] TUP_DU1 ||
      && (allow_unknown_arch == (uint8_t)OMNI_U_CONST(0));                                                           // | || [B.3.1] TUP_DU2 ||
  OMNI_THROW_IF(                                                                                                     // | || [B.3.1] TUP_TH1 ||
      !omni_target_is_valid_arch(arch_id) || !omni_target_is_valid_plat(plat_id)                                     // | || [B.3.1] TUP_TH2 ||
          || (allow_unknown_arch > (uint8_t)OMNI_U_CONST(1)) || denied_unk                                           // | || [B.3.1] TUP_TH3 ||
          || (ptr_st == OMNI_TARGET_ROLLBACK),                                                                       // | || [B.3.1] TUP_TH4 ||
      OMNI_TARGET_ROLLBACK);                                                                                         // | || [B.3.1] TUP_TH5 ||
  isa_st = OMNI_CATCH_OR(                                                                                            // | || [B.3.1] TUP_IS1 ||
      arch_id != (uint8_t)OMNI_ARCH_UNKNOWN, OMNI_TARGET_PROCEED, OMNI_TARGET_AWAIT);                                // | || [B.3.1] TUP_IS2 ||
  return omni_target_t4_meet(isa_st, ptr_st);                                                                      // ==| || [B.3.1] TUP_RET ||
}                                                                                                                    // | || [B.3.1] END_TUP ||
/** @brief Evaluate pure quad-state T4 target status (+1/0/-1/-2) over optional policy cfg card. */                  // | || [B.3.1] DOC_PRO ||
OMNI_NODISCARD static inline enum omnicode_target_status                                                             // | || [B.3.1] RET_PRO ||
omni_target_protocol_status(const omnicode_target_cfg_t *cfg) OMNI_NOEXCEPT {                                        // | || [B.3.1] FN_PRO  ||
  omnicode_target_cfg_t resolved;                                                                                    // | || [B.3.1] CFG_LOC ||
  omnicode_target_source_t src;                                                                                      // | || [B.3.1] SRC_LOC ||
  return omni_target_resolve_cfg(cfg, &resolved, &src);                                                            // ==| || [B.3.1] COMPOSE ||
}                                                                                                                    // | || [B.3.1] END_PRO ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Turns raw CPU, OS, pointer, and SIMD/crypto detections into clear four-state checks    : || [B.4] HUMAN     ||
// ||   :   that reject poison or bad inputs before any caller memory is touched.                                       : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure Y-Space lowering host/ISA/cap predicates, atomic OMNI_RESTRICT     : || [B.4] ENGINE    ||
// ||   :   target policy resolution, monotone t4_meet & 4-state pointer/host-tuple gates cleanly atop prelude.h (0xFF).: || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | archetype=operational | subsystems=3 | zero_heap=true | omni_null=true        : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Target 4x4 State Bench    | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Target 4x4 State Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-+ || [A.0] QA_INDEX  ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 0 T4 bench (domain=chassis | subsystems=3).  | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   Always Pass   : 9 OMNI_STATIC_ASSERT pins & sec1_always_pass (+1/0/-1/NULL intake gate).  | || [A.0] ITEM_1    ||
// || | - [A.2]    [VALIDATE] Never Fail    : Fault-inversion (-1 rollback vs -2 halt), atomic sinks & self_audit().    | || [A.0] ITEM_2    ||
// || | - [A.3]    [TRIAD]    Live Relations: OMNI_TRIPWIRE & triad_gate check target provenance & ptr (+1/0/-1/-2).    | || [A.0] ITEM_3    ||
// || | - [A.4]    [EMERGE]   1-Layer Up    : Trit-lane, ISA cap, host-tuple, t4_meet, probe/chassis seams & DAR_MAP.   | || [A.0] ITEM_4    ||
// || | - [A.5]    [PROOF]    Proof Sheet   : CPI-<->-SI transducers, macro_clarity(), audit_verdict() & Proof Sheet.   | || [A.0] ITEM_5    ||
// || | - [A.6]    [WHY]      WHY/Contract  : Z=-1 dual WHY & honest 22-key @audit_contract (`AUDIT --> CLOSING`).      | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static ABI, Floor 0 Seal & Twin-Rail Pins) | Z=0 ALWAYS_PASS ]-------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 9 zero-cost OMNI_STATIC_ASSERT calipers + sec1_always_pass() over O.3..O.4 pins & 0xFF seal.  | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Any broken Rev 5, Floor 0 seal, ptr width, polarity, or POD padding halts at compile time or t0.    | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 lowers across C99..C23 & C++11..23; A.1.2 checks prelude readiness, names, caps & host tuple. | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (9 static pins + Floor 0 0xFF seal + known 64b ISA) | 0=AWAIT (injected or 32b/unk)     | || [A.1] T4_COND1  ||
// || | T4_COND A.1+ -1=ROLLBACK (string/flag/ISA corridor skew) | NULL=HALT (Floor 0 0xFF unready, Rev 5 or ptr break) | || [A.1] T4_COND2  ||
// || | ---[ A.1.1: Nine Compile-Time Rev 5, Floor 0 Seal, ISA/Ptr/Polarity, POD & Twin-Rail Lattice Calipers ]-------- | || [A.1.1] PINS    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] REV_OPN ||
    (OMNI_TARGET_INTERFACE_REV == OMNI_U_CONST(5))                                                                   // | || [A.1.1] REV_A   ||
        && (OMNI_CHASSIS_INTERFACE_REV == OMNI_U_CONST(5)),                                                          // | || [A.1.1] REV_B   ||
    chassis_target_rev5_pin, "Floor 1 Leaf 0 target ABI revision must stay pinned to Rev 5"                          // | || [A.1.1] REV_MSG ||
);                                                                                                                 // ==| || [A.1.1] REV_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] PRE_OPN ||
    (OMNI_PRELUDE_SEALED == OMNI_U_CONST(1))                                                                         // | || [A.1.1] PRE_A   ||
        && (OMNI_PRELUDE_ACTIVE_MASK == OMNI_TARGET_UPSTREAM_PRELUDE_MASK),                                          // | || [A.1.1] PRE_B   ||
    chassis_target_prelude_seal_pin, "Floor 0 prelude.h must mount full 0xFF sealed frontier"                        // | || [A.1.1] PRE_MSG ||
);                                                                                                                 // ==| || [A.1.1] PRE_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] ID_OPN  ||
    (OMNI_ARCH_ID <= OMNI_ARCH_MAX) && (OMNI_PLAT_ID <= OMNI_PLAT_MAX)                                               // | || [A.1.1] ID_A    ||
        && (OMNI_ARCH_BOOT_MAX == OMNI_ARCH_X86_16) && (OMNI_HOST_CALLCONV <= OMNI_CALLCONV_MAX)                     // | || [A.1.1] ID_AB   ||
        && OMNI_TARGET_IS_VA_RUNG(OMNI_HOST_VA_BITS) && (OMNI_ISA_CAP_MASK <= OMNI_ISA_CAP_ALL)                      // | || [A.1.1] ID_B    ||
        && (OMNI_ISA_CAP_ALL == OMNI_BITS_MASK_U32(OMNI_TARGET_AXIOM_CAP_BITS))                                      // | || [A.1.1] ID_C    ||
        && ((OMNI_ISA_EXT_CAP_MASK & OMNI_ISA_CAP_ALL) == OMNI_ISA_CAP_MASK)                                         // | || [A.1.1] ID_D    ||
        && (OMNI_ISA_EXT_CAP_MASK <= OMNI_ISA_EXT_CAP_ALL),                                                          // | || [A.1.1] ID_E    ||
    chassis_target_id_corridor_pin, "ARCH/PLAT/CC/VA and 3b/12b ISA cap masks must stay bounded"                     // | || [A.1.1] ID_MSG  ||
);                                                                                                                 // ==| || [A.1.1] ID_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] PTR_OPN ||
    OMNI_TARGET_IS_RUNG_PTR_BITS(OMNI_PTR_BITS) && OMNI_IS_POW2_U64(OMNI_PTR_BITS)                                   // | || [A.1.1] PTR_A   ||
        && ((sizeof(void *) * OMNI_PRELUDE_BYTE_BITS) == OMNI_PTR_BITS),                                             // | || [A.1.1] PTR_B   ||
    chassis_target_ptr_bits_pin, "OMNI_PTR_BITS must be 32/64 and match sizeof(void *) * 8"                          // | || [A.1.1] PTR_MSG ||
);                                                                                                                 // ==| || [A.1.1] PTR_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] HTR_OPN ||
    (OMNI_CHASSIS_HOST_BITS == OMNI_PTR_BITS)                                                                        // | || [A.1.1] HTR_A   ||
        && (OMNI_BITS_TO_TRITS(OMNI_CHASSIS_HOST_BITS) == OMNI_CHASSIS_HOST_TRITS),                                  // | || [A.1.1] HTR_B   ||
    chassis_target_host_trit_pin, "CHASSIS_HOST_BITS and 2:1 HOST_TRITS must match PTR_BITS"                         // | || [A.1.1] HTR_MSG ||
);                                                                                                                 // ==| || [A.1.1] HTR_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] POL_OPN ||
    (OMNI_HOSTED <= OMNI_U_CONST(1)) && (OMNI_TARGET_IS_FREESTANDING <= OMNI_U_CONST(1))                             // | || [A.1.1] POL_A   ||
        && ((OMNI_HOSTED + OMNI_TARGET_IS_FREESTANDING) == OMNI_U_CONST(1))                                          // | || [A.1.1] POL_B   ||
        && (OMNI_ENDIAN_LITTLE <= OMNI_U_CONST(1)),                                                                  // | || [A.1.1] POL_C   ||
    chassis_target_polarity_pin, "Hosted/freestanding flags must strictly invert & endian <= 1"                      // | || [A.1.1] POL_MSG ||
);                                                                                                                 // ==| || [A.1.1] POL_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] POD_OPN ||
    (sizeof(omnicode_target_cfg_t) == OMNI_TARGET_CFG_BYTES)                                                         // | || [A.1.1] POD_A   ||
        && (sizeof(omnicode_target_flight_card_t) == OMNI_TARGET_FLIGHT_CARD_BYTES),                                 // | || [A.1.1] POD_B   ||
    chassis_target_pod_sizes_pin, "Target cfg (8B) and Flight Card (20B) must carry zero pad"                        // | || [A.1.1] POD_MSG ||
);                                                                                                                 // ==| || [A.1.1] POD_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SI_OPN  ||
    (OMNI_TARGET_HALT == -2) && (OMNI_TARGET_ROLLBACK == -1)                                                         // | || [A.1.1] SI_NEG  ||
        && (OMNI_TARGET_AWAIT == 0) && (OMNI_TARGET_PROCEED == 1)                                                    // | || [A.1.1] SI_POS  ||
        && (OMNI_TARGET_SRC_FALLBACK == 0) && (OMNI_TARGET_SRC_CONFIG == 1)                                          // | || [A.1.1] SI_SR0  ||
        && (OMNI_TARGET_SRC_DATA == 2) && (OMNI_TARGET_SRC_CONFIG_DATA == 3),                                        // | || [A.1.1] SI_SR1  ||
    chassis_target_si_lattice_pin,                                                                                   // | || [A.1.1] SI_ID   ||
    "-SI T4 lattice (-2..+1) and 2-bit provenance (0..3) must stay pinned"                                           // | || [A.1.1] SI_MSG  ||
);                                                                                                                 // ==| || [A.1.1] SI_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] CPI_OPN ||
    (OMNI_TARGET_CPI_TRIP == -2) && (OMNI_TARGET_CPI_THROW == -1)                                                    // | || [A.1.1] CPI_NEG ||
        && (OMNI_TARGET_CPI_CATCH == 0) && (OMNI_TARGET_CPI_CLEAR == 1),                                             // | || [A.1.1] CPI_POS ||
    chassis_target_cpi_lattice_pin, "CPI- quad lattice order (-2 < -1 < 0 < +1) must stay pinned"                    // | || [A.1.1] CPI_MSG ||
);                                                                                                                 // ==| || [A.1.1] CPI_PIN ||
// || | ---[ A.1.2: Section 1 Always-Pass Intake & Upstream Floor 0 Seal Evaluator ]----------------------------------- | || [A.1.2] SEC1_EV ||
/** @brief Check Section 1 Leaf 0 health, Floor 0 0xFF seal & host pins. @return T4 status. */                       // | || [A.1.2] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_target_status                                                             // | || [A.1.2] RET_S1  ||
omni_target_sec1_always_pass(bool allow_injected_proceed) OMNI_NOEXCEPT {                                            // | || [A.1.2] FN_S1   ||
  const uint32_t rev = (uint32_t)OMNI_CHASSIS_INTERFACE_REV;                                                         // | || [A.1.2] S1_REV  ||
  const uint32_t pre_seal = (uint32_t)OMNI_PRELUDE_SEALED;                                                           // | || [A.1.2] S1_PSL  ||
  const uint32_t pre_mask = (uint32_t)OMNI_PRELUDE_ACTIVE_MASK;                                                      // | || [A.1.2] S1_PMK  ||
  const bool injected = (OMNI_TARGET_CFG_INJECTED > 0);                                                              // | || [A.1.2] S1_INJ  ||
  const uint8_t h_trits = omni_target_trit_lanes_for_ptr((uint16_t)OMNI_PTR_BITS);                                   // | || [A.1.2] S1_HTR  ||
  const bool host_ok = ((sizeof(void *) * (size_t)OMNI_PRELUDE_BYTE_BITS) == (size_t)OMNI_PTR_BITS)                  // | || [A.1.2] S1_HP   ||
      && (h_trits == (uint8_t)OMNI_CHASSIS_HOST_TRITS);                                                              // | || [A.1.2] S1_HT   ||
  const bool base_ok = (pre_seal != 0U) && (pre_mask == (uint32_t)OMNI_TARGET_UPSTREAM_PRELUDE_MASK)                 // | || [A.1.2] S1_BS1  ||
      && (rev == (uint32_t)OMNI_TARGET_AXIOM_REV) && host_ok;                                                        // | || [A.1.2] S1_BS2B ||
  const bool fs_ok = (omni_chassis_target_is_hosted() == (OMNI_TARGET_IS_FREESTANDING == 0U));                       // | || [A.1.2] S1_FS   ||
  const bool is_64 = (OMNI_PTR_BITS == OMNI_TARGET_PTR_ABS_MAX);                                                     // | || [A.1.2] S1_I64  ||
  const bool b64_ok = (omni_chassis_target_is_64bit() == is_64);                                                     // | || [A.1.2] S1_B64  ||
  const bool names_ok = (OMNI_ARCH_NAME[0] != '\0') && (OMNI_PLAT_NAME[0] != '\0');                                  // | || [A.1.2] S1_NM   ||
  const bool caps_ok = (omni_target_isa_caps() <= (uint8_t)OMNI_ISA_CAP_ALL)                                         // | || [A.1.2] S1_CP1  ||
      && (OMNI_ENDIAN_LITTLE <= OMNI_U_CONST(1));                                                                    // | || [A.1.2] S1_CP2  ||
  const enum omnicode_target_status tup_st = omni_target_eval_host_tuple(                                            // | || [A.1.2] S1_TP1  ||
      (uint8_t)OMNI_ARCH_ID, (uint8_t)OMNI_PLAT_ID,                                                                  // | || [A.1.2] S1_TP2  ||
      (uint16_t)OMNI_PTR_BITS, (uint8_t)OMNI_TARGET_ALLOW_UNKNOWN_ARCH);                                             // | || [A.1.2] S1_TP3  ||
  OMNI_TRIPWIRE_GATE(base_ok && (tup_st != OMNI_TARGET_HALT), OMNI_TARGET_HALT);                                     // | || [A.1.2] S1_HLT  ||
  OMNI_THROW_IF(                                                                                                     // | || [A.1.2] S1_RB1  ||
      !fs_ok || !b64_ok || !names_ok || !caps_ok || (tup_st == OMNI_TARGET_ROLLBACK),                                // | || [A.1.2] S1_RB2  ||
      OMNI_TARGET_ROLLBACK);                                                                                         // | || [A.1.2] S1_RB3  ||
  OMNI_CLEAR_IF((tup_st == OMNI_TARGET_PROCEED) && (!injected || allow_injected_proceed),                            // | || [A.1.2] S1_CL1  ||
      OMNI_TARGET_PROCEED);                                                                                          // | || [A.1.2] S1_CL2  ||
  return OMNI_TARGET_AWAIT;                                                                                        // ==| || [A.1.2] S1_AWT  ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Fault Inversion, Atomic Sinks & Policy Traps) | Z=0 NEVER_FAIL ]----+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Injects void/poison (-2), corridor/denied-unk (-1) & step-down/fallback (0) + proves sink canaries. | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves Block 3 isolates HALT, ROLLBACK & AWAIT without ever mutating caller stack memory on fault.  | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 runs stack-only sec2_never_fail(), T4 self_audit() & legacy omni_chassis_target_self_audit(). | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (HALT==-2, ROLLBACK==-1, AWAIT==0 & sinks clean) | 0=AWAIT (step-down/fallback hold)    | || [A.2] T4_COND1  ||
// || | T4_COND A.2+ -1=ROLLBACK (fault class skew) | NULL=HALT (void/poison trap passed >=0 or mutated stack sink)     | || [A.2] T4_COND2  ||
// || | ---[ A.2.1: Stack-Only Fault Inversion, Atomic Sink Guard & Legacy Self-Audit Bridge ]------------------------- | || [A.2.1] AUDIT   ||
/** @brief Probe -2 HALT, -1 ROLLBACK & 0 AWAIT traps plus atomic sink guard. @return T4 status. */                  // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_target_status                                                             // | || [A.2.1] RET_S2  ||
omni_target_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                    // | || [A.2.1] FN_S2   ||
  const omnicode_target_cfg_t seed = OMNI_TARGET_DEFAULT_CFG;                                                        // | || [A.2.1] SEED    ||
  const uint32_t rev5 = (uint32_t)OMNI_TARGET_AXIOM_REV;                                                             // | || [A.2.1] REV5    ||
  const uint16_t p32 = (uint16_t)OMNI_TARGET_PTR_ABS_MIN;                                                            // | || [A.2.1] P32     ||
  const uint16_t p64 = (uint16_t)OMNI_TARGET_PTR_ABS_MAX;                                                            // | || [A.2.1] P64     ||
  const uint8_t x64 = (uint8_t)OMNI_ARCH_X86_64;                                                                     // | || [A.2.1] X64     ||
  const uint8_t unk = (uint8_t)OMNI_ARCH_UNKNOWN;                                                                    // | || [A.2.1] UNK     ||
  const enum omnicode_target_status exp_32 = OMNI_CATCH_OR(                                                          // | || [A.2.1] E32_1   ||
      (uint16_t)OMNI_TARGET_IDEAL_PTR_BITS > p32, OMNI_TARGET_AWAIT, OMNI_TARGET_PROCEED);                           // | || [A.2.1] E32_2   ||
  omnicode_target_cfg_t guard_cfg = seed;                                                                            // | || [A.2.1] GRD_CF  ||
  omnicode_target_cfg_t tmp_cfg = seed;                                                                              // | || [A.2.1] TMP_CF  ||
  omnicode_target_source_t guard_src = OMNI_TARGET_SRC_DATA;                                                         // | || [A.2.1] GRD_SR  ||
  omnicode_target_cfg_t zero_void;                                                                                   // | || [A.2.1] ZV_DCL  ||
  omnicode_target_cfg_t psn_rev;                                                                                     // | || [A.2.1] PR_DCL  ||
  omnicode_target_cfg_t psn_ptr;                                                                                     // | || [A.2.1] PP_DCL  ||
  omnicode_target_cfg_t psn_arc;                                                                                     // | || [A.2.1] PA_DCL  ||
  omnicode_target_cfg_t psn_unk;                                                                                     // | || [A.2.1] PU_DCL  ||
  omnicode_target_cfg_t stale_cfg;                                                                                   // | || [A.2.1] ST_DCL  ||
  omnicode_target_cfg_t sub_ptr;                                                                                     // | || [A.2.1] SP_DCL  ||
  omnicode_target_cfg_t bad_ptr;                                                                                     // | || [A.2.1] BP_DCL  ||
  omnicode_target_cfg_t over_ptr;                                                                                    // | || [A.2.1] OP_DCL  ||
  omnicode_target_cfg_t bad_arc;                                                                                     // | || [A.2.1] BA_DCL  ||
  omnicode_target_cfg_t bad_flg;                                                                                     // | || [A.2.1] BF_DCL  ||
  omnicode_target_cfg_t deny_unk;                                                                                    // | || [A.2.1] DU_DCL  ||
  omnicode_target_cfg_t step32;                                                                                      // | || [A.2.1] S32_DC  ||
  omnicode_target_cfg_t allow_unk;                                                                                   // | || [A.2.1] AU_DCL  ||
  enum omnicode_target_status h1;                                                                                    // | || [A.2.1] H1_VAR  ||
  enum omnicode_target_status h2;                                                                                    // | || [A.2.1] H2_VAR  ||
  enum omnicode_target_status h3;                                                                                    // | || [A.2.1] H3_VAR  ||
  enum omnicode_target_status h4;                                                                                    // | || [A.2.1] H4_VAR  ||
  enum omnicode_target_status h5;                                                                                    // | || [A.2.1] H5_VAR  ||
  bool rbk_a;                                                                                                        // | || [A.2.1] RBK_A   ||
  bool rbk_b;                                                                                                        // | || [A.2.1] RBK_B   ||
  bool awt_ok;                                                                                                       // | || [A.2.1] AWT_OK  ||
  bool sink_ok;                                                                                                      // | || [A.2.1] SNK_OK  ||
  zero_void.version_tag = 0U; zero_void.ideal_ptr_bits = 0U;                                                         // | || [A.2.1] ZV_1    ||
  zero_void.arch_id = 0U; zero_void.allow_unknown_arch = 0U;                                                         // | || [A.2.1] ZV_2    ||
  psn_rev.version_tag = OMNI_TARGET_VOID_REV32; psn_rev.ideal_ptr_bits = p64;                                        // | || [A.2.1] PR_1    ||
  psn_rev.arch_id = x64; psn_rev.allow_unknown_arch = 0U;                                                            // | || [A.2.1] PR_2    ||
  psn_ptr.version_tag = rev5; psn_ptr.ideal_ptr_bits = OMNI_TARGET_VOID_U16;                                         // | || [A.2.1] PP_1    ||
  psn_ptr.arch_id = x64; psn_ptr.allow_unknown_arch = 0U;                                                            // | || [A.2.1] PP_2    ||
  psn_arc.version_tag = rev5; psn_arc.ideal_ptr_bits = p64;                                                          // | || [A.2.1] PA_1    ||
  psn_arc.arch_id = OMNI_TARGET_VOID_U8; psn_arc.allow_unknown_arch = 0U;                                            // | || [A.2.1] PA_2    ||
  psn_unk.version_tag = rev5; psn_unk.ideal_ptr_bits = p64;                                                          // | || [A.2.1] PU_1    ||
  psn_unk.arch_id = x64; psn_unk.allow_unknown_arch = OMNI_TARGET_VOID_U8;                                           // | || [A.2.1] PU_2    ||
  stale_cfg.version_tag = OMNI_TARGET_STALE_REV4; stale_cfg.ideal_ptr_bits = p64;                                    // | || [A.2.1] ST_1    ||
  stale_cfg.arch_id = x64; stale_cfg.allow_unknown_arch = 0U;                                                        // | || [A.2.1] ST_2    ||
  sub_ptr.version_tag = rev5; sub_ptr.ideal_ptr_bits = OMNI_TARGET_SUB_PTR16;                                        // | || [A.2.1] SP_1    ||
  sub_ptr.arch_id = x64; sub_ptr.allow_unknown_arch = 0U;                                                            // | || [A.2.1] SP_2    ||
  bad_ptr.version_tag = rev5; bad_ptr.ideal_ptr_bits = OMNI_TARGET_BAD_PTR48;                                        // | || [A.2.1] BP_1    ||
  bad_ptr.arch_id = x64; bad_ptr.allow_unknown_arch = 0U;                                                            // | || [A.2.1] BP_2    ||
  over_ptr.version_tag = rev5; over_ptr.ideal_ptr_bits = OMNI_TARGET_OVER_PTR128;                                    // | || [A.2.1] OP_1    ||
  over_ptr.arch_id = x64; over_ptr.allow_unknown_arch = 0U;                                                          // | || [A.2.1] OP_2    ||
  bad_arc.version_tag = rev5; bad_arc.ideal_ptr_bits = p64;                                                          // | || [A.2.1] BA_1    ||
  bad_arc.arch_id = OMNI_TARGET_BAD_ARCH7; bad_arc.allow_unknown_arch = 0U;                                          // | || [A.2.1] BA_2    ||
  bad_flg.version_tag = rev5; bad_flg.ideal_ptr_bits = p64;                                                          // | || [A.2.1] BF_1    ||
  bad_flg.arch_id = x64; bad_flg.allow_unknown_arch = OMNI_TARGET_BAD_BOOL2;                                         // | || [A.2.1] BF_2    ||
  deny_unk.version_tag = rev5; deny_unk.ideal_ptr_bits = p64;                                                        // | || [A.2.1] DU_1    ||
  deny_unk.arch_id = unk; deny_unk.allow_unknown_arch = 0U;                                                          // | || [A.2.1] DU_2    ||
  step32.version_tag = rev5; step32.ideal_ptr_bits = p32;                                                            // | || [A.2.1] S32_1   ||
  step32.arch_id = x64; step32.allow_unknown_arch = 0U;                                                              // | || [A.2.1] S32_2   ||
  allow_unk.version_tag = rev5; allow_unk.ideal_ptr_bits = p64;                                                      // | || [A.2.1] AU_1    ||
  allow_unk.arch_id = unk; allow_unk.allow_unknown_arch = 1U;                                                        // | || [A.2.1] AU_2    ||
  h1 = omni_target_validate_cfg(&zero_void);                                                                         // | || [A.2.1] RUN_H1  ||
  h2 = omni_target_resolve_cfg(&psn_rev, &guard_cfg, &guard_src);                                                    // | || [A.2.1] RUN_H2  ||
  h3 = omni_target_protocol_status(&psn_ptr);                                                                        // | || [A.2.1] RUN_H3  ||
  h4 = omni_target_resolve_cfg(&psn_arc, &guard_cfg, &guard_src);                                                    // | || [A.2.1] RUN_H4  ||
  h5 = omni_target_resolve_cfg(&psn_unk, OMNI_NULL, &guard_src);                                                     // | || [A.2.1] RUN_H5  ||
  rbk_a = (omni_target_validate_cfg(OMNI_NULL) == OMNI_TARGET_ROLLBACK)                                              // | || [A.2.1] RBK_1   ||
      && (omni_target_resolve_cfg(OMNI_NULL, OMNI_NULL, &guard_src) == OMNI_TARGET_ROLLBACK)                         // | || [A.2.1] RBK_2   ||
      && (omni_target_resolve_cfg(&stale_cfg, &guard_cfg, &guard_src) == OMNI_TARGET_ROLLBACK)                       // | || [A.2.1] RBK_3   ||
      && (omni_target_resolve_cfg(&sub_ptr, &guard_cfg, &guard_src) == OMNI_TARGET_ROLLBACK)                         // | || [A.2.1] RBK_4   ||
      && (omni_target_resolve_cfg(&bad_ptr, &guard_cfg, &guard_src) == OMNI_TARGET_ROLLBACK);                        // | || [A.2.1] RBK_5   ||
  rbk_b = (omni_target_resolve_cfg(&over_ptr, &guard_cfg, &guard_src) == OMNI_TARGET_ROLLBACK)                       // | || [A.2.1] RBK_6   ||
      && (omni_target_resolve_cfg(&bad_arc, &guard_cfg, &guard_src) == OMNI_TARGET_ROLLBACK)                         // | || [A.2.1] RBK_7   ||
      && (omni_target_resolve_cfg(&bad_flg, &guard_cfg, &guard_src) == OMNI_TARGET_ROLLBACK)                         // | || [A.2.1] RBK_8   ||
      && (omni_target_resolve_cfg(&deny_unk, &guard_cfg, &guard_src) == OMNI_TARGET_ROLLBACK);                       // | || [A.2.1] RBK_9   ||
  awt_ok = (omni_target_resolve_cfg(&step32, &tmp_cfg, OMNI_NULL) == exp_32)                                         // | || [A.2.1] AWT_1   ||
      && (omni_target_resolve_cfg(&allow_unk, &tmp_cfg, OMNI_NULL) == OMNI_TARGET_AWAIT)                             // | || [A.2.1] AWT_2   ||
      && (omni_target_protocol_status(OMNI_NULL) == OMNI_TARGET_AWAIT)                                               // | || [A.2.1] AWT_3   ||
      && (omni_target_resolve_cfg(OMNI_NULL, &tmp_cfg, OMNI_NULL) == OMNI_TARGET_AWAIT)                              // | || [A.2.1] AWT_4   ||
      && (tmp_cfg.ideal_ptr_bits == seed.ideal_ptr_bits) && (tmp_cfg.arch_id == seed.arch_id);                       // | || [A.2.1] AWT_5   ||
  sink_ok = (guard_cfg.version_tag == seed.version_tag)                                                              // | || [A.2.1] SNK_1   ||
      && (guard_cfg.ideal_ptr_bits == seed.ideal_ptr_bits)                                                           // | || [A.2.1] SNK_2   ||
      && (guard_cfg.arch_id == seed.arch_id)                                                                         // | || [A.2.1] SNK_3   ||
      && (guard_cfg.allow_unknown_arch == seed.allow_unknown_arch)                                                   // | || [A.2.1] SNK_4   ||
      && (guard_src == OMNI_TARGET_SRC_DATA);                                                                        // | || [A.2.1] SNK_5   ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [A.2.1] HLT_OPN ||
      sink_ok && (h1 < OMNI_TARGET_AWAIT) && (h2 < OMNI_TARGET_AWAIT)                                                // | || [A.2.1] HLT_C1  ||
          && (h3 < OMNI_TARGET_AWAIT) && (h4 < OMNI_TARGET_AWAIT)                                                    // | || [A.2.1] HLT_C2  ||
          && (h5 < OMNI_TARGET_AWAIT),                                                                               // | || [A.2.1] HLT_C3  ||
      OMNI_TARGET_HALT);                                                                                             // | || [A.2.1] S2_HLT  ||
  OMNI_THROW_IF(                                                                                                     // | || [A.2.1] RBK_OPN ||
      (h1 != OMNI_TARGET_HALT) || (h2 != OMNI_TARGET_HALT) || (h3 != OMNI_TARGET_HALT)                               // | || [A.2.1] RBK_C1  ||
          || (h4 != OMNI_TARGET_HALT) || (h5 != OMNI_TARGET_HALT)                                                    // | || [A.2.1] RBK_C2  ||
          || !rbk_a || !rbk_b || !awt_ok,                                                                            // | || [A.2.1] RBK_C3  ||
      OMNI_TARGET_ROLLBACK);                                                                                         // | || [A.2.1] S2_RBK  ||
  return OMNI_TARGET_PROCEED;                                                                                      // ==| || [A.2.1] S2_OK   ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Run quad-state T4 target self-audit combining Section 1 & Section 2 via T4 meet. */                       // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline enum omnicode_target_status                                                             // | || [A.2.1] RET_SA  ||
omni_target_self_audit(void) OMNI_NOEXCEPT {                                                                         // | || [A.2.1] FN_SA   ||
  return omni_target_t4_meet(omni_target_sec1_always_pass(true), omni_target_sec2_never_fail());                   // ==| || [A.2.1] SA_MEET ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
/**
 * @brief Legacy bool self-audit bridge for Floor 1 probe.h, chassis.h & unit tests.
 * @note Everyday: Confirms Floor 0 and target CPU/OS/pointer pins hold cleanly before mount.
 * @note Systems: Requires Floor 0 sealed baton, sec2=+1 PROCEED and sec1 >= 0 AWAIT.
 * @return True when target pins and fault-inversion traps hold cleanly; false on fault/halt.
 */                                                                                                                  // | || [A.2.1] DOC_LEG ||
OMNI_NODISCARD static inline bool omni_chassis_target_self_audit(void) OMNI_NOEXCEPT {                               // | || [A.2.1] FN_LEG  ||
  const uint32_t pre_m = (uint32_t)OMNI_PRELUDE_ACTIVE_MASK;                                                         // | || [A.2.1] LEG_PM  ||
  return ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                                       // | || [A.2.1] LEG_PRE ||
      && (pre_m == (uint32_t)OMNI_TARGET_UPSTREAM_PRELUDE_MASK)                                                      // | || [A.2.1] LEG_PMK ||
      && (omni_target_sec2_never_fail() == OMNI_TARGET_PROCEED)                                                      // | || [A.2.1] LEG_S2  ||
      && (omni_target_sec1_always_pass(true) >= OMNI_TARGET_AWAIT);                                                // ==| || [A.2.1] LEG_RET ||
}                                                                                                                    // | || [A.2.1] END_LEG ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Relational Assertions & Signal Quad Gate | AUDIT --> CLOSING ]----------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks OMNI_TRIPWIRE and runs live target provenance + pointer-corridor gating via 4-Signal Quad.    | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Active Clear/Catch/Throw/Tripwire gating catches stale config, void sentinels & bad pointers live.  | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 runs OMNI_TRIPWIRE + OMNI_TRIPWIRE_GATE -> OMNI_THROW_IF -> OMNI_CLEAR_IF -> OMNI_CATCH_OR.   | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (known ISA + ideal ptr + SRC_DATA) | 0=AWAIT (OMNI_NULL fallback, 32b or allowed unk)   | || [A.3] T4_COND1  ||
// || | T4_COND A.3+ -1=ROLLBACK (provenance drift, stale rev, bad arch/ptr) | NULL=HALT (audit fault or void poison)   | || [A.3] T4_COND2  ||
// || | ---[ A.3.1: Compile-Time Tripwire, Live Provenance Interlock & Pointer Corridor Gate ]------------------------- | || [A.3.1] GATE    ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    OMNI_TARGET_IS_RUNG_PTR_BITS(OMNI_CHASSIS_HOST_BITS)                                                             // | || [A.3.1] WIRE_2A ||
        && (OMNI_CHASSIS_HOST_BITS == OMNI_PTR_BITS)                                                                 // | || [A.3.1] WIRE_2B ||
        && (OMNI_TARGET_UPSTREAM_PRELUDE_MASK == OMNI_U_CONST(255)),                                                 // | || [A.3.1] WIRE_2C ||
    chassis_target_host_bits_wire,                                                                                   // | || [A.3.1] WIRE_3  ||
    "Tripwire: Floor 1 host word bits must match 32/64 PTR_BITS over 0xFF prelude frontier"                          // | || [A.3.1] WIRE_4  ||
);                                                                                                                 // ==| || [A.3.1] WIRE_5  ||
/** @brief Internal Leaf 0 triad-gate core reusing caller sec2 status & exporting cfg/src 1x. */                     // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_target_status omni_target_triad_gate_core_(                               // | || [A.3.1] FN_TGC1 ||
    const omnicode_target_cfg_t *probe_cfg,                                                                          // | || [A.3.1] FN_TGC2 ||
    omnicode_target_source_t caller_src,                                                                             // | || [A.3.1] FN_TCS  ||
    bool sec2_ok,                                                                                                    // | || [A.3.1] FN_TGC3 ||
    omnicode_target_cfg_t *OMNI_RESTRICT out_res,                                                                    // | || [A.3.1] FN_TGC4 ||
    omnicode_target_source_t *OMNI_RESTRICT out_src                                                                  // | || [A.3.1] FN_TGC5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGC6 ||
  const omnicode_target_cfg_t def_cfg = OMNI_TARGET_DEFAULT_CFG;                                                     // | || [A.3.1] DEF_CF  ||
  const bool injected = (OMNI_TARGET_CFG_INJECTED > 0);                                                              // | || [A.3.1] INJ_FLG ||
  const omnicode_target_source_t exp_flb = OMNI_CATCH_OR(                                                            // | || [A.3.1] EXP_F1  ||
      injected, OMNI_TARGET_SRC_CONFIG, OMNI_TARGET_SRC_FALLBACK);                                                   // | || [A.3.1] EXP_F2  ||
  const bool seals_ok = ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                        // | || [A.3.1] SL_OK1  ||
      && ((uint32_t)OMNI_PRELUDE_ACTIVE_MASK == (uint32_t)OMNI_TARGET_UPSTREAM_PRELUDE_MASK);                        // | || [A.3.1] SL_OK2  ||
  omnicode_target_cfg_t resolved;                                                                                    // | || [A.3.1] RES_CF  ||
  omnicode_target_source_t src = OMNI_TARGET_SRC_FALLBACK;                                                           // | || [A.3.1] RES_SR  ||
  enum omnicode_target_status st;                                                                                    // | || [A.3.1] ST_VAR  ||
  bool prov_ok;                                                                                                      // | || [A.3.1] PRV_OK  ||
  OMNI_TRIPWIRE_GATE(seals_ok && sec2_ok, OMNI_TARGET_HALT);                                                         // | || [A.3.1] S3_HL1  ||
  st = omni_target_resolve_cfg_from(probe_cfg, caller_src, &resolved, &src);                                         // | || [A.3.1] RES_RUN ||
  OMNI_TRIPWIRE_GATE(st != OMNI_TARGET_HALT, OMNI_TARGET_HALT);                                                      // | || [A.3.1] PSN_HLT ||
  OMNI_THROW_IF(st == OMNI_TARGET_ROLLBACK, OMNI_TARGET_ROLLBACK);                                                   // | || [A.3.1] RBK_THW ||
  if (probe_cfg != OMNI_NULL) {                                                                                      // | || [A.3.1] EXP_IF  ||
    prov_ok = (src == caller_src) && (resolved.version_tag == probe_cfg->version_tag)                                // | || [A.3.1] PRV_D1  ||
        && (resolved.ideal_ptr_bits == probe_cfg->ideal_ptr_bits)                                                    // | || [A.3.1] PRV_D2  ||
        && (resolved.arch_id == probe_cfg->arch_id)                                                                  // | || [A.3.1] PRV_D3  ||
        && (resolved.allow_unknown_arch == probe_cfg->allow_unknown_arch);                                           // | || [A.3.1] PRV_D4  ||
  } else {                                                                                                           // | || [A.3.1] FLB_EL  ||
    prov_ok = (src == exp_flb) && (resolved.version_tag == def_cfg.version_tag)                                      // | || [A.3.1] PRV_F1  ||
        && (resolved.ideal_ptr_bits == def_cfg.ideal_ptr_bits)                                                       // | || [A.3.1] PRV_F2  ||
        && (resolved.arch_id == def_cfg.arch_id)                                                                     // | || [A.3.1] PRV_F3  ||
        && (resolved.allow_unknown_arch == def_cfg.allow_unknown_arch);                                              // | || [A.3.1] PRV_F4  ||
  }                                                                                                                  // | || [A.3.1] PRV_EN  ||
  OMNI_THROW_IF(!prov_ok, OMNI_TARGET_ROLLBACK);                                                                     // | || [A.3.1] PRV_THW ||
  if (out_res != OMNI_NULL) { *out_res = resolved; }                                                                 // | || [A.3.1] WR_RES  ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [A.3.1] WR_SRC  ||
  OMNI_CLEAR_IF(st == OMNI_TARGET_PROCEED, OMNI_TARGET_PROCEED);                                                     // | || [A.3.1] CLR_RET ||
  return OMNI_CATCH_OR(st == OMNI_TARGET_PROCEED, OMNI_TARGET_PROCEED, OMNI_TARGET_AWAIT);                         // ==| || [A.3.1] CAT_RET ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/**
 * @brief Run live relational provenance assertions through Leaf 0's 4-Signal Quad interlock gate.
 * @param[in] probe_cfg Optional borrowed target policy card (OMNI_NULL selects fallback card).
 * @return PROCEED (+1 known ideal), AWAIT (0 fallback/32b/unk), ROLLBACK (-1), or HALT (-2).
 */                                                                                                                  // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_target_status                                                             // | || [A.3.1] RET_TG  ||
omni_target_triad_gate(const omnicode_target_cfg_t *probe_cfg) OMNI_NOEXCEPT {                                       // | || [A.3.1] FN_TG   ||
  const bool sec2_ok = (omni_target_sec2_never_fail() == OMNI_TARGET_PROCEED);                                       // | || [A.3.1] TG_S2   ||
  return omni_target_triad_gate_core_(probe_cfg, OMNI_TARGET_SRC_DATA, sec2_ok,                                      // | || [A.3.1] TG_CA1  ||
      (omnicode_target_cfg_t *)OMNI_NULL, (omnicode_target_source_t *)OMNI_NULL);                                  // ==| || [A.3.1] TG_CA2  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
/** @brief Section 3 alias delegating live target assertions to omni_target_triad_gate(). */                         // | || [A.3.1] DOC_S3  ||
OMNI_NODISCARD static inline enum omnicode_target_status                                                             // | || [A.3.1] RET_S3  ||
omni_target_sec3_assertions(const omnicode_target_cfg_t *probe_cfg) OMNI_NOEXCEPT {                                  // | || [A.3.1] FN_S3   ||
  return omni_target_triad_gate(probe_cfg);                                                                        // ==| || [A.3.1] S3_CALL ||
}                                                                                                                    // | || [A.3.1] END_S3  ||
/**
 * @brief Legacy int pointer triad gate delegating to quad-state omni_target_eval_ptr_bits().
 * @param[in] ptr_bits Candidate pointer width (32 or 64 bits; 0/0xFF halt, others rollback).
 * @return +1 (64b ideal), 0 (32b await), -1 (bad rung rollback), or -2 (void/audit halt).
 */                                                                                                                  // | || [A.3.1] DOC_LTG ||
OMNI_NODISCARD static inline int omni_chassis_target_triad_gate(uint8_t ptr_bits) OMNI_NOEXCEPT {                    // | || [A.3.1] FN_LTG  ||
  OMNI_TRIPWIRE_GATE(omni_chassis_target_self_audit(), (int)OMNI_TARGET_HALT);                                       // | || [A.3.1] LTG_HLT ||
  return (int)omni_target_eval_ptr_bits((uint16_t)ptr_bits);                                                       // ==| || [A.3.1] LTG_RET ||
}                                                                                                                    // | || [A.3.1] END_LTG ||
// || | Clear (+1) / Catch (0): OMNI_CLEAR_IF + OMNI_CATCH_OR | Throw (-1): OMNI_THROW_IF | Tripwire (-2): GATE/WIRE.   | || [A.3.1] SIG_SUM ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, ISA/Tuple Edges & DAR_MAP | Z=0 EMERGENCE ]-----------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Probes trit-lane edges, ISA caps, host tuples, t4_meet laws, triad_gate 4-state & DAR_MAP pointers. | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Uncaught ISA/ptr/poison skew fractures Floor 1 probe.h, chassis.h & Track 0 capabilities 1-up.      | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 runs stack-only omni_target_edge_probe(); A.4.2 binds DAR_MAP rows to include/error_codes.    | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (trit/cap/tuple edges + meet laws + 4-state gates clear) | 0=AWAIT (step-down hold)     | || [A.4] T4_COND1  ||
// || | T4_COND A.4+ -1=ROLLBACK (invalid cap/arch/plat/ptr leak) | NULL=HALT (void sentinel bypassed 1-up triad_gate)  | || [A.4] T4_COND2  ||
// || | ---[ A.4.1: Trit-Lane, ISA Cap, Host-Tuple, Lattice & 1-Layer-Up Convergence Probe ]--------------------------- | || [A.4.1] EDGE    ||
/** @brief Probe trit lanes, ISA caps, host tuples, t4_meet laws & 4-state triad_gate edges. */                      // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_target_status                                                             // | || [A.4.1] RET_EDG ||
omni_target_edge_probe(void) OMNI_NOEXCEPT {                                                                         // | || [A.4.1] FN_EDG  ||
  const uint32_t rev5 = (uint32_t)OMNI_TARGET_AXIOM_REV;                                                             // | || [A.4.1] REV5    ||
  const uint16_t p32 = (uint16_t)OMNI_TARGET_PTR_ABS_MIN;                                                            // | || [A.4.1] P32     ||
  const uint16_t p64 = (uint16_t)OMNI_TARGET_PTR_ABS_MAX;                                                            // | || [A.4.1] P64     ||
  const uint8_t p48 = (uint8_t)OMNI_TARGET_BAD_PTR48;                                                                // | || [A.4.1] P48     ||
  const uint8_t x64 = (uint8_t)OMNI_ARCH_X86_64;                                                                     // | || [A.4.1] X64     ||
  const uint8_t a64 = (uint8_t)OMNI_ARCH_AARCH64;                                                                    // | || [A.4.1] A64     ||
  const uint8_t unk = (uint8_t)OMNI_ARCH_UNKNOWN;                                                                    // | || [A.4.1] UNK     ||
  const uint8_t plin = (uint8_t)OMNI_PLAT_LINUX;                                                                     // | || [A.4.1] PLIN    ||
  const uint8_t puefi = (uint8_t)OMNI_PLAT_UEFI;                                                                     // | || [A.4.1] PUEFI   ||
  const uint8_t pbare = (uint8_t)OMNI_PLAT_BARE_METAL;                                                               // | || [A.4.1] PBARE   ||
  const enum omnicode_target_status exp_32 = OMNI_CATCH_OR(                                                          // | || [A.4.1] E32_1   ||
      (uint16_t)OMNI_TARGET_IDEAL_PTR_BITS > p32, OMNI_TARGET_AWAIT, OMNI_TARGET_PROCEED);                           // | || [A.4.1] E32_2   ||
  const omnicode_target_cfg_t act_cfg = OMNI_TARGET_DEFAULT_CFG;                                                     // | || [A.4.1] ACT_CF  ||
  const bool act_idl = (OMNI_ARCH_ID != OMNI_ARCH_UNKNOWN)                                                           // | || [A.4.1] ACT_I1  ||
      && ((uint16_t)OMNI_PTR_BITS >= (uint16_t)OMNI_TARGET_IDEAL_PTR_BITS);                                          // | || [A.4.1] ACT_I2  ||
  const enum omnicode_target_status exp_act = OMNI_CATCH_OR(                                                         // | || [A.4.1] EXP_A1  ||
      act_idl, OMNI_TARGET_PROCEED, OMNI_TARGET_AWAIT);                                                              // | || [A.4.1] EXP_A2  ||
  omnicode_target_cfg_t unk_cfg;                                                                                     // | || [A.4.1] UNK_CF  ||
  omnicode_target_cfg_t bad_cfg;                                                                                     // | || [A.4.1] BAD_CF  ||
  omnicode_target_cfg_t psn_cfg;                                                                                     // | || [A.4.1] PSN_CF  ||
  enum omnicode_target_status psn_st;                                                                                // | || [A.4.1] PSN_ST  ||
  bool trit_ok;                                                                                                      // | || [A.4.1] TRT_OK  ||
  bool cap_ok;                                                                                                       // | || [A.4.1] CAP_OK  ||
  bool tup_ok;                                                                                                       // | || [A.4.1] TUP_OK  ||
  bool meet_ok;                                                                                                      // | || [A.4.1] MET_OK  ||
  bool gate_ok;                                                                                                      // | || [A.4.1] GAT_OK  ||
  bool all_ok;                                                                                                       // | || [A.4.1] ALL_OK  ||
  unk_cfg.version_tag = rev5; unk_cfg.ideal_ptr_bits = p64;                                                          // | || [A.4.1] UK_1    ||
  unk_cfg.arch_id = unk; unk_cfg.allow_unknown_arch = 1U;                                                            // | || [A.4.1] UK_2    ||
  bad_cfg.version_tag = rev5; bad_cfg.ideal_ptr_bits = OMNI_TARGET_BAD_PTR48;                                        // | || [A.4.1] BD_1    ||
  bad_cfg.arch_id = OMNI_TARGET_BAD_ARCH7; bad_cfg.allow_unknown_arch = 0U;                                          // | || [A.4.1] BD_2    ||
  psn_cfg.version_tag = rev5; psn_cfg.ideal_ptr_bits = OMNI_TARGET_VOID_U16;                                         // | || [A.4.1] PS_1    ||
  psn_cfg.arch_id = x64; psn_cfg.allow_unknown_arch = 0U;                                                            // | || [A.4.1] PS_2    ||
  trit_ok = (omni_target_trit_lanes_for_ptr(p32) == (uint8_t)OMNI_TRIT_MID_LANES)                                    // | || [A.4.1] T_32    ||
      && (omni_target_trit_lanes_for_ptr(p64) == (uint8_t)OMNI_TRIT_MAX_LANES)                                       // | || [A.4.1] T_64    ||
      && (omni_target_trit_lanes_for_ptr(0U) == 0U)                                                                  // | || [A.4.1] T_0     ||
      && (omni_target_trit_lanes_for_ptr(OMNI_TARGET_SUB_PTR16) == 0U)                                               // | || [A.4.1] T_16    ||
      && (omni_target_trit_lanes_for_ptr(OMNI_TARGET_BAD_PTR48) == 0U)                                               // | || [A.4.1] T_48    ||
      && (omni_target_trit_lanes_for_ptr(OMNI_TARGET_OVER_PTR128) == 0U)                                             // | || [A.4.1] T_128   ||
      && (omni_target_trit_lanes_for_ptr(OMNI_TARGET_VOID_U16) == 0U)                                                // | || [A.4.1] T_VOID  ||
      && omni_is_pow2_u32((uint32_t)p32) && omni_is_pow2_u32((uint32_t)p64)                                          // | || [A.4.1] T_POW2  ||
      && !omni_is_pow2_u32((uint32_t)p48);                                                                           // | || [A.4.1] T_NPW2  ||
  cap_ok = !omni_target_has_isa_cap((uint8_t)OMNI_ISA_CAP_NONE)                                                      // | || [A.4.1] C_NONE  ||
      && !omni_target_has_isa_cap(OMNI_TARGET_BAD_CAP8)                                                              // | || [A.4.1] C_BAD8  ||
      && !omni_target_has_isa_cap(OMNI_TARGET_VOID_U8)                                                               // | || [A.4.1] C_VOID  ||
      && (omni_target_has_isa_cap((uint8_t)OMNI_ISA_CAP_AVX2) == (OMNI_ISA_HAS_AVX2 != 0U))                          // | || [A.4.1] C_AVX2  ||
      && (omni_target_has_isa_cap((uint8_t)OMNI_ISA_CAP_AES) == (OMNI_ISA_HAS_AES != 0U))                            // | || [A.4.1] C_AES   ||
      && (omni_target_has_isa_cap((uint8_t)OMNI_ISA_CAP_SHA) == (OMNI_ISA_HAS_SHA != 0U))                            // | || [A.4.1] C_SHA   ||
      && (omni_target_isa_cap_count() <= (uint8_t)OMNI_TARGET_AXIOM_CAP_BITS)                                        // | || [A.4.1] C_PCNT  ||
      && !omni_target_has_isa_ext_cap((uint16_t)OMNI_ISA_CAP_NONE)                                                   // | || [A.4.1] C_EX0   ||
      && !omni_target_has_isa_ext_cap(OMNI_TARGET_BAD_EXT_CAP12)                                                     // | || [A.4.1] C_EXB   ||
      && (omni_target_isa_ext_cap_count() <= (uint8_t)OMNI_TARGET_AXIOM_EXT_CAP_BITS)                                // | || [A.4.1] C_EXCT  ||
      && omni_target_is_boot_arch((uint8_t)OMNI_ARCH_X86_16)                                                         // | || [A.4.1] C_BX16  ||
      && omni_target_is_valid_callconv((uint8_t)OMNI_HOST_CALLCONV)                                                  // | || [A.4.1] C_CCOK  ||
      && !omni_target_is_valid_callconv(OMNI_TARGET_BAD_CC8)                                                         // | || [A.4.1] C_CCBD  ||
      && omni_target_is_va_rung((uint8_t)OMNI_HOST_VA_BITS)                                                          // | || [A.4.1] C_VAOK  ||
      && !omni_target_is_va_rung(OMNI_TARGET_BAD_VA40);                                                              // | || [A.4.1] C_VABD  ||
  tup_ok = (omni_target_eval_host_tuple(x64, plin, p64, 0U) == OMNI_TARGET_PROCEED)                                  // | || [A.4.1] TP_PRD  ||
      && (omni_target_eval_host_tuple(a64, puefi, p32, 0U) == exp_32)                                                // | || [A.4.1] TP_32   ||
      && (omni_target_eval_host_tuple(unk, pbare, p64, 1U) == OMNI_TARGET_AWAIT)                                     // | || [A.4.1] TP_UOK  ||
      && (omni_target_eval_host_tuple(unk, pbare, p64, 0U) == OMNI_TARGET_ROLLBACK)                                  // | || [A.4.1] TP_UDN  ||
      && (omni_target_eval_host_tuple(OMNI_TARGET_BAD_ARCH7, plin, p64, 0U) == OMNI_TARGET_ROLLBACK)                 // | || [A.4.1] TP_BAR  ||
      && (omni_target_eval_host_tuple(x64, OMNI_TARGET_BAD_PLAT5, p64, 0U) == OMNI_TARGET_ROLLBACK)                  // | || [A.4.1] TP_BPL  ||
      && (omni_target_eval_host_tuple(x64, plin, OMNI_TARGET_BAD_PTR48, 0U) == OMNI_TARGET_ROLLBACK)                 // | || [A.4.1] TP_BPT  ||
      && (omni_target_eval_host_tuple(OMNI_TARGET_VOID_U8, plin, p64, 0U) == OMNI_TARGET_HALT)                       // | || [A.4.1] TP_VA   ||
      && (omni_target_eval_host_tuple(x64, OMNI_TARGET_VOID_U8, p64, 0U) == OMNI_TARGET_HALT)                        // | || [A.4.1] TP_VP   ||
      && (omni_target_eval_host_tuple(x64, plin, 0U, 0U) == OMNI_TARGET_HALT);                                       // | || [A.4.1] TP_V0   ||
  meet_ok = (omni_target_t4_meet(OMNI_TARGET_PROCEED, OMNI_TARGET_HALT) == OMNI_TARGET_HALT)                         // | || [A.4.1] M_HLT   ||
      && (omni_target_t4_meet(OMNI_TARGET_AWAIT, OMNI_TARGET_ROLLBACK) == OMNI_TARGET_ROLLBACK)                      // | || [A.4.1] M_RBK   ||
      && (omni_target_t4_meet(OMNI_TARGET_PROCEED, OMNI_TARGET_AWAIT) == OMNI_TARGET_AWAIT)                          // | || [A.4.1] M_AWT   ||
      && (omni_target_t4_meet(OMNI_TARGET_PROCEED, OMNI_TARGET_PROCEED) == OMNI_TARGET_PROCEED);                     // | || [A.4.1] M_PRD   ||
  {                                                                                                                  // | || [A.4.1] TG_BLK  ||
    omnicode_target_cfg_t *const n_cfg = (omnicode_target_cfg_t *)OMNI_NULL;                                         // | || [A.4.1] N_CFG   ||
    omnicode_target_source_t *const n_src = (omnicode_target_source_t *)OMNI_NULL;                                   // | || [A.4.1] N_SRC   ||
    psn_st = omni_target_triad_gate_core_(&psn_cfg, OMNI_TARGET_SRC_DATA, true, n_cfg, n_src);                       // | || [A.4.1] RUN_PSN ||
    OMNI_TRIPWIRE_GATE(psn_st == OMNI_TARGET_HALT, OMNI_TARGET_HALT);                                                // | || [A.4.1] EDG_HLT ||
    gate_ok =                                                                                                        // | || [A.4.1] G_OPN   ||
        (omni_target_triad_gate_core_(&act_cfg, OMNI_TARGET_SRC_DATA, true, n_cfg, n_src)                            // | || [A.4.1] G_ACT1  ||
            == exp_act)                                                                                              // | || [A.4.1] G_ACT2  ||
        && (omni_target_triad_gate_core_(OMNI_NULL, OMNI_TARGET_SRC_DATA, true, n_cfg, n_src)                        // | || [A.4.1] G_NUL1  ||
            == OMNI_TARGET_AWAIT)                                                                                    // | || [A.4.1] G_NUL2  ||
        && (omni_target_triad_gate_core_(&unk_cfg, OMNI_TARGET_SRC_DATA, true, n_cfg, n_src)                         // | || [A.4.1] G_UNK1  ||
            == OMNI_TARGET_AWAIT)                                                                                    // | || [A.4.1] G_UNK2  ||
        && (omni_target_triad_gate_core_(&bad_cfg, OMNI_TARGET_SRC_DATA, true, n_cfg, n_src)                         // | || [A.4.1] G_BAD1  ||
            == OMNI_TARGET_ROLLBACK)                                                                                 // | || [A.4.1] G_BAD2  ||
        && (omni_target_triad_gate_core_(OMNI_NULL, OMNI_TARGET_SRC_DATA, false, n_cfg, n_src)                       // | || [A.4.1] G_S2F1  ||
            == OMNI_TARGET_HALT)                                                                                     // | || [A.4.1] G_S2F2  ||
        && (omni_target_eval_ptr_bits(p64) == OMNI_TARGET_PROCEED)                                                   // | || [A.4.1] LG_64   ||
        && (omni_target_eval_ptr_bits(p32) == exp_32)                                                                // | || [A.4.1] LG_32   ||
        && (omni_target_eval_ptr_bits((uint16_t)p48) == OMNI_TARGET_ROLLBACK)                                        // | || [A.4.1] LG_48   ||
        && (omni_target_eval_ptr_bits(0U) == OMNI_TARGET_HALT)                                                       // | || [A.4.1] LG_0    ||
        && (omni_target_eval_ptr_bits((uint16_t)OMNI_TARGET_VOID_U8) == OMNI_TARGET_HALT);                           // | || [A.4.1] LG_FF   ||
  }                                                                                                                  // | || [A.4.1] TG_END  ||
  all_ok = trit_ok && cap_ok && tup_ok && meet_ok && gate_ok;                                                        // | || [A.4.1] CHK_ALL ||
  return OMNI_CATCH_OR(all_ok, OMNI_TARGET_PROCEED, OMNI_TARGET_ROLLBACK);                                         // ==| || [A.4.1] EDG_RET ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 1-Layer-Up Consumer Seam) ]------------- | || [A.4.2] DAR_MAP ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF9 ROLLBACK) | NULL:TRIPWIRE (0xF3 HALT)  | || [A.4.2] SIG_QUD ||
// || | DAR_MAP 1: sec=A.1 | target=target.h:O.3..O.4   | res=R20 | code=T0.F1.TARGET.ERR_VOID_OR_POISON_CFG | 0xFF     | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=target.h:B.1..B.2   | res=R10 | code=T0.F1.TARGET.ERR_SEAL_OR_SIZEOF_BREACH | 0xF3  | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=target.h:resolve    | res=R15 | code=T0.F1.TARGET.ERR_ARCH_PLAT_PTR_OOB | 0xF9      | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=probe.h+chassis.h   | res=R5  | code=T0.F1.TARGET.ERR_NULL_CFG_OR_SINK | 0xF4       | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Twin-Rail Clarity & Composite Arbiter (AUDIT --> CLOSING) | Z=0 PROOF ]-+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes sec1..sec4 via omni_target_t4_meet(), CPI- Macro clarity & live VALID/SOUND Proof Sheet.| || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Macro CPI- ground clarity (CLEAR/CATCH/THROW/TRIP) distinct from Micro -SI request control.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exposes si<->cpi transducers, macro_clarity() over sec1/sec2/sec4 & 4-room audit_verdict().   | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Twin-Rail Transducers, Macro CPI- Clarity Evaluator & Composite Four-Section T4 Arbiter ]---------- | || [A.5.1] ARBITER ||
/** @brief Translate a -SI target control state into its corresponding CPI- clarity signal. */                       // | || [A.5.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_target_cpi_signal                                                         // | || [A.5.1] RET_S2C ||
omni_target_si_to_cpi(enum omnicode_target_status st) OMNI_NOEXCEPT {                                                // | || [A.5.1] FN_S2C  ||
  OMNI_CLEAR_IF(st == OMNI_TARGET_PROCEED, OMNI_TARGET_CPI_CLEAR);                                                   // | || [A.5.1] S2C_CLR ||
  if (st == OMNI_TARGET_AWAIT) {                                                                                     // | || [A.5.1] S2C_A   ||
    return OMNI_TARGET_CPI_CATCH;                                                                                    // | || [A.5.1] S2C_CAT ||
  }                                                                                                                  // | || [A.5.1] S2C_EA  ||
  OMNI_THROW_IF(st == OMNI_TARGET_ROLLBACK, OMNI_TARGET_CPI_THROW);                                                  // | || [A.5.1] S2C_THW ||
  return OMNI_TARGET_CPI_TRIP;                                                                                     // ==| || [A.5.1] S2C_TRP ||
}                                                                                                                    // | || [A.5.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI target control rail value. */                       // | || [A.5.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_target_status                                                             // | || [A.5.1] RET_C2S ||
omni_target_cpi_to_si(enum omnicode_target_cpi_signal sig) OMNI_NOEXCEPT {                                           // | || [A.5.1] FN_C2S  ||
  OMNI_CLEAR_IF(sig == OMNI_TARGET_CPI_CLEAR, OMNI_TARGET_PROCEED);                                                  // | || [A.5.1] C2S_PRD ||
  if (sig == OMNI_TARGET_CPI_CATCH) {                                                                                // | || [A.5.1] C2S_K   ||
    return OMNI_TARGET_AWAIT;                                                                                        // | || [A.5.1] C2S_AWT ||
  }                                                                                                                  // | || [A.5.1] C2S_EK  ||
  OMNI_THROW_IF(sig == OMNI_TARGET_CPI_THROW, OMNI_TARGET_ROLLBACK);                                                 // | || [A.5.1] C2S_RBK ||
  return OMNI_TARGET_HALT;                                                                                         // ==| || [A.5.1] C2S_HLT ||
}                                                                                                                    // | || [A.5.1] END_C2S ||
/** @brief Project precomputed ground meet (s1 & s2 & s4) onto Macro CPI- clarity rail cleanly. */                   // | || [A.5.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_target_cpi_signal                                                         // | || [A.5.1] RET_MFG ||
omni_target_macro_from_ground(enum omnicode_target_status s_ground) OMNI_NOEXCEPT {                                  // | || [A.5.1] FN_MFG  ||
  const bool injected = (OMNI_TARGET_CFG_INJECTED > 0);                                                              // | || [A.5.1] MFG_INJ ||
  if ((s_ground == OMNI_TARGET_PROCEED) && injected) {                                                               // | || [A.5.1] MFG_IF  ||
    return OMNI_TARGET_CPI_CATCH;                                                                                    // | || [A.5.1] MFG_CAT ||
  }                                                                                                                  // | || [A.5.1] MFG_EIF ||
  return omni_target_si_to_cpi(s_ground);                                                                          // ==| || [A.5.1] MFG_RET ||
}                                                                                                                    // | || [A.5.1] END_MFG ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/sec4 & Floor 0 0xFF seal on CPI- rail. */                    // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_target_cpi_signal                                                         // | || [A.5.1] RET_MAC ||
omni_target_macro_clarity(void) OMNI_NOEXCEPT {                                                                      // | || [A.5.1] FN_MAC  ||
  const bool up_ok = ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                           // | || [A.5.1] MAC_UP1 ||
      && ((uint32_t)OMNI_PRELUDE_ACTIVE_MASK == (uint32_t)OMNI_TARGET_UPSTREAM_PRELUDE_MASK);                        // | || [A.5.1] MAC_UP2 ||
  enum omnicode_target_status s24;                                                                                   // | || [A.5.1] MAC_24  ||
  enum omnicode_target_status s_ground;                                                                              // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_TARGET_CPI_TRIP);                                                                   // | || [A.5.1] MAC_TRP ||
  s24 = omni_target_t4_meet(omni_target_sec2_never_fail(), omni_target_edge_probe());                                // | || [A.5.1] MAC_C24 ||
  s_ground = omni_target_t4_meet(omni_target_sec1_always_pass(true), s24);                                           // | || [A.5.1] MAC_CGN ||
  return omni_target_macro_from_ground(s_ground);                                                                  // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 target proof sections via Twin-Rail T4 meet-lattice (1x sec2). */                           // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_target_status                                                             // | || [A.5.1] RET_VRD ||
omni_target_audit_verdict(const omnicode_target_cfg_t *cfg) OMNI_NOEXCEPT {                                          // | || [A.5.1] FN_VRD  ||
  const bool up_ok = ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                           // | || [A.5.1] VRD_UP1 ||
      && ((uint32_t)OMNI_PRELUDE_ACTIVE_MASK == (uint32_t)OMNI_TARGET_UPSTREAM_PRELUDE_MASK);                        // | || [A.5.1] VRD_UP2 ||
  const enum omnicode_target_status s1 =                                                                             // | || [A.5.1] RUN_S1A ||
      OMNI_CATCH_OR(up_ok, omni_target_sec1_always_pass(true), OMNI_TARGET_HALT);                                    // | || [A.5.1] RUN_S1B ||
  const enum omnicode_target_status s2 = omni_target_sec2_never_fail();                                              // | || [A.5.1] RUN_S2  ||
  const bool sa_ok = (omni_target_t4_meet(s1, s2) >= OMNI_TARGET_AWAIT);                                             // | || [A.5.1] RUN_SA  ||
  const enum omnicode_target_status s3 = omni_target_triad_gate_core_(                                               // | || [A.5.1] RUN_S30 ||
      cfg, OMNI_TARGET_SRC_DATA, sa_ok,                                                                              // | || [A.5.1] RUN_S3A ||
      (omnicode_target_cfg_t *)OMNI_NULL, (omnicode_target_source_t *)OMNI_NULL);                                    // | || [A.5.1] RUN_S3B ||
  const enum omnicode_target_status s4 = omni_target_edge_probe();                                                   // | || [A.5.1] RUN_S4  ||
  const enum omnicode_target_status gnd =                                                                            // | || [A.5.1] RUN_GN1 ||
      omni_target_t4_meet(s1, omni_target_t4_meet(s2, s4));                                                          // | || [A.5.1] RUN_GN2 ||
  const enum omnicode_target_cpi_signal mc =                                                                         // | || [A.5.1] RUN_MC1 ||
      OMNI_CATCH_OR(up_ok, omni_target_macro_from_ground(gnd), OMNI_TARGET_CPI_TRIP);                                // | || [A.5.1] RUN_MC2 ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] MEET_1  ||
      up_ok, omni_target_t4_meet(omni_target_cpi_to_si(mc), s3), OMNI_TARGET_HALT);                                // ==| || [A.5.1] MEET_OK ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves CPU family, OS mode, pointer size, byte order & SIMD/crypto capabilities agree  : || [A.6] HUMAN     ||
// ||   :   and reject poison or invalid sizes without touching caller memory before Block 5 passes Leaf 0's baton on.  : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 0 [TARGET] 4x4 state-machine bench pinning 9 static asserts,  : || [A.6] ENGINE    ||
// ||   :   1 compile-time OMNI_TRIPWIRE, active 4-Signal Quad gating, Macro CPI- clarity & DAR_MAP error pointers.     : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=chassis | subsystems=3 | archetype=c_header_abi                       : || [A.6] CONTRACT  ||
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
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 0 closing port (baton 0x01 -> probe/chassis).| || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Target Execution & 20B Flight Card | Z=0 EXECUTION ]---------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes the 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x01 passes only after verified ISA/OS/ptr/cap pins & Floor 0 0xFF seal readiness.    | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 meets Macro CPI- clarity (sec1/sec2/sec4) with Micro -SI (A.3) & 0xFF prelude pre-resolve.    | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 0 Flight Card synthesizer returning resolved cfg/src (1x resolve). */                    // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_target_status omni_target_flight_card_resolved_(                          // | || [C.1.1] FN_FCR1 ||
    const omnicode_target_cfg_t *cfg,                                                                                // | || [C.1.1] FN_FCR2 ||
    omnicode_target_source_t caller_src,                                                                             // | || [C.1.1] FN_FCS  ||
    omnicode_target_flight_card_t *OMNI_RESTRICT out_card,                                                           // | || [C.1.1] FN_FCR3 ||
    omnicode_target_cfg_t *OMNI_RESTRICT out_res,                                                                    // | || [C.1.1] FN_FCR4 ||
    omnicode_target_source_t *OMNI_RESTRICT out_src                                                                  // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_target_cfg_t res_cfg = OMNI_TARGET_DEFAULT_CFG;                                                           // | || [C.1.1] RES_CF  ||
  omnicode_target_source_t res_src = OMNI_TARGET_SRC_FALLBACK;                                                       // | || [C.1.1] RES_SR  ||
  const uint32_t pre_seal = (uint32_t)OMNI_PRELUDE_SEALED;                                                           // | || [C.1.1] PRE_SL  ||
  const uint32_t pre_mask = (uint32_t)OMNI_PRELUDE_ACTIVE_MASK;                                                      // | || [C.1.1] PRE_MK  ||
  const bool up_ok = (pre_seal != 0U)                                                                                // | || [C.1.1] UP_OK1  ||
      && (pre_mask == (uint32_t)OMNI_TARGET_UPSTREAM_PRELUDE_MASK);                                                  // | || [C.1.1] UP_OK2  ||
  enum omnicode_target_status s1;                                                                                    // | || [C.1.1] VAR_S1  ||
  enum omnicode_target_status s2;                                                                                    // | || [C.1.1] VAR_S2  ||
  enum omnicode_target_status s3;                                                                                    // | || [C.1.1] VAR_S3  ||
  enum omnicode_target_status s4;                                                                                    // | || [C.1.1] VAR_S4  ||
  enum omnicode_target_cpi_signal macro_cpi;                                                                         // | || [C.1.1] VAR_MC  ||
  enum omnicode_target_status macro_st;                                                                              // | || [C.1.1] VAR_MS  ||
  enum omnicode_target_status final_st;                                                                              // | || [C.1.1] VAR_FN  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  s1 = OMNI_CATCH_OR(up_ok, omni_target_sec1_always_pass(true), OMNI_TARGET_HALT);                                   // | || [C.1.1] RUN_S1  ||
  s2 = omni_target_sec2_never_fail();                                                                                // | || [C.1.1] RUN_S2  ||
  s3 = omni_target_triad_gate_core_(                                                                                 // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, omni_target_t4_meet(s1, s2) >= OMNI_TARGET_AWAIT, &res_cfg, &res_src);                        // | || [C.1.1] RUN_S3B ||
  s4 = omni_target_edge_probe();                                                                                     // | || [C.1.1] RUN_S4  ||
  macro_cpi = OMNI_CATCH_OR(                                                                                         // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_target_macro_from_ground(omni_target_t4_meet(s1, omni_target_t4_meet(s2, s4))),                    // | || [C.1.1] RUN_MC2 ||
      OMNI_TARGET_CPI_TRIP);                                                                                         // | || [C.1.1] RUN_MC3 ||
  macro_st = omni_target_cpi_to_si(macro_cpi);                                                                       // | || [C.1.1] C2S_MC  ||
  final_st = OMNI_CATCH_OR(up_ok, omni_target_t4_meet(macro_st, s3), OMNI_TARGET_HALT);                              // | || [C.1.1] TWIN_MT ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_target_t4_meet(final_st, OMNI_TARGET_ROLLBACK);                                                      // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_TARGET_AWAIT)) {                                                                    // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_TARGET_BATON_BIT;                                                                     // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_TARGET_INTERFACE_REV;                                                     // | || [C.1.1] ST_REV  ||
  out_card->ptr_bits = (uint16_t)OMNI_PTR_BITS;                                                                      // | || [C.1.1] ST_PTR  ||
  out_card->arch_id = res_cfg.arch_id;                                                                               // | || [C.1.1] ST_ARC  ||
  out_card->plat_id = (uint8_t)OMNI_PLAT_ID;                                                                         // | || [C.1.1] ST_PLT  ||
  out_card->trit_lanes = omni_target_trit_lanes_for_ptr((uint16_t)OMNI_PTR_BITS);                                    // | || [C.1.1] ST_TLN  ||
  out_card->isa_caps = omni_target_isa_caps();                                                                       // | || [C.1.1] ST_CAP  ||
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
/** @brief Populate Leaf 0 20B Flight Card preserving explicit 2-bit caller provenance (0..3). */                    // | || [C.1.1] DOC_FCF ||
OMNI_NODISCARD static inline enum omnicode_target_status                                                             // | || [C.1.1] RET_FCF ||
omni_target_flight_card_from(                                                                                        // | || [C.1.1] FN_FCF1 ||
    const omnicode_target_cfg_t *cfg,                                                                                // | || [C.1.1] FN_FCF2 ||
    omnicode_target_source_t caller_src,                                                                             // | || [C.1.1] FN_FCF3 ||
    omnicode_target_flight_card_t *OMNI_RESTRICT out_card                                                            // | || [C.1.1] FN_FCF4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCF5 ||
  return omni_target_flight_card_resolved_(cfg, caller_src, out_card,                                                // | || [C.1.1] FCF_DL1 ||
      (omnicode_target_cfg_t *)OMNI_NULL, (omnicode_target_source_t *)OMNI_NULL);                                  // ==| || [C.1.1] FCF_DL2 ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Populate Leaf 0 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0xFF seal. */                     // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_target_status                                                             // | || [C.1.1] RET_FC  ||
omni_target_flight_card(                                                                                             // | || [C.1.1] FN_FC1  ||
    const omnicode_target_cfg_t *cfg,                                                                                // | || [C.1.1] FN_FC2  ||
    omnicode_target_flight_card_t *OMNI_RESTRICT out_card                                                            // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_target_flight_card_from(cfg, OMNI_TARGET_SRC_DATA, out_card);                                        // ==| || [C.1.1] FC_DL1  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect closing gate preserving explicit 2-bit caller provenance (0..3). */                       // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_target_status                                                             // | || [C.1.1] RET_EXF ||
omni_target_execute_from(                                                                                            // | || [C.1.1] FN_EF1  ||
    const omnicode_target_cfg_t *cfg,                                                                                // | || [C.1.1] FN_EF2  ||
    omnicode_target_source_t caller_src,                                                                             // | || [C.1.1] FN_EF2B ||
    omnicode_target_cfg_t *OMNI_RESTRICT out_cfg,                                                                    // | || [C.1.1] FN_EF3  ||
    omnicode_target_source_t *OMNI_RESTRICT out_src,                                                                 // | || [C.1.1] FN_EF4  ||
    omnicode_target_flight_card_t *OMNI_RESTRICT out_card                                                            // | || [C.1.1] FN_EF5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EF6  ||
  omnicode_target_flight_card_t card;                                                                                // | || [C.1.1] EX_CRD  ||
  omnicode_target_cfg_t res_cfg = OMNI_TARGET_DEFAULT_CFG;                                                           // | || [C.1.1] EX_RCF  ||
  omnicode_target_source_t res_src = OMNI_TARGET_SRC_FALLBACK;                                                       // | || [C.1.1] EX_RSR  ||
  const enum omnicode_target_status card_st =                                                                        // | || [C.1.1] EX_BL1  ||
      omni_target_flight_card_resolved_(cfg, caller_src, &card, &res_cfg, &res_src);                                 // | || [C.1.1] EX_BL2  ||
  enum omnicode_target_status final_st;                                                                              // | || [C.1.1] EX_FST  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_TARGET_HALT);                                               // | || [C.1.1] EX_WHL  ||
    final_st = omni_target_t4_meet(card_st, OMNI_TARGET_ROLLBACK);                                                   // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_TARGET_HALT, OMNI_TARGET_ROLLBACK);                         // | || [C.1.1] EX_NMC  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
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
/** @brief Sandwich-Effect closing gate: routes through Block 4 Flight Card before Body commit. */                   // | || [C.1.1] DOC_EX  ||
OMNI_NODISCARD static inline enum omnicode_target_status                                                             // | || [C.1.1] RET_EX  ||
omni_target_execute(                                                                                                 // | || [C.1.1] FN_EX1  ||
    const omnicode_target_cfg_t *cfg,                                                                                // | || [C.1.1] FN_EX2  ||
    omnicode_target_cfg_t *OMNI_RESTRICT out_cfg,                                                                    // | || [C.1.1] FN_EX3  ||
    omnicode_target_source_t *OMNI_RESTRICT out_src,                                                                 // | || [C.1.1] FN_EX4  ||
    omnicode_target_flight_card_t *OMNI_RESTRICT out_card                                                            // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_target_execute_from(cfg, OMNI_TARGET_SRC_DATA, out_cfg, out_src, out_card);                          // ==| || [C.1.1] EX_DL1  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 0 Flight Card commits baton 0x01 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_target_is_ready(void) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_RDY  ||
  const omnicode_target_cfg_t act_cfg = OMNI_TARGET_DEFAULT_CFG;                                                     // | || [C.1.1] RDY_CF  ||
  omnicode_target_flight_card_t card;                                                                                // | || [C.1.1] RDY_CD  ||
  const enum omnicode_target_status st = omni_target_flight_card(&act_cfg, &card);                                   // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_TARGET_AWAIT) && (card.trit_lanes == (uint8_t)OMNI_CHASSIS_HOST_TRITS)                          // | || [C.1.1] RDY_OK1 ||
      && (card.commit_ok != 0U) && (card.baton_mask == (uint8_t)OMNI_TARGET_BATON_BIT);                            // ==| || [C.1.1] RDY_OK2 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
/** @brief Floor 1 chassis readiness alias delegating cleanly to omni_target_is_ready(). */                          // | || [C.1.1] DOC_CRD ||
OMNI_NODISCARD static inline bool omni_chassis_target_is_ready(void) OMNI_NOEXCEPT {                                 // | || [C.1.1] FN_CRD  ||
  return omni_target_is_ready();                                                                                   // ==| || [C.1.1] CRD_RET ||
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
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> known ISA, 64b ideal & 0xFF seal clear; baton 0x01 )   | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback, 32b step-down or allowed unk; 0x01 )  | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> stale rev, bad arch/ptr/null; baton 0 )    | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> 0/0xFF/0xFFFF poison, sizeof or 0xFF prelude seal breach)  | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 0 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives probe.h, chassis.h & ASM TUs verifiable header identity and clean C++ linkage closure.        | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[probe.h, chassis.h, capabilities.h]                 | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 1 Leaf 0 identity seal matching Block 1 @id. */                                   // | || [C.3.1] DOC_ID  ||
#define OMNI_CHASSIS_TARGET_HEADER_ID "omnicode.track0.bedrock.chassis.target.h"                                     // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 1 Leaf 0 Block 5 completion latch (1 = sealed, ASM-safe). */                           // | || [C.3.1] DOC_SL  ||
#define OMNI_CHASSIS_TARGET_SEALED OMNI_U_CONST(1)                                                                 // ==| || [C.3.1] SEALED  ||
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
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving CPU family, OS mode, pointer size & SIMD/crypto    : || [C.5] HUMAN     ||
// ||   :   capabilities hold cleanly before handing Leaf 0's 0x01 baton forward to probe.h and chassis.h.              : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating (Closing -> Audit -> Body) across   : || [C.5] ENGINE    ||
// ||   :   0xFF Floor 0 readiness, exporting HEADER_ID/SEALED and closing extern "C" cleanly at floor exit.            : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; known ISA, 64b ideal & 0xFF seal clear, baton 0x01 passed.   : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback, 32b step-down or allowed unk rests.   : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; stale rev, bad arch/plat/ptr or null sink refused.    : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; 0/0xFF/0xFFFF poison, sizeof skew or 0xFF seal breach locked.    : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key 1 Chronicles 6:65 (open:WEB) [C43.72[-++--]]                                             : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_CHASSIS_TARGET_H */
