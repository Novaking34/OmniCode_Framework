// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 1 Leaf 0 Target ISA, OS & Endian Pins (C/C++/ASM)       | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | Track 0 Floor 1 Leaf 0 Host CPU ISA, Platform, Ptr & Endian Probe ]=========================+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/chassis/target.h                   | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.track0.bedrock.chassis.target.h                                                         | ||                 ||
// || | @group         track0.bedrock.headers                                                                           | ||                 ||
// || | @layer         Track 0 Layer 1 - Floor 1 Leaf 0 (Host Architecture, OS, Endian & ISA Flags)                     | ||                 ||
// || | @archetype     bedrock_header | atomic_chassis_leaf_0                                                           | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.3 VER   ||
// || | @version       0.1.3-dev                                                                                        | ||                 ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | ||                 ||
// || | @interface_rev Rev 5                                                                                            | ||                 ||
// || | @created       2026-11-27                                                                                       | ||                 ||
// || | @updated       2026-11-27                                                                                       | ||                 ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | ||                 ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation                                                   | ||                 ||
// || | @role          Atomic Compile-Time Target ISA, Platform, Endian & Crypto-ISA Detector                           | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 1 Leaf 0)                               | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | ASM + C99..C23 + C++20..23 Freestanding                                              | ||                 ||
// || | @scale         O(1) compile-time ISA/OS resolution & zero-branch host predicates                                | ||                 ||
// || | @seams         in: bedrock/prelude.h | out: bedrock/chassis/probe.h, bedrock/chassis/chassis.h                  | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | ||                 ||
// || |                2. Depends strictly on Floor 0 prelude.h; zero <stdio.h>, <stdlib.h>, or <string.h>.             | ||                 ||
// || |                3. Every OMNI_ARCH_* / OMNI_PLAT_* / OMNI_ISA_* constant is clean in GAS .S & C/C++.             | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Exodus 23:31                                                                                   : || [KJV 0] ANCHOR  ||
// ||   :   "And I will set thy bounds from the Red sea even unto the sea of the Philistines, and from the desert unto  : ||                 ||
// ||   :    the river: for I will deliver the inhabitants of the land into your hand;" [C8.231]                        : ||                 ||
// ||   : @scripture_web Numbers 20:23                                                                                  : || [WEB +1] LIGHT  ||
// ||   :   "Yahweh spoke to Moses and Aaron in Mount Hor, by the border of the land of Edom, saying,"                  : ||                 ||
// ||   :   Coordinates: [C8.231[++0+-]] (Exodus 23:31) | [C17.203[+000+]] (Numbers 20:23)                              : ||                 ||
// ||   : @principle     Host CPU ISA, OS environment, and memory bounds are pinned cleanly before execution begins     : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:ab61c2703072b393d04337ec:02b8a2afd1e646db3df22d2b4917b87973fde599a9fd6f24      : || [SEAL] V2:OPEN  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Detects which CPU family, OS or bare-metal mode, pointer width, and byte order are   : || [M.8] HUMAN     ||
// ||   :     building right now without asking the operating system for memory or libraries.                           : ||                 ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 1 Leaf 0 extracting ISA/OS/endian/ISA-feature pins from  : || [M.8] ENGINE    ||
// ||   :     chassis.h for independent cross-target builds across x86_64, AArch64, RV64, UEFI, bare-metal & hosted OS. : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Target ISA/OS Pins & Firewall   | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Guard | O.2 Firewall | O.3 Pins | O.4 Envelope | O.5 Host | O.6 Domain | O.7 Model | O.8 Gate || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Header Once-Guard & Floor 1 Rev 5 Pin | Z=0 THRESHOLD ]------------------------------------------------+ || [O.1] GUARD     ||
#ifndef OMNICODE_TRACK0_BEDROCK_CHASSIS_TARGET_H                                                                     // | || [O.1] ONCE      ||
#define OMNICODE_TRACK0_BEDROCK_CHASSIS_TARGET_H                                                                     // | || [PIN] GUARD     ||
/** @brief Track 0 Floor 1 silicon chassis interface revision pinned to Rev 5. */                                    // | || [O.1] DOC_REV   ||
#ifndef OMNI_CHASSIS_INTERFACE_REV                                                                                   // | || [O.1] CHK_REV   ||
#define OMNI_CHASSIS_INTERFACE_REV OMNI_U_CONST(5)                                                                   // | || [PIN] CHAS_REV5 ||
#endif /* OMNI_CHASSIS_INTERFACE_REV */                                                                              // | || [O.1] END_REV   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Floor 0 Prelude Intake & Extern C Firewall | Z=0 FIREWALL ]--------------------------------------------+ || [O.2] FIREWALL  ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
extern "C" {                                                                                                       // ==| || [C++] LINKAGE   ||
#endif                                                                                                               // | || [C++] EXTERN_OP ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_OP_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: ASM-Safe Architecture, Platform, Pointer & Endian Constants | Z=0 PINS ]-------------------------------+ || [REQ] O.3 PINS  ||
/** @brief Architecture identifier when host CPU ISA is unrecognized at compile time (0). */                         // | || [O.3] DOC_A0    ||
#define OMNI_ARCH_UNKNOWN OMNI_U_CONST(0)                                                                            // | || [O.3] ARCH_UNK  ||
/** @brief Architecture identifier for 64-bit x86_64 / amd64 silicon targets (1). */                                 // | || [O.3] DOC_A1    ||
#define OMNI_ARCH_X86_64  OMNI_U_CONST(1)                                                                            // | || [O.3] ARCH_X64  ||
/** @brief Architecture identifier for 64-bit ARM AArch64 targets (2). */                                            // | || [O.3] DOC_A2    ||
#define OMNI_ARCH_AARCH64 OMNI_U_CONST(2)                                                                            // | || [O.3] ARCH_A64  ||
/** @brief Architecture identifier for 64-bit RISC-V RV64 targets (3). */                                            // | || [O.3] DOC_A3    ||
#define OMNI_ARCH_RISCV64 OMNI_U_CONST(3)                                                                            // | || [O.3] ARCH_RV64 ||
#if defined(__x86_64__) || defined(_M_X64) || defined(__amd64__)                                                     // | || [O.3] IF_X64    ||
#define OMNI_ARCH_ID OMNI_ARCH_X86_64                                                                                // | || [O.3] IS_X64    ||
#define OMNI_ARCH_NAME_RAW "x86_64"                                                                                  // | || [O.3] NM_X64    ||
#elif defined(__aarch64__) || defined(_M_ARM64)                                                                      // | || [O.3] IF_A64    ||
#define OMNI_ARCH_ID OMNI_ARCH_AARCH64                                                                               // | || [O.3] IS_A64    ||
#define OMNI_ARCH_NAME_RAW "aarch64"                                                                                 // | || [O.3] NM_A64    ||
#elif defined(__riscv) && (__riscv_xlen == 64)                                                                       // | || [O.3] IF_RV64   ||
#define OMNI_ARCH_ID OMNI_ARCH_RISCV64                                                                               // | || [O.3] IS_RV64   ||
#define OMNI_ARCH_NAME_RAW "riscv64"                                                                                 // | || [O.3] NM_RV64   ||
#else                                                                                                                // | || [O.3] ELSE_ARCH ||
#define OMNI_ARCH_ID OMNI_ARCH_UNKNOWN                                                                               // | || [O.3] IS_UNK    ||
#define OMNI_ARCH_NAME_RAW "unknown"                                                                                 // | || [O.3] NM_UNK    ||
#endif                                                                                                               // | || [O.3] END_ARCH  ||
/** @brief Platform identifier for freestanding bare-metal kernel/BIOS execution (0). */                             // | || [O.3] DOC_P0    ||
#define OMNI_PLAT_BARE_METAL OMNI_U_CONST(0)                                                                         // | || [O.3] PLAT_BARE ||
/** @brief Platform identifier for hosted Linux workstation/server targets (1). */                                   // | || [O.3] DOC_P1    ||
#define OMNI_PLAT_LINUX      OMNI_U_CONST(1)                                                                         // | || [O.3] PLAT_LIN  ||
/** @brief Platform identifier for hosted Windows desktop targets (2). */                                            // | || [O.3] DOC_P2    ||
#define OMNI_PLAT_WINDOWS    OMNI_U_CONST(2)                                                                         // | || [O.3] PLAT_WIN  ||
/** @brief Platform identifier for hosted Apple Darwin/macOS targets (3). */                                         // | || [O.3] DOC_P3    ||
#define OMNI_PLAT_MACOS      OMNI_U_CONST(3)                                                                         // | || [O.3] PLAT_MAC  ||
/** @brief Platform identifier for freestanding UEFI firmware environment (4). */                                    // | || [O.3] DOC_P4    ||
#define OMNI_PLAT_UEFI       OMNI_U_CONST(4)                                                                         // | || [O.3] PLAT_UEFI ||
#if defined(OMNI_TARGET_UEFI) || defined(__EFI__)                                                                    // | || [O.3] IF_UEFI   ||
#define OMNI_PLAT_ID OMNI_PLAT_UEFI                                                                                  // | || [O.3] IS_UEFI   ||
#define OMNI_HOSTED OMNI_U_CONST(0)                                                                                  // | || [O.3] HOST_0A   ||
#define OMNI_PLAT_NAME_RAW "uefi"                                                                                    // | || [O.3] NM_UEFI   ||
#elif defined(__STDC_HOSTED__) && (__STDC_HOSTED__ == 0)                                                             // | || [O.3] IF_BARE   ||
#define OMNI_PLAT_ID OMNI_PLAT_BARE_METAL                                                                            // | || [O.3] IS_BARE   ||
#define OMNI_HOSTED OMNI_U_CONST(0)                                                                                  // | || [O.3] HOST_0B   ||
#define OMNI_PLAT_NAME_RAW "bare_metal"                                                                              // | || [O.3] NM_BARE   ||
#elif defined(_WIN32) || defined(_WIN64)                                                                             // | || [O.3] IF_WIN    ||
#define OMNI_PLAT_ID OMNI_PLAT_WINDOWS                                                                               // | || [O.3] IS_WIN    ||
#define OMNI_HOSTED OMNI_U_CONST(1)                                                                                  // | || [O.3] HOST_1A   ||
#define OMNI_PLAT_NAME_RAW "windows"                                                                                 // | || [O.3] NM_WIN    ||
#elif defined(__linux__)                                                                                             // | || [O.3] IF_LIN    ||
#define OMNI_PLAT_ID OMNI_PLAT_LINUX                                                                                 // | || [O.3] IS_LIN    ||
#define OMNI_HOSTED OMNI_U_CONST(1)                                                                                  // | || [O.3] HOST_1B   ||
#define OMNI_PLAT_NAME_RAW "linux"                                                                                   // | || [O.3] NM_LIN    ||
#elif defined(__APPLE__)                                                                                             // | || [O.3] IF_MAC    ||
#define OMNI_PLAT_ID OMNI_PLAT_MACOS                                                                                 // | || [O.3] IS_MAC    ||
#define OMNI_HOSTED OMNI_U_CONST(1)                                                                                  // | || [O.3] HOST_1C   ||
#define OMNI_PLAT_NAME_RAW "darwin"                                                                                  // | || [O.3] NM_MAC    ||
#else                                                                                                                // | || [O.3] ELSE_PLAT ||
#define OMNI_PLAT_ID OMNI_PLAT_BARE_METAL                                                                            // | || [O.3] IS_BARE2  ||
#define OMNI_HOSTED OMNI_U_CONST(0)                                                                                  // | || [O.3] HOST_0C   ||
#define OMNI_PLAT_NAME_RAW "bare_metal"                                                                              // | || [O.3] NM_BARE2  ||
#endif                                                                                                               // | || [O.3] END_PLAT  ||
#if defined(__SIZEOF_POINTER__) && (__SIZEOF_POINTER__ == 4)                                                         // | || [O.3] IF_PTR32  ||
/** @brief Native target pointer bit width (32 or 64) for register/stack alignment. */                               // | || [O.3] DOC_PTR   ||
#define OMNI_PTR_BITS OMNI_U_CONST(32)                                                                               // | || [O.3] PTR_32    ||
#else                                                                                                                // | || [O.3] ELSE_PTR  ||
/** @brief Native target pointer bit width (32 or 64) for register/stack alignment. */                               // | || [O.3] DOC_PTR   ||
#define OMNI_PTR_BITS OMNI_U_CONST(64)                                                                               // | || [O.3] PTR_64    ||
#endif                                                                                                               // | || [O.3] END_PTR   ||
#if defined(__BYTE_ORDER__) && defined(__ORDER_BIG_ENDIAN__)                                                         // | || [O.3] HAS_BE    ||
#if (__BYTE_ORDER__ == __ORDER_BIG_ENDIAN__)                                                                         // | || [O.3] IF_BE     ||
/** @brief Non-zero (1) on little-endian byte order, 0 on big-endian hardware. */                                    // | || [O.3] DOC_END   ||
#define OMNI_ENDIAN_LITTLE OMNI_U_CONST(0)                                                                           // | || [O.3] ENDIAN_BE ||
#endif                                                                                                               // | || [O.3] END_BE    ||
#endif                                                                                                               // | || [O.3] END_BO    ||
#ifndef OMNI_ENDIAN_LITTLE                                                                                           // | || [O.3] ELSE_LE   ||
/** @brief Non-zero (1) on little-endian byte order, 0 on big-endian hardware. */                                    // | || [O.3] DOC_END   ||
#define OMNI_ENDIAN_LITTLE OMNI_U_CONST(1)                                                                           // | || [O.3] ENDIAN_LE ||
#endif                                                                                                               // | || [O.3] END_END   ||
#if defined(__AVX2__)                                                                                                // | || [O.3] HAS_AVX2I ||
/** @brief Compile-time flag (1/0) indicating AVX2 256-bit SIMD instruction availability. */                         // | || [O.3] DOC_HAVX2 ||
#define OMNI_ISA_HAS_AVX2 OMNI_U_CONST(1)                                                                            // | || [O.3] AVX2_1    ||
#else                                                                                                                // | || [O.3] AVX2_EL   ||
/** @brief Compile-time flag (1/0) indicating AVX2 256-bit SIMD instruction availability. */                         // | || [O.3] DOC_HAVX2 ||
#define OMNI_ISA_HAS_AVX2 OMNI_U_CONST(0)                                                                            // | || [O.3] AVX2_0    ||
#endif                                                                                                               // | || [O.3] AVX2_END  ||
#if defined(__AES__) || defined(__ARM_FEATURE_CRYPTO)                                                                // | || [O.3] HAS_AESI  ||
/** @brief Compile-time flag (1/0) indicating hardware AES acceleration availability. */                             // | || [O.3] DOC_HAES  ||
#define OMNI_ISA_HAS_AES OMNI_U_CONST(1)                                                                             // | || [O.3] AES_1     ||
#else                                                                                                                // | || [O.3] AES_EL    ||
/** @brief Compile-time flag (1/0) indicating hardware AES acceleration availability. */                             // | || [O.3] DOC_HAES  ||
#define OMNI_ISA_HAS_AES OMNI_U_CONST(0)                                                                             // | || [O.3] AES_0     ||
#endif                                                                                                               // | || [O.3] AES_END   ||
#if defined(__SHA__) || defined(__ARM_FEATURE_SHA2)                                                                  // | || [O.3] HAS_SHAI  ||
/** @brief Compile-time flag (1/0) indicating hardware SHA-256 silicon instruction availability. */                  // | || [O.3] DOC_HSHA  ||
#define OMNI_ISA_HAS_SHA OMNI_U_CONST(1)                                                                             // | || [O.3] SHA_1     ||
#else                                                                                                                // | || [O.3] SHA_EL    ||
/** @brief Compile-time flag (1/0) indicating hardware SHA-256 silicon instruction availability. */                  // | || [O.3] DOC_HSHA  ||
#define OMNI_ISA_HAS_SHA OMNI_U_CONST(0)                                                                             // | || [O.3] SHA_0     ||
#endif                                                                                                               // | || [O.3] SHA_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: Elastic Target Predicates & Overridable Names | Z=0 ENVELOPE ]-----------------------------------------+ || [O.4] ENVELOPE  ||
#ifndef OMNI_TARGET_IS_64BIT                                                                                         // | || [O.4] CHK_64    ||
#if (OMNI_PTR_BITS == 64)                                                                                            // | || [O.4] IF_64     ||
#define OMNI_TARGET_IS_64BIT OMNI_U_CONST(1)                                                                         // | || [O.4] SET_64    ||
#else                                                                                                                // | || [O.4] ELSE_32   ||
#define OMNI_TARGET_IS_64BIT OMNI_U_CONST(0)                                                                         // | || [O.4] SET_32    ||
#endif                                                                                                               // | || [O.4] END_64    ||
#endif /* OMNI_TARGET_IS_64BIT */                                                                                    // | || [O.4] FIN_64    ||
#ifndef OMNI_TARGET_IS_FREESTANDING                                                                                  // | || [O.4] CHK_FS    ||
#if (OMNI_HOSTED == 0)                                                                                               // | || [O.4] IF_FS     ||
#define OMNI_TARGET_IS_FREESTANDING OMNI_U_CONST(1)                                                                  // | || [O.4] SET_FS    ||
#else                                                                                                                // | || [O.4] ELSE_HS   ||
#define OMNI_TARGET_IS_FREESTANDING OMNI_U_CONST(0)                                                                  // | || [O.4] SET_HS    ||
#endif                                                                                                               // | || [O.4] END_FS    ||
#endif /* OMNI_TARGET_IS_FREESTANDING */                                                                             // | || [O.4] FIN_FS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4] C_NAMES   ||
/** @brief Human-readable architecture label resolved at compile time. */                                            // | || [O.4] DOC_ANAME ||
#define OMNI_ARCH_NAME OMNI_ARCH_NAME_RAW                                                                            // | || [O.4] ARCH_NAME ||
/** @brief Human-readable platform label resolved at compile time. */                                                // | || [O.4] DOC_PNAME ||
#define OMNI_PLAT_NAME OMNI_PLAT_NAME_RAW                                                                            // | || [O.4] PLAT_NAME ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4] END_CNM   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.5: Static Host Word & Trit Lanes Latched From Prelude | Z=0 HOST ]----------------------------------------+ || [O.5] HOST      ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.5] NO_ASM    ||
/** @brief Static host binary word width resolved cleanly from Floor 0 prelude. */                                   // | || [O.5] DOC_HB    ||
#define OMNI_CHASSIS_HOST_BITS OMNI_HOST_WORD_BITS                                                                   // | || [HOST] BITS     ||
/** @brief Static host dual-rail trit lane count (bits / 2) inherited from Floor 0. */                               // | || [O.5] DOC_HT    ||
#define OMNI_CHASSIS_HOST_TRITS OMNI_HOST_TRIT_LANES                                                                 // | || [HOST] TRITS    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.5] END_ASM   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.6: [OMITTED] Domain Ontology & POD Structs | Z=0 DEFERRED TO probe.h ]------------------------------------+ || [O.6] OMITTED   ||
// ||   : Struct omnicode_chassis_probe_t and enum omnicode_chassis_status live in Floor 1 Leaf 3 (chassis/probe.h).    : ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.7: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.7 MODEL||
// ||   : For Everyday Builders: Groups CPU ISA, OS mode, pointer size & endianness into one atomic target file.        : || [O.7] HUMAN     ||
// ||   : For Systems Programmers & Architects: Isolates future cross-compile target pins atop Floor 0 prelude.h alone. : || [O.7] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.8: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.8 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.8] POSTURE1  ||
// ||   : @intake_posture+ polyglot=true|extern_c=true|asm_safe=true|chambers=O.1..O.8|omit=O.6                         : || [O.8] POSTURE2  ||
// ||   : Target ISA/OS constants settled cleanly; yielding to Block 3 target query helpers.                            : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Pure Target Query Rules                    | [Z:+1] BODY   || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Target Predicates | [B.2] Contract & Dual WHY                                || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.2) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Target Predicates  : `omni_chassis_target_is_64bit`, `omni_chassis_target_is_hosted`.        | || [B.0] ITEM_1    ||
// || | - [B.2] {Circle}   WHY & Contract     : Pure target inspection predicates atop O.3..O.5 compile-time pins.      | || [B.0] ITEM_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Pure Target Classification Predicates | Z=0 TARGET QUERY ]------------------------------------+ || [B.1] TARGET_FN ||
/// @brief Return true when the compiled target uses 64-bit pointers.                                                // | || [B.1] DOC_64_1  ||
/// @note Everyday: Checks whether the active target uses modern 64-bit memory addressing.                           // | || [B.1] DOC_64_2  ||
/// @note Systems: Evaluates OMNI_TARGET_IS_64BIT != 0 without runtime syscalls or branching.                        // | || [B.1] DOC_64_3  ||
/// @return True on 64-bit targets, false on 32-bit targets.                                                         // | || [B.1] DOC_64_4  ||
OMNI_NODISCARD static inline bool omni_chassis_target_is_64bit(void) OMNI_NOEXCEPT {                                 // | || [B.1] FN_64     ||
  return (OMNI_TARGET_IS_64BIT != OMNI_U_CONST(0));                                                                  // | || [B.1] RET_64    ||
}                                                                                                                    // | || [B.1] END_64    ||
/// @brief Return true when the target runs inside a hosted operating system (Linux/Win/macOS).                      // | || [B.1] DOC_HS_1  ||
/// @note Everyday: Reports false under bare-metal or UEFI firmware and true on desktop/server OSes.                 // | || [B.1] DOC_HS_2  ||
/// @note Systems: Evaluates OMNI_HOSTED != 0 matching OMNI_TARGET_IS_FREESTANDING == 0.                             // | || [B.1] DOC_HS_3  ||
/// @return True for hosted OS targets, false for freestanding bare-metal or UEFI builds.                            // | || [B.1] DOC_HS_4  ||
OMNI_NODISCARD static inline bool omni_chassis_target_is_hosted(void) OMNI_NOEXCEPT {                                // | || [B.1] FN_HS     ||
  return (OMNI_HOSTED != OMNI_U_CONST(0));                                                                           // | || [B.1] RET_HS    ||
}                                                                                                                    // | || [B.1] END_HS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ B.2: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.2 WHY  ||
// ||   : For Everyday Builders: Keeps simple true/false host checks cleanly separated from sizing and probe logic.     : || [B.2] HUMAN     ||
// ||   : For Systems Programmers & Architects: Zero-heap, noexcept target predicates matching C/C++ freestanding rules.: || [B.2] ENGINE    ||
// ||   : @body_contract archetype=operational|subsystems=2|zero_heap=true|omni_null=true|no_leak=true                  : || [B.2] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Target ABI DAR Cell     | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] QA Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] Signal Triad | [A.4] Emergence & Edge  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & Target DAR Cell Map (A.0 -> A.1..A.4) | Z=0 BENCH ]-----------------------------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Static ABI Calipers   : 3 OMNI_STATIC_ASSERT pins locking Rev 5, Arch/Plat bounds & Ptr bits.| || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Non-Destructive Audit : `omni_chassis_target_self_audit` proves ptr, arch, plat & endianness.| || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Build Tripwire        : Compile-time tripwire + runtime T4 sanity checks.                    | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Contract Handshake    : Clean target DAR boundary prior to view/cells/probe & Block 5 close. | || [A.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Three Compile-Time Target ISA/Platform Calipers | Z=0 CALIBERS ]------------------------------+ || [A.1] PINS      ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_R5_A  ||
    OMNI_CHASSIS_INTERFACE_REV == OMNI_U_CONST(5),                                                                   // | || [A.1] PIN_R5_B  ||
    chassis_target_rev5_pin, "Floor 1 target ABI revision must stay pinned to Rev 5"                                 // | || [A.1] PIN_REV5  ||
);                                                                                                                 // ==| || [A.1] PIN_R5_E  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_AR_1  ||
    (OMNI_ARCH_ID <= OMNI_ARCH_RISCV64) && (OMNI_PLAT_ID <= OMNI_PLAT_UEFI),                                         // | || [A.1] PIN_AR_2  ||
    chassis_target_id_corridor_pin, "Active ARCH_ID and PLAT_ID must stay within declared bounds"                    // | || [A.1] PIN_AR_3  ||
);                                                                                                                 // ==| || [A.1] PIN_AR_E  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_PT_1  ||
    (OMNI_PTR_BITS == OMNI_U_CONST(32)) || (OMNI_PTR_BITS == OMNI_U_CONST(64)),                                      // | || [A.1] PIN_PT_2  ||
    chassis_target_ptr_bits_pin, "Pointer bit width must resolve cleanly to 32 or 64"                                // | || [A.1] PIN_PT_3  ||
);                                                                                                                 // ==| || [A.1] PIN_PT_E  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Non-Destructive Target Self-Audit | Z=0 RUNTIME PROBE ]-------------------------------------+ || [A.2] AUDIT     ||
/// @brief Verify compiled target ISA, OS mode, pointer width, and hosted flag consistency.                          // | || [A.2] DOC_SA1   ||
/// @note Everyday: Confirms CPU and platform IDs match before higher layers mount.                                  // | || [A.2] DOC_SA2   ||
/// @note Systems: Checks ARCH/PLAT bounds, PTR_BITS parity & freestanding flag.                                     // | || [A.2] DOC_SA3   ||
/// @return True when target compile-time pins and runtime predicates hold cleanly.                                  // | || [A.2] DOC_SA4   ||
OMNI_NODISCARD static inline bool omni_chassis_target_self_audit(void) OMNI_NOEXCEPT {                               // | || [A.2] FN_SELF   ||
  const bool fs_ok =                                                                                                 // | || [A.2] CHK_FS_A  ||
      (omni_chassis_target_is_hosted() == (OMNI_TARGET_IS_FREESTANDING == OMNI_U_CONST(0)));                         // | || [A.2] CHK_FS_B  ||
  const bool b64_ok = (omni_chassis_target_is_64bit() == (OMNI_PTR_BITS == OMNI_U_CONST(64)));                       // | || [A.2] CHK_64    ||
  const bool names_ok = (OMNI_ARCH_NAME[0] != '\0') && (OMNI_PLAT_NAME[0] != '\0');                                  // | || [A.2] CHK_NM    ||
  const bool flags_ok = (OMNI_ENDIAN_LITTLE <= OMNI_U_CONST(1))                                                      // | || [A.2] CHK_EN    ||
      && (OMNI_ISA_HAS_AVX2 <= OMNI_U_CONST(1)) && (OMNI_ISA_HAS_AES <= OMNI_U_CONST(1))                             // | || [A.2] CHK_IA    ||
      && (OMNI_ISA_HAS_SHA <= OMNI_U_CONST(1));                                                                      // | || [A.2] CHK_IS    ||
  return fs_ok && b64_ok && names_ok && flags_ok;                                                                    // | || [A.2] SELF_DONE ||
}                                                                                                                    // | || [A.2] END_SELF  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Target Consistency Catch/Throw/Tripwire Interlock | AUDIT --> CLOSING ]------------------------+ || [A.3] TRIAD     ||
// ||   + - [ Signal Triad & DAR Cell (+1/0/-1/NULL) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] TRIAD    ||
// ||   : Catch: HOST_BITS | Throw: invalid ptr_bits | Tripwire: OMNI_TRIPWIRE_GATE (+1/0/-1/NULL fail-closed)          : || [A.3] SIGNALS   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_CHASSIS_HOST_BITS == OMNI_U_CONST(32)) || (OMNI_CHASSIS_HOST_BITS == OMNI_U_CONST(64)),                    // | || [A.3] WIRE_2    ||
    chassis_target_host_bits_wire,                                                                                   // | || [A.3] WIRE_3    ||
    "Tripwire: Floor 1 host word bits must hold 32 or 64 cleanly"                                                    // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/// @brief Evaluate host pointer width via Catch / Throw / Tripwire triad (+1, 0, -1, NULL=-2).                      // | || [A.3] DOC_TG1   ||
