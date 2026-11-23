// +===================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Polyglot Split-Guard Orchestrator & Chassis Probe          | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +===================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]-------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                       | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/bedrock.h                       | || [M.1] FILE      ||
// || | @id            omnicode.track0.bedrock.orchestrator.h                                                        | || [M.2] IDENTITY  ||
// || | @group         track0.bedrock.headers                                                                        | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Modular Split-Guard C/C++/ASM Bedrock Orchestrator                          | || [M.2] LAYER     ||
// || | @archetype     orchestrator_header | split_guard_reentrant_dispatcher                                        | || [M.2] KIND      ||
// || | @version       0.1.3-dev                                                                                     | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                   | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                         | || [M.3] REV5 LOCK ||
// || | @created       2026-11-21                                                                                    | || [M.3] CREATED   ||
// || | @updated       2026-11-23                                                                                    | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                      | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                              | || [M.3] ORIGIN    ||
// || +--------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]-------------------------------+ || [Z:0] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation                                                | || [M.4] SYSTEM    ||
// || | @role          Demand-Driven Polyglot Routing, Chassis Self-Config & C/C++/Rust/Go/ASM ABI                   | || [M.4] ROLE      ||
// || | @maturity      Leg 0 Pass 1 Polyglot C/C++/ASM Split-Guard Orchestrator (ALLOC_ZERO_HEAP)                    | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | C99..C23 + C++20..23 + Rust #[repr(C)] + Go CGO + GAS/NASM Freestanding           | || [M.5] CHASSIS   ||
// || | @scale         O(1) compile-time limb bitmask dispatch + exact 12-byte host chassis probe                    | || [M.5] SCALE     ||
// || | @seams         peers: bedrock/bedrock.{omni,tape}, lib.rs | routes: {sentinels,scan,registers}               | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Rev 5; 140-col Block 1/2 Vault/Vestibule; <=100 code body).    | || [M.6] INVAR 1   ||
// || |                2. Zero <stdio.h>, <stdlib.h>, or <string.h>; ALLOC_ZERO_HEAP; 7-bit printable ASCII.         | || [M.6] INVAR 2   ||
// || |                3. Split-Guard Law: core types & chassis probe once-guarded; OMNI_BEDROCK_NEED_* re-entrant.  | || [M.6] INVAR 3   ||
// || +--------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - + || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Ephesians 4:16                                                                              : || [Z:-1] KJV (0)  ||
// ||   :   "From whom the whole body fitly joined together and compacted by that which every joint supplieth..."    : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Exodus 25:40                                                                                : || [Z:-1] WEB (+1) ||
// ||   :   "See that you make them after their pattern, which has been shown to you on the mountain."               : || [Z:-1] LIGHT    ||
// ||   : @principle     Modular body limbs join strictly on demand after the host pattern                           : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V1:24ce6bdb3bec79a0:1a1ff9b9229d6a25abdb20133a5e633061340704767212f2             : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                              : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Imagine a smart workshop breaker box that detects what power tools and screen     : || [M.8] HUMAN     ||
// ||   :     size you brought (80-col rescue TTY, 100-col compact terminal, or 140-col desktop) and powers on       : || [M.8] HUMAN     ||
// ||   :     only the modules you ask for without pulling in bulky clutter.                                         : || [M.8] HUMAN     ||
// ||   :   For Systems Programmers & Architects: Once-guarded ABI hub (C99..C23, C++20..23, Rust #[repr(C)],        : || [M.8] ENGINE    ||
// ||   :     Go CGO, GAS __ASSEMBLER__) paired with an unguarded Split-Guard OMNI_BEDROCK_NEED_* dispatcher.        : || [M.8] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
// +===================================================================================================================+===================+

