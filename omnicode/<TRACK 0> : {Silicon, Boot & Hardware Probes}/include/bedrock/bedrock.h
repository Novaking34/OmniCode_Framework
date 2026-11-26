// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Polyglot Split-Guard Orchestrator & Chassis Probe             | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/bedrock.h                          | || [M.1] FILE      ||
// || | @id            omnicode.track0.bedrock.orchestrator.h                                                           | || [M.2] IDENTITY  ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Modular Split-Guard C/C++/ASM Bedrock Orchestrator                             | || [M.2] LAYER     ||
// || | @archetype     orchestrator_header | split_guard_reentrant_dispatcher                                           | || [M.2] KIND      ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-11-25                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [Z:0] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation                                                   | || [M.4] SYSTEM    ||
// || | @role          Demand-Driven Polyglot Routing, Chassis Self-Config & C/C++/Rust/Go/ASM ABI                      | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Silicon-Cell Split-Guard ABI)                                 | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | C99..C23 + C++20..23 + Rust #[repr(C)] + Go CGO + GAS/NASM Freestanding              | || [M.5] CHASSIS   ||
// || | @scale         O(1) compile-time limb bitmask dispatch + exact 12-byte host chassis probe                       | || [M.5] SCALE     ||
// || | @seams         peers: bedrock/omni/bedrock.{omni,tape}, lib.rs | routes: {sentinels,scan,registers}             | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | || [M.6] INVAR 1   ||
// || |                2. Zero <stdio.h>, <stdlib.h>, or <string.h>; ALLOC_ZERO_HEAP; 7-bit printable ASCII.            | || [M.6] INVAR 2   ||
// || |                3. Split-Guard Law: core types & chassis probe once-guarded; OMNI_BEDROCK_NEED_* re-entrant.     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Ephesians 4:16                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "From whom the whole body fitly joined together and compacted by that which every joint supplieth..."       : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Exodus 25:40                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "See that you make them after their pattern, which has been shown to you on the mountain."                  : || [Z:-1] LIGHT    ||
// ||   : @principle     Modular body limbs join strictly on demand after the host pattern                              : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V1:24ce6bdb3bec79a0:1a1ff9b9229d6a25abdb20133a5e633061340704767212f2                : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Imagine a smart workshop breaker box that detects what power tools and screen        : || [M.8] HUMAN     ||
// ||   :     size you brought (80 rescue, 100 compact, 121 room, or 143-col Sovereign desktop) and powers on           : || [M.8] HUMAN     ||
// ||   :     only the modules you ask for without pulling in bulky clutter.                                            : || [M.8] HUMAN     ||
// ||   :   For Systems Programmers & Architects: Once-guarded ABI hub (C99..C23, C++20..23, Rust #[repr(C)],           : || [M.8] ENGINE    ||
// ||   :     Go CGO, GAS __ASSEMBLER__) paired with an unguarded Split-Guard OMNI_BEDROCK_NEED_* dispatcher.           : || [M.8] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Polyglot Split-Guard & Chassis                     || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Guard | O.2 Firewall | O.3 Ladder & Chassis | O.4 Probe & Coherence | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Threshold Declarations, Once-Guard & Assembly Constant Bridge | Z=0 MACHINE SURFACE ]------------------+ || [O.1] Z=0 BOX   ||
// || | Core types and chassis macros guard once; Block 3 re-enters on every #include for demand routing.               | || [O.1] INTENT    ||
#ifndef OMNICODE_TRACK0_BEDROCK_H                                                                                    // | || [O.1] GUARD     ||
#define OMNICODE_TRACK0_BEDROCK_H                                                                                    // | || [O.1] DEFINE    ||
#ifdef __ASSEMBLER__                                                                                                 // | || [O.1] ASM_MODE  ||
#define OMNI_U_CONST(v) (v)                                                                                          // | || [O.1] ASM_LIT   ||
#else                                                                                                                // | || [O.1] C_MODE    ||
#define OMNI_U_CONST(v) (v##U)                                                                                       // | || [O.1] C_LIT     ||
#endif                                                                                                               // | || [O.1] END_MODE  ||
/** @brief Track 0 Bedrock header contract revision pinned to Rev 5. */                                              // | || [O.1] DOC_REV   ||
#define OMNI_BEDROCK_INTERFACE_REV OMNI_U_CONST(5)                                                                   // | || [O.1] REV5_PIN  ||
/** @brief Track 0 ABI semantic major version shared with Rust, Go, and Assembly. */                                 // | || [O.1] DOC_MAJ   ||
#define OMNI_BEDROCK_ABI_MAJOR OMNI_U_CONST(0)                                                                       // | || [O.1] ABI_MAJ   ||
/** @brief Track 0 ABI semantic minor version shared with Rust, Go, and Assembly. */                                 // | || [O.1] DOC_MIN   ||
#define OMNI_BEDROCK_ABI_MINOR OMNI_U_CONST(1)                                                                       // | || [O.1] ABI_MIN   ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.1] C_ONLY    ||
/** @brief Canonical movement-resilient Track 0 orchestrator header identifier. */                                   // | || [O.1] DOC_ID    ||
#define OMNI_BEDROCK_HEADER_ID "omnicode.track0.bedrock.orchestrator.h"                                              // | || [O.1] HDR_ID    ||
#endif                                                                                                               // | || [O.1] END_C     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Intake Dependencies, Zero-Libc Firewall & Pass-2 Probes | Z=0 FIREWALL ]-------------------------------+ || [O.2] Z=0 BOX   ||
// || | Tier 1: Strictly freestanding ISO C headers (<stddef.h>, <stdint.h>, C-only <stdbool.h>); Tier 2: NONE.         | || [O.2] FIREWALL  ||
// || | Guarded cleanly against __ASSEMBLER__ so .S assembly sources never ingest C headers or extern "C".              | || [O.2] ASM_SAFE  ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.2] C_GUARD   ||
#include <stddef.h>                                                                                                  // | || [O.2] TIER1_DEF ||
#include <stdint.h>                                                                                                  // | || [O.2] TIER1_INT ||
#if !defined(__cplusplus)                                                                                            // | || [O.2] C_BOOL_IF ||
#include <stdbool.h>                                                                                                 // | || [O.2] TIER1_BOOL||
#endif                                                                                                               // | || [O.2] C_BOOL_EN ||
#if defined(__has_include)                                                                                           // | || [O.2] PROBE_IF  ||
#define OMNI_HAS_INCLUDE_SUPPORTED 1                                                                                 // | || [O.2] HAS_INC_1 ||
#if __has_include("bedrock/capabilities/capabilities.h")                                                             // | || [O.2] CAP_CHECK ||
/** @brief Non-zero when optional Leg 0 Pass 2 capabilities.h header exists on disk. */                              // | || [O.2] DOC_CAP   ||
#define OMNI_BEDROCK_AVAIL_CAPABILITIES 1                                                                            // | || [O.2] CAP_AVAIL ||
#else                                                                                                                // | || [O.2] CAP_ELSE  ||
#define OMNI_BEDROCK_AVAIL_CAPABILITIES 0                                                                            // | || [O.2] CAP_NONE  ||
#endif                                                                                                               // | || [O.2] CAP_END   ||
#if __has_include("bedrock/landmarks/landmarks.h")                                                                   // | || [O.2] LMK_CHECK ||
/** @brief Non-zero when optional Leg 0 Pass 2 landmarks.h header exists on disk. */                                 // | || [O.2] DOC_LMK   ||
#define OMNI_BEDROCK_AVAIL_LANDMARKS 1                                                                               // | || [O.2] LMK_AVAIL ||
#else                                                                                                                // | || [O.2] LMK_ELSE  ||
#define OMNI_BEDROCK_AVAIL_LANDMARKS 0                                                                               // | || [O.2] LMK_NONE  ||
#endif                                                                                                               // | || [O.2] LMK_END   ||
#else                                                                                                                // | || [O.2] PROBE_ELS ||
#define OMNI_HAS_INCLUDE_SUPPORTED 0                                                                                 // | || [O.2] HAS_INC_0 ||
#define OMNI_BEDROCK_AVAIL_CAPABILITIES 0                                                                            // | || [O.2] CAP_NONE2 ||
#define OMNI_BEDROCK_AVAIL_LANDMARKS 0                                                                               // | || [O.2] LMK_NONE2 ||
#endif                                                                                                               // | || [O.2] PROBE_END ||
#ifdef __cplusplus                                                                                                   // | || [O.2] CPP_OPEN  ||
extern "C" {                                                                                                         // | || [O.2] EXTERN_C  ||
#endif                                                                                                               // | || [O.2] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] END_C     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Polyglot Ladder, Host Chassis Detection & Limb Bitmasks | Z=0 BOUNDS ]---------------------------------+ || [O.3] Z=0 BOX   ||
// || | Integer ISA, platform, view-width & limb bitmask pins work verbatim in C, C++, Rust, Go CGO, and .S ASM.        | || [O.3] POLYGLOT  ||
/** @brief Architecture identifier when host CPU ISA is unrecognized at compile time (0). */                         // | || [O.3] DOC_A0    ||
#define OMNI_ARCH_UNKNOWN OMNI_U_CONST(0)                                                                            // | || [O.3] ARCH_UNK  ||
/** @brief Architecture identifier for 64-bit x86_64 / amd64 Silicon targets (1). */                                 // | || [O.3] DOC_A1    ||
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
#if defined(__BYTE_ORDER__) && defined(__ORDER_BIG_ENDIAN__)                                                         // | || [O.3] IF_ORDER  ||
#if (__BYTE_ORDER__ == __ORDER_BIG_ENDIAN__)                                                                         // | || [O.3] IF_BE     ||
/** @brief Non-zero (1) on little-endian byte order, 0 on big-endian hardware. */                                    // | || [O.3] DOC_END   ||
#define OMNI_ENDIAN_LITTLE OMNI_U_CONST(0)                                                                           // | || [O.3] ENDIAN_BE ||
#else                                                                                                                // | || [O.3] ELSE_LE1  ||
/** @brief Non-zero (1) on little-endian byte order, 0 on big-endian hardware. */                                    // | || [O.3] DOC_END   ||
#define OMNI_ENDIAN_LITTLE OMNI_U_CONST(1)                                                                           // | || [O.3] ENDIAN_LE1||
#endif                                                                                                               // | || [O.3] END_ORDER ||
#else                                                                                                                // | || [O.3] ELSE_LE   ||
/** @brief Non-zero (1) on little-endian byte order, 0 on big-endian hardware. */                                    // | || [O.3] DOC_END   ||
#define OMNI_ENDIAN_LITTLE OMNI_U_CONST(1)                                                                           // | || [O.3] ENDIAN_LE ||
#endif                                                                                                               // | || [O.3] END_END   ||
/** @brief Elasticity floor tier (min: -1 lens / headless low-spec baseline, 0). */                                  // | || [O.3] DOC_TMIN  ||
#define OMNI_TIER_MIN   OMNI_U_CONST(0)                                                                              // | || [O.3] TIER_MIN  ||
/** @brief Elasticity balanced workstation tier (ideal: 0 lens / standard flow, 1). */                               // | || [O.3] DOC_TIDE  ||
#define OMNI_TIER_IDEAL OMNI_U_CONST(1)                                                                              // | || [O.3] TIER_IDE  ||
/** @brief Elasticity full-chassis performance tier (max: +1 lens / ceiling, 2). */                                  // | || [O.3] DOC_TMAX  ||
#define OMNI_TIER_MAX   OMNI_U_CONST(2)                                                                              // | || [O.3] TIER_MAX  ||
/** @brief Invalid silicon-cell trap sentinel (NULL lens matching FaithNet 0xFF). */                                 // | || [O.3] DOC_TNUL  ||
#define OMNI_TIER_NULL  OMNI_U_CONST(0xFF)                                                                           // | || [O.3] TIER_NULL ||
/** @brief Rescue/serial TTY operator column width (80 cols) matching 5-Block trim. */                               // | || [O.3] DOC_V80   ||
#define OMNI_VIEW_COLS_RESCUE    OMNI_U_CONST(80)                                                                    // | || [O.3] VIEW_80   ||
/** @brief Compact code/terminal operator column width (100 cols). */                                                // | || [O.3] DOC_V100  ||
#define OMNI_VIEW_COLS_COMPACT   OMNI_U_CONST(100)                                                                   // | || [O.3] VIEW_100  ||
/** @brief Option A inner content room column budget (121 cols = 122 pillar - 1). */                                 // | || [O.3] DOC_V121  ||
#define OMNI_VIEW_COLS_CONTENT   OMNI_U_CONST(121)                                                                   // | || [O.3] VIEW_121  ||
/** @brief Full Option A Sovereign Vault column width (143 cols; +1 LF = 144 B record). */                           // | || [O.3] DOC_V143  ||
#define OMNI_VIEW_COLS_SOVEREIGN OMNI_U_CONST(143)                                                                   // | || [O.3] VIEW_143  ||
/** @brief Physical Option A Vault line byte span including 1 LF terminator (144 B). */                              // | || [O.3] DOC_VREC  ||
#define OMNI_VAULT_RECORD_BYTES       OMNI_U_CONST(144)                                                              // | || [O.3] VAULT_B   ||
/** @brief Standard hardware MMU virtual memory 4 KiB page size (4096 B). */                                         // | || [O.3] DOC_PG4K  ||
#define OMNI_PAGE_SIZE_BYTES          OMNI_U_CONST(4096)                                                             // | || [O.3] PAGE_4K   ||
/** @brief Standard x86_64/ARM64 2 MiB huge-page physical span (2097152 B). */                                       // | || [O.3] DOC_PG2M  ||
#define OMNI_PAGE_HUGE_BYTES          OMNI_U_CONST(2097152)                                                          // | || [O.3] PAGE_2M   ||
/** @brief Minimum supported silicon L1/L2 cache line width (-1 lens: 32 B). */                                      // | || [O.3] DOC_CLMN  ||
#define OMNI_CACHELINE_BYTES_MIN      OMNI_U_CONST(32)                                                               // | || [O.3] CL_MIN    ||
/** @brief Ideal universal workstation/server L1/L2 cache line width (0 lens: 64 B). */                              // | || [O.3] DOC_CLID  ||
#define OMNI_CACHELINE_BYTES          OMNI_U_CONST(64)                                                               // | || [O.3] CL_64     ||
/** @brief Maximum wide spatial cache line width (+1 lens / Apple M-series: 128 B). */                               // | || [O.3] DOC_CLMX  ||
#define OMNI_CACHELINE_BYTES_MAX      OMNI_U_CONST(128)                                                              // | || [O.3] CL_MAX    ||
/** @brief Minimum 64-bit scalar/MMX vector register width (8 B). */                                                 // | || [O.3] DOC_SMN   ||
#define OMNI_SIMD_BYTES_MIN           OMNI_U_CONST(8)                                                                // | || [O.3] SIMD_8    ||
/** @brief Baseline 128-bit SSE2/NEON/RVV-128 SIMD width (16 B). */                                                  // | || [O.3] DOC_SBS   ||
#define OMNI_SIMD_BYTES_BASE          OMNI_U_CONST(16)                                                               // | || [O.3] SIMD_16   ||
/** @brief Ideal 256-bit AVX2 workstation SIMD width matching i5-13420H (32 B). */                                   // | || [O.3] DOC_SID   ||
#define OMNI_SIMD_BYTES_IDEAL         OMNI_U_CONST(32)                                                               // | || [O.3] SIMD_32   ||
/** @brief Maximum 512-bit AVX-512 cache-line-wide SIMD ceiling (64 B). */                                           // | || [O.3] DOC_SMX   ||
#define OMNI_SIMD_BYTES_MAX           OMNI_U_CONST(64)                                                               // | || [O.3] SIMD_64   ||
/** @brief Universal 9-cache-line Vault resonance factor linking 32/64/128 B to 144 B. */                            // | || [O.3] DOC_SLCL  ||
#define OMNI_VAULT_SLAB_CACHELINES    OMNI_U_CONST(9)                                                                // | || [O.3] SLAB_CL9  ||
/** @brief Minimum Vault slab record count at 32 B cache line (2 * 144 = 288 B). */                                  // | || [O.3] DOC_SRMN  ||
#define OMNI_VAULT_SLAB_RECORDS_MIN   OMNI_U_CONST(2)                                                                // | || [O.3] SLAB_R2   ||
/** @brief Ideal Vault slab record count at 64 B cache line (4 * 144 = 576 B). */                                    // | || [O.3] DOC_SRID  ||
#define OMNI_VAULT_SLAB_RECORDS_IDEAL OMNI_U_CONST(4)                                                                // | || [O.3] SLAB_R4   ||
/** @brief Maximum Vault slab record count at 128 B cache line (8 * 144 = 1152 B). */                                // | || [O.3] DOC_SRMX  ||
#define OMNI_VAULT_SLAB_RECORDS_MAX   OMNI_U_CONST(8)                                                                // | || [O.3] SLAB_R8   ||
/** @brief Minimum aligned Vault slab byte span (9 * 32 = 288 B = 2 * 144 B). */                                     // | || [O.3] DOC_SBMN  ||
#define OMNI_VAULT_SLAB_BYTES_MIN     OMNI_U_CONST(288)                                                              // | || [O.3] SLAB_288  ||
/** @brief Ideal aligned Vault slab byte span (9 * 64 = 576 B = 4 * 144 B). */                                       // | || [O.3] DOC_SBID  ||
#define OMNI_VAULT_SLAB_BYTES_IDEAL   OMNI_U_CONST(576)                                                              // | || [O.3] SLAB_576  ||
/** @brief Maximum aligned Vault slab byte span (9 * 128 = 1152 B = 8 * 144 B). */                                   // | || [O.3] DOC_SBMX  ||
#define OMNI_VAULT_SLAB_BYTES_MAX     OMNI_U_CONST(1152)                                                             // | || [O.3] SLAB_1152 ||
/** @brief Ideal 64 B cache line count containing one 208 B RegBank (4 * 64 = 256 B). */                             // | || [O.3] DOC_RBCL  ||
#define OMNI_REGBANK_CACHELINES_IDEAL OMNI_U_CONST(4)                                                                // | || [O.3] RB_CL4    ||
/** @brief Cache-line-aligned RegBank stride in bytes at 64 B lines (256 B). */                                      // | || [O.3] DOC_RBST  ||
#define OMNI_REGBANK_STRIDE_BYTES     OMNI_U_CONST(256)                                                              // | || [O.3] RB_256    ||
/** @brief Physical 6-transistor CMOS SRAM cell count per bit (3072 T per 64 B line). */                             // | || [O.3] DOC_6T    ||
#define OMNI_SRAM_6T_TRANSISTORS_PER_BIT OMNI_U_CONST(6)                                                             // | || [O.3] SRAM_6T   ||
#if defined(__AVX512F__)                                                                                             // | || [O.3] IF_A512   ||
#define OMNI_SIMD_BYTES_ACTIVE OMNI_SIMD_BYTES_MAX                                                                   // | || [O.3] SIMD_A64  ||
#elif defined(__AVX2__)                                                                                              // | || [O.3] IF_AVX2   ||
#define OMNI_SIMD_BYTES_ACTIVE OMNI_SIMD_BYTES_IDEAL                                                                 // | || [O.3] SIMD_A32  ||
#elif defined(__SSE2__) || defined(__ARM_NEON) || defined(__aarch64__)                                               // | || [O.3] IF_SIMD16 ||
#define OMNI_SIMD_BYTES_ACTIVE OMNI_SIMD_BYTES_BASE                                                                  // | || [O.3] SIMD_A16  ||
#else                                                                                                                // | || [O.3] EL_SIMD   ||
#define OMNI_SIMD_BYTES_ACTIVE OMNI_SIMD_BYTES_MIN                                                                   // | || [O.3] SIMD_A8   ||
#endif                                                                                                               // | || [O.3] END_SIMD  ||
#if defined(__AVX2__)                                                                                                // | || [O.3] HAS_AVX2I ||
/** @brief Compile-time flag (1/0) indicating AVX2 256-bit SIMD instruction availability. */                         // | || [O.3] DOC_HAVX2 ||
#define OMNI_ISA_HAS_AVX2 OMNI_U_CONST(1)                                                                            // | || [O.3] AVX2_1    ||
#else                                                                                                                // | || [O.3] AVX2_EL   ||
/** @brief Compile-time flag (1/0) indicating AVX2 256-bit SIMD instruction availability. */                         // | || [O.3] DOC_HAVX2 ||
#define OMNI_ISA_HAS_AVX2 OMNI_U_CONST(0)                                                                            // | || [O.3] AVX2_0    ||
#endif                                                                                                               // | || [O.3] AVX2_END  ||
#if defined(__AES__) || defined(__ARM_FEATURE_CRYPTO)                                                                // | || [O.3] HAS_AESI  ||
/** @brief Compile-time flag (1/0) indicating hardware AES acceleration availability. */                             // | || [O.3] DOC_HAES  ||
#define OMNI_ISA_HAS_AES  OMNI_U_CONST(1)                                                                            // | || [O.3] AES_1     ||
#else                                                                                                                // | || [O.3] AES_EL    ||
/** @brief Compile-time flag (1/0) indicating hardware AES acceleration availability. */                             // | || [O.3] DOC_HAES  ||
#define OMNI_ISA_HAS_AES  OMNI_U_CONST(0)                                                                            // | || [O.3] AES_0     ||
#endif                                                                                                               // | || [O.3] AES_END   ||
#if defined(__SHA__) || defined(__ARM_FEATURE_SHA2)                                                                  // | || [O.3] HAS_SHAI  ||
/** @brief Compile-time flag (1/0) indicating hardware SHA-256 silicon instruction availability. */                  // | || [O.3] DOC_HSHA  ||
#define OMNI_ISA_HAS_SHA  OMNI_U_CONST(1)                                                                            // | || [O.3] SHA_1     ||
#else                                                                                                                // | || [O.3] SHA_EL    ||
/** @brief Compile-time flag (1/0) indicating hardware SHA-256 silicon instruction availability. */                  // | || [O.3] DOC_HSHA  ||
#define OMNI_ISA_HAS_SHA  OMNI_U_CONST(0)                                                                            // | || [O.3] SHA_0     ||
#endif                                                                                                               // | || [O.3] SHA_END   ||
/** @brief Limb bit 0: Tryte5 control & trap sentinels (0xF3..0xFF). */                                              // | || [O.3] DOC_B0    ||
#define OMNI_BEDROCK_BIT_SENTINELS       (OMNI_U_CONST(1) << 0)                                                      // | || [O.3] BIT_0     ||
/** @brief Limb bit 1: Zero-heap ASCII slice, radix decoders & vault collider. */                                    // | || [O.3] DOC_B1    ||
#define OMNI_BEDROCK_BIT_SCAN            (OMNI_U_CONST(1) << 1)                                                      // | || [O.3] BIT_1     ||
/** @brief Limb bit 2: 27 signed tribble registers & 208-byte RegBank ABI. */                                        // | || [O.3] DOC_B2    ||
#define OMNI_BEDROCK_BIT_REGISTERS       (OMNI_U_CONST(1) << 2)                                                      // | || [O.3] BIT_2     ||
/** @brief Limb bit 3: Dual TOML + Sovereign Tablet sentinel table reader. */                                        // | || [O.3] DOC_B3    ||
#define OMNI_BEDROCK_BIT_SENTINEL_READER (OMNI_U_CONST(1) << 3)                                                      // | || [O.3] BIT_3     ||
/** @brief Limb bit 4: Dual TOML + Sovereign Tablet register table reader. */                                        // | || [O.3] DOC_B4    ||
#define OMNI_BEDROCK_BIT_REG_READER      (OMNI_U_CONST(1) << 4)                                                      // | || [O.3] BIT_4     ||
/** @brief Limb bit 5: Optional Leg 0 Pass 2 hardware body capability probes. */                                     // | || [O.3] DOC_B5    ||
#define OMNI_BEDROCK_BIT_CAPABILITIES    (OMNI_U_CONST(1) << 5)                                                      // | || [O.3] BIT_5     ||
/** @brief Limb bit 6: Optional Leg 0 Pass 2 landmark registry probes. */                                            // | || [O.3] DOC_B6    ||
#define OMNI_BEDROCK_BIT_LANDMARKS       (OMNI_U_CONST(1) << 6)                                                      // | || [O.3] BIT_6     ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3] C_LADDER  ||
/** @brief Human-readable architecture label resolved at compile time. */                                            // | || [O.3] DOC_ANAME ||
#define OMNI_ARCH_NAME OMNI_ARCH_NAME_RAW                                                                            // | || [O.3] ARCH_NAME ||
/** @brief Human-readable platform label resolved at compile time. */                                                // | || [O.3] DOC_PNAME ||
#define OMNI_PLAT_NAME OMNI_PLAT_NAME_RAW                                                                            // | || [O.3] PLAT_NAME ||
#if defined(__cplusplus)                                                                                             // | || [O.3] IF_CXX    ||
#define OMNI_C_STD_TIER 0                                                                                            // | || [O.3] C_TIER_0  ||
#if (__cplusplus >= 202302L)                                                                                         // | || [O.3] CXX23_IF  ||
#define OMNI_CXX_STD_TIER 23                                                                                         // | || [O.3] CXX_23    ||
#elif (__cplusplus >= 202002L)                                                                                       // | || [O.3] CXX20_IF  ||
#define OMNI_CXX_STD_TIER 20                                                                                         // | || [O.3] CXX_20    ||
#elif (__cplusplus >= 201703L)                                                                                       // | || [O.3] CXX17_IF  ||
#define OMNI_CXX_STD_TIER 17                                                                                         // | || [O.3] CXX_17    ||
#else                                                                                                                // | || [O.3] CXX11_EL  ||
#define OMNI_CXX_STD_TIER 11                                                                                         // | || [O.3] CXX_11    ||
#endif                                                                                                               // | || [O.3] CXX_END   ||
#else                                                                                                                // | || [O.3] ELSE_C    ||
#define OMNI_CXX_STD_TIER 0                                                                                          // | || [O.3] CXX_0     ||
#if defined(__STDC_VERSION__) && (__STDC_VERSION__ >= 202311L)                                                       // | || [O.3] C23_IF    ||
#define OMNI_C_STD_TIER 23                                                                                           // | || [O.3] C_23      ||
#elif defined(__STDC_VERSION__) && (__STDC_VERSION__ >= 201710L)                                                     // | || [O.3] C17_IF    ||
#define OMNI_C_STD_TIER 17                                                                                           // | || [O.3] C_17      ||
#elif defined(__STDC_VERSION__) && (__STDC_VERSION__ >= 201112L)                                                     // | || [O.3] C11_IF    ||
#define OMNI_C_STD_TIER 11                                                                                           // | || [O.3] C_11      ||
#else                                                                                                                // | || [O.3] C99_EL    ||
#define OMNI_C_STD_TIER 9                                                                                            // | || [O.3] C_99      ||
#endif                                                                                                               // | || [O.3] C_END     ||
#endif                                                                                                               // | || [O.3] STD_END   ||
#if (OMNI_CXX_STD_TIER >= 17) || (OMNI_C_STD_TIER >= 23)                                                             // | || [O.3] ATTR_17   ||
/** @brief Require callers to inspect return values (C23/C++17 [[nodiscard]] ladder). */                             // | || [O.3] DOC_NOD   ||
#define OMNI_NODISCARD [[nodiscard]]                                                                                 // | || [O.3] NOD_ON    ||
/** @brief Silence intentional unused-symbol diagnostics (C23/C++17 [[maybe_unused]]). */                            // | || [O.3] DOC_MU    ||
#define OMNI_MAYBE_UNUSED [[maybe_unused]]                                                                           // | || [O.3] MU_STD    ||
/** @brief Annotate intentional switch case fallthrough cleanly under -Wpedantic. */                                 // | || [O.3] DOC_FT    ||
#define OMNI_FALLTHROUGH [[fallthrough]]                                                                             // | || [O.3] FT_STD    ||
#else                                                                                                                // | || [O.3] ATTR_OLD  ||
#define OMNI_NODISCARD                                                                                               // | || [O.3] NOD_OFF   ||
#if defined(__GNUC__) || defined(__clang__)                                                                          // | || [O.3] GNU_MU    ||
#define OMNI_MAYBE_UNUSED __attribute__((unused))                                                                    // | || [O.3] MU_GNU    ||
#else                                                                                                                // | || [O.3] NOMU      ||
#define OMNI_MAYBE_UNUSED                                                                                            // | || [O.3] MU_OFF    ||
#endif                                                                                                               // | || [O.3] MU_END    ||
#if (defined(__GNUC__) && (__GNUC__ >= 7)) || defined(__clang__)                                                     // | || [O.3] GNU_FT    ||
#define OMNI_FALLTHROUGH __attribute__((fallthrough))                                                                // | || [O.3] FT_GNU    ||
#else                                                                                                                // | || [O.3] NOFT      ||
#define OMNI_FALLTHROUGH ((void)0)                                                                                   // | || [O.3] FT_OFF    ||
#endif                                                                                                               // | || [O.3] FT_END    ||
#endif                                                                                                               // | || [O.3] ATTR_END  ||
#if defined(__cplusplus) || (OMNI_C_STD_TIER >= 23)                                                                  // | || [O.3] ALN_STD   ||
/** @brief Portable ISO alignment query across C99..C23 and C++20..C++23. */                                         // | || [O.3] DOC_ALN   ||
#define OMNI_ALIGNOF(T) alignof(T)                                                                                   // | || [O.3] ALN_23    ||
#elif (OMNI_C_STD_TIER >= 11)                                                                                        // | || [O.3] ALN_11_IF ||
#define OMNI_ALIGNOF(T) _Alignof(T)                                                                                  // | || [O.3] ALN_11    ||
#elif defined(__GNUC__) || defined(__clang__)                                                                        // | || [O.3] ALN_99_IF ||
#define OMNI_ALIGNOF(T) __extension__ __alignof__(T)                                                                 // | || [O.3] ALN_99    ||
#else                                                                                                                // | || [O.3] ALN_ELS   ||
#define OMNI_ALIGNOF(T) sizeof(T)                                                                                    // | || [O.3] ALN_SZ    ||
#endif                                                                                                               // | || [O.3] ALN_END   ||
#if defined(__cplusplus) || (OMNI_C_STD_TIER >= 23)                                                                  // | || [O.3] ALAS_STD  ||
/** @brief Portable explicit byte alignment specifier across C99..C23 and C++20..C++23. */                           // | || [O.3] DOC_ALAS  ||
#define OMNI_ALIGNAS(n) alignas(n)                                                                                   // | || [O.3] ALAS_23   ||
#elif (OMNI_C_STD_TIER >= 11)                                                                                        // | || [O.3] ALAS_11IF ||
#define OMNI_ALIGNAS(n) _Alignas(n)                                                                                  // | || [O.3] ALAS_11   ||
#elif defined(__GNUC__) || defined(__clang__)                                                                        // | || [O.3] ALAS_99IF ||
#define OMNI_ALIGNAS(n) __attribute__((aligned(n)))                                                                  // | || [O.3] ALAS_99   ||
#else                                                                                                                // | || [O.3] ALAS_ELS  ||
#define OMNI_ALIGNAS(n)                                                                                              // | || [O.3] ALAS_FB   ||
#endif                                                                                                               // | || [O.3] ALAS_END  ||
/** @brief Align object or struct field cleanly onto a 64-byte workstation cache line. */                            // | || [O.3] DOC_CLALN ||
#define OMNI_CACHELINE_ALIGNED OMNI_ALIGNAS(64)                                                                      // | || [O.3] CL_ALIGN  ||
#if defined(__cplusplus)                                                                                             // | || [O.3] NOEX_IF   ||
/** @brief Zero-throw specifier for polyglot FFI helpers in C++ (empty in C). */                                     // | || [O.3] DOC_NOEX  ||
#define OMNI_NOEXCEPT noexcept                                                                                       // | || [O.3] NOEX_ON   ||
/** @brief Pointer aliasing hint (`restrict` in C99+, empty in C++). */                                              // | || [O.3] DOC_REST  ||
#define OMNI_RESTRICT                                                                                                // | || [O.3] REST_OFF  ||
/** @brief Type-safe null pointer literal (`nullptr` in C++/C23, `(void*)0` below). */                               // | || [O.3] DOC_NULL  ||
#define OMNI_NULL nullptr                                                                                            // | || [O.3] NULL_PTR  ||
#else                                                                                                                // | || [O.3] NOEX_EL   ||
#define OMNI_NOEXCEPT                                                                                                // | || [O.3] NOEX_OFF  ||
#define OMNI_RESTRICT restrict                                                                                       // | || [O.3] REST_ON   ||
#if (OMNI_C_STD_TIER >= 23)                                                                                          // | || [O.3] NULL_23IF ||
#define OMNI_NULL nullptr                                                                                            // | || [O.3] NULL_23   ||
#else                                                                                                                // | || [O.3] NULL_OLD  ||
#define OMNI_NULL ((void *)0)                                                                                        // | || [O.3] NULL_C99  ||
#endif                                                                                                               // | || [O.3] NULL_END  ||
#endif                                                                                                               // | || [O.3] C_CPP_END ||
/** @brief Explicit ABI calling convention extension hook for cross-OS FFI surfaces. */                              // | || [O.3] DOC_CALL  ||
#define OMNI_ABI_CALL                                                                                                // | || [O.3] ABI_CALL  ||
#ifndef OMNI_STATIC_ASSERT                                                                                           // | || [O.3] SA_GUARD  ||
#if defined(__cplusplus)                                                                                             // | || [O.3] SA_CXX    ||
#define OMNI_STATIC_ASSERT(cond, uid, msg) static_assert((cond), msg)                                                // | || [O.3] SA_CXX_OK ||
#elif (OMNI_C_STD_TIER >= 23)                                                                                        // | || [O.3] SA_C23    ||
#define OMNI_STATIC_ASSERT(cond, uid, msg) static_assert((cond), msg)                                                // | || [O.3] SA_C23_OK ||
#elif (OMNI_C_STD_TIER >= 11)                                                                                        // | || [O.3] SA_C11    ||
#define OMNI_STATIC_ASSERT(cond, uid, msg) _Static_assert((cond), msg)                                               // | || [O.3] SA_C11_OK ||
#else                                                                                                                // | || [O.3] SA_C99    ||
#define OMNI_STATIC_ASSERT(cond, uid, msg) typedef char omni_static_assert_##uid[(cond) ? 1 : -1]                    // | || [O.3] SA_C99_OK ||
#endif                                                                                                               // | || [O.3] SA_END    ||
#endif /* OMNI_STATIC_ASSERT */                                                                                      // | || [O.3] SA_DONE   ||
#if defined(__GNUC__) || defined(__clang__)                                                                          // | || [O.3] HINT_IF   ||
#define OMNI_LIKELY(x) __builtin_expect(!!(x), 1)                                                                    // | || [O.3] LIKELY    ||
#define OMNI_UNLIKELY(x) __builtin_expect(!!(x), 0)                                                                  // | || [O.3] UNLIKELY  ||
#define OMNI_UNUSED __attribute__((unused))                                                                          // | || [O.3] UNUSED    ||
#else                                                                                                                // | || [O.3] HINT_ELS  ||
#define OMNI_LIKELY(x) (x)                                                                                           // | || [O.3] LIKELY_FB ||
#define OMNI_UNLIKELY(x) (x)                                                                                         // | || [O.3] UNLKY_FB  ||
#define OMNI_UNUSED                                                                                                  // | || [O.3] UNUSED_FB ||
#endif                                                                                                               // | || [O.3] HINT_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: Polyglot ABI Types, Self-Configuring Chassis Probe & Coherence | Z=0 SURFACE ]-------------------------+ || [O.4] Z=0 BOX   ||
// || | Fixed 12-byte POD chassis struct (0 padding holes) shared across C, C++, Rust #[repr(C)], Go CGO, and ASM.      | || [O.4] ABI_POD   ||
/// @brief Fixed 12-byte compile-time host chassis descriptor (0 padding bytes).                                     // | || [O.4] DOC_STR1  ||
/// @note Everyday: Records host CPU/OS class and screen column bounds cleanly.                                      // | || [O.4] DOC_STR2  ||
/// @note Systems: Matches C++, Rust #[repr(C)], Go CGO, and ASM byte offsets 0..11.                                 // | || [O.4] DOC_STR3  ||
struct omnicode_chassis_probe {                                                                                      // | || [O.4] CHASSIS_S ||
  uint8_t arch_id;       /**< Host CPU ISA ID (OMNI_ARCH_* constant; byte offset 0). */                              // | || [O.4] F_ARCH    ||
  uint8_t plat_id;       /**< Host OS/firmware ID (OMNI_PLAT_* constant; byte offset 1). */                          // | || [O.4] F_PLAT    ||
  uint8_t ptr_bits;      /**< Native pointer bit width (32 or 64; byte offset 2). */                                 // | || [O.4] F_PTR     ||
  uint8_t endian_little; /**< Byte order flag (1=little-endian, 0=big-endian; byte offset 3). */                     // | || [O.4] F_END     ||
  uint8_t c_std_tier;    /**< Active ISO C tier (23/17/11/9 or 0 in C++; byte offset 4). */                          // | || [O.4] F_CSTD    ||
  uint8_t cxx_std_tier;  /**< Active ISO C++ tier (23/20/17/11 or 0 in C; byte offset 5). */                         // | || [O.4] F_CXXSTD  ||
  uint8_t hosted_env;    /**< Host flag (1=hosted OS, 0=bare/UEFI; byte offset 6). */                                // | || [O.4] F_HOSTED  ||
  uint8_t default_tier;  /**< Boot elasticity tier (OMNI_TIER_MIN at t=0; byte offset 7). */                         // | || [O.4] F_TIER    ||
  uint16_t view_cols_min;/**< Safe narrowest operator view column ceiling (80; bytes 8..9). */                       // | || [O.4] F_VMIN    ||
  uint16_t view_cols_max;/**< Wide Option A Sovereign Vault ceiling (143; bytes 10..11). */                          // | || [O.4] F_VMAX    ||
};                                                                                                                   // | || [O.4] END_STR   ||
typedef struct omnicode_chassis_probe omnicode_chassis_probe_t;                                                      // | || [O.4] TYPEDEF   ||
                                                                                                                     // | || [O.4] GAP_1     ||
/// @brief Captures deterministic host architecture, standard tier & viewport limits at t=0.                         // | || [O.4] DOC_FN1A  ||
/// @note Everyday: Builds the initial chassis card cleanly without disk I/O or heap allocation.                     // | || [O.4] DOC_FN1B  ||
/// @note Systems: Pure inline POD builder; safe across C99..C23, C++20..23 & freestanding.                          // | || [O.4] DOC_FN1C  ||
/// @return Fixed 12-byte omnicode_chassis_probe_t populated from compile-time probes.                               // | || [O.4] DOC_FN1R  ||
OMNI_NODISCARD static inline omnicode_chassis_probe_t                                                                // | || [O.4] FN1_DECL  ||
omni_chassis_probe_compile_time(void) OMNI_NOEXCEPT {                                                                // | || [O.4] FN_PROBE  ||
  omnicode_chassis_probe_t p;                                                                                        // | || [O.4] VAR_P     ||
  p.arch_id = (uint8_t)OMNI_ARCH_ID;                                                                                 // | || [O.4] SET_ARCH  ||
  p.plat_id = (uint8_t)OMNI_PLAT_ID;                                                                                 // | || [O.4] SET_PLAT  ||
  p.ptr_bits = (uint8_t)OMNI_PTR_BITS;                                                                               // | || [O.4] SET_PTR   ||
  p.endian_little = (uint8_t)OMNI_ENDIAN_LITTLE;                                                                     // | || [O.4] SET_END   ||
  p.c_std_tier = (uint8_t)OMNI_C_STD_TIER;                                                                           // | || [O.4] SET_C     ||
  p.cxx_std_tier = (uint8_t)OMNI_CXX_STD_TIER;                                                                       // | || [O.4] SET_CXX   ||
  p.hosted_env = (uint8_t)OMNI_HOSTED;                                                                               // | || [O.4] SET_HOST  ||
  p.default_tier = (uint8_t)OMNI_TIER_MIN;                                                                           // | || [O.4] SET_TIER  ||
  p.view_cols_min = (uint16_t)OMNI_VIEW_COLS_RESCUE;                                                                 // | || [O.4] SET_VMIN  ||
  p.view_cols_max = (uint16_t)OMNI_VIEW_COLS_SOVEREIGN;                                                              // | || [O.4] SET_VMAX  ||
  return p;                                                                                                          // | || [O.4] RET_P     ||
}                                                                                                                    // | || [O.4] END_FN1   ||
                                                                                                                     // | || [O.4] GAP_2     ||
/// @brief Selects canonical 143/121/100/80 operator viewport width for active terminal/screen.                      // | || [O.4] DOC_FN2A  ||
/// @note Everyday: Keeps Option A frames intact on desktops and steps down cleanly by tier.                         // | || [O.4] DOC_FN2B  ||
/// @param[in] term_cols Available display/terminal column count measured on the host.                               // | || [O.4] DOC_FN2P  ||
/// @return Canonical column budget (143, 121, 100, or 80).                                                          // | || [O.4] DOC_FN2R  ||
OMNI_NODISCARD static inline uint16_t                                                                                // | || [O.4] FN2_DECL  ||
omni_chassis_select_view_cols(uint16_t term_cols) OMNI_NOEXCEPT {                                                    // | || [O.4] FN_VIEW   ||
  if (term_cols >= (uint16_t)OMNI_VIEW_COLS_SOVEREIGN) {                                                             // | || [O.4] IF_143    ||
    return (uint16_t)OMNI_VIEW_COLS_SOVEREIGN;                                                                       // | || [O.4] RET_143   ||
  }                                                                                                                  // | || [O.4] END_143   ||
  if (term_cols >= (uint16_t)OMNI_VIEW_COLS_CONTENT) {                                                               // | || [O.4] IF_121    ||
    return (uint16_t)OMNI_VIEW_COLS_CONTENT;                                                                         // | || [O.4] RET_121   ||
  }                                                                                                                  // | || [O.4] END_121   ||
  if (term_cols >= (uint16_t)OMNI_VIEW_COLS_COMPACT) {                                                               // | || [O.4] IF_100    ||
    return (uint16_t)OMNI_VIEW_COLS_COMPACT;                                                                         // | || [O.4] RET_100   ||
  }                                                                                                                  // | || [O.4] END_100   ||
  return (uint16_t)OMNI_VIEW_COLS_RESCUE;                                                                            // | || [O.4] RET_80    ||
}                                                                                                                    // | || [O.4] END_FN2   ||
                                                                                                                     // | || [O.4] GAP_2B    ||
/// @brief Classifies hardware L1/L2 cache line width into min/ideal/max/NULL resonance tier.                        // | || [O.4] DOC_FN4A  ||
/// @note Systems: Maps 32->MIN(-1), 64->IDEAL(0), 128->MAX(+1), any other width->TIER_NULL(0xFF).                   // | || [O.4] DOC_FN4B  ||
OMNI_NODISCARD static inline uint8_t                                                                                 // | || [O.4] FN4_DECL  ||
omni_silicon_classify_cacheline(uint16_t line_bytes) OMNI_NOEXCEPT {                                                 // | || [O.4] FN_CLCLS  ||
  if (line_bytes == (uint16_t)OMNI_CACHELINE_BYTES_MIN) {                                                            // | || [O.4] CL_IF32   ||
    return (uint8_t)OMNI_TIER_MIN;                                                                                   // | || [O.4] CL_RMIN   ||
  }                                                                                                                  // | || [O.4] CL_E32    ||
  if (line_bytes == (uint16_t)OMNI_CACHELINE_BYTES) {                                                                // | || [O.4] CL_IF64   ||
    return (uint8_t)OMNI_TIER_IDEAL;                                                                                 // | || [O.4] CL_RIDE   ||
  }                                                                                                                  // | || [O.4] CL_E64    ||
  if (line_bytes == (uint16_t)OMNI_CACHELINE_BYTES_MAX) {                                                            // | || [O.4] CL_IF128  ||
    return (uint8_t)OMNI_TIER_MAX;                                                                                   // | || [O.4] CL_RMAX   ||
  }                                                                                                                  // | || [O.4] CL_E128   ||
  return (uint8_t)OMNI_TIER_NULL;                                                                                    // | || [O.4] CL_RNULL  ||
}                                                                                                                    // | || [O.4] END_FN4   ||
                                                                                                                     // | || [O.4] GAP_2C    ||
/// @brief Classifies SIMD vector register width into min/ideal/max/NULL elasticity tier.                            // | || [O.4] DOC_FN5A  ||
/// @note Systems: Maps 8|16->MIN(-1), 32->IDEAL(0), 64->MAX(+1), invalid width->TIER_NULL(0xFF).                    // | || [O.4] DOC_FN5B  ||
OMNI_NODISCARD static inline uint8_t                                                                                 // | || [O.4] FN5_DECL  ||
omni_silicon_classify_simd(uint16_t simd_bytes) OMNI_NOEXCEPT {                                                      // | || [O.4] FN_SMCLS  ||
  if (simd_bytes == (uint16_t)OMNI_SIMD_BYTES_MIN ||                                                                 // | || [O.4] SM_IF8    ||
      simd_bytes == (uint16_t)OMNI_SIMD_BYTES_BASE) {                                                                // | || [O.4] SM_IF16   ||
    return (uint8_t)OMNI_TIER_MIN;                                                                                   // | || [O.4] SM_RMIN   ||
  }                                                                                                                  // | || [O.4] SM_E16    ||
  if (simd_bytes == (uint16_t)OMNI_SIMD_BYTES_IDEAL) {                                                               // | || [O.4] SM_IF32   ||
    return (uint8_t)OMNI_TIER_IDEAL;                                                                                 // | || [O.4] SM_RIDE   ||
  }                                                                                                                  // | || [O.4] SM_E32    ||
  if (simd_bytes == (uint16_t)OMNI_SIMD_BYTES_MAX) {                                                                 // | || [O.4] SM_IF64   ||
    return (uint8_t)OMNI_TIER_MAX;                                                                                   // | || [O.4] SM_RMAX   ||
  }                                                                                                                  // | || [O.4] SM_E64    ||
  return (uint8_t)OMNI_TIER_NULL;                                                                                    // | || [O.4] SM_RNULL  ||
}                                                                                                                    // | || [O.4] END_FN5   ||
                                                                                                                     // | || [O.4] GAP_2D    ||
/// @brief Returns aligned 9-cache-line Option A Vault slab bytes (288/576/1152) or 0 on NULL cell.                  // | || [O.4] DOC_FN6A  ||
OMNI_NODISCARD static inline uint16_t                                                                                // | || [O.4] FN6_DECL  ||
omni_silicon_slab_bytes(uint16_t line_bytes) OMNI_NOEXCEPT {                                                         // | || [O.4] FN_SLAB   ||
  if (line_bytes == (uint16_t)OMNI_CACHELINE_BYTES_MIN) {                                                            // | || [O.4] SB_IF32   ||
    return (uint16_t)OMNI_VAULT_SLAB_BYTES_MIN;                                                                      // | || [O.4] SB_288    ||
  }                                                                                                                  // | || [O.4] SB_E32    ||
  if (line_bytes == (uint16_t)OMNI_CACHELINE_BYTES) {                                                                // | || [O.4] SB_IF64   ||
    return (uint16_t)OMNI_VAULT_SLAB_BYTES_IDEAL;                                                                    // | || [O.4] SB_576    ||
  }                                                                                                                  // | || [O.4] SB_E64    ||
  if (line_bytes == (uint16_t)OMNI_CACHELINE_BYTES_MAX) {                                                            // | || [O.4] SB_IF128  ||
    return (uint16_t)OMNI_VAULT_SLAB_BYTES_MAX;                                                                      // | || [O.4] SB_1152   ||
  }                                                                                                                  // | || [O.4] SB_E128   ||
  return 0U;                                                                                                         // | || [O.4] SB_NULL   ||
}                                                                                                                    // | || [O.4] END_FN6   ||
                                                                                                                     // | || [O.4] GAP_2E    ||
/// @brief Returns cache-aligned byte stride for 208B RegBank (224 at 32B, 256 at 64/128B, 0 NULL).                  // | || [O.4] DOC_FN7A  ||
OMNI_NODISCARD static inline uint16_t                                                                                // | || [O.4] FN7_DECL  ||
omni_silicon_regbank_stride(uint16_t line_bytes) OMNI_NOEXCEPT {                                                     // | || [O.4] FN_RBSTR  ||
  if (line_bytes == (uint16_t)OMNI_CACHELINE_BYTES_MIN) {                                                            // | || [O.4] RB_IF32   ||
    return (uint16_t)224U;                                                                                           // | || [O.4] RB_224    ||
  }                                                                                                                  // | || [O.4] RB_E32    ||
  if (line_bytes == (uint16_t)OMNI_CACHELINE_BYTES ||                                                                // | || [O.4] RB_IF64   ||
      line_bytes == (uint16_t)OMNI_CACHELINE_BYTES_MAX) {                                                            // | || [O.4] RB_IF128  ||
    return (uint16_t)OMNI_REGBANK_STRIDE_BYTES;                                                                      // | || [O.4] RB_256B   ||
  }                                                                                                                  // | || [O.4] RB_E128   ||
  return 0U;                                                                                                         // | || [O.4] RB_NULL   ||
}                                                                                                                    // | || [O.4] END_FN7   ||
                                                                                                                     // | || [O.4] GAP_3     ||
/* Split-Guard note: stays once-guarded here so Block 3 re-entry never redefines inline symbols. */                  // | || [O.4] SPLIT_NT  ||
/// @brief Verifies transitive Bedrock DAG invariants for any computed limb bitmask.                                 // | || [O.4] DOC_FN3A  ||
/// @note Everyday: Prevents high-level readers from starting without lower scanners.                                // | || [O.4] DOC_FN3B  ||
/// @note Systems: Checks downward prerequisites against OMNI_BEDROCK_BIT_* mask.                                    // | || [O.4] DOC_FN3C  ||
/// @param[in] mask Bitmask assembled by OMNI_BEDROCK_ACTIVE_MASK across #include stages.                            // | || [O.4] DOC_FN3P  ||
/// @return true when all active bits pass downward DAG bounds, false on error.                                      // | || [O.4] DOC_FN3R  ||
OMNI_NODISCARD static inline bool omni_bedrock_mask_is_coherent(unsigned mask) OMNI_NOEXCEPT {                       // | || [O.4] FN_COHER  ||
  if ((mask & OMNI_BEDROCK_BIT_SCAN) != 0U && (mask & OMNI_BEDROCK_BIT_SENTINELS) == 0U) {                           // | || [O.4] CHK_SCAN  ||
    return false;                                                                                                    // | || [O.4] FAIL_1    ||
  }                                                                                                                  // | || [O.4] END_SCAN  ||
  if ((mask & OMNI_BEDROCK_BIT_REGISTERS) != 0U && (mask & OMNI_BEDROCK_BIT_SENTINELS) == 0U) {                      // | || [O.4] CHK_REG   ||
    return false;                                                                                                    // | || [O.4] FAIL_2    ||
  }                                                                                                                  // | || [O.4] END_REG   ||
  if ((mask & OMNI_BEDROCK_BIT_SENTINEL_READER) != 0U) {                                                             // | || [O.4] IF_SRDR   ||
    const unsigned need = OMNI_BEDROCK_BIT_SENTINELS | OMNI_BEDROCK_BIT_SCAN;                                        // | || [O.4] NEED_S    ||
    if ((mask & need) != need) {                                                                                     // | || [O.4] CHK_SRDR  ||
      return false;                                                                                                  // | || [O.4] FAIL_3    ||
    }                                                                                                                // | || [O.4] END_CHK3  ||
  }                                                                                                                  // | || [O.4] END_SRDR  ||
  if ((mask & OMNI_BEDROCK_BIT_REG_READER) != 0U) {                                                                  // | || [O.4] IF_RRDR   ||
    const unsigned need =                                                                                            // | || [O.4] NEED_R1   ||
        OMNI_BEDROCK_BIT_SENTINELS | OMNI_BEDROCK_BIT_SCAN | OMNI_BEDROCK_BIT_REGISTERS;                             // | || [O.4] NEED_R2   ||
    if ((mask & need) != need) {                                                                                     // | || [O.4] CHK_RRDR  ||
      return false;                                                                                                  // | || [O.4] FAIL_4    ||
    }                                                                                                                // | || [O.4] END_CHK4  ||
  }                                                                                                                  // | || [O.4] END_RRDR  ||
  return true;                                                                                                       // | || [O.4] RET_OK    ||
}                                                                                                                    // | || [O.4] END_FN3   ||
#ifdef __cplusplus                                                                                                   // | || [O.4] CLOSE_CXX ||
}                                                                                                                    // | || [O.4] CLOSE_EXT ||
#endif                                                                                                               // | || [O.4] END_CXX   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4] END_C     ||
#endif /* OMNICODE_TRACK0_BEDROCK_H */                                                                               // | || [O.4] END_GUARD ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Pulling all headers blindly once caused an old collision in `kernel.h/trit.h`.         : || [O.5] HUMAN     ||
// ||   :   This Split-Guard doorway also sizes views (80 rescue, 100 compact, 121 room, 143 Sovereign desktop).        : || [O.5] HUMAN     ||
// ||   : For Systems Programmers & Architects: Guarding core definitions once while leaving Block 3 unguarded          : || [O.5] ENGINE    ||
// ||   :   allows selective NEED_* accumulation while exposing C99..C23/C++20..23/Rust/Go/ASM-safe chassis ABI.        : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.6] PROMISE1  ||
// ||   : @intake_posture polyglot=true|extern_c=true|asm_safe=true                                                     : || [O.6] PROMISE2  ||
// ||   : Once-guarded core ABI, silicon bounds & 12B chassis probe settled cleanly; yielding to re-entrant Block 3.    : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [EXEC] SYNTYNE | BODY --> AUDIT | Re-Entrant Dispatcher                                       || [Z:+1] BODY     ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart | Z=0 HEAD ]------------------------------------------------------------------------+ || [B.0] Z=0 BOX   ||
// || | Route [B.1] Aggregate Need -> [B.2] Downward DAG Closure -> [B.3] Bottom-Up Leaf Routing                        | || [B.0] FLOW      ||
// || | Re-entrant dispatcher runs OUTSIDE include guard & extern C; leaves hold their own guards.                      | || [B.0] REENTRY   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] Aggregate Limb Demand Expansion | Z=0 COGS ]--------------------------------------------------+ || [B.1] Z=0 BOX   ||
// || | Expand OMNI_BEDROCK_NEED_ALL and OMNI_BEDROCK_NEED_READERS before downward transitive DAG closure.              | || [B.1] ROLE      ||
#if defined(OMNI_BEDROCK_NEED_ALL) && (OMNI_BEDROCK_NEED_ALL)                                                        // | || [B.1] ALL_IF    ||
#ifndef OMNI_BEDROCK_NEED_READERS                                                                                    // | || [B.1] NEED_RDRS ||
#define OMNI_BEDROCK_NEED_READERS 1                                                                                  // | || [B.1] SET_RDRS  ||
#endif                                                                                                               // | || [B.1] END_RDRS  ||
#ifndef OMNI_BEDROCK_NEED_CAPABILITIES                                                                               // | || [B.1] NEED_CAP  ||
#define OMNI_BEDROCK_NEED_CAPABILITIES 1                                                                             // | || [B.1] SET_CAP   ||
#endif                                                                                                               // | || [B.1] END_CAP   ||
#ifndef OMNI_BEDROCK_NEED_LANDMARKS                                                                                  // | || [B.1] NEED_LND  ||
#define OMNI_BEDROCK_NEED_LANDMARKS 1                                                                                // | || [B.1] SET_LND   ||
#endif                                                                                                               // | || [B.1] END_LND   ||
#endif                                                                                                               // | || [B.1] ALL_END   ||
#if defined(OMNI_BEDROCK_NEED_READERS) && (OMNI_BEDROCK_NEED_READERS)                                                // | || [B.1] RDRS_IF   ||
#ifndef OMNI_BEDROCK_NEED_SENTINEL_READER                                                                            // | || [B.1] NEED_SR   ||
#define OMNI_BEDROCK_NEED_SENTINEL_READER 1                                                                          // | || [B.1] SET_SR    ||
#endif                                                                                                               // | || [B.1] END_SR    ||
#ifndef OMNI_BEDROCK_NEED_REG_READER                                                                                 // | || [B.1] NEED_RR   ||
#define OMNI_BEDROCK_NEED_REG_READER 1                                                                               // | || [B.1] SET_RR    ||
#endif                                                                                                               // | || [B.1] END_RR    ||
#endif                                                                                                               // | || [B.1] RDRS_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: <Triangle> Transitive Downward DAG Closure | Z=0 COGS ]------------------------------------------------+ || [B.2] Z=0 BOX   ||
// || | Propagate downward requirements across Bedrock DAG layers cleanly (readers -> registers/scan -> sentinels).     | || [B.2] DAG_RULE  ||
#if defined(OMNI_BEDROCK_NEED_SENTINEL_READER) && (OMNI_BEDROCK_NEED_SENTINEL_READER)                                // | || [B.2] SR_IF     ||
#ifndef OMNI_BEDROCK_NEED_SENTINELS                                                                                  // | || [B.2] SR_SENT   ||
#define OMNI_BEDROCK_NEED_SENTINELS 1                                                                                // | || [B.2] SET_S1    ||
#endif                                                                                                               // | || [B.2] END_S1    ||
#ifndef OMNI_BEDROCK_NEED_SCAN                                                                                       // | || [B.2] SR_SCAN   ||
#define OMNI_BEDROCK_NEED_SCAN 1                                                                                     // | || [B.2] SET_SC1   ||
#endif                                                                                                               // | || [B.2] END_SC1   ||
#endif                                                                                                               // | || [B.2] SR_END    ||
#if defined(OMNI_BEDROCK_NEED_REG_READER) && (OMNI_BEDROCK_NEED_REG_READER)                                          // | || [B.2] RR_IF     ||
#ifndef OMNI_BEDROCK_NEED_REGISTERS                                                                                  // | || [B.2] RR_REG    ||
#define OMNI_BEDROCK_NEED_REGISTERS 1                                                                                // | || [B.2] SET_REG   ||
#endif                                                                                                               // | || [B.2] END_REG   ||
#ifndef OMNI_BEDROCK_NEED_SCAN                                                                                       // | || [B.2] RR_SCAN   ||
#define OMNI_BEDROCK_NEED_SCAN 1                                                                                     // | || [B.2] SET_SC2   ||
#endif                                                                                                               // | || [B.2] END_SC2   ||
#endif                                                                                                               // | || [B.2] RR_END    ||
#if defined(OMNI_BEDROCK_NEED_REGISTERS) && (OMNI_BEDROCK_NEED_REGISTERS)                                            // | || [B.2] REG_IF    ||
#ifndef OMNI_BEDROCK_NEED_SENTINELS                                                                                  // | || [B.2] REG_SENT  ||
#define OMNI_BEDROCK_NEED_SENTINELS 1                                                                                // | || [B.2] SET_S2    ||
#endif                                                                                                               // | || [B.2] END_S2    ||
#endif                                                                                                               // | || [B.2] REG_END   ||
#if defined(OMNI_BEDROCK_NEED_SCAN) && (OMNI_BEDROCK_NEED_SCAN)                                                      // | || [B.2] SCAN_IF   ||
#ifndef OMNI_BEDROCK_NEED_SENTINELS                                                                                  // | || [B.2] SC_SENT   ||
#define OMNI_BEDROCK_NEED_SENTINELS 1                                                                                // | || [B.2] SET_S3    ||
#endif                                                                                                               // | || [B.2] END_S3    ||
#endif                                                                                                               // | || [B.2] SCAN_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||                                                                                                                     || [B.3] OPEN      ||
// || +---[ B.3: {Circle} Bottom-Up Leaf Header Routing | Z=0 COGS ]----------------------------------------------------+ || [B.3] Z=0 BOX   ||
// || | Include leaves bottom-up; sentinels.h, scan.h & registers.h route into .S ASM while readers stay guarded.       | || [B.3] ROUTE_ASM ||
#if defined(OMNI_BEDROCK_NEED_SENTINELS) && (OMNI_BEDROCK_NEED_SENTINELS)                                            // | || [B.3] NEED_S    ||
#include "bedrock/sentinels/sentinels.h"                                                                             // | || [B.3] INC_SENT  ||
#endif                                                                                                               // | || [B.3] END_S     ||
#if defined(OMNI_BEDROCK_NEED_SCAN) && (OMNI_BEDROCK_NEED_SCAN)                                                      // | || [B.3] NEED_SC   ||
#include "bedrock/scan.h"                                                                                            // | || [B.3] INC_SCAN  ||
#endif                                                                                                               // | || [B.3] END_SC    ||
#if defined(OMNI_BEDROCK_NEED_REGISTERS) && (OMNI_BEDROCK_NEED_REGISTERS)                                            // | || [B.3] NEED_REG  ||
#include "bedrock/registers/registers.h"                                                                             // | || [B.3] INC_REG   ||
#endif                                                                                                               // | || [B.3] END_REG   ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.3] NOASM_2   ||
#if defined(OMNI_BEDROCK_NEED_SENTINEL_READER) && (OMNI_BEDROCK_NEED_SENTINEL_READER)                                // | || [B.3] NEED_SR   ||
#include "bedrock/sentinels/reader.h"                                                                                // | || [B.3] INC_SR    ||
#endif                                                                                                               // | || [B.3] END_SR    ||
#if defined(OMNI_BEDROCK_NEED_REG_READER) && (OMNI_BEDROCK_NEED_REG_READER)                                          // | || [B.3] NEED_RR   ||
#include "bedrock/registers/reader.h"                                                                                // | || [B.3] INC_RR    ||
#endif                                                                                                               // | || [B.3] END_RR    ||
#if defined(OMNI_BEDROCK_NEED_CAPABILITIES) && (OMNI_BEDROCK_NEED_CAPABILITIES)                                      // | || [B.3] NEED_CAP  ||
#if OMNI_BEDROCK_AVAIL_CAPABILITIES                                                                                  // | || [B.3] AVAIL_CP  ||
#include "bedrock/capabilities/capabilities.h"                                                                       // | || [B.3] INC_CAP   ||
#endif                                                                                                               // | || [B.3] END_ACP   ||
#endif                                                                                                               // | || [B.3] END_CAP   ||
#if defined(OMNI_BEDROCK_NEED_LANDMARKS) && (OMNI_BEDROCK_NEED_LANDMARKS)                                            // | || [B.3] NEED_LND  ||
#if OMNI_BEDROCK_AVAIL_LANDMARKS                                                                                     // | || [B.3] AVAIL_LN  ||
#include "bedrock/landmarks/landmarks.h"                                                                             // | || [B.3] INC_LND   ||
#endif                                                                                                               // | || [B.3] END_ALN   ||
#endif                                                                                                               // | || [B.3] END_LND   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] NOASM_E2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||                                                                                                                     || [Z:-1] OPEN     ||
// ||   + - [ WHY: Dual-Audience Dispatcher Rationale | Z=-1 SANCTUARY ] -----------------------------------------------+ || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Request only the parts you need instead of pulling every header at once.               : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Keeping Block 3 unguarded outside extern C supports additive            : || [Z:-1] ENGINE   ||
// ||   :   demand accumulation across C/C++/Rust/Go FFI while letting .S ASM assemble clean scan constants.            : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [Z:-1] GATE     ||
// ||   + - [ Contract & Block 4 Handoff | Z=-1 SANCTUARY ] ------------------------------------------------------------+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=3|no_leak=true|zero_heap=true                                 : || [Z:-1] PROMISE  ||
// ||   : BODY --> AUDIT routes leaf limbs cleanly without hosted libc or Block 4/5 leaks.                              : || [Z:-1] READY    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | Static ABI Pins, Re-Entrant Mask & Signal Triad               | [Z:+1] OUTER HULL || [Z:+1] QA BENCH ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX, SIGNAL TRIAD & AUDIT --> CLOSING GATE | T4 INTERLOCK ]---------------------------------------+ || [A.0] Z=0 INDEX ||
// || | WHY Everyday: Built-in circuit checks confirm the parts match before anything downstream runs.                  | || [A.0] EVERYDAY  ||
// || | WHY Systems: Separates Verification (static ABI), Validation (re-entrant mask & preflight), and T4 Triad.       | || [A.0] SYSTEMS   ||
// || | [A.1] Static ABI Pins | [A.2] Re-Entrant Active Mask & Preflight | [A.3] Catch/Throw/Tripwire & T4 Interlock    | || [A.0] MAP       ||
// || | @audit_contract archetype=c_header_orchestrator|verify=static_asserts|validate=preflight_mask                   | || [A.0] CONTRACT  ||
// || | @audit_contract+ static_asserts=7|self_audit=true|signal_triad=true|t4_tripwires=true                           | || [A.0] CONTRACT+ ||
// || | @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true                                               | || [A.0] CONTRACT2 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: Verification - Compile-Time Bitmask, Silicon Cell & Probe ABI Pins | Z=0 VERIFY ]----------------------+ || [A.1] Z=0 VER   ||
// || | Once-guarded compile-time proofs lock 0x7F bits, Rev 5, 12B probe, 143+1 Vault, 9-line slabs & 64B SRAM.        | || [A.1] NOTE      ||
#ifndef OMNICODE_TRACK0_BEDROCK_AUDIT_ONCE                                                                           // | || [A.1] ONCE_IFN  ||
#define OMNICODE_TRACK0_BEDROCK_AUDIT_ONCE OMNI_U_CONST(1)                                                           // | || [A.1] ONCE_DEF  ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.1] C_GUARD   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] ASSERT_1A ||
    (OMNI_BEDROCK_BIT_SENTINELS | OMNI_BEDROCK_BIT_SCAN |                                                            // | || [A.1] ASSERT_1B ||
     OMNI_BEDROCK_BIT_REGISTERS | OMNI_BEDROCK_BIT_SENTINEL_READER |                                                 // | || [A.1] ASSERT_1C ||
     OMNI_BEDROCK_BIT_REG_READER | OMNI_BEDROCK_BIT_CAPABILITIES |                                                   // | || [A.1] ASSERT_1D ||
     OMNI_BEDROCK_BIT_LANDMARKS) == 0x7FU,                                                                           // | || [A.1] ASSERT_1E ||
    bedrock_bitmask_contiguous_7_bits,                                                                               // | || [A.1] ASSERT_1F ||
    "Bedrock active limb bitmask must form 7 distinct orthogonal bits (0x7F)"                                        // | || [A.1] ASSERT_1G ||
);                                                                                                                   // | || [A.1] ASSERT_1H ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] ASSERT_2A ||
    OMNI_BEDROCK_INTERFACE_REV == 5U,                                                                                // | || [A.1] ASSERT_2B ||
    bedrock_rev5_pinned,                                                                                             // | || [A.1] ASSERT_2C ||
    "Track 0 Bedrock orchestrator must declare Rev 5 alignment"                                                      // | || [A.1] ASSERT_2D ||
);                                                                                                                   // | || [A.1] ASSERT_2E ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] ASSERT_3A ||
    sizeof(omnicode_chassis_probe_t) == 12U,                                                                         // | || [A.1] ASSERT_3B ||
    bedrock_chassis_probe_12b,                                                                                       // | || [A.1] ASSERT_3C ||
    "omnicode_chassis_probe_t must stay exact 12 bytes across C/C++/Rust/Go/ASM"                                     // | || [A.1] ASSERT_3D ||
);                                                                                                                   // | || [A.1] ASSERT_3E ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] ASSERT_4A ||
    (OMNI_VIEW_COLS_CONTENT == 121U) && (OMNI_VIEW_COLS_SOVEREIGN == 143U) &&                                        // | || [A.1] ASSERT_4B ||
    (OMNI_VAULT_RECORD_BYTES == 144U),                                                                               // | || [A.1] ASSERT_4C ||
    bedrock_option_a_143_144b_geometry,                                                                              // | || [A.1] ASSERT_4D ||
    "Option A must lock 121-col content room, 143-col Vault, and 144-byte record width"                              // | || [A.1] ASSERT_4E ||
);                                                                                                                   // | || [A.1] ASSERT_4F ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] ASSERT_5A ||
    ((OMNI_VAULT_SLAB_CACHELINES * OMNI_CACHELINE_BYTES_MIN) == OMNI_VAULT_SLAB_BYTES_MIN) &&                        // | || [A.1] ASSERT_5B ||
    ((OMNI_VAULT_SLAB_CACHELINES * OMNI_CACHELINE_BYTES) == OMNI_VAULT_SLAB_BYTES_IDEAL) &&                          // | || [A.1] ASSERT_5C ||
    ((OMNI_VAULT_SLAB_CACHELINES * OMNI_CACHELINE_BYTES_MAX) == OMNI_VAULT_SLAB_BYTES_MAX),                          // | || [A.1] ASSERT_5D ||
    bedrock_nine_cacheline_slab_resonance,                                                                           // | || [A.1] ASSERT_5E ||
    "9 cache lines (32/64/128B) must resonate with exact 288/576/1152B Vault slabs"                                  // | || [A.1] ASSERT_5F ||
);                                                                                                                   // | || [A.1] ASSERT_5G ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] ASSERT_6A ||
    (OMNI_VAULT_SLAB_BYTES_IDEAL == (4U * OMNI_VAULT_RECORD_BYTES)) &&                                               // | || [A.1] ASSERT_6B ||
    ((OMNI_REGBANK_CACHELINES_IDEAL * OMNI_CACHELINE_BYTES) == OMNI_REGBANK_STRIDE_BYTES),                           // | || [A.1] ASSERT_6C ||
    bedrock_ideal_slab_and_regbank_stride,                                                                           // | || [A.1] ASSERT_6D ||
    "576B ideal slab must equal 4x144B records and RegBank stride must lock at 256B"                                 // | || [A.1] ASSERT_6E ||
);                                                                                                                   // | || [A.1] ASSERT_6F ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] ASSERT_7A ||
    ((OMNI_PAGE_SIZE_BYTES % OMNI_CACHELINE_BYTES) == 0U) &&                                                         // | || [A.1] ASSERT_7B ||
    ((OMNI_SRAM_6T_TRANSISTORS_PER_BIT * 8U * OMNI_CACHELINE_BYTES) == 3072U),                                       // | || [A.1] ASSERT_7C ||
    bedrock_page_and_6t_sram_cell_law,                                                                               // | || [A.1] ASSERT_7D ||
    "4 KiB page must divide 64B cache line and 6T SRAM cell must equal 3072 T/line"                                  // | || [A.1] ASSERT_7E ||
);                                                                                                                   // | || [A.1] ASSERT_7F ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.1] END_C     ||
#endif /* OMNICODE_TRACK0_BEDROCK_AUDIT_ONCE */                                                                      // | || [A.1] END_ONCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: Validation - Re-Entrant Active Limb Bitmask & Preflight Gate | Z=0 VALIDATE ]--------------------------+ || [A.2] Z=0 VAL   ||
// || | Recomputed on every re-entrant include without trailing backslashes so C99..C23, C++23, Rust & GAS parse.       | || [A.2] NOTE      ||
#ifdef OMNI_BEDROCK_HAS_SENTINELS                                                                                    // | || [A.2] UN_SENT   ||
#undef OMNI_BEDROCK_HAS_SENTINELS                                                                                    // | || [A.2] UD_SENT   ||
#endif                                                                                                               // | || [A.2] EI_SENT   ||
#ifdef OMNI_BEDROCK_ACT_SENTINELS                                                                                    // | || [A.2] UNA_SENT  ||
#undef OMNI_BEDROCK_ACT_SENTINELS                                                                                    // | || [A.2] UDA_SENT  ||
#endif                                                                                                               // | || [A.2] EIA_SENT  ||
#ifdef OMNICODE_TRACK0_BEDROCK_SENTINELS_H                                                                           // | || [A.2] IF_SENT   ||
#define OMNI_BEDROCK_HAS_SENTINELS OMNI_U_CONST(1)                                                                   // | || [A.2] HAS_SENT1 ||
#define OMNI_BEDROCK_ACT_SENTINELS OMNI_BEDROCK_BIT_SENTINELS                                                        // | || [A.2] ACT_SENT1 ||
#else                                                                                                                // | || [A.2] EL_SENT   ||
#define OMNI_BEDROCK_HAS_SENTINELS OMNI_U_CONST(0)                                                                   // | || [A.2] HAS_SENT0 ||
#define OMNI_BEDROCK_ACT_SENTINELS OMNI_U_CONST(0)                                                                   // | || [A.2] ACT_SENT0 ||
#endif                                                                                                               // | || [A.2] EN_SENT   ||
#ifdef OMNI_BEDROCK_HAS_SCAN                                                                                         // | || [A.2] UN_SCAN   ||
#undef OMNI_BEDROCK_HAS_SCAN                                                                                         // | || [A.2] UD_SCAN   ||
#endif                                                                                                               // | || [A.2] EI_SCAN   ||
#ifdef OMNI_BEDROCK_ACT_SCAN                                                                                         // | || [A.2] UNA_SCAN  ||
#undef OMNI_BEDROCK_ACT_SCAN                                                                                         // | || [A.2] UDA_SCAN  ||
#endif                                                                                                               // | || [A.2] EIA_SCAN  ||
#ifdef OMNICODE_TRACK0_BEDROCK_SCAN_H                                                                                // | || [A.2] IF_SCAN   ||
#define OMNI_BEDROCK_HAS_SCAN OMNI_U_CONST(1)                                                                        // | || [A.2] HAS_SCAN1 ||
#define OMNI_BEDROCK_ACT_SCAN OMNI_BEDROCK_BIT_SCAN                                                                  // | || [A.2] ACT_SCAN1 ||
#else                                                                                                                // | || [A.2] EL_SCAN   ||
#define OMNI_BEDROCK_HAS_SCAN OMNI_U_CONST(0)                                                                        // | || [A.2] HAS_SCAN0 ||
#define OMNI_BEDROCK_ACT_SCAN OMNI_U_CONST(0)                                                                        // | || [A.2] ACT_SCAN0 ||
#endif                                                                                                               // | || [A.2] EN_SCAN   ||
#ifdef OMNI_BEDROCK_HAS_REGISTERS                                                                                    // | || [A.2] UN_REG    ||
#undef OMNI_BEDROCK_HAS_REGISTERS                                                                                    // | || [A.2] UD_REG    ||
#endif                                                                                                               // | || [A.2] EI_REG    ||
#ifdef OMNI_BEDROCK_ACT_REGISTERS                                                                                    // | || [A.2] UNA_REG   ||
#undef OMNI_BEDROCK_ACT_REGISTERS                                                                                    // | || [A.2] UDA_REG   ||
#endif                                                                                                               // | || [A.2] EIA_REG   ||
#ifdef OMNICODE_TRACK0_BEDROCK_REGISTERS_H                                                                           // | || [A.2] IF_REG    ||
#define OMNI_BEDROCK_HAS_REGISTERS OMNI_U_CONST(1)                                                                   // | || [A.2] HAS_REG1  ||
#define OMNI_BEDROCK_ACT_REGISTERS OMNI_BEDROCK_BIT_REGISTERS                                                        // | || [A.2] ACT_REG1  ||
#else                                                                                                                // | || [A.2] EL_REG    ||
#define OMNI_BEDROCK_HAS_REGISTERS OMNI_U_CONST(0)                                                                   // | || [A.2] HAS_REG0  ||
#define OMNI_BEDROCK_ACT_REGISTERS OMNI_U_CONST(0)                                                                   // | || [A.2] ACT_REG0  ||
#endif                                                                                                               // | || [A.2] EN_REG    ||
#ifdef OMNI_BEDROCK_HAS_SENTINEL_READER                                                                              // | || [A.2] UN_SRDR   ||
#undef OMNI_BEDROCK_HAS_SENTINEL_READER                                                                              // | || [A.2] UD_SRDR   ||
#endif                                                                                                               // | || [A.2] EI_SRDR   ||
#ifdef OMNI_BEDROCK_ACT_SENTINEL_READER                                                                              // | || [A.2] UNA_SRDR  ||
#undef OMNI_BEDROCK_ACT_SENTINEL_READER                                                                              // | || [A.2] UDA_SRDR  ||
#endif                                                                                                               // | || [A.2] EIA_SRDR  ||
#ifdef OMNICODE_TRACK0_BEDROCK_SENTINELS_READER_H                                                                    // | || [A.2] IF_SRDR   ||
#define OMNI_BEDROCK_HAS_SENTINEL_READER OMNI_U_CONST(1)                                                             // | || [A.2] HAS_SRDR1 ||
#define OMNI_BEDROCK_ACT_SENTINEL_READER OMNI_BEDROCK_BIT_SENTINEL_READER                                            // | || [A.2] ACT_SRDR1 ||
#else                                                                                                                // | || [A.2] EL_SRDR   ||
#define OMNI_BEDROCK_HAS_SENTINEL_READER OMNI_U_CONST(0)                                                             // | || [A.2] HAS_SRDR0 ||
#define OMNI_BEDROCK_ACT_SENTINEL_READER OMNI_U_CONST(0)                                                             // | || [A.2] ACT_SRDR0 ||
#endif                                                                                                               // | || [A.2] EN_SRDR   ||
#ifdef OMNI_BEDROCK_HAS_REG_READER                                                                                   // | || [A.2] UN_RRDR   ||
#undef OMNI_BEDROCK_HAS_REG_READER                                                                                   // | || [A.2] UD_RRDR   ||
#endif                                                                                                               // | || [A.2] EI_RRDR   ||
#ifdef OMNI_BEDROCK_ACT_REG_READER                                                                                   // | || [A.2] UNA_RRDR  ||
#undef OMNI_BEDROCK_ACT_REG_READER                                                                                   // | || [A.2] UDA_RRDR  ||
#endif                                                                                                               // | || [A.2] EIA_RRDR  ||
#ifdef OMNICODE_TRACK0_BEDROCK_REGISTERS_READER_H                                                                    // | || [A.2] IF_RRDR   ||
#define OMNI_BEDROCK_HAS_REG_READER OMNI_U_CONST(1)                                                                  // | || [A.2] HAS_RRDR1 ||
#define OMNI_BEDROCK_ACT_REG_READER OMNI_BEDROCK_BIT_REG_READER                                                      // | || [A.2] ACT_RRDR1 ||
#else                                                                                                                // | || [A.2] EL_RRDR   ||
#define OMNI_BEDROCK_HAS_REG_READER OMNI_U_CONST(0)                                                                  // | || [A.2] HAS_RRDR0 ||
#define OMNI_BEDROCK_ACT_REG_READER OMNI_U_CONST(0)                                                                  // | || [A.2] ACT_RRDR0 ||
#endif                                                                                                               // | || [A.2] EN_RRDR   ||
#ifdef OMNI_BEDROCK_HAS_CAPABILITIES                                                                                 // | || [A.2] UN_CAP    ||
#undef OMNI_BEDROCK_HAS_CAPABILITIES                                                                                 // | || [A.2] UD_CAP    ||
#endif                                                                                                               // | || [A.2] EI_CAP    ||
#ifdef OMNI_BEDROCK_ACT_CAPABILITIES                                                                                 // | || [A.2] UNA_CAP   ||
#undef OMNI_BEDROCK_ACT_CAPABILITIES                                                                                 // | || [A.2] UDA_CAP   ||
#endif                                                                                                               // | || [A.2] EIA_CAP   ||
#ifdef OMNICODE_TRACK0_BEDROCK_CAPABILITIES_H                                                                        // | || [A.2] IF_CAP    ||
#define OMNI_BEDROCK_HAS_CAPABILITIES OMNI_U_CONST(1)                                                                // | || [A.2] HAS_CAP1  ||
#define OMNI_BEDROCK_ACT_CAPABILITIES OMNI_BEDROCK_BIT_CAPABILITIES                                                  // | || [A.2] ACT_CAP1  ||
#else                                                                                                                // | || [A.2] EL_CAP    ||
#define OMNI_BEDROCK_HAS_CAPABILITIES OMNI_U_CONST(0)                                                                // | || [A.2] HAS_CAP0  ||
#define OMNI_BEDROCK_ACT_CAPABILITIES OMNI_U_CONST(0)                                                                // | || [A.2] ACT_CAP0  ||
#endif                                                                                                               // | || [A.2] EN_CAP    ||
#ifdef OMNI_BEDROCK_HAS_LANDMARKS                                                                                    // | || [A.2] UN_LND    ||
#undef OMNI_BEDROCK_HAS_LANDMARKS                                                                                    // | || [A.2] UD_LND    ||
#endif                                                                                                               // | || [A.2] EI_LND    ||
#ifdef OMNI_BEDROCK_ACT_LANDMARKS                                                                                    // | || [A.2] UNA_LND   ||
#undef OMNI_BEDROCK_ACT_LANDMARKS                                                                                    // | || [A.2] UDA_LND   ||
#endif                                                                                                               // | || [A.2] EIA_LND   ||
#ifdef OMNICODE_TRACK0_BEDROCK_LANDMARKS_H                                                                           // | || [A.2] IF_LND    ||
#define OMNI_BEDROCK_HAS_LANDMARKS OMNI_U_CONST(1)                                                                   // | || [A.2] HAS_LND1  ||
#define OMNI_BEDROCK_ACT_LANDMARKS OMNI_BEDROCK_BIT_LANDMARKS                                                        // | || [A.2] ACT_LND1  ||
#else                                                                                                                // | || [A.2] EL_LND    ||
#define OMNI_BEDROCK_HAS_LANDMARKS OMNI_U_CONST(0)                                                                   // | || [A.2] HAS_LND0  ||
#define OMNI_BEDROCK_ACT_LANDMARKS OMNI_U_CONST(0)                                                                   // | || [A.2] ACT_LND0  ||
#endif                                                                                                               // | || [A.2] EN_LND    ||
#ifdef OMNI_BEDROCK_MASK_L0                                                                                          // | || [A.2] UN_ML0    ||
#undef OMNI_BEDROCK_MASK_L0                                                                                          // | || [A.2] UD_ML0    ||
#endif                                                                                                               // | || [A.2] EI_ML0    ||
#ifdef OMNI_BEDROCK_MASK_L1                                                                                          // | || [A.2] UN_ML1    ||
#undef OMNI_BEDROCK_MASK_L1                                                                                          // | || [A.2] UD_ML1    ||
#endif                                                                                                               // | || [A.2] EI_ML1    ||
#ifdef OMNI_BEDROCK_MASK_L2                                                                                          // | || [A.2] UN_ML2    ||
#undef OMNI_BEDROCK_MASK_L2                                                                                          // | || [A.2] UD_ML2    ||
#endif                                                                                                               // | || [A.2] EI_ML2    ||
#ifdef OMNI_BEDROCK_MASK_L3                                                                                          // | || [A.2] UN_ML3    ||
#undef OMNI_BEDROCK_MASK_L3                                                                                          // | || [A.2] UD_ML3    ||
#endif                                                                                                               // | || [A.2] EI_ML3    ||
#ifdef OMNI_BEDROCK_ACTIVE_MASK                                                                                      // | || [A.2] UN_AMSK   ||
#undef OMNI_BEDROCK_ACTIVE_MASK                                                                                      // | || [A.2] UD_AMSK   ||
#endif                                                                                                               // | || [A.2] EI_AMSK   ||
/** @brief Active limb submask 0 combining SENTINELS and SCAN bits without continuations. */                         // | || [A.2] DOC_ML0   ||
#define OMNI_BEDROCK_MASK_L0 (OMNI_BEDROCK_ACT_SENTINELS | OMNI_BEDROCK_ACT_SCAN)                                    // | || [A.2] DEF_ML0   ||
/** @brief Active limb submask 1 combining REGISTERS and SENTINEL_READER bits cleanly. */                            // | || [A.2] DOC_ML1   ||
#define OMNI_BEDROCK_MASK_L1 (OMNI_BEDROCK_ACT_REGISTERS | OMNI_BEDROCK_ACT_SENTINEL_READER)                         // | || [A.2] DEF_ML1   ||
/** @brief Active limb submask 2 combining REG_READER and CAPABILITIES bits cleanly. */                              // | || [A.2] DOC_ML2   ||
#define OMNI_BEDROCK_MASK_L2 (OMNI_BEDROCK_ACT_REG_READER | OMNI_BEDROCK_ACT_CAPABILITIES)                           // | || [A.2] DEF_ML2   ||
/** @brief Active limb submask 3 folding submasks 0, 1, and 2 across limbs. */                                       // | || [A.2] DOC_ML3   ||
#define OMNI_BEDROCK_MASK_L3 (OMNI_BEDROCK_MASK_L0 | OMNI_BEDROCK_MASK_L1 | OMNI_BEDROCK_MASK_L2)                    // | || [A.2] DEF_ML3   ||
/** @brief Re-entrant bitmask of active Track 0 bedrock limbs (GAS/C/C++/Rust/Go safe). */                           // | || [A.2] DOC_AMSK  ||
#define OMNI_BEDROCK_ACTIVE_MASK (OMNI_BEDROCK_MASK_L3 | OMNI_BEDROCK_ACT_LANDMARKS)                                 // | || [A.2] DEF_AMSK  ||
#ifdef OMNI_BEDROCK_MASK_OK                                                                                          // | || [A.2] UN_MOK    ||
#undef OMNI_BEDROCK_MASK_OK                                                                                          // | || [A.2] UD_MOK    ||
#endif                                                                                                               // | || [A.2] EI_MOK    ||
/** @brief Validates re-entrant limb mask coherency without trailing backslashes. */                                 // | || [A.2] DOC_MOK   ||
#define OMNI_BEDROCK_MASK_OK() omni_bedrock_mask_is_coherent(OMNI_BEDROCK_ACTIVE_MASK)                               // | || [A.2] DEF_MOK   ||
#ifdef OMNI_BEDROCK_AUDIT_SCAN                                                                                       // | || [A.2] UN_ASCN   ||
#undef OMNI_BEDROCK_AUDIT_SCAN                                                                                       // | || [A.2] UD_ASCN   ||
#endif                                                                                                               // | || [A.2] EI_ASCN   ||
#ifdef OMNICODE_TRACK0_BEDROCK_SCAN_H                                                                                // | || [A.2] IF_SCAN_P ||
/** @brief Runs scanner leaf self-audit when bedrock/scan.h is loaded. */                                            // | || [A.2] DOC_ASCN1 ||
#define OMNI_BEDROCK_AUDIT_SCAN() omni_scan_self_audit()                                                             // | || [A.2] DEF_ASCN1 ||
#else                                                                                                                // | || [A.2] EL_SCAN_P ||
/** @brief Passes scanner sub-audit cleanly when bedrock/scan.h is not loaded. */                                    // | || [A.2] DOC_ASCN0 ||
#define OMNI_BEDROCK_AUDIT_SCAN() (1 != 0)                                                                           // | || [A.2] DEF_ASCN0 ||
#endif                                                                                                               // | || [A.2] EN_SCAN_P ||
#ifdef OMNI_BEDROCK_AUDIT_REG                                                                                        // | || [A.2] UN_AREG   ||
#undef OMNI_BEDROCK_AUDIT_REG                                                                                        // | || [A.2] UD_AREG   ||
#endif                                                                                                               // | || [A.2] EI_AREG   ||
#ifdef OMNICODE_TRACK0_BEDROCK_REGISTERS_H                                                                           // | || [A.2] IF_REG_P  ||
/** @brief Runs register ABI self-audit when bedrock/registers/registers.h is loaded. */                             // | || [A.2] DOC_AREG1 ||
#define OMNI_BEDROCK_AUDIT_REG() omni_registers_self_audit()                                                         // | || [A.2] DEF_AREG1 ||
#else                                                                                                                // | || [A.2] EL_REG_P  ||
/** @brief Passes register sub-audit cleanly when bedrock/registers/registers.h is not loaded. */                    // | || [A.2] DOC_AREG0 ||
#define OMNI_BEDROCK_AUDIT_REG() (1 != 0)                                                                            // | || [A.2] DEF_AREG0 ||
#endif                                                                                                               // | || [A.2] EN_REG_P  ||
#ifdef OMNI_BEDROCK_AUDIT_RRDR                                                                                       // | || [A.2] UN_ARRDR  ||
#undef OMNI_BEDROCK_AUDIT_RRDR                                                                                       // | || [A.2] UD_ARRDR  ||
#endif                                                                                                               // | || [A.2] EI_ARRDR  ||
#ifdef OMNICODE_TRACK0_BEDROCK_REGISTERS_READER_H                                                                    // | || [A.2] IF_RRDR_P ||
/** @brief Runs register dual-reader self-audit when bedrock/registers/reader.h is loaded. */                        // | || [A.2] DOC_ARR1  ||
#define OMNI_BEDROCK_AUDIT_RRDR() omni_registers_reader_self_audit()                                                 // | || [A.2] DEF_ARR1  ||
#else                                                                                                                // | || [A.2] EL_RRDR_P ||
/** @brief Passes register dual-reader sub-audit when bedrock/registers/reader.h is not loaded. */                   // | || [A.2] DOC_ARR0  ||
#define OMNI_BEDROCK_AUDIT_RRDR() (1 != 0)                                                                           // | || [A.2] DEF_ARR0  ||
#endif                                                                                                               // | || [A.2] EN_RRDR_P ||
#ifdef OMNI_BEDROCK_AUDIT_SENT                                                                                       // | || [A.2] UN_ASNT   ||
#undef OMNI_BEDROCK_AUDIT_SENT                                                                                       // | || [A.2] UD_ASNT   ||
#endif                                                                                                               // | || [A.2] EI_ASNT   ||
#ifdef OMNICODE_TRACK0_BEDROCK_SENTINELS_H                                                                           // | || [A.2] IF_SNT_P  ||
/** @brief Runs sentinels ABI self-audit when bedrock/sentinels/sentinels.h is loaded. */                            // | || [A.2] DOC_ASNT1 ||
#define OMNI_BEDROCK_AUDIT_SENT() omni_sentinels_self_audit()                                                        // | || [A.2] DEF_ASNT1 ||
#else                                                                                                                // | || [A.2] EL_SNT_P  ||
/** @brief Passes sentinels ABI sub-audit cleanly when sentinels.h is not loaded. */                                 // | || [A.2] DOC_ASNT0 ||
#define OMNI_BEDROCK_AUDIT_SENT() (1 != 0)                                                                           // | || [A.2] DEF_ASNT0 ||
#endif                                                                                                               // | || [A.2] EN_SNT_P  ||
#ifdef OMNI_BEDROCK_AUDIT_SRDR                                                                                       // | || [A.2] UN_ASRDR  ||
#undef OMNI_BEDROCK_AUDIT_SRDR                                                                                       // | || [A.2] UD_ASRDR  ||
#endif                                                                                                               // | || [A.2] EI_ASRDR  ||
#ifdef OMNICODE_TRACK0_BEDROCK_SENTINELS_READER_H                                                                    // | || [A.2] IF_SRDR_P ||
/** @brief Runs sentinels dual-reader self-audit when bedrock/sentinels/reader.h is loaded. */                       // | || [A.2] DOC_ASR1  ||
#define OMNI_BEDROCK_AUDIT_SRDR() omni_sentinels_reader_self_audit()                                                 // | || [A.2] DEF_ASR1  ||
#else                                                                                                                // | || [A.2] EL_SRDR_P ||
/** @brief Passes sentinels dual-reader sub-audit cleanly when sentinels/reader.h is not loaded. */                  // | || [A.2] DOC_ASR0  ||
#define OMNI_BEDROCK_AUDIT_SRDR() (1 != 0)                                                                           // | || [A.2] DEF_ASR0  ||
#endif                                                                                                               // | || [A.2] EN_SRDR_P ||
#ifdef OMNI_BEDROCK_AUDIT_CORE                                                                                       // | || [A.2] UN_ACORE  ||
#undef OMNI_BEDROCK_AUDIT_CORE                                                                                       // | || [A.2] UD_ACORE  ||
#endif                                                                                                               // | || [A.2] EI_ACORE  ||
/** @brief Checks bedrock mask coherency plus scanner leaf self-audit cleanly. */                                    // | || [A.2] DOC_ACORE ||
#define OMNI_BEDROCK_AUDIT_CORE() (OMNI_BEDROCK_MASK_OK() && OMNI_BEDROCK_AUDIT_SCAN())                              // | || [A.2] DEF_ACORE ||
#ifdef OMNI_BEDROCK_AUDIT_SENTS                                                                                      // | || [A.2] UN_ASNTS  ||
#undef OMNI_BEDROCK_AUDIT_SENTS                                                                                      // | || [A.2] UD_ASNTS  ||
#endif                                                                                                               // | || [A.2] EI_ASNTS  ||
/** @brief Checks loaded sentinel table and dual-reader self-audits cleanly. */                                      // | || [A.2] DOC_ASNTS ||
#define OMNI_BEDROCK_AUDIT_SENTS() (OMNI_BEDROCK_AUDIT_SENT() && OMNI_BEDROCK_AUDIT_SRDR())                          // | || [A.2] DEF_ASNTS ||
#ifdef OMNI_BEDROCK_AUDIT_REGS                                                                                       // | || [A.2] UN_AREGS  ||
#undef OMNI_BEDROCK_AUDIT_REGS                                                                                       // | || [A.2] UD_AREGS  ||
#endif                                                                                                               // | || [A.2] EI_AREGS  ||
/** @brief Checks loaded register table and dual-reader self-audits cleanly. */                                      // | || [A.2] DOC_AREGS ||
#define OMNI_BEDROCK_AUDIT_REGS() (OMNI_BEDROCK_AUDIT_REG() && OMNI_BEDROCK_AUDIT_RRDR())                            // | || [A.2] DEF_AREGS ||
#ifdef OMNI_BEDROCK_AUDIT_LEAVES                                                                                     // | || [A.2] UN_ALVS   ||
#undef OMNI_BEDROCK_AUDIT_LEAVES                                                                                     // | || [A.2] UD_ALVS   ||
#endif                                                                                                               // | || [A.2] EI_ALVS   ||
/** @brief Checks both loaded sentinels and registers subsystem self-audits cleanly. */                              // | || [A.2] DOC_ALVS  ||
#define OMNI_BEDROCK_AUDIT_LEAVES() (OMNI_BEDROCK_AUDIT_SENTS() && OMNI_BEDROCK_AUDIT_REGS())                        // | || [A.2] DEF_ALVS  ||
#ifdef OMNI_BEDROCK_PREFLIGHT_OK                                                                                     // | || [A.2] UN_PREF   ||
#undef OMNI_BEDROCK_PREFLIGHT_OK                                                                                     // | || [A.2] UD_PREF   ||
#endif                                                                                                               // | || [A.2] EI_PREF   ||
/** @brief Executes full preflight audit (mask coherency + all 5 loaded leaf self-audits). */                        // | || [A.2] DOC_PR1   ||
#define OMNI_BEDROCK_PREFLIGHT_OK() (OMNI_BEDROCK_AUDIT_CORE() && OMNI_BEDROCK_AUDIT_LEAVES())                       // | || [A.2] DEF_PR1   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: Catch / Throw / Tripwire Signal Triad & T4 Interlock | AUDIT --> CLOSING ]-----------------------------+ || [A.3] Z=0 BOX   ||
// ||   + - [ Signal Triad & T4 Gate Thresholds | Z=-1 SANCTUARY ] -----------------------------------------------------+ || [Z:-1] TRIAD    ||
// ||   : CATCH   (+1 adaptive MUX)   -> OMNI_BEDROCK_AVAIL_* / HAS_* adapt safely to partial limbs & .S ASM.           : || [Z:-1] CATCH    ||
// ||   : THROW   (0 / -1 inspect)    -> Coherency failure (reader without base ABI) flags state for investigation.     : || [Z:-1] THROW    ||
// ||   : TRIPWIRE (-1 -> 0 / NULL)   -> OMNI_STATIC_ASSERT / failed PREFLIGHT_OK locks last stable state cleanly.      : || [Z:-1] TRIPWIRE ||
// ||   : T4 GATE  (+1 / 0 / -1 / NULL) -> AUDIT --> CLOSING clears output seal strictly after 7 pins + coherency.      : || [Z:-1] T4 GATE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Re-Entrant Seal, Quad-State T4 Switch & Baton Handoff                  | [Z:+1] OUTER HULL || [Z:+1] OUTPUT   ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & AUDIT --> CLOSING OUTPUT PORT | T4 SWITCHBOARD ]---------------------------------------+ || [C.0] Z=0 INDEX ||
// || | WHY Everyday: Flipping this closing switch shows whether the hardware foundation is safe to build upon.         | || [C.0] EVERYDAY  ||
// || | WHY Systems: Exposes re-entrant seal macro, all 4 T4 switch states, baton consumers, and Exodus WEB echo.       | || [C.0] SYSTEMS   ||
// || | [C.1] Re-Entrant Seal Macro | [C.2] 4 T4 Switch Positions | [C.3] Baton Consumers | [C.4] WEB Scripture Echo    | || [C.0] MAP       ||
// || | @closing_contract archetype=c_header_orchestrator|seal_macro=true|guard_close=true|t4_positions=4               | || [C.0] CONTRACT  ||
// || | @closing_contract+ web_echo=true|zero_heap=true|no_leak=true                                                    | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Re-Entrant Output Seal & Stateless Polyglot Bus | Z=0 OUTPUT PORT ]------------------------------------+ || [C.1] Z=0 SEAL  ||
// || | Re-entrant orchestrator intentionally carries no outer once-guard close; O.4 closed the core guard cleanly.     | || [C.1] STATELESS ||
#ifndef OMNICODE_TRACK0_BEDROCK_SEALED                                                                               // | || [C.1] SEAL_IFN  ||
/** @brief Canonical re-entrant Track 0 orchestrator seal flag (1U). */                                              // | || [C.1] DOC_SEAL  ||
#define OMNICODE_TRACK0_BEDROCK_SEALED OMNI_U_CONST(1)                                                               // | || [C.1] SEAL_DEF  ||
#endif /* OMNICODE_TRACK0_BEDROCK_SEALED */                                                                          // | || [C.1] SEAL_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Output Switch Positions | Catch / Throw / Tripwire Handoff ]-----------------------------+ || [C.2] Z=0 T4    ||
// ||   + - [ T4 Switchboard | Z=-1 SANCTUARY ] ------------------------------------------------------------------------+ || [Z:-1] SWITCH   ||
// ||   : +1:PROCEED  -> All 7 static ABI/silicon pins pass & PREFLIGHT_OK() holds; limbs active downstream.            : || [Z:-1] T4 +1    ||
// ||   :  0:AWAIT    -> Partial demand mask loaded cleanly (Catch); caller awaits further OMNI_BEDROCK_NEED_* pass.    : || [Z:-1] T4 0     ||
// ||   : -1:ROLLBACK -> Incoherent active mask or failed scan_self_audit (Throw/Tripwire); revert limb request.        : || [Z:-1] T4 -1    ||
// ||   : NULL:HALT   -> Broken 0x7F bitmask, Rev drift, 12B/144B/576B/64B skew or NULL cell; hard build lock.          : || [Z:-1] T4 NULL  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Downstream Baton Consumers (Delegates to Body Map) ]---------------------------------------------------+ || [C.3] Z=0 BATON ||
// || | Consumed by: tablet_reader.h, scan.h, sentinels/*, registers/*, 6-std CMake tests, Rust #[repr(C)],             | || [C.3] CONS_1    ||
// || | Go CGO bindings, .S ASM probes, Tracks 1..6, FaithNet FNP/1, and Cornerstone Track 6 chassis brings-up.         | || [C.3] CONS_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// ||   + - [ C.4: Scripture Anchor Echo (ALGO-02 WEB=+1 Light) | Z=-1 SANCTUARY ] -------------------------------------+ || [Z:-1] WEB ECHO ||
// ||   : @scripture_web_echo Exodus 25:40 -- "See that you make them after their pattern..."                           : || [Z:-1] EXODUS   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+