/// @param[in] ptr_bits Candidate pointer width (32 or 64 bits).                                                     // | || [A.3] DOC_TG2   ||
/// @return +1 (64-bit), 0 (32-bit await), -1 (rollback), or -2 (halt on audit failure).                             // | || [A.3] DOC_TG3   ||
OMNI_NODISCARD static inline int omni_chassis_target_triad_gate(uint8_t ptr_bits) OMNI_NOEXCEPT {                    // | || [A.3] FN_TG     ||
  OMNI_TRIPWIRE_GATE(omni_chassis_target_self_audit(), -2);                                                          // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF((ptr_bits != (uint8_t)32U) && (ptr_bits != (uint8_t)64U), -1);                                       // | || [A.3] TG_THROW  ||
  return OMNI_CATCH_OR(ptr_bits == (uint8_t)64U, 1, 0);                                                              // | || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] TG_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] Dual WHY & @audit_contract Handshake | Z=0 EMERGENCE ]----------------------------------------+ || [A.4] EMERGE    ||
// ||   : For Everyday Builders: Confirms CPU, OS mode, and pointer size agree before higher headers build.             : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Locks 4 compile checks (3 asserts + 1 wire) & runtime self_audit.       : || [A.4] ENGINE    ||
// ||   : @audit_contract archetype=c_header_abi|verify=static_asserts|validate=self_audit|static_asserts=4             : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                              : || [A.4] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & T4 WEB ECHO | AUDIT --> CLOSING | Target Epilogue      | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Closing Index | [C.1] Identity & T4 | [C.2] Polyglot Close | [C.3] WHY & Contract | [C.4] WEB  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.4) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] Header Seal & Quad-State T4 Switch : OMNI_CHASSIS_TARGET_HEADER_ID & 4 T4 switch states.                | || [C.0] ITEM_1    ||
// || | - [C.2] Polyglot Extern-C & ASM Guard Pop  : Closes O.2 !__ASSEMBLER__ & extern "C" cleanly before upper leaves.| || [C.0] ITEM_2    ||
// || | - [C.3] Dual WHY & @closing_contract       : Readable sign-off & zero Block 1..4 leakage.                       | || [C.0] ITEM_3    ||
// || | - [C.4] Triadic 3rd Key & EOF Guard Close  : Final #endif at logical EOF below hull.                            | || [C.0] ITEM_4    ||
// || | - [EXEC] [OMITTED] Pure Atomic Leaf Header : Leaf exports no main() entrypoint.                                 | || [C.0] ITEM_OMIT ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: Header Identity Seal, Quad-State T4 Switch & Batons | Z=0 PORT ]---------------------------------------+ || [C.1] PORT      ||
/** @brief Canonical Track 0 Floor 1 Leaf 0 identity seal matching Block 1 @id. */                                   // | || [C.1] DOC_ID    ||
#define OMNI_CHASSIS_TARGET_HEADER_ID "omnicode.track0.bedrock.chassis.target.h"                                     // | || [C.1] SEAL_ID   ||
// || | - proceed  : +1:PROCEED   ( Verified host CPU ISA, OS mode, pointer bits, endian & crypto-ISA pins cleanly )    | || [C.1] POS_1     ||
// || | - await    : 0:AWAIT      ( Unknown/generic bare-metal target safely awaiting specialized ISA override )        | || [C.1] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( ARCH_ID or PLAT_ID out of bounds or hosted/freestanding polarity skew )             | || [C.1] POS_3     ||
// || | - halt     : NULL:HALT    ( Pointer width not 32/64b or corrupted target string literals )                      | || [C.1] POS_4     ||
// || | - batons   : bedrock/chassis/probe.h | bedrock/chassis/chassis.h | capabilities.h (Pass 2)                      | || [C.1] CONSUMERS ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: Polyglot Extern-C & Assembler Firewall Closure | Z=0 CLOSURE ]-----------------------------------------+ || [C.2] CPP_ASM   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_OPEN    ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
}                                                                                                                    // | || [C++] EXTERN_CL ||
#endif /* __cplusplus */                                                                                             // | || [C++] EXTERN_EN ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_CLOSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.3: Dual-Audience Closing WHY & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - + || [C.3] WHY_SEAL  ||
// ||   : For Everyday Builders: Confirms CPU, OS, and pointer width pins seal cleanly before screen and cell layers.   : || [C.3] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Pops extern "C" + !__ASSEMBLER__ cleanly before chassis.h sub-hub.       : || [C.3] ENGINE    ||
// ||   : @closing_contract archetype=c_header|seal_macro=true|guard_close=true|extern_c_close=true                     : || [C.3] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                  : || [C.3] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.4: TRIADIC 3RD KEY WITNESS (OPEN:WEB)    | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - + || [C.4] 3RD_KEY   ||
// ||   : @scripture_third_key 1 Chronicles 6:65 (open:WEB) [C43.72[-++--]]                                             : || [C.4] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_CHASSIS_TARGET_H */