// +===================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Polyglot Split-Guard & Chassis                  || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Guard | O.2 Firewall | O.3 Ladder & Chassis | O.4 Probe & Coherence | O.5 Model | O.6 Gate || [Z:0] BLUEPRINT ||
// +===================================================================================================================+===================+
// ||                                                                                                                  || [O.1] OPEN      ||
// || +---[ O.1: Threshold Declarations, Once-Guard & Assembly Constant Bridge | Z=0 MACHINE SURFACE ]---------------+ || [O.1] Z=0 BOX   ||
// || | Core types and chassis macros guard once; Block 3 re-enters on every #include for demand routing.            | || [O.1] INTENT    ||
#ifndef OMNICODE_TRACK0_BEDROCK_H                                                                                 // | || [O.1] GUARD     ||
#define OMNICODE_TRACK0_BEDROCK_H                                                                                 // | || [O.1] DEFINE    ||
#ifdef __ASSEMBLER__                                                                                              // | || [O.1] ASM_MODE  ||
#define OMNI_U_CONST(v) (v)                                                                                       // | || [O.1] ASM_LIT   ||
#else                                                                                                             // | || [O.1] C_MODE    ||
#define OMNI_U_CONST(v) (v##U)                                                                                    // | || [O.1] C_LIT     ||
#endif                                                                                                            // | || [O.1] END_MODE  ||
/** @brief Track 0 Bedrock header contract revision pinned to Rev 5. */                                           // | || [O.1] DOC_REV   ||
#define OMNI_BEDROCK_INTERFACE_REV OMNI_U_CONST(5)                                                                // | || [O.1] REV5_PIN  ||
/** @brief Track 0 ABI semantic major version shared with Rust, Go, and Assembly. */                              // | || [O.1] DOC_MAJ   ||
#define OMNI_BEDROCK_ABI_MAJOR OMNI_U_CONST(0)                                                                    // | || [O.1] ABI_MAJ   ||
/** @brief Track 0 ABI semantic minor version shared with Rust, Go, and Assembly. */                              // | || [O.1] DOC_MIN   ||
#define OMNI_BEDROCK_ABI_MINOR OMNI_U_CONST(1)                                                                    // | || [O.1] ABI_MIN   ||
#ifndef __ASSEMBLER__                                                                                             // | || [O.1] C_ONLY    ||
/** @brief Canonical movement-resilient Track 0 orchestrator header identifier. */                                // | || [O.1] DOC_ID    ||
#define OMNI_BEDROCK_HEADER_ID "omnicode.track0.bedrock.orchestrator.h"                                           // | || [O.1] HDR_ID    ||
#endif                                                                                                            // | || [O.1] END_C     ||
// || +--------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                  || [O.2] OPEN      ||
// || +---[ O.2: Intake Dependencies, Zero-Libc Firewall & Pass-2 Probes | Z=0 FIREWALL ]----------------------------+ || [O.2] Z=0 BOX   ||
// || | Tier 1: Strictly freestanding ISO C headers (<stddef.h>, <stdint.h>, C-only <stdbool.h>); Tier 2: NONE.      | || [O.2] FIREWALL  ||
// || | Guarded cleanly against __ASSEMBLER__ so .S assembly sources never ingest C headers or extern "C".           | || [O.2] ASM_SAFE  ||
#ifndef __ASSEMBLER__                                                                                             // | || [O.2] C_GUARD   ||
#include <stddef.h>                                                                                               // | || [O.2] TIER1_DEF ||
#include <stdint.h>                                                                                               // | || [O.2] TIER1_INT ||
#if !defined(__cplusplus)                                                                                         // | || [O.2] C_BOOL_IF ||
#include <stdbool.h>                                                                                              // | || [O.2] TIER1_BOOL||
#endif                                                                                                            // | || [O.2] C_BOOL_EN ||
#if defined(__has_include)                                                                                        // | || [O.2] PROBE_IF  ||
#define OMNI_HAS_INCLUDE_SUPPORTED 1                                                                              // | || [O.2] HAS_INC_1 ||
#if __has_include("bedrock/capabilities/capabilities.h")                                                          // | || [O.2] CAP_CHECK ||
/** @brief Non-zero when optional Leg 0 Pass 2 capabilities.h header exists on disk. */                           // | || [O.2] DOC_CAP   ||
#define OMNI_BEDROCK_AVAIL_CAPABILITIES 1                                                                         // | || [O.2] CAP_AVAIL ||
#else                                                                                                             // | || [O.2] CAP_ELSE  ||
#define OMNI_BEDROCK_AVAIL_CAPABILITIES 0                                                                         // | || [O.2] CAP_NONE  ||
#endif                                                                                                            // | || [O.2] CAP_END   ||
#if __has_include("bedrock/landmarks/landmarks.h")                                                                // | || [O.2] LMK_CHECK ||
/** @brief Non-zero when optional Leg 0 Pass 2 landmarks.h header exists on disk. */                              // | || [O.2] DOC_LMK   ||
#define OMNI_BEDROCK_AVAIL_LANDMARKS 1                                                                            // | || [O.2] LMK_AVAIL ||
#else                                                                                                             // | || [O.2] LMK_ELSE  ||
#define OMNI_BEDROCK_AVAIL_LANDMARKS 0                                                                            // | || [O.2] LMK_NONE  ||
#endif                                                                                                            // | || [O.2] LMK_END   ||
#else                                                                                                             // | || [O.2] PROBE_ELS ||
#define OMNI_HAS_INCLUDE_SUPPORTED 0                                                                              // | || [O.2] HAS_INC_0 ||
#define OMNI_BEDROCK_AVAIL_CAPABILITIES 0                                                                         // | || [O.2] CAP_NONE2 ||
#define OMNI_BEDROCK_AVAIL_LANDMARKS 0                                                                            // | || [O.2] LMK_NONE2 ||
#endif                                                                                                            // | || [O.2] PROBE_END ||
#ifdef __cplusplus                                                                                                // | || [O.2] CPP_OPEN  ||
extern "C" {                                                                                                      // | || [O.2] EXTERN_C  ||
#endif                                                                                                            // | || [O.2] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                       // | || [O.2] END_C     ||
// || +--------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                  || [O.3] OPEN      ||
// || +---[ O.3: Polyglot Ladder, Host Chassis Detection & Limb Bitmasks | Z=0 BOUNDS ]------------------------------+ || [O.3] Z=0 BOX   ||
// || | Integer ISA, platform, view-width & limb bitmask pins work verbatim in C, C++, Rust, Go CGO, and .S ASM.     | || [O.3] POLYGLOT  ||
/** @brief Architecture identifier when host CPU ISA is unrecognized at compile time (0). */                      // | || [O.3] DOC_A0    ||
#define OMNI_ARCH_UNKNOWN OMNI_U_CONST(0)                                                                         // | || [O.3] ARCH_UNK  ||
/** @brief Architecture identifier for 64-bit x86_64 / amd64 Silicon targets (1). */                              // | || [O.3] DOC_A1    ||
#define OMNI_ARCH_X86_64  OMNI_U_CONST(1)                                                                         // | || [O.3] ARCH_X64  ||
/** @brief Architecture identifier for 64-bit ARM AArch64 targets (2). */                                         // | || [O.3] DOC_A2    ||
#define OMNI_ARCH_AARCH64 OMNI_U_CONST(2)                                                                         // | || [O.3] ARCH_A64  ||
/** @brief Architecture identifier for 64-bit RISC-V RV64 targets (3). */                                         // | || [O.3] DOC_A3    ||
#define OMNI_ARCH_RISCV64 OMNI_U_CONST(3)                                                                         // | || [O.3] ARCH_RV64 ||
#if defined(__x86_64__) || defined(_M_X64) || defined(__amd64__)                                                  // | || [O.3] IF_X64    ||
#define OMNI_ARCH_ID OMNI_ARCH_X86_64                                                                             // | || [O.3] IS_X64    ||
#define OMNI_ARCH_NAME_RAW "x86_64"                                                                               // | || [O.3] NM_X64    ||
#elif defined(__aarch64__) || defined(_M_ARM64)                                                                   // | || [O.3] IF_A64    ||
#define OMNI_ARCH_ID OMNI_ARCH_AARCH64                                                                            // | || [O.3] IS_A64    ||
#define OMNI_ARCH_NAME_RAW "aarch64"                                                                              // | || [O.3] NM_A64    ||
#elif defined(__riscv) && (__riscv_xlen == 64)                                                                    // | || [O.3] IF_RV64   ||
#define OMNI_ARCH_ID OMNI_ARCH_RISCV64                                                                            // | || [O.3] IS_RV64   ||
#define OMNI_ARCH_NAME_RAW "riscv64"                                                                              // | || [O.3] NM_RV64   ||
#else                                                                                                             // | || [O.3] ELSE_ARCH ||
#define OMNI_ARCH_ID OMNI_ARCH_UNKNOWN                                                                            // | || [O.3] IS_UNK    ||
#define OMNI_ARCH_NAME_RAW "unknown"                                                                              // | || [O.3] NM_UNK    ||
#endif                                                                                                            // | || [O.3] END_ARCH  ||
/** @brief Platform identifier for freestanding bare-metal kernel/BIOS execution (0). */                          // | || [O.3] DOC_P0    ||
#define OMNI_PLAT_BARE_METAL OMNI_U_CONST(0)                                                                      // | || [O.3] PLAT_BARE ||
/** @brief Platform identifier for hosted Linux workstation/server targets (1). */                                // | || [O.3] DOC_P1    ||
#define OMNI_PLAT_LINUX      OMNI_U_CONST(1)                                                                      // | || [O.3] PLAT_LIN  ||
/** @brief Platform identifier for hosted Windows desktop targets (2). */                                         // | || [O.3] DOC_P2    ||
#define OMNI_PLAT_WINDOWS    OMNI_U_CONST(2)                                                                      // | || [O.3] PLAT_WIN  ||
/** @brief Platform identifier for hosted Apple Darwin/macOS targets (3). */                                      // | || [O.3] DOC_P3    ||
#define OMNI_PLAT_MACOS      OMNI_U_CONST(3)                                                                      // | || [O.3] PLAT_MAC  ||
/** @brief Platform identifier for freestanding UEFI firmware environment (4). */                                 // | || [O.3] DOC_P4    ||
#define OMNI_PLAT_UEFI       OMNI_U_CONST(4)                                                                      // | || [O.3] PLAT_UEFI ||
#if defined(OMNI_TARGET_UEFI) || defined(__EFI__)                                                                 // | || [O.3] IF_UEFI   ||
#define OMNI_PLAT_ID OMNI_PLAT_UEFI                                                                               // | || [O.3] IS_UEFI   ||
#define OMNI_HOSTED OMNI_U_CONST(0)                                                                               // | || [O.3] HOST_0A   ||
#define OMNI_PLAT_NAME_RAW "uefi"                                                                                 // | || [O.3] NM_UEFI   ||
#elif defined(__STDC_HOSTED__) && (__STDC_HOSTED__ == 0)                                                          // | || [O.3] IF_BARE   ||
#define OMNI_PLAT_ID OMNI_PLAT_BARE_METAL                                                                         // | || [O.3] IS_BARE   ||
#define OMNI_HOSTED OMNI_U_CONST(0)                                                                               // | || [O.3] HOST_0B   ||
#define OMNI_PLAT_NAME_RAW "bare_metal"                                                                           // | || [O.3] NM_BARE   ||
#elif defined(_WIN32) || defined(_WIN64)                                                                          // | || [O.3] IF_WIN    ||
#define OMNI_PLAT_ID OMNI_PLAT_WINDOWS                                                                            // | || [O.3] IS_WIN    ||
#define OMNI_HOSTED OMNI_U_CONST(1)                                                                               // | || [O.3] HOST_1A   ||
#define OMNI_PLAT_NAME_RAW "windows"                                                                              // | || [O.3] NM_WIN    ||
#elif defined(__linux__)                                                                                          // | || [O.3] IF_LIN    ||
#define OMNI_PLAT_ID OMNI_PLAT_LINUX                                                                              // | || [O.3] IS_LIN    ||
#define OMNI_HOSTED OMNI_U_CONST(1)                                                                               // | || [O.3] HOST_1B   ||
#define OMNI_PLAT_NAME_RAW "linux"                                                                                // | || [O.3] NM_LIN    ||
#elif defined(__APPLE__)                                                                                          // | || [O.3] IF_MAC    ||
#define OMNI_PLAT_ID OMNI_PLAT_MACOS                                                                              // | || [O.3] IS_MAC    ||
#define OMNI_HOSTED OMNI_U_CONST(1)                                                                               // | || [O.3] HOST_1C   ||
#define OMNI_PLAT_NAME_RAW "darwin"                                                                               // | || [O.3] NM_MAC    ||
#else                                                                                                             // | || [O.3] ELSE_PLAT ||
#define OMNI_PLAT_ID OMNI_PLAT_BARE_METAL                                                                         // | || [O.3] IS_BARE2  ||
#define OMNI_HOSTED OMNI_U_CONST(0)                                                                               // | || [O.3] HOST_0C   ||
#define OMNI_PLAT_NAME_RAW "bare_metal"                                                                           // | || [O.3] NM_BARE2  ||
#endif                                                                                                            // | || [O.3] END_PLAT  ||
#if defined(__SIZEOF_POINTER__) && (__SIZEOF_POINTER__ == 4)                                                      // | || [O.3] IF_PTR32  ||
/** @brief Native target pointer bit width (32 or 64) for register/stack alignment. */                            // | || [O.3] DOC_PTR   ||
#define OMNI_PTR_BITS OMNI_U_CONST(32)                                                                            // | || [O.3] PTR_32    ||
#else                                                                                                             // | || [O.3] ELSE_PTR  ||
/** @brief Native target pointer bit width (32 or 64) for register/stack alignment. */                            // | || [O.3] DOC_PTR   ||
#define OMNI_PTR_BITS OMNI_U_CONST(64)                                                                            // | || [O.3] PTR_64    ||
#endif                                                                                                            // | || [O.3] END_PTR   ||
#if defined(__BYTE_ORDER__) && defined(__ORDER_BIG_ENDIAN__)                                                      // | || [O.3] IF_ORDER  ||
#if (__BYTE_ORDER__ == __ORDER_BIG_ENDIAN__)                                                                      // | || [O.3] IF_BE     ||
/** @brief Non-zero (1) on little-endian byte order, 0 on big-endian hardware. */                                 // | || [O.3] DOC_END   ||
#define OMNI_ENDIAN_LITTLE OMNI_U_CONST(0)                                                                        // | || [O.3] ENDIAN_BE ||
#else                                                                                                             // | || [O.3] ELSE_LE1  ||
/** @brief Non-zero (1) on little-endian byte order, 0 on big-endian hardware. */                                 // | || [O.3] DOC_END   ||
#define OMNI_ENDIAN_LITTLE OMNI_U_CONST(1)                                                                        // | || [O.3] ENDIAN_LE1||
#endif                                                                                                            // | || [O.3] END_ORDER ||
#else                                                                                                             // | || [O.3] ELSE_LE   ||
/** @brief Non-zero (1) on little-endian byte order, 0 on big-endian hardware. */                                 // | || [O.3] DOC_END   ||
#define OMNI_ENDIAN_LITTLE OMNI_U_CONST(1)                                                                        // | || [O.3] ENDIAN_LE ||
#endif                                                                                                            // | || [O.3] END_END   ||
/** @brief Elasticity floor tier (min: headless/low-spec survival baseline, 0). */                                // | || [O.3] DOC_TMIN  ||
#define OMNI_TIER_MIN   OMNI_U_CONST(0)                                                                           // | || [O.3] TIER_MIN  ||
/** @brief Elasticity balanced workstation tier (ideal: standard desktop flow, 1). */                             // | || [O.3] DOC_TIDE  ||
#define OMNI_TIER_IDEAL OMNI_U_CONST(1)                                                                           // | || [O.3] TIER_IDE  ||
/** @brief Elasticity full-chassis performance tier (max: headroom ceiling, 2). */                                // | || [O.3] DOC_TMAX  ||
#define OMNI_TIER_MAX   OMNI_U_CONST(2)                                                                           // | || [O.3] TIER_MAX  ||
/** @brief Rescue/serial TTY operator column width (80 cols) matching 5-Block trim. */                            // | || [O.3] DOC_V80   ||
#define OMNI_VIEW_COLS_RESCUE    OMNI_U_CONST(80)                                                                 // | || [O.3] VIEW_80   ||
/** @brief Compact code/terminal operator column width (100 cols). */                                             // | || [O.3] DOC_V100  ||
#define OMNI_VIEW_COLS_COMPACT   OMNI_U_CONST(100)                                                                // | || [O.3] VIEW_100  ||
/** @brief Full Sovereign Vellum desktop/terminal operator column width (140 cols). */                            // | || [O.3] DOC_V140  ||
#define OMNI_VIEW_COLS_SOVEREIGN OMNI_U_CONST(140)                                                                // | || [O.3] VIEW_140  ||
/** @brief Limb bit 0: Tryte5 control & trap sentinels (0xF3..0xFF). */                                           // | || [O.3] DOC_B0    ||
#define OMNI_BEDROCK_BIT_SENTINELS       (OMNI_U_CONST(1) << 0)                                                   // | || [O.3] BIT_0     ||
/** @brief Limb bit 1: Zero-heap ASCII slice, radix decoders & vault collider. */                                 // | || [O.3] DOC_B1    ||
#define OMNI_BEDROCK_BIT_SCAN            (OMNI_U_CONST(1) << 1)                                                   // | || [O.3] BIT_1     ||
/** @brief Limb bit 2: 27 signed tribble registers & 208-byte RegBank ABI. */                                     // | || [O.3] DOC_B2    ||
#define OMNI_BEDROCK_BIT_REGISTERS       (OMNI_U_CONST(1) << 2)                                                   // | || [O.3] BIT_2     ||
/** @brief Limb bit 3: Dual TOML + Sovereign Tablet sentinel table reader. */                                     // | || [O.3] DOC_B3    ||
#define OMNI_BEDROCK_BIT_SENTINEL_READER (OMNI_U_CONST(1) << 3)                                                   // | || [O.3] BIT_3     ||
/** @brief Limb bit 4: Dual TOML + Sovereign Tablet register table reader. */                                     // | || [O.3] DOC_B4    ||
#define OMNI_BEDROCK_BIT_REG_READER      (OMNI_U_CONST(1) << 4)                                                   // | || [O.3] BIT_4     ||
/** @brief Limb bit 5: Optional Leg 0 Pass 2 hardware body capability probes. */                                  // | || [O.3] DOC_B5    ||
#define OMNI_BEDROCK_BIT_CAPABILITIES    (OMNI_U_CONST(1) << 5)                                                   // | || [O.3] BIT_5     ||
/** @brief Limb bit 6: Optional Leg 0 Pass 2 landmark registry probes. */                                         // | || [O.3] DOC_B6    ||
#define OMNI_BEDROCK_BIT_LANDMARKS       (OMNI_U_CONST(1) << 6)                                                   // | || [O.3] BIT_6     ||
#ifndef __ASSEMBLER__                                                                                             // | || [O.3] C_LADDER  ||
/** @brief Human-readable architecture label resolved at compile time. */                                         // | || [O.3] DOC_ANAME ||
#define OMNI_ARCH_NAME OMNI_ARCH_NAME_RAW                                                                         // | || [O.3] ARCH_NAME ||
/** @brief Human-readable platform label resolved at compile time. */                                             // | || [O.3] DOC_PNAME ||
#define OMNI_PLAT_NAME OMNI_PLAT_NAME_RAW                                                                         // | || [O.3] PLAT_NAME ||
#if defined(__cplusplus)                                                                                          // | || [O.3] IF_CXX    ||
#define OMNI_C_STD_TIER 0                                                                                         // | || [O.3] C_TIER_0  ||
#if (__cplusplus >= 202302L)                                                                                      // | || [O.3] CXX23_IF  ||
#define OMNI_CXX_STD_TIER 23                                                                                      // | || [O.3] CXX_23    ||
#elif (__cplusplus >= 202002L)                                                                                    // | || [O.3] CXX20_IF  ||
#define OMNI_CXX_STD_TIER 20                                                                                      // | || [O.3] CXX_20    ||
#elif (__cplusplus >= 201703L)                                                                                    // | || [O.3] CXX17_IF  ||
#define OMNI_CXX_STD_TIER 17                                                                                      // | || [O.3] CXX_17    ||
#else                                                                                                             // | || [O.3] CXX11_EL  ||
#define OMNI_CXX_STD_TIER 11                                                                                      // | || [O.3] CXX_11    ||
#endif                                                                                                            // | || [O.3] CXX_END   ||
#else                                                                                                             // | || [O.3] ELSE_C    ||
#define OMNI_CXX_STD_TIER 0                                                                                       // | || [O.3] CXX_0     ||
#if defined(__STDC_VERSION__) && (__STDC_VERSION__ >= 202311L)                                                    // | || [O.3] C23_IF    ||
#define OMNI_C_STD_TIER 23                                                                                        // | || [O.3] C_23      ||
#elif defined(__STDC_VERSION__) && (__STDC_VERSION__ >= 201710L)                                                  // | || [O.3] C17_IF    ||
#define OMNI_C_STD_TIER 17                                                                                        // | || [O.3] C_17      ||
#elif defined(__STDC_VERSION__) && (__STDC_VERSION__ >= 201112L)                                                  // | || [O.3] C11_IF    ||
#define OMNI_C_STD_TIER 11                                                                                        // | || [O.3] C_11      ||
#else                                                                                                             // | || [O.3] C99_EL    ||
#define OMNI_C_STD_TIER 9                                                                                         // | || [O.3] C_99      ||
#endif                                                                                                            // | || [O.3] C_END     ||
#endif                                                                                                            // | || [O.3] STD_END   ||
#if (OMNI_CXX_STD_TIER >= 17) || (OMNI_C_STD_TIER >= 23)                                                          // | || [O.3] ATTR_17   ||
/** @brief Require callers to inspect return values (C23/C++17 [[nodiscard]] ladder). */                          // | || [O.3] DOC_NOD   ||
#define OMNI_NODISCARD [[nodiscard]]                                                                              // | || [O.3] NOD_ON    ||
/** @brief Silence intentional unused-symbol diagnostics (C23/C++17 [[maybe_unused]]). */                         // | || [O.3] DOC_MU    ||
#define OMNI_MAYBE_UNUSED [[maybe_unused]]                                                                        // | || [O.3] MU_STD    ||
/** @brief Annotate intentional switch case fallthrough cleanly under -Wpedantic. */                              // | || [O.3] DOC_FT    ||
#define OMNI_FALLTHROUGH [[fallthrough]]                                                                          // | || [O.3] FT_STD    ||
#else                                                                                                             // | || [O.3] ATTR_OLD  ||
#define OMNI_NODISCARD                                                                                            // | || [O.3] NOD_OFF   ||
#if defined(__GNUC__) || defined(__clang__)                                                                       // | || [O.3] GNU_MU    ||
#define OMNI_MAYBE_UNUSED __attribute__((unused))                                                                 // | || [O.3] MU_GNU    ||
#else                                                                                                             // | || [O.3] NOMU      ||
#define OMNI_MAYBE_UNUSED                                                                                         // | || [O.3] MU_OFF    ||
#endif                                                                                                            // | || [O.3] MU_END    ||
#if (defined(__GNUC__) && (__GNUC__ >= 7)) || defined(__clang__)                                                  // | || [O.3] GNU_FT    ||
#define OMNI_FALLTHROUGH __attribute__((fallthrough))                                                             // | || [O.3] FT_GNU    ||
#else                                                                                                             // | || [O.3] NOFT      ||
#define OMNI_FALLTHROUGH ((void)0)                                                                                // | || [O.3] FT_OFF    ||
#endif                                                                                                            // | || [O.3] FT_END    ||
#endif                                                                                                            // | || [O.3] ATTR_END  ||
#if defined(__cplusplus) || (OMNI_C_STD_TIER >= 23)                                                               // | || [O.3] ALN_STD   ||
/** @brief Portable ISO alignment query across C99..C23 and C++20..C++23. */                                      // | || [O.3] DOC_ALN   ||
#define OMNI_ALIGNOF(T) alignof(T)                                                                                // | || [O.3] ALN_23    ||
#elif (OMNI_C_STD_TIER >= 11)                                                                                     // | || [O.3] ALN_11_IF ||
#define OMNI_ALIGNOF(T) _Alignof(T)                                                                               // | || [O.3] ALN_11    ||
#elif defined(__GNUC__) || defined(__clang__)                                                                     // | || [O.3] ALN_99_IF ||
#define OMNI_ALIGNOF(T) __extension__ __alignof__(T)                                                              // | || [O.3] ALN_99    ||
#else                                                                                                             // | || [O.3] ALN_ELS   ||
#define OMNI_ALIGNOF(T) sizeof(T)                                                                                 // | || [O.3] ALN_SZ    ||
#endif                                                                                                            // | || [O.3] ALN_END   ||
#if defined(__cplusplus)                                                                                          // | || [O.3] NOEX_IF   ||
/** @brief Zero-throw specifier for polyglot FFI helpers in C++ (empty in C). */                                  // | || [O.3] DOC_NOEX  ||
#define OMNI_NOEXCEPT noexcept                                                                                    // | || [O.3] NOEX_ON   ||
/** @brief Pointer aliasing hint (`restrict` in C99+, empty in C++). */                                           // | || [O.3] DOC_REST  ||
#define OMNI_RESTRICT                                                                                             // | || [O.3] REST_OFF  ||
/** @brief Type-safe null pointer literal (`nullptr` in C++/C23, `(void*)0` below). */                            // | || [O.3] DOC_NULL  ||
#define OMNI_NULL nullptr                                                                                         // | || [O.3] NULL_PTR  ||
#else                                                                                                             // | || [O.3] NOEX_EL   ||
#define OMNI_NOEXCEPT                                                                                             // | || [O.3] NOEX_OFF  ||
#define OMNI_RESTRICT restrict                                                                                    // | || [O.3] REST_ON   ||
#if (OMNI_C_STD_TIER >= 23)                                                                                       // | || [O.3] NULL_23IF ||
#define OMNI_NULL nullptr                                                                                         // | || [O.3] NULL_23   ||
#else                                                                                                             // | || [O.3] NULL_OLD  ||
#define OMNI_NULL ((void *)0)                                                                                     // | || [O.3] NULL_C99  ||
#endif                                                                                                            // | || [O.3] NULL_END  ||
#endif                                                                                                            // | || [O.3] C_CPP_END ||
/** @brief Explicit ABI calling convention extension hook for cross-OS FFI surfaces. */                           // | || [O.3] DOC_CALL  ||
#define OMNI_ABI_CALL                                                                                             // | || [O.3] ABI_CALL  ||
#ifndef OMNI_STATIC_ASSERT                                                                                        // | || [O.3] SA_GUARD  ||
#if defined(__cplusplus)                                                                                          // | || [O.3] SA_CXX    ||
#define OMNI_STATIC_ASSERT(cond, uid, msg) static_assert((cond), msg)                                             // | || [O.3] SA_CXX_OK ||
#elif (OMNI_C_STD_TIER >= 23)                                                                                     // | || [O.3] SA_C23    ||
#define OMNI_STATIC_ASSERT(cond, uid, msg) static_assert((cond), msg)                                             // | || [O.3] SA_C23_OK ||
#elif (OMNI_C_STD_TIER >= 11)                                                                                     // | || [O.3] SA_C11    ||
#define OMNI_STATIC_ASSERT(cond, uid, msg) _Static_assert((cond), msg)                                            // | || [O.3] SA_C11_OK ||
#else                                                                                                             // | || [O.3] SA_C99    ||
#define OMNI_STATIC_ASSERT(cond, uid, msg) typedef char omni_static_assert_##uid[(cond) ? 1 : -1]                 // | || [O.3] SA_C99_OK ||
#endif                                                                                                            // | || [O.3] SA_END    ||
#endif /* OMNI_STATIC_ASSERT */                                                                                   // | || [O.3] SA_DONE   ||
#if defined(__GNUC__) || defined(__clang__)                                                                       // | || [O.3] HINT_IF   ||
#define OMNI_LIKELY(x) __builtin_expect(!!(x), 1)                                                                 // | || [O.3] LIKELY    ||
#define OMNI_UNLIKELY(x) __builtin_expect(!!(x), 0)                                                               // | || [O.3] UNLIKELY  ||
#define OMNI_UNUSED __attribute__((unused))                                                                       // | || [O.3] UNUSED    ||
#else                                                                                                             // | || [O.3] HINT_ELS  ||
#define OMNI_LIKELY(x) (x)                                                                                        // | || [O.3] LIKELY_FB ||
#define OMNI_UNLIKELY(x) (x)                                                                                      // | || [O.3] UNLKY_FB  ||
#define OMNI_UNUSED                                                                                               // | || [O.3] UNUSED_FB ||
#endif                                                                                                            // | || [O.3] HINT_END  ||
// || +--------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                  || [O.4] OPEN      ||
// || +---[ O.4: Polyglot ABI Types, Self-Configuring Chassis Probe & Coherence | Z=0 SURFACE ]----------------------+ || [O.4] Z=0 BOX   ||
// || | Fixed 12-byte POD chassis struct (0 padding holes) shared across C, C++, Rust #[repr(C)], Go CGO, and ASM.   | || [O.4] ABI_POD   ||
/// @brief Fixed 12-byte compile-time host chassis descriptor (0 padding bytes).                                  // | || [O.4] DOC_STR1  ||
/// @note Everyday: Records host CPU/OS class and screen column bounds cleanly.                                   // | || [O.4] DOC_STR2  ||
/// @note Systems: Matches C++, Rust #[repr(C)], Go CGO, and ASM byte offsets 0..11.                              // | || [O.4] DOC_STR3  ||
struct omnicode_chassis_probe {                                                                                   // | || [O.4] CHASSIS_S ||
  uint8_t arch_id;       /**< Host CPU ISA ID (OMNI_ARCH_* constant; byte offset 0). */                           // | || [O.4] F_ARCH    ||
  uint8_t plat_id;       /**< Host OS/firmware ID (OMNI_PLAT_* constant; byte offset 1). */                       // | || [O.4] F_PLAT    ||
  uint8_t ptr_bits;      /**< Native pointer bit width (32 or 64; byte offset 2). */                              // | || [O.4] F_PTR     ||
  uint8_t endian_little; /**< Byte order flag (1=little-endian, 0=big-endian; byte offset 3). */                  // | || [O.4] F_END     ||
  uint8_t c_std_tier;    /**< Active ISO C tier (23/17/11/9 or 0 in C++; byte offset 4). */                       // | || [O.4] F_CSTD    ||
  uint8_t cxx_std_tier;  /**< Active ISO C++ tier (23/20/17/11 or 0 in C; byte offset 5). */                      // | || [O.4] F_CXXSTD  ||
  uint8_t hosted_env;    /**< Host flag (1=hosted OS, 0=bare/UEFI; byte offset 6). */                             // | || [O.4] F_HOSTED  ||
  uint8_t default_tier;  /**< Boot elasticity tier (OMNI_TIER_MIN at t=0; byte offset 7). */                      // | || [O.4] F_TIER    ||
  uint16_t view_cols_min;/**< Safe narrowest operator view column ceiling (80; bytes 8..9). */                    // | || [O.4] F_VMIN    ||
  uint16_t view_cols_max;/**< Wide desktop/TTY column ceiling (140; bytes 10..11). */                             // | || [O.4] F_VMAX    ||
};                                                                                                                // | || [O.4] END_STR   ||
typedef struct omnicode_chassis_probe omnicode_chassis_probe_t;                                                   // | || [O.4] TYPEDEF   ||
                                                                                                                  // | || [O.4] GAP_1     ||
/// @brief Captures deterministic host architecture, standard tier & viewport limits at t=0.                      // | || [O.4] DOC_FN1A  ||
/// @note Everyday: Builds the initial chassis card cleanly without disk I/O or heap allocation.                  // | || [O.4] DOC_FN1B  ||
/// @note Systems: Pure inline POD builder; safe across C99..C23, C++20..23 & freestanding.                       // | || [O.4] DOC_FN1C  ||
/// @return Fixed 12-byte omnicode_chassis_probe_t populated from compile-time probes.                            // | || [O.4] DOC_FN1R  ||
OMNI_NODISCARD static inline omnicode_chassis_probe_t                                                             // | || [O.4] FN1_DECL  ||
omni_chassis_probe_compile_time(void) OMNI_NOEXCEPT {                                                             // | || [O.4] FN_PROBE  ||
  omnicode_chassis_probe_t p;                                                                                     // | || [O.4] VAR_P     ||
  p.arch_id = (uint8_t)OMNI_ARCH_ID;                                                                              // | || [O.4] SET_ARCH  ||
  p.plat_id = (uint8_t)OMNI_PLAT_ID;                                                                              // | || [O.4] SET_PLAT  ||
  p.ptr_bits = (uint8_t)OMNI_PTR_BITS;                                                                            // | || [O.4] SET_PTR   ||
  p.endian_little = (uint8_t)OMNI_ENDIAN_LITTLE;                                                                  // | || [O.4] SET_END   ||
  p.c_std_tier = (uint8_t)OMNI_C_STD_TIER;                                                                        // | || [O.4] SET_C     ||
  p.cxx_std_tier = (uint8_t)OMNI_CXX_STD_TIER;                                                                    // | || [O.4] SET_CXX   ||
  p.hosted_env = (uint8_t)OMNI_HOSTED;                                                                            // | || [O.4] SET_HOST  ||
  p.default_tier = (uint8_t)OMNI_TIER_MIN;                                                                        // | || [O.4] SET_TIER  ||
  p.view_cols_min = (uint16_t)OMNI_VIEW_COLS_RESCUE;                                                              // | || [O.4] SET_VMIN  ||
  p.view_cols_max = (uint16_t)OMNI_VIEW_COLS_SOVEREIGN;                                                           // | || [O.4] SET_VMAX  ||
  return p;                                                                                                       // | || [O.4] RET_P     ||
}                                                                                                                 // | || [O.4] END_FN1   ||
                                                                                                                  // | || [O.4] GAP_2     ||
/// @brief Selects canonical 140/100/80 operator viewport width for the active terminal or screen.                // | || [O.4] DOC_FN2A  ||
/// @note Everyday: Keeps Sovereign frames intact on desktops and steps down cleanly.                             // | || [O.4] DOC_FN2B  ||
/// @param[in] term_cols Available display/terminal column count measured on the host.                            // | || [O.4] DOC_FN2P  ||
/// @return Canonical column budget (140, 100, or 80).                                                            // | || [O.4] DOC_FN2R  ||
OMNI_NODISCARD static inline uint16_t                                                                             // | || [O.4] FN2_DECL  ||
omni_chassis_select_view_cols(uint16_t term_cols) OMNI_NOEXCEPT {                                                 // | || [O.4] FN_VIEW   ||
  if (term_cols >= (uint16_t)OMNI_VIEW_COLS_SOVEREIGN) {                                                          // | || [O.4] IF_140    ||
    return (uint16_t)OMNI_VIEW_COLS_SOVEREIGN;                                                                    // | || [O.4] RET_140   ||
  }                                                                                                               // | || [O.4] END_140   ||
  if (term_cols >= (uint16_t)OMNI_VIEW_COLS_COMPACT) {                                                            // | || [O.4] IF_100    ||
    return (uint16_t)OMNI_VIEW_COLS_COMPACT;                                                                      // | || [O.4] RET_100   ||
  }                                                                                                               // | || [O.4] END_100   ||
  return (uint16_t)OMNI_VIEW_COLS_RESCUE;                                                                         // | || [O.4] RET_80    ||
}                                                                                                                 // | || [O.4] END_FN2   ||
                                                                                                                  // | || [O.4] GAP_3     ||
/* Split-Guard note: stays once-guarded here so Block 3 re-entry never redefines inline symbols. */               // | || [O.4] SPLIT_NT  ||
/// @brief Verifies transitive Bedrock DAG invariants for any computed limb bitmask.                              // | || [O.4] DOC_FN3A  ||
/// @note Everyday: Prevents high-level readers from starting without lower scanners.                             // | || [O.4] DOC_FN3B  ||
/// @note Systems: Checks downward prerequisites against OMNI_BEDROCK_BIT_* mask.                                 // | || [O.4] DOC_FN3C  ||
/// @param[in] mask Bitmask assembled by OMNI_BEDROCK_ACTIVE_MASK across #include stages.                         // | || [O.4] DOC_FN3P  ||
/// @return true when all active bits pass downward DAG bounds, false on error.                                   // | || [O.4] DOC_FN3R  ||
OMNI_NODISCARD static inline bool omni_bedrock_mask_is_coherent(unsigned mask) OMNI_NOEXCEPT {                    // | || [O.4] FN_COHER  ||
  if ((mask & OMNI_BEDROCK_BIT_SCAN) != 0U && (mask & OMNI_BEDROCK_BIT_SENTINELS) == 0U) {                        // | || [O.4] CHK_SCAN  ||
    return false;                                                                                                 // | || [O.4] FAIL_1    ||
  }                                                                                                               // | || [O.4] END_SCAN  ||
  if ((mask & OMNI_BEDROCK_BIT_REGISTERS) != 0U && (mask & OMNI_BEDROCK_BIT_SENTINELS) == 0U) {                   // | || [O.4] CHK_REG   ||
    return false;                                                                                                 // | || [O.4] FAIL_2    ||
  }                                                                                                               // | || [O.4] END_REG   ||
  if ((mask & OMNI_BEDROCK_BIT_SENTINEL_READER) != 0U) {                                                          // | || [O.4] IF_SRDR   ||
    const unsigned need = OMNI_BEDROCK_BIT_SENTINELS | OMNI_BEDROCK_BIT_SCAN;                                     // | || [O.4] NEED_S    ||
    if ((mask & need) != need) {                                                                                  // | || [O.4] CHK_SRDR  ||
      return false;                                                                                               // | || [O.4] FAIL_3    ||
    }                                                                                                             // | || [O.4] END_CHK3  ||
  }                                                                                                               // | || [O.4] END_SRDR  ||
  if ((mask & OMNI_BEDROCK_BIT_REG_READER) != 0U) {                                                               // | || [O.4] IF_RRDR   ||
    const unsigned need =                                                                                         // | || [O.4] NEED_R1   ||
        OMNI_BEDROCK_BIT_SENTINELS | OMNI_BEDROCK_BIT_SCAN | OMNI_BEDROCK_BIT_REGISTERS;                          // | || [O.4] NEED_R2   ||
    if ((mask & need) != need) {                                                                                  // | || [O.4] CHK_RRDR  ||
      return false;                                                                                               // | || [O.4] FAIL_4    ||
    }                                                                                                             // | || [O.4] END_CHK4  ||
  }                                                                                                               // | || [O.4] END_RRDR  ||
  return true;                                                                                                    // | || [O.4] RET_OK    ||
}                                                                                                                 // | || [O.4] END_FN3   ||
#ifdef __cplusplus                                                                                                // | || [O.4] CLOSE_CXX ||
}                                                                                                                 // | || [O.4] CLOSE_EXT ||
#endif                                                                                                            // | || [O.4] END_CXX   ||
#endif /* !__ASSEMBLER__ */                                                                                       // | || [O.4] END_C     ||
#endif /* OMNICODE_TRACK0_BEDROCK_H */                                                                            // | || [O.4] END_GUARD ||
// || +--------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                  || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] -------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Pulling all headers blindly once caused an old collision in `kernel.h/trit.h`.      : || [O.5] HUMAN     ||
// ||   :   This Split-Guard doorway also sizes the view cleanly (80 rescue TTY, 100 compact, 140 desktop).          : || [O.5] HUMAN     ||
// ||   : For Systems Programmers & Architects: Guarding core definitions once while leaving Block 3 unguarded       : || [O.5] ENGINE    ||
// ||   :   allows selective NEED_* accumulation while exposing C99..C23/C++20..23/Rust/Go/ASM-safe chassis ABI.     : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.5] FLOOR     ||
// ||                                                                                                                  || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] ----------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                               : || [O.6] PROMISE1  ||
// ||   : @intake_posture polyglot=true|extern_c=true|asm_safe=true                                                  : || [O.6] PROMISE2  ||
// ||   : Once-guarded core ABI & 12B chassis probe settled cleanly; yielding custody to re-entrant Block 3 DAG.     : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.6] FLOOR     ||
// +===================================================================================================================+===================+

// +===================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [EXEC] SYNTYNE | BODY --> AUDIT | Re-Entrant Dispatcher                                    || [Z:+1] BODY     ||
// +===================================================================================================================+===================+
// ||                                                                                                                  || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart | Z=0 HEAD ]---------------------------------------------------------------------+ || [B.0] Z=0 BOX   ||
// || | Route [B.1] Aggregate Need -> [B.2] Downward DAG Closure -> [B.3] Bottom-Up Leaf Routing                     | || [B.0] FLOW      ||
// || | Re-entrant dispatcher runs OUTSIDE include guard & extern C; leaves hold their own guards.                   | || [B.0] REENTRY   ||
// || +--------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                  || [B.1] OPEN      ||
// || +---[ B.1: [Square] Aggregate Limb Demand Expansion | Z=0 COGS ]-----------------------------------------------+ || [B.1] Z=0 BOX   ||
// || | Expand OMNI_BEDROCK_NEED_ALL and OMNI_BEDROCK_NEED_READERS before downward transitive DAG closure.           | || [B.1] ROLE      ||
#if defined(OMNI_BEDROCK_NEED_ALL) && (OMNI_BEDROCK_NEED_ALL)                                                     // | || [B.1] ALL_IF    ||
#ifndef OMNI_BEDROCK_NEED_READERS                                                                                 // | || [B.1] NEED_RDRS ||
#define OMNI_BEDROCK_NEED_READERS 1                                                                               // | || [B.1] SET_RDRS  ||
#endif                                                                                                            // | || [B.1] END_RDRS  ||
#ifndef OMNI_BEDROCK_NEED_CAPABILITIES                                                                            // | || [B.1] NEED_CAP  ||
#define OMNI_BEDROCK_NEED_CAPABILITIES 1                                                                          // | || [B.1] SET_CAP   ||
#endif                                                                                                            // | || [B.1] END_CAP   ||
#ifndef OMNI_BEDROCK_NEED_LANDMARKS                                                                               // | || [B.1] NEED_LND  ||
#define OMNI_BEDROCK_NEED_LANDMARKS 1                                                                             // | || [B.1] SET_LND   ||
#endif                                                                                                            // | || [B.1] END_LND   ||
#endif                                                                                                            // | || [B.1] ALL_END   ||
#if defined(OMNI_BEDROCK_NEED_READERS) && (OMNI_BEDROCK_NEED_READERS)                                             // | || [B.1] RDRS_IF   ||
#ifndef OMNI_BEDROCK_NEED_SENTINEL_READER                                                                         // | || [B.1] NEED_SR   ||
#define OMNI_BEDROCK_NEED_SENTINEL_READER 1                                                                       // | || [B.1] SET_SR    ||
#endif                                                                                                            // | || [B.1] END_SR    ||
#ifndef OMNI_BEDROCK_NEED_REG_READER                                                                              // | || [B.1] NEED_RR   ||
#define OMNI_BEDROCK_NEED_REG_READER 1                                                                            // | || [B.1] SET_RR    ||
#endif                                                                                                            // | || [B.1] END_RR    ||
#endif                                                                                                            // | || [B.1] RDRS_END  ||
// || +--------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                  || [B.2] OPEN      ||
// || +---[ B.2: <Triangle> Transitive Downward DAG Closure | Z=0 COGS ]---------------------------------------------+ || [B.2] Z=0 BOX   ||
// || | Propagate downward requirements across Bedrock DAG layers cleanly (readers -> registers/scan -> sentinels).  | || [B.2] DAG_RULE  ||
#if defined(OMNI_BEDROCK_NEED_SENTINEL_READER) && (OMNI_BEDROCK_NEED_SENTINEL_READER)                             // | || [B.2] SR_IF     ||
#ifndef OMNI_BEDROCK_NEED_SENTINELS                                                                               // | || [B.2] SR_SENT   ||
#define OMNI_BEDROCK_NEED_SENTINELS 1                                                                             // | || [B.2] SET_S1    ||
#endif                                                                                                            // | || [B.2] END_S1    ||
#ifndef OMNI_BEDROCK_NEED_SCAN                                                                                    // | || [B.2] SR_SCAN   ||
#define OMNI_BEDROCK_NEED_SCAN 1                                                                                  // | || [B.2] SET_SC1   ||
#endif                                                                                                            // | || [B.2] END_SC1   ||
#endif                                                                                                            // | || [B.2] SR_END    ||
#if defined(OMNI_BEDROCK_NEED_REG_READER) && (OMNI_BEDROCK_NEED_REG_READER)                                       // | || [B.2] RR_IF     ||
#ifndef OMNI_BEDROCK_NEED_REGISTERS                                                                               // | || [B.2] RR_REG    ||
#define OMNI_BEDROCK_NEED_REGISTERS 1                                                                             // | || [B.2] SET_REG   ||
#endif                                                                                                            // | || [B.2] END_REG   ||
#ifndef OMNI_BEDROCK_NEED_SCAN                                                                                    // | || [B.2] RR_SCAN   ||
#define OMNI_BEDROCK_NEED_SCAN 1                                                                                  // | || [B.2] SET_SC2   ||
#endif                                                                                                            // | || [B.2] END_SC2   ||
#endif                                                                                                            // | || [B.2] RR_END    ||
#if defined(OMNI_BEDROCK_NEED_REGISTERS) && (OMNI_BEDROCK_NEED_REGISTERS)                                         // | || [B.2] REG_IF    ||
#ifndef OMNI_BEDROCK_NEED_SENTINELS                                                                               // | || [B.2] REG_SENT  ||
#define OMNI_BEDROCK_NEED_SENTINELS 1                                                                             // | || [B.2] SET_S2    ||
#endif                                                                                                            // | || [B.2] END_S2    ||
#endif                                                                                                            // | || [B.2] REG_END   ||
#if defined(OMNI_BEDROCK_NEED_SCAN) && (OMNI_BEDROCK_NEED_SCAN)                                                   // | || [B.2] SCAN_IF   ||
#ifndef OMNI_BEDROCK_NEED_SENTINELS                                                                               // | || [B.2] SC_SENT   ||
#define OMNI_BEDROCK_NEED_SENTINELS 1                                                                             // | || [B.2] SET_S3    ||
#endif                                                                                                            // | || [B.2] END_S3    ||
#endif                                                                                                            // | || [B.2] SCAN_END  ||
// || +--------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||                                                                                                                  || [B.3] OPEN      ||
// || +---[ B.3: {Circle} Bottom-Up Leaf Header Routing | Z=0 COGS ]-------------------------------------------------+ || [B.3] Z=0 BOX   ||
// || | Include requested leaves bottom-up; scan.h routes into .S ASM while C-only leaves guard !__ASSEMBLER__.      | || [B.3] ROUTE_ASM ||
#ifndef __ASSEMBLER__                                                                                             // | || [B.3] NOASM_1   ||
#if defined(OMNI_BEDROCK_NEED_SENTINELS) && (OMNI_BEDROCK_NEED_SENTINELS)                                         // | || [B.3] NEED_S    ||
#include "bedrock/sentinels/sentinels.h"                                                                          // | || [B.3] INC_SENT  ||
#endif                                                                                                            // | || [B.3] END_S     ||
#endif /* !__ASSEMBLER__ */                                                                                       // | || [B.3] NOASM_E1  ||
#if defined(OMNI_BEDROCK_NEED_SCAN) && (OMNI_BEDROCK_NEED_SCAN)                                                   // | || [B.3] NEED_SC   ||
#include "bedrock/scan.h"                                                                                         // | || [B.3] INC_SCAN  ||
#endif                                                                                                            // | || [B.3] END_SC    ||
#ifndef __ASSEMBLER__                                                                                             // | || [B.3] NOASM_2   ||
#if defined(OMNI_BEDROCK_NEED_REGISTERS) && (OMNI_BEDROCK_NEED_REGISTERS)                                         // | || [B.3] NEED_REG  ||
#include "bedrock/registers/registers.h"                                                                          // | || [B.3] INC_REG   ||
#endif                                                                                                            // | || [B.3] END_REG   ||
#if defined(OMNI_BEDROCK_NEED_SENTINEL_READER) && (OMNI_BEDROCK_NEED_SENTINEL_READER)                             // | || [B.3] NEED_SR   ||
#include "bedrock/sentinels/reader.h"                                                                             // | || [B.3] INC_SR    ||
#endif                                                                                                            // | || [B.3] END_SR    ||
#if defined(OMNI_BEDROCK_NEED_REG_READER) && (OMNI_BEDROCK_NEED_REG_READER)                                       // | || [B.3] NEED_RR   ||
#include "bedrock/registers/reader.h"                                                                             // | || [B.3] INC_RR    ||
#endif                                                                                                            // | || [B.3] END_RR    ||
#if defined(OMNI_BEDROCK_NEED_CAPABILITIES) && (OMNI_BEDROCK_NEED_CAPABILITIES)                                   // | || [B.3] NEED_CAP  ||
#if OMNI_BEDROCK_AVAIL_CAPABILITIES                                                                               // | || [B.3] AVAIL_CP  ||
#include "bedrock/capabilities/capabilities.h"                                                                    // | || [B.3] INC_CAP   ||
#endif                                                                                                            // | || [B.3] END_ACP   ||
#endif                                                                                                            // | || [B.3] END_CAP   ||
#if defined(OMNI_BEDROCK_NEED_LANDMARKS) && (OMNI_BEDROCK_NEED_LANDMARKS)                                         // | || [B.3] NEED_LND  ||
#if OMNI_BEDROCK_AVAIL_LANDMARKS                                                                                  // | || [B.3] AVAIL_LN  ||
#include "bedrock/landmarks/landmarks.h"                                                                          // | || [B.3] INC_LND   ||
#endif                                                                                                            // | || [B.3] END_ALN   ||
#endif                                                                                                            // | || [B.3] END_LND   ||
#endif /* !__ASSEMBLER__ */                                                                                       // | || [B.3] NOASM_E2  ||
// || +--------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||                                                                                                                  || [Z:-1] OPEN     ||
// ||   + - [ WHY: Dual-Audience Dispatcher Rationale | Z=-1 SANCTUARY ] --------------------------------------------+ || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Request only the parts you need instead of pulling every header at once.            : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Keeping Block 3 unguarded outside extern C supports additive         : || [Z:-1] ENGINE   ||
// ||   :   demand accumulation across C/C++/Rust/Go FFI while letting .S ASM assemble clean scan constants.         : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
// ||                                                                                                                  || [Z:-1] GATE     ||
// ||   + - [ Contract & Block 4 Handoff | Z=-1 SANCTUARY ] ---------------------------------------------------------+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=3|no_leak=true|zero_heap=true                              : || [Z:-1] PROMISE  ||
// ||   : BODY --> AUDIT routes leaf limbs cleanly without hosted libc or Block 4/5 leaks.                           : || [Z:-1] READY    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
// +===================================================================================================================+===================+

// +===================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | Static ABI Pins, Re-Entrant Mask & Signal Triad            | [Z:+1] OUTER HULL || [Z:+1] QA BENCH ||
// +===================================================================================================================+===================+
// || +---[ A.0: QA INDEX, SIGNAL TRIAD & AUDIT --> CLOSING GATE | T4 INTERLOCK ]------------------------------------+ || [A.0] Z=0 INDEX ||
// || | WHY Everyday: Built-in circuit checks confirm the parts match before anything downstream runs.               | || [A.0] EVERYDAY  ||
// || | WHY Systems: Separates Verification (static ABI), Validation (re-entrant mask & preflight), and T4 Triad.    | || [A.0] SYSTEMS   ||
// || | [A.1] Static ABI Pins | [A.2] Re-Entrant Active Mask & Preflight | [A.3] Catch/Throw/Tripwire & T4 Interlock | || [A.0] MAP       ||
// || | @audit_contract archetype=c_header_orchestrator|verify=static_asserts|validate=preflight_mask                | || [A.0] CONTRACT  ||
// || | @audit_contract+ static_asserts=3|self_audit=true|signal_triad=true|t4_tripwires=true                        | || [A.0] CONTRACT+ ||
// || | @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true                                            | || [A.0] CONTRACT2 ||
// || +--------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                  || [A.1] OPEN      ||
// || +---[ A.1: Verification - Compile-Time Bitmask, Rev 5 & Probe ABI Pins | Z=0 VERIFY ]--------------------------+ || [A.1] Z=0 VER   ||
// || | Once-guarded compile-time proofs lock 7 orthogonal limb bits (0x7F), Rev 5, and 12B host chassis probe ABI.  | || [A.1] NOTE      ||
#ifndef OMNICODE_TRACK0_BEDROCK_AUDIT_ONCE                                                                        // | || [A.1] ONCE_IFN  ||
#define OMNICODE_TRACK0_BEDROCK_AUDIT_ONCE OMNI_U_CONST(1)                                                        // | || [A.1] ONCE_DEF  ||
#ifndef __ASSEMBLER__                                                                                             // | || [A.1] C_GUARD   ||
OMNI_STATIC_ASSERT(                                                                                               // | || [A.1] ASSERT_1A ||
    (OMNI_BEDROCK_BIT_SENTINELS | OMNI_BEDROCK_BIT_SCAN |                                                         // | || [A.1] ASSERT_1B ||
     OMNI_BEDROCK_BIT_REGISTERS | OMNI_BEDROCK_BIT_SENTINEL_READER |                                              // | || [A.1] ASSERT_1C ||
     OMNI_BEDROCK_BIT_REG_READER | OMNI_BEDROCK_BIT_CAPABILITIES |                                                // | || [A.1] ASSERT_1D ||
     OMNI_BEDROCK_BIT_LANDMARKS) == 0x7FU,                                                                        // | || [A.1] ASSERT_1E ||
    bedrock_bitmask_contiguous_7_bits,                                                                            // | || [A.1] ASSERT_1F ||
    "Bedrock active limb bitmask must form 7 distinct orthogonal bits (0x7F)"                                     // | || [A.1] ASSERT_1G ||
);                                                                                                                // | || [A.1] ASSERT_1H ||
OMNI_STATIC_ASSERT(                                                                                               // | || [A.1] ASSERT_2A ||
    OMNI_BEDROCK_INTERFACE_REV == 5U,                                                                             // | || [A.1] ASSERT_2B ||
    bedrock_rev5_pinned,                                                                                          // | || [A.1] ASSERT_2C ||
    "Track 0 Bedrock orchestrator must declare Rev 5 alignment"                                                   // | || [A.1] ASSERT_2D ||
);                                                                                                                // | || [A.1] ASSERT_2E ||
OMNI_STATIC_ASSERT(                                                                                               // | || [A.1] ASSERT_3A ||
    sizeof(omnicode_chassis_probe_t) == 12U,                                                                      // | || [A.1] ASSERT_3B ||
    bedrock_chassis_probe_12b,                                                                                    // | || [A.1] ASSERT_3C ||
    "omnicode_chassis_probe_t must stay exact 12 bytes across C/C++/Rust/Go/ASM"                                  // | || [A.1] ASSERT_3D ||
);                                                                                                                // | || [A.1] ASSERT_3E ||
#endif /* !__ASSEMBLER__ */                                                                                       // | || [A.1] END_C     ||
#endif /* OMNICODE_TRACK0_BEDROCK_AUDIT_ONCE */                                                                   // | || [A.1] END_ONCE  ||
// || +--------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                  || [A.2] OPEN      ||
// || +---[ A.2: Validation - Re-Entrant Active Limb Bitmask & Preflight Gate | Z=0 VALIDATE ]-----------------------+ || [A.2] Z=0 VAL   ||
// || | Recomputed on every re-entrant include without trailing backslashes so C99..C23, C++23, Rust & GAS parse.    | || [A.2] NOTE      ||
#ifdef OMNI_BEDROCK_HAS_SENTINELS                                                                                 // | || [A.2] UN_SENT   ||
#undef OMNI_BEDROCK_HAS_SENTINELS                                                                                 // | || [A.2] UD_SENT   ||
#endif                                                                                                            // | || [A.2] EI_SENT   ||
#ifdef OMNI_BEDROCK_ACT_SENTINELS                                                                                 // | || [A.2] UNA_SENT  ||
#undef OMNI_BEDROCK_ACT_SENTINELS                                                                                 // | || [A.2] UDA_SENT  ||
#endif                                                                                                            // | || [A.2] EIA_SENT  ||
#ifdef OMNICODE_TRACK0_BEDROCK_SENTINELS_H                                                                        // | || [A.2] IF_SENT   ||
#define OMNI_BEDROCK_HAS_SENTINELS OMNI_U_CONST(1)                                                                // | || [A.2] HAS_SENT1 ||
#define OMNI_BEDROCK_ACT_SENTINELS OMNI_BEDROCK_BIT_SENTINELS                                                     // | || [A.2] ACT_SENT1 ||
#else                                                                                                             // | || [A.2] EL_SENT   ||
#define OMNI_BEDROCK_HAS_SENTINELS OMNI_U_CONST(0)                                                                // | || [A.2] HAS_SENT0 ||
#define OMNI_BEDROCK_ACT_SENTINELS OMNI_U_CONST(0)                                                                // | || [A.2] ACT_SENT0 ||
#endif                                                                                                            // | || [A.2] EN_SENT   ||
#ifdef OMNI_BEDROCK_HAS_SCAN                                                                                      // | || [A.2] UN_SCAN   ||
#undef OMNI_BEDROCK_HAS_SCAN                                                                                      // | || [A.2] UD_SCAN   ||
#endif                                                                                                            // | || [A.2] EI_SCAN   ||
#ifdef OMNI_BEDROCK_ACT_SCAN                                                                                      // | || [A.2] UNA_SCAN  ||
#undef OMNI_BEDROCK_ACT_SCAN                                                                                      // | || [A.2] UDA_SCAN  ||
#endif                                                                                                            // | || [A.2] EIA_SCAN  ||
#ifdef OMNICODE_TRACK0_BEDROCK_SCAN_H                                                                             // | || [A.2] IF_SCAN   ||
#define OMNI_BEDROCK_HAS_SCAN OMNI_U_CONST(1)                                                                     // | || [A.2] HAS_SCAN1 ||
#define OMNI_BEDROCK_ACT_SCAN OMNI_BEDROCK_BIT_SCAN                                                               // | || [A.2] ACT_SCAN1 ||
#else                                                                                                             // | || [A.2] EL_SCAN   ||
#define OMNI_BEDROCK_HAS_SCAN OMNI_U_CONST(0)                                                                     // | || [A.2] HAS_SCAN0 ||
#define OMNI_BEDROCK_ACT_SCAN OMNI_U_CONST(0)                                                                     // | || [A.2] ACT_SCAN0 ||
#endif                                                                                                            // | || [A.2] EN_SCAN   ||
#ifdef OMNI_BEDROCK_HAS_REGISTERS                                                                                 // | || [A.2] UN_REG    ||
#undef OMNI_BEDROCK_HAS_REGISTERS                                                                                 // | || [A.2] UD_REG    ||
#endif                                                                                                            // | || [A.2] EI_REG    ||
#ifdef OMNI_BEDROCK_ACT_REGISTERS                                                                                 // | || [A.2] UNA_REG   ||
#undef OMNI_BEDROCK_ACT_REGISTERS                                                                                 // | || [A.2] UDA_REG   ||
#endif                                                                                                            // | || [A.2] EIA_REG   ||
#ifdef OMNICODE_TRACK0_BEDROCK_REGISTERS_H                                                                        // | || [A.2] IF_REG    ||
#define OMNI_BEDROCK_HAS_REGISTERS OMNI_U_CONST(1)                                                                // | || [A.2] HAS_REG1  ||
#define OMNI_BEDROCK_ACT_REGISTERS OMNI_BEDROCK_BIT_REGISTERS                                                     // | || [A.2] ACT_REG1  ||
#else                                                                                                             // | || [A.2] EL_REG    ||
#define OMNI_BEDROCK_HAS_REGISTERS OMNI_U_CONST(0)                                                                // | || [A.2] HAS_REG0  ||
#define OMNI_BEDROCK_ACT_REGISTERS OMNI_U_CONST(0)                                                                // | || [A.2] ACT_REG0  ||
#endif                                                                                                            // | || [A.2] EN_REG    ||
#ifdef OMNI_BEDROCK_HAS_SENTINEL_READER                                                                           // | || [A.2] UN_SRDR   ||
#undef OMNI_BEDROCK_HAS_SENTINEL_READER                                                                           // | || [A.2] UD_SRDR   ||
#endif                                                                                                            // | || [A.2] EI_SRDR   ||
#ifdef OMNI_BEDROCK_ACT_SENTINEL_READER                                                                           // | || [A.2] UNA_SRDR  ||
#undef OMNI_BEDROCK_ACT_SENTINEL_READER                                                                           // | || [A.2] UDA_SRDR  ||
#endif                                                                                                            // | || [A.2] EIA_SRDR  ||
#ifdef OMNICODE_TRACK0_BEDROCK_SENTINELS_READER_H                                                                 // | || [A.2] IF_SRDR   ||
#define OMNI_BEDROCK_HAS_SENTINEL_READER OMNI_U_CONST(1)                                                          // | || [A.2] HAS_SRDR1 ||
#define OMNI_BEDROCK_ACT_SENTINEL_READER OMNI_BEDROCK_BIT_SENTINEL_READER                                         // | || [A.2] ACT_SRDR1 ||
#else                                                                                                             // | || [A.2] EL_SRDR   ||
#define OMNI_BEDROCK_HAS_SENTINEL_READER OMNI_U_CONST(0)                                                          // | || [A.2] HAS_SRDR0 ||
#define OMNI_BEDROCK_ACT_SENTINEL_READER OMNI_U_CONST(0)                                                          // | || [A.2] ACT_SRDR0 ||
#endif                                                                                                            // | || [A.2] EN_SRDR   ||
#ifdef OMNI_BEDROCK_HAS_REG_READER                                                                                // | || [A.2] UN_RRDR   ||
#undef OMNI_BEDROCK_HAS_REG_READER                                                                                // | || [A.2] UD_RRDR   ||
#endif                                                                                                            // | || [A.2] EI_RRDR   ||
#ifdef OMNI_BEDROCK_ACT_REG_READER                                                                                // | || [A.2] UNA_RRDR  ||
#undef OMNI_BEDROCK_ACT_REG_READER                                                                                // | || [A.2] UDA_RRDR  ||
#endif                                                                                                            // | || [A.2] EIA_RRDR  ||
#ifdef OMNICODE_TRACK0_BEDROCK_REGISTERS_READER_H                                                                 // | || [A.2] IF_RRDR   ||
#define OMNI_BEDROCK_HAS_REG_READER OMNI_U_CONST(1)                                                               // | || [A.2] HAS_RRDR1 ||
#define OMNI_BEDROCK_ACT_REG_READER OMNI_BEDROCK_BIT_REG_READER                                                   // | || [A.2] ACT_RRDR1 ||
#else                                                                                                             // | || [A.2] EL_RRDR   ||
#define OMNI_BEDROCK_HAS_REG_READER OMNI_U_CONST(0)                                                               // | || [A.2] HAS_RRDR0 ||
#define OMNI_BEDROCK_ACT_REG_READER OMNI_U_CONST(0)                                                               // | || [A.2] ACT_RRDR0 ||
#endif                                                                                                            // | || [A.2] EN_RRDR   ||
#ifdef OMNI_BEDROCK_HAS_CAPABILITIES                                                                              // | || [A.2] UN_CAP    ||
#undef OMNI_BEDROCK_HAS_CAPABILITIES                                                                              // | || [A.2] UD_CAP    ||
#endif                                                                                                            // | || [A.2] EI_CAP    ||
#ifdef OMNI_BEDROCK_ACT_CAPABILITIES                                                                              // | || [A.2] UNA_CAP   ||
#undef OMNI_BEDROCK_ACT_CAPABILITIES                                                                              // | || [A.2] UDA_CAP   ||
#endif                                                                                                            // | || [A.2] EIA_CAP   ||
#ifdef OMNICODE_TRACK0_BEDROCK_CAPABILITIES_H                                                                     // | || [A.2] IF_CAP    ||
#define OMNI_BEDROCK_HAS_CAPABILITIES OMNI_U_CONST(1)                                                             // | || [A.2] HAS_CAP1  ||
#define OMNI_BEDROCK_ACT_CAPABILITIES OMNI_BEDROCK_BIT_CAPABILITIES                                               // | || [A.2] ACT_CAP1  ||
#else                                                                                                             // | || [A.2] EL_CAP    ||
#define OMNI_BEDROCK_HAS_CAPABILITIES OMNI_U_CONST(0)                                                             // | || [A.2] HAS_CAP0  ||
#define OMNI_BEDROCK_ACT_CAPABILITIES OMNI_U_CONST(0)                                                             // | || [A.2] ACT_CAP0  ||
#endif                                                                                                            // | || [A.2] EN_CAP    ||
#ifdef OMNI_BEDROCK_HAS_LANDMARKS                                                                                 // | || [A.2] UN_LND    ||
#undef OMNI_BEDROCK_HAS_LANDMARKS                                                                                 // | || [A.2] UD_LND    ||
#endif                                                                                                            // | || [A.2] EI_LND    ||
#ifdef OMNI_BEDROCK_ACT_LANDMARKS                                                                                 // | || [A.2] UNA_LND   ||
#undef OMNI_BEDROCK_ACT_LANDMARKS                                                                                 // | || [A.2] UDA_LND   ||
#endif                                                                                                            // | || [A.2] EIA_LND   ||
#ifdef OMNICODE_TRACK0_BEDROCK_LANDMARKS_H                                                                        // | || [A.2] IF_LND    ||
#define OMNI_BEDROCK_HAS_LANDMARKS OMNI_U_CONST(1)                                                                // | || [A.2] HAS_LND1  ||
#define OMNI_BEDROCK_ACT_LANDMARKS OMNI_BEDROCK_BIT_LANDMARKS                                                     // | || [A.2] ACT_LND1  ||
#else                                                                                                             // | || [A.2] EL_LND    ||
#define OMNI_BEDROCK_HAS_LANDMARKS OMNI_U_CONST(0)                                                                // | || [A.2] HAS_LND0  ||
#define OMNI_BEDROCK_ACT_LANDMARKS OMNI_U_CONST(0)                                                                // | || [A.2] ACT_LND0  ||
#endif                                                                                                            // | || [A.2] EN_LND    ||
#ifdef OMNI_BEDROCK_MASK_L0                                                                                       // | || [A.2] UN_ML0    ||
#undef OMNI_BEDROCK_MASK_L0                                                                                       // | || [A.2] UD_ML0    ||
#endif                                                                                                            // | || [A.2] EI_ML0    ||
#ifdef OMNI_BEDROCK_MASK_L1                                                                                       // | || [A.2] UN_ML1    ||
#undef OMNI_BEDROCK_MASK_L1                                                                                       // | || [A.2] UD_ML1    ||
#endif                                                                                                            // | || [A.2] EI_ML1    ||
#ifdef OMNI_BEDROCK_MASK_L2                                                                                       // | || [A.2] UN_ML2    ||
#undef OMNI_BEDROCK_MASK_L2                                                                                       // | || [A.2] UD_ML2    ||
#endif                                                                                                            // | || [A.2] EI_ML2    ||
#ifdef OMNI_BEDROCK_MASK_L3                                                                                       // | || [A.2] UN_ML3    ||
#undef OMNI_BEDROCK_MASK_L3                                                                                       // | || [A.2] UD_ML3    ||
#endif                                                                                                            // | || [A.2] EI_ML3    ||
#ifdef OMNI_BEDROCK_ACTIVE_MASK                                                                                   // | || [A.2] UN_AMSK   ||
#undef OMNI_BEDROCK_ACTIVE_MASK                                                                                   // | || [A.2] UD_AMSK   ||
#endif                                                                                                            // | || [A.2] EI_AMSK   ||
/** @brief Active limb submask 0 combining SENTINELS and SCAN bits without continuations. */                      // | || [A.2] DOC_ML0   ||
#define OMNI_BEDROCK_MASK_L0 (OMNI_BEDROCK_ACT_SENTINELS | OMNI_BEDROCK_ACT_SCAN)                                 // | || [A.2] DEF_ML0   ||
/** @brief Active limb submask 1 combining REGISTERS and SENTINEL_READER bits cleanly. */                         // | || [A.2] DOC_ML1   ||
#define OMNI_BEDROCK_MASK_L1 (OMNI_BEDROCK_ACT_REGISTERS | OMNI_BEDROCK_ACT_SENTINEL_READER)                      // | || [A.2] DEF_ML1   ||
/** @brief Active limb submask 2 combining REG_READER and CAPABILITIES bits cleanly. */                           // | || [A.2] DOC_ML2   ||
#define OMNI_BEDROCK_MASK_L2 (OMNI_BEDROCK_ACT_REG_READER | OMNI_BEDROCK_ACT_CAPABILITIES)                        // | || [A.2] DEF_ML2   ||
/** @brief Active limb submask 3 folding submasks 0, 1, and 2 across limbs. */                                    // | || [A.2] DOC_ML3   ||
#define OMNI_BEDROCK_MASK_L3 (OMNI_BEDROCK_MASK_L0 | OMNI_BEDROCK_MASK_L1 | OMNI_BEDROCK_MASK_L2)                 // | || [A.2] DEF_ML3   ||
/** @brief Re-entrant bitmask of active Track 0 bedrock limbs (GAS/C/C++/Rust/Go safe). */                        // | || [A.2] DOC_AMSK  ||
#define OMNI_BEDROCK_ACTIVE_MASK (OMNI_BEDROCK_MASK_L3 | OMNI_BEDROCK_ACT_LANDMARKS)                              // | || [A.2] DEF_AMSK  ||
#ifdef OMNI_BEDROCK_MASK_OK                                                                                       // | || [A.2] UN_MOK    ||
#undef OMNI_BEDROCK_MASK_OK                                                                                       // | || [A.2] UD_MOK    ||
#endif                                                                                                            // | || [A.2] EI_MOK    ||
/** @brief Validates re-entrant limb mask coherency without trailing backslashes. */                              // | || [A.2] DOC_MOK   ||
#define OMNI_BEDROCK_MASK_OK() omni_bedrock_mask_is_coherent(OMNI_BEDROCK_ACTIVE_MASK)                            // | || [A.2] DEF_MOK   ||
#ifdef OMNI_BEDROCK_PREFLIGHT_OK                                                                                  // | || [A.2] UN_PREF   ||
#undef OMNI_BEDROCK_PREFLIGHT_OK                                                                                  // | || [A.2] UD_PREF   ||
#endif                                                                                                            // | || [A.2] EI_PREF   ||
#ifdef OMNICODE_TRACK0_BEDROCK_SCAN_H                                                                             // | || [A.2] IF_SCAN_P ||
/** @brief Executes full preflight audit (limb coherency + scan self-audit when loaded). */                       // | || [A.2] DOC_PR1   ||
#define OMNI_BEDROCK_PREFLIGHT_OK() (OMNI_BEDROCK_MASK_OK() && omni_scan_self_audit())                            // | || [A.2] DEF_PR1   ||
#else                                                                                                             // | || [A.2] EL_SCAN_P ||
/** @brief Executes limb coherency audit when scanner primitives are not requested yet. */                        // | || [A.2] DOC_PR0   ||
#define OMNI_BEDROCK_PREFLIGHT_OK() OMNI_BEDROCK_MASK_OK()                                                        // | || [A.2] DEF_PR0   ||
#endif                                                                                                            // | || [A.2] EN_SCAN_P ||
// || +--------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                  || [A.3] OPEN      ||
// || +---[ A.3: Catch / Throw / Tripwire Signal Triad & T4 Interlock | AUDIT --> CLOSING ]--------------------------+ || [A.3] Z=0 BOX   ||
// ||   + - [ Signal Triad & T4 Gate Thresholds | Z=-1 SANCTUARY ] --------------------------------------------------+ || [Z:-1] TRIAD    ||
// ||   : CATCH   (+1 adaptive MUX)   -> OMNI_BEDROCK_AVAIL_* / HAS_* adapt safely to partial limbs & .S ASM.        : || [Z:-1] CATCH    ||
// ||   : THROW   (0 / -1 inspect)    -> Coherency failure (reader without base ABI) flags state for investigation.  : || [Z:-1] THROW    ||
// ||   : TRIPWIRE (-1 -> 0 / NULL)   -> OMNI_STATIC_ASSERT / failed PREFLIGHT_OK locks last stable state cleanly.   : || [Z:-1] TRIPWIRE ||
// ||   : T4 GATE  (+1 / 0 / -1 / NULL) -> AUDIT --> CLOSING clears output seal strictly after pins + coherency.     : || [Z:-1] T4 GATE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
// || +--------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +===================================================================================================================+===================+

// +===================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Re-Entrant Seal, Quad-State T4 Switch & Baton Handoff               | [Z:+1] OUTER HULL || [Z:+1] OUTPUT   ||
// +===================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & AUDIT --> CLOSING OUTPUT PORT | T4 SWITCHBOARD ]------------------------------------+ || [C.0] Z=0 INDEX ||
// || | WHY Everyday: Flipping this closing switch shows whether the hardware foundation is safe to build upon.      | || [C.0] EVERYDAY  ||
// || | WHY Systems: Exposes re-entrant seal macro, all 4 T4 switch states, baton consumers, and Exodus WEB echo.    | || [C.0] SYSTEMS   ||
// || | [C.1] Re-Entrant Seal Macro | [C.2] 4 T4 Switch Positions | [C.3] Baton Consumers | [C.4] WEB Scripture Echo | || [C.0] MAP       ||
// || | @closing_contract archetype=c_header_orchestrator|seal_macro=true|guard_close=true|t4_positions=4            | || [C.0] CONTRACT  ||
// || | @closing_contract+ web_echo=true|zero_heap=true|no_leak=true                                                 | || [C.0] CONTRACT+ ||
// || +--------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                  || [C.1] OPEN      ||
// || +---[ C.1: Re-Entrant Output Seal & Stateless Polyglot Bus | Z=0 OUTPUT PORT ]---------------------------------+ || [C.1] Z=0 SEAL  ||
// || | Re-entrant orchestrator intentionally carries no outer once-guard close; O.4 closed the core guard cleanly.  | || [C.1] STATELESS ||
#ifndef OMNICODE_TRACK0_BEDROCK_SEALED                                                                            // | || [C.1] SEAL_IFN  ||
/** @brief Canonical re-entrant Track 0 orchestrator seal flag (1U). */                                           // | || [C.1] DOC_SEAL  ||
#define OMNICODE_TRACK0_BEDROCK_SEALED OMNI_U_CONST(1)                                                            // | || [C.1] SEAL_DEF  ||
#endif /* OMNICODE_TRACK0_BEDROCK_SEALED */                                                                       // | || [C.1] SEAL_END  ||
// || +--------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                  || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Output Switch Positions | Catch / Throw / Tripwire Handoff ]--------------------------+ || [C.2] Z=0 T4    ||
// ||   + - [ T4 Switchboard | Z=-1 SANCTUARY ] ---------------------------------------------------------------------+ || [Z:-1] SWITCH   ||
// ||   : +1:PROCEED  -> All 3 static ABI pins pass & OMNI_BEDROCK_PREFLIGHT_OK() holds; limbs active downstream.    : || [Z:-1] T4 +1    ||
// ||   :  0:AWAIT    -> Partial demand mask loaded cleanly (Catch); caller awaits further OMNI_BEDROCK_NEED_* pass. : || [Z:-1] T4 0     ||
// ||   : -1:ROLLBACK -> Incoherent active mask or failed scan_self_audit (Throw/Tripwire); revert limb request.     : || [Z:-1] T4 -1    ||
// ||   : NULL:HALT   -> Broken 0x7F bitmask, Rev drift, or 12B probe ABI mismatch (Tripwire); hard build lock.      : || [Z:-1] T4 NULL  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
// || +--------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                  || [C.3] OPEN      ||
// || +---[ C.3: Downstream Baton Consumers (Delegates to Body Map) ]------------------------------------------------+ || [C.3] Z=0 BATON ||
// || | Consumed by: tablet_reader.h, scan.h, sentinels/*, registers/*, 6-std CMake tests, Rust #[repr(C)],          | || [C.3] CONS_1    ||
// || | Go CGO bindings, .S ASM probes, Tracks 1..6, FaithNet FNP/1, and Cornerstone Track 6 chassis brings-up.      | || [C.3] CONS_2    ||
// || +--------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                  || [C.4] OPEN      ||
// ||   + - [ C.4: Scripture Anchor Echo (ALGO-02 WEB=+1 Light) | Z=-1 SANCTUARY ] ----------------------------------+ || [Z:-1] WEB ECHO ||
// ||   : @scripture_web_echo Exodus 25:40 -- "See that you make them after their pattern..."                        : || [Z:-1] EXODUS   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
// +===================================================================================================================+===================+
