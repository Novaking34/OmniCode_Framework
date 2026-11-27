// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 1 Silicon Chassis Probe & Elasticity                    | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | Track 0 Floor 1 Host ISA, OS, Viewport & SRAM Silicon Chassis (C/C++/ASM) ]=================+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/chassis/chassis.h                  | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.track0.bedrock.chassis.h                                                                | ||                 ||
// || | @group         track0.bedrock.headers                                                                           | ||                 ||
// || | @layer         Track 0 Layer 1 - Floor 1 Silicon Chassis Probe & Elasticity                                     | ||                 ||
// || | @archetype     bedrock_header | silicon_chassis_probe                                                           | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.3 VER   ||
// || | @version       0.1.3-dev                                                                                        | ||                 ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | ||                 ||
// || | @interface_rev Rev 5                                                                                            | ||                 ||
// || | @created       2026-11-26                                                                                       | ||                 ||
// || | @updated       2026-11-26                                                                                       | ||                 ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | ||                 ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation                                                   | ||                 ||
// || | @role          ISA/OS Compile-Time Probe, 12B Chassis POD & Silicon-Cell Tier Calibration                       | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 1 Chassis)                              | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | C99..C23 + C++20..23 + GAS/NASM + Rust #[repr(C)] + Go CGO                           | ||                 ||
// || | @scale         O(1) zero-heap 12B chassis struct & deterministic cacheline/SIMD/slab classifiers                | ||                 ||
// || | @format        c_header_chassis | freestanding_polyglot | elastic_floor_1                                       | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit | 80/100/121/143 viewports | 32/64/128B lines                 | || [EXT] LADDER    ||
// || | @envelope      NULL=0xFF | MIN=32B/8B-SIMD | IDEAL=64B/32B-AVX2 | MAX=128B/64B-SIMD                             | || [EXT] ENVELOPE  ||
// || | @tags          domain:silicon class:chassis_probe abi:12B_pod asm_safe:constants                                | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.6 SEAMS ||
// || | @seams         in: bedrock/prelude.h | out: bedrock.h, bedrock/chassis.rs, capabilities.h (Pass 2)              | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; 80 banner).    | ||                 ||
// || |                2. Depends strictly on Floor 0 prelude.h; zero <stdio.h>, <stdlib.h>, or <string.h>.             | ||                 ||
// || |                3. 12B omnicode_chassis_probe_t (0 pad bytes) matches Rust ChassisProbe & Go CGO identically.    | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Exodus 26:15                                                                                   : || [KJV 0] ANCHOR  ||
// ||   :   "And thou shalt make boards for the tabernacle of shittim wood standing up." [C9.63]                        : ||                 ||
// ||   : @scripture_web Exodus 36:20                                                                                   : || [WEB +1] LIGHT  ||
// ||   :   "He made the boards for the tent of acacia wood, standing up." [C10.156]                                    : ||                 ||
// ||   :   Coordinates: [C9.63] (Exodus 26:15) | [C10.156] (Exodus 36:20) dual-witness anchor                          : ||                 ||
// ||   : @principle     Standing silicon frame dimensions mirror commanded board geometry identically across C and Rust: ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:be0c51133d17542b1d2c28ba:10d94c52157c286b6acb332e323d3c2dd62243c0093763bc      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Measures host CPU family, OS/bare-metal mode, screen width tiers (80..143),          : || [M.8] HUMAN     ||
// ||   :     and hardware cache/SIMD frame sizes cleanly before upper Bedrock layers run.                              : ||                 ||
// ||   :   For Systems Programmers & Architects: Moves Floor 1 ISA/OS macros, compiler C/C++ standard tiers, alignment : || [M.8] ENGINE    ||
// ||   :     hints, 12B omnicode_chassis_probe_t, and silicon-cell resonance helpers atop Floor 0 prelude.h.           : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Silicon Chassis Intake & ABI    | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Guard | O.2 Firewall | O.3 Pins | O.4 Envelope | O.5 Host | O.6 Domain | O.7 Model | O.8 Gate || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Header Once-Guard & Floor 1 Revision Pin | Z=0 THRESHOLD ]---------------------------------------------+ || [O.1] GUARD     ||
// ||   + - [ DOC: Once-Inclusion Guard & Floor 1 Revision Pin ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Prevents double-loading this hardware frame file when multiple upper modules request it.            : ||                 ||
// ||   : Systems : Canonical macro guard wrapping Floor 1 chassis; matched #endif closes cleanly at logical EOF.       : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
#ifndef OMNICODE_TRACK0_BEDROCK_CHASSIS_H                                                                            // | ||                 ||
#define OMNICODE_TRACK0_BEDROCK_CHASSIS_H                                                                          // ==| || [PIN] ONCE_GUARD||
/** @brief Track 0 Floor 1 silicon chassis interface revision pinned to Rev 5. */                                    // | ||                 ||
#define OMNI_CHASSIS_INTERFACE_REV OMNI_U_CONST(5)                                                                   // | || [PIN] CHAS_REV5 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Floor 0 Prelude Intake, Zero-Libc Firewall & Extern C Baton | Z=0 FIREWALL ]---------------------------+ || [O.2] FIREWALL  ||
// ||   + - [ DOC: Strict Upward Dependency on Floor 0 Prelude & Extern C Entrance ] - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Pulls shared Floor 0 rules cleanly while blocking hosted file, terminal, and heap bloat.            : ||                 ||
// ||   : Systems : Depends ONLY on bedrock/prelude.h (outside !__ASSEMBLER__); opens extern "C" closed in Block 5.     : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] EXTERN_C  ||
#ifdef __cplusplus                                                                                                   // | ||                 ||
extern "C" {                                                                                                       // ==| || [C++] LINKAGE   ||
#endif                                                                                                               // | ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: ASM-Safe Immutable ISA, OS, Viewport, Cacheline, SIMD & SRAM Pins | Z=0 PINS ]-------------------------+ || [REQ] O.3 PINS  ||
// ||   + - [ DOC: Immutable Hardware Constants Across C99..C23, C++20..23, Rust & GAS ] - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Locks host CPU/OS numbers, 80..143 screen tiers & 32/64/128B memory frame widths at compile time.   : ||                 ||
// ||   : Systems : Unconditional ASM-safe OMNI_U_CONST numeric pins extracted cleanly from Floor 6 bedrock.h.          : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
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
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: Elastic Fallback Envelope & Compiler Alignment Ladder | Z=0 ENVELOPE ]---------------------------------+ || [O.4] ENVELOPE  ||
// ||   + - [ DOC: Quarantined Fallback Rungs & Portable C99..C23 / C++20..23 Attributes ] - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Picks safe defaults for cache width and compiler hints when data profiles or C++23 aren't active.   : ||                 ||
// ||   : Systems : Quarantined #ifndef silicon/elastic defaults plus portable alignas/alignof/fallthrough/restrict.    : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
/** @brief Quarantined elastic silicon cache-line fallback (overridable by host calibration). */                     // | ||                 ||
#ifndef OMNI_CHASSIS_IDEAL_CACHELINE                                                                                 // | ||                 ||
#define OMNI_CHASSIS_IDEAL_CACHELINE OMNI_CACHELINE_BYTES                                                            // | || [DFLT] CL=64B   ||
#endif /* OMNI_CHASSIS_IDEAL_CACHELINE */                                                                            // | ||                 ||
/** @brief Quarantined host elasticity tier default (0=rescue MIN fallback, 1=workstation IDEAL). */                 // | ||                 ||
#ifndef OMNI_CHASSIS_ELASTIC_TIER                                                                                    // | ||                 ||
#define OMNI_CHASSIS_ELASTIC_TIER OMNI_TIER_IDEAL                                                                    // | || [DFLT] TIER=1   ||
#endif /* OMNI_CHASSIS_ELASTIC_TIER */                                                                               // | ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4] C_LADDER  ||
/** @brief Human-readable architecture label resolved at compile time. */                                            // | || [O.4] DOC_ANAME ||
#define OMNI_ARCH_NAME OMNI_ARCH_NAME_RAW                                                                            // | || [O.4] ARCH_NAME ||
/** @brief Human-readable platform label resolved at compile time. */                                                // | || [O.4] DOC_PNAME ||
#define OMNI_PLAT_NAME OMNI_PLAT_NAME_RAW                                                                            // | || [O.4] PLAT_NAME ||
#if defined(__cplusplus)                                                                                             // | || [O.4] IF_CXX    ||
#define OMNI_C_STD_TIER 0                                                                                            // | || [O.4] C_TIER_0  ||
#if (__cplusplus >= 202302L)                                                                                         // | || [O.4] CXX23_IF  ||
#define OMNI_CXX_STD_TIER 23                                                                                         // | || [O.4] CXX_23    ||
#elif (__cplusplus >= 202002L)                                                                                       // | || [O.4] CXX20_IF  ||
#define OMNI_CXX_STD_TIER 20                                                                                         // | || [O.4] CXX_20    ||
#elif (__cplusplus >= 201703L)                                                                                       // | || [O.4] CXX17_IF  ||
#define OMNI_CXX_STD_TIER 17                                                                                         // | || [O.4] CXX_17    ||
#else                                                                                                                // | || [O.4] CXX11_EL  ||
#define OMNI_CXX_STD_TIER 11                                                                                         // | || [O.4] CXX_11    ||
#endif                                                                                                               // | || [O.4] CXX_END   ||
#else                                                                                                                // | || [O.4] ELSE_C    ||
#define OMNI_CXX_STD_TIER 0                                                                                          // | || [O.4] CXX_0     ||
#if defined(__STDC_VERSION__) && (__STDC_VERSION__ >= 202311L)                                                       // | || [O.4] C23_IF    ||
#define OMNI_C_STD_TIER 23                                                                                           // | || [O.4] C_23      ||
#elif defined(__STDC_VERSION__) && (__STDC_VERSION__ >= 201710L)                                                     // | || [O.4] C17_IF    ||
#define OMNI_C_STD_TIER 17                                                                                           // | || [O.4] C_17      ||
#elif defined(__STDC_VERSION__) && (__STDC_VERSION__ >= 201112L)                                                     // | || [O.4] C11_IF    ||
#define OMNI_C_STD_TIER 11                                                                                           // | || [O.4] C_11      ||
#else                                                                                                                // | || [O.4] C99_EL    ||
#define OMNI_C_STD_TIER 9                                                                                            // | || [O.4] C_99      ||
#endif                                                                                                               // | || [O.4] C_END     ||
#endif                                                                                                               // | || [O.4] STD_END   ||
#if (OMNI_CXX_STD_TIER >= 17) || (OMNI_C_STD_TIER >= 23)                                                             // | || [O.4] ATTR_17   ||
/// @brief Mark parameters or declarations unused to silence warnings cleanly.                                       // | || [O.4] DOC_MU1   ||
/// @note Everyday: Marks a placeholder unused on purpose, not forgotten.                                            // | || [O.4] DOC_MU2   ||
/// @note Systems: Expands to [[maybe_unused]] on C++17/C23 or GNU unused.                                           // | || [O.4] DOC_MU3   ||
/// @return Compiler attribute token sequence safe under -Wall -Wextra -Wpedantic -Werror.                           // | || [O.4] DOC_MU4   ||
#define OMNI_MAYBE_UNUSED [[maybe_unused]]                                                                           // | || [O.4] MU_STD    ||
/// @brief Mark deliberate switch fallthrough so -Wimplicit-fallthrough passes.                                      // | || [O.4] DOC_FT1   ||
/// @note Everyday: Confirms a switch case flows forward on purpose cleanly.                                         // | || [O.4] DOC_FT2   ||
/// @note Systems: Lowers to [[fallthrough]], GNU attribute, or ((void)0).                                           // | || [O.4] DOC_FT3   ||
/// @return Compiler-safe attribute or no-op void expression marking intentional fallthrough.                        // | || [O.4] DOC_FT4   ||
#define OMNI_FALLTHROUGH [[fallthrough]]                                                                             // | || [O.4] FT_STD    ||
#else                                                                                                                // | || [O.4] ATTR_OLD  ||
#if defined(__GNUC__) || defined(__clang__)                                                                          // | || [O.4] GNU_MU    ||
#define OMNI_MAYBE_UNUSED __attribute__((unused))                                                                    // | || [O.4] MU_GNU    ||
#else                                                                                                                // | || [O.4] NOMU      ||
#define OMNI_MAYBE_UNUSED                                                                                            // | || [O.4] MU_OFF    ||
#endif                                                                                                               // | || [O.4] MU_END    ||
#if (defined(__GNUC__) && (__GNUC__ >= 7)) || defined(__clang__)                                                     // | || [O.4] GNU_FT    ||
#define OMNI_FALLTHROUGH __attribute__((fallthrough))                                                                // | || [O.4] FT_GNU    ||
#else                                                                                                                // | || [O.4] NOFT      ||
#define OMNI_FALLTHROUGH ((void)0)                                                                                   // | || [O.4] FT_OFF    ||
#endif                                                                                                               // | || [O.4] FT_END    ||
#endif                                                                                                               // | || [O.4] ATTR_END  ||
#if defined(__cplusplus) || (OMNI_C_STD_TIER >= 23)                                                                  // | || [O.4] ALN_STD   ||
/// @brief Query required byte alignment of type T cleanly across C99..C23 and C++20..23.                            // | || [O.4] DOC_ALN1  ||
/// @note Everyday: Measures how many bytes a data type must align to in hardware memory.                            // | || [O.4] DOC_ALN2  ||
/// @note Systems: Lowers to alignof(T), _Alignof(T), __alignof__(T), or sizeof(T).                                  // | || [O.4] DOC_ALN3  ||
/// @param[in] T Complete C or C++ object type name to query for hardware alignment.                                 // | || [O.4] DOC_ALN4  ||
/// @return Constant size_t alignment requirement in bytes for type T.                                               // | || [O.4] DOC_ALN5  ||
#define OMNI_ALIGNOF(T) alignof(T)                                                                                   // | || [O.4] ALN_23    ||
#elif (OMNI_C_STD_TIER >= 11)                                                                                        // | || [O.4] ALN_11_IF ||
#define OMNI_ALIGNOF(T) _Alignof(T)                                                                                  // | || [O.4] ALN_11    ||
#elif defined(__GNUC__) || defined(__clang__)                                                                        // | || [O.4] ALN_99_IF ||
#define OMNI_ALIGNOF(T) __extension__ __alignof__(T)                                                                 // | || [O.4] ALN_99    ||
#else                                                                                                                // | || [O.4] ALN_ELS   ||
#define OMNI_ALIGNOF(T) sizeof(T)                                                                                    // | || [O.4] ALN_SZ    ||
#endif                                                                                                               // | || [O.4] ALN_END   ||
#if defined(__cplusplus) || (OMNI_C_STD_TIER >= 23)                                                                  // | || [O.4] ALAS_STD  ||
/// @brief Specify explicit minimum byte alignment n on a declaration across C99..23 & C++20..23.                    // | || [O.4] DOC_ALA1  ||
/// @note Everyday: Places buffers on clean CPU cacheline boundaries.                                                // | || [O.4] DOC_ALA2  ||
/// @note Systems: Lowers to alignas(n), _Alignas(n), aligned(n), or empty.                                          // | || [O.4] DOC_ALA3  ||
/// @param[in] n Power-of-two byte alignment boundary (typically 8, 32, 64, or 128).                                 // | || [O.4] DOC_ALA4  ||
/// @return Compiler declaration specifier aligning the object onto an n-byte boundary.                              // | || [O.4] DOC_ALA5  ||
#define OMNI_ALIGNAS(n) alignas(n)                                                                                   // | || [O.4] ALAS_23   ||
#elif (OMNI_C_STD_TIER >= 11)                                                                                        // | || [O.4] ALAS_11IF ||
#define OMNI_ALIGNAS(n) _Alignas(n)                                                                                  // | || [O.4] ALAS_11   ||
#elif defined(__GNUC__) || defined(__clang__)                                                                        // | || [O.4] ALAS_99IF ||
#define OMNI_ALIGNAS(n) __attribute__((aligned(n)))                                                                  // | || [O.4] ALAS_99   ||
#else                                                                                                                // | || [O.4] ALAS_ELS  ||
#define OMNI_ALIGNAS(n)                                                                                              // | || [O.4] ALAS_FB   ||
#endif                                                                                                               // | || [O.4] ALAS_END  ||
/// @brief Align an object or struct member cleanly onto a 64-byte workstation cache line.                           // | || [O.4] DOC_CLA1  ||
/// @note Everyday: Keeps hot hardware buffers aligned to a standard 64-byte CPU cache line.                         // | || [O.4] DOC_CLA2  ||
/// @note Systems: Expands cleanly to OMNI_ALIGNAS(64) matching OMNI_CACHELINE_BYTES.                                // | || [O.4] DOC_CLA3  ||
/// @return Alignment declaration specifier locking 64-byte boundary placement.                                      // | || [O.4] DOC_CLA4  ||
#define OMNI_CACHELINE_ALIGNED OMNI_ALIGNAS(64)                                                                      // | || [O.4] CL_ALIGN  ||
#if defined(__cplusplus)                                                                                             // | || [O.4] REST_IF   ||
/// @brief Pointer aliasing hint (`restrict` in C99..C23, empty in standard C++).                                    // | || [O.4] DOC_RST1  ||
/// @note Everyday: Tells C compilers two pointers do not alias memory.                                              // | || [O.4] DOC_RST2  ||
/// @note Systems: Expands to ISO restrict in C99..C23 and empty in C++.                                             // | || [O.4] DOC_RST3  ||
/// @return Pointer qualifier token safe across mixed C and C++ translation units.                                   // | || [O.4] DOC_RST4  ||
#define OMNI_RESTRICT                                                                                                // | || [O.4] REST_OFF  ||
#else                                                                                                                // | || [O.4] REST_EL   ||
#define OMNI_RESTRICT restrict                                                                                       // | || [O.4] REST_ON   ||
#endif                                                                                                               // | || [O.4] REST_END  ||
/// @brief Explicit ABI calling convention hook for cross-OS or FFI boundary functions.                              // | || [O.4] DOC_CAL1  ||
/// @note Everyday: Placeholder tag marking functions that cross boundaries between C, Rust, and Go.                 // | || [O.4] DOC_CAL2  ||
/// @note Systems: Empty by default on SysV/MS-ABI x86_64/AArch64/RV64; overrideable before include.                 // | || [O.4] DOC_CAL3  ||
/// @return Calling convention attribute stream (empty on default ABIs).                                             // | || [O.4] DOC_CAL4  ||
#define OMNI_ABI_CALL                                                                                                // | || [O.4] ABI_CALL  ||
#if defined(__GNUC__) || defined(__clang__)                                                                          // | || [O.4] HINT_IF   ||
/// @brief Hint branch predictor that boolean condition x is expected to be true (1).                                // | || [O.4] DOC_LK1   ||
/// @note Everyday: Guides the CPU toward the common fast path without changing program logic.                       // | || [O.4] DOC_LK2   ||
/// @note Systems: Lowers to __builtin_expect(!!(x), 1) on GNU/Clang or identity (x) elsewhere.                      // | || [O.4] DOC_LK3   ||
/// @param[in] x Scalar or comparison expression evaluated for truthiness.                                           // | || [O.4] DOC_LK4   ||
/// @return Truth-normalized integral result matching boolean value of x.                                            // | || [O.4] DOC_LK5   ||
#define OMNI_LIKELY(x) __builtin_expect(!!(x), 1)                                                                    // | || [O.4] LIKELY    ||
/// @brief Hint branch predictor that boolean condition x is expected to be false (0 / fault path).                  // | || [O.4] DOC_UL1   ||
/// @note Everyday: Keeps rare error branches out of the main hot instruction pipeline.                              // | || [O.4] DOC_UL2   ||
/// @note Systems: Lowers to __builtin_expect(!!(x), 0) on GNU/Clang or identity (x) elsewhere.                      // | || [O.4] DOC_UL3   ||
/// @param[in] x Failure or trap condition expression evaluated for truthiness.                                      // | || [O.4] DOC_UL4   ||
/// @return Truth-normalized integral result matching boolean value of x.                                            // | || [O.4] DOC_UL5   ||
#define OMNI_UNLIKELY(x) __builtin_expect(!!(x), 0)                                                                  // | || [O.4] UNLIKELY  ||
/// @brief Mark internal helper or argument unused under GNU or Clang.                                               // | || [O.4] DOC_UN1   ||
/// @note Everyday: Silences noisy warnings on optional helper hooks compiled into partial builds.                   // | || [O.4] DOC_UN2   ||
/// @note Systems: Expands to __attribute__((unused)) on GNU/Clang and empty elsewhere.                              // | || [O.4] DOC_UN3   ||
/// @return Attribute token stream suppressing unused-symbol diagnostics cleanly.                                    // | || [O.4] DOC_UN4   ||
#define OMNI_UNUSED __attribute__((unused))                                                                          // | || [O.4] UNUSED    ||
#else                                                                                                                // | || [O.4] HINT_ELS  ||
#define OMNI_LIKELY(x) (x)                                                                                           // | || [O.4] LIKELY_FB ||
#define OMNI_UNLIKELY(x) (x)                                                                                         // | || [O.4] UNLKY_FB  ||
#define OMNI_UNUSED                                                                                                  // | || [O.4] UNUSED_FB ||
#endif                                                                                                               // | || [O.4] HINT_END  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4] C_LAD_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.5: Static Host Word, Trit Lanes & Pointer Envelope Latches | Z=0 HOST ]-----------------------------------+ || [O.5] HOST      ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.5] NO_ASM    ||
/** @brief Static host binary word width resolved cleanly from Floor 0 prelude. */                                   // | ||                 ||
#define OMNI_CHASSIS_HOST_BITS OMNI_HOST_WORD_BITS                                                                   // | || [HOST] BITS     ||
/** @brief Static host dual-rail trit lane count (bits / 2) inherited from Floor 0. */                               // | ||                 ||
#define OMNI_CHASSIS_HOST_TRITS OMNI_HOST_TRIT_LANES                                                                 // | || [HOST] TRITS    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.6: Domain Ontology, Quad-State Chassis Enum & 12B POD Struct | Z=0 ONTOLOGY ]-----------------------------+ || [O.6] ONTOLOGY  ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.6] NO_ASM    ||
// || +--[ omnicode_chassis_status_t ]------------------------------------------------------------------------------====+ || >> STATUS_ENUM  ||
// ||   + - [ DOC: Explicit Quad-State T4 Chassis Gate Outcome ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Names whether hardware probing passed (+1), held on degraded fallback (0), failed (-1), or halted.  : ||                 ||
// ||   : Systems : Non-anonymous T4 status enum (+1 PROCEED, 0 AWAIT, -1 ROLLBACK, -2 HALT) for Block 4 triad checks.  : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
/// @brief Quad-state T4 outcome from Floor 1 chassis probes and gates.                                              // | || [O.6] DOC_ENUM1 ||
/// @note Everyday: Tells if hardware passed (+1), fell back (0), failed (-1), or halt.                              // | || [O.6] DOC_ENUM2 ||
/// @note Systems: Signed T4 enum (+1 PROCEED..0..-1..-2 HALT) matching Block 5 T4 switch.                           // | || [O.6] DOC_ENUM3 ||
enum omnicode_chassis_status {                                                                                       // | ||                 ||
  OMNI_CHAS_PROCEED = 1,   /**< Nominal +1:PROCEED: ideal silicon & ABI bounds verified. */                        // ==| || [+1] PROCEED    ||
  OMNI_CHAS_AWAIT = 0,     /**< Balanced 0:AWAIT: safe degraded 32B/128B fallback active. */                         // | || [0] AWAIT       ||
  OMNI_CHAS_ROLLBACK = -1, /**< Reject -1:ROLLBACK: invalid width or recoverable fault. */                           // | || [-1] ROLLBACK   ||
  OMNI_CHAS_HALT = -2      /**< Fail-closed NULL:HALT: chassis tripwire locked. */                                   // | || [NULL] HALT     ||
};                                                                                                                   // | ||                 ||
// || +-------------------------------------------------------------------------------------------------------------====+ ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] DIVIDE    ||
// || +--[ omnicode_chassis_probe_t ]-------------------------------------------------------------------------------====+ || >> CHASSIS_POD  ||
/// @brief Fixed 12-byte compile-time host chassis descriptor (0 padding holes).                                     // | || [O.6] DOC_STR1  ||
/// @note Everyday: Stores host CPU, OS/mode, pointer size, and screen column bounds.                                // | || [O.6] DOC_STR2  ||
/// @note Systems: Matches C++, Rust ChassisProbe, Go CGO & ASM byte offsets 0..11.                                  // | || [O.6] DOC_STR3  ||
struct omnicode_chassis_probe {                                                                                      // | || [O.6] CHASSIS_S ||
  uint8_t arch_id;       /**< Host CPU ISA ID (OMNI_ARCH_* constant; byte offset 0). */                              // | || [O.6] F_ARCH    ||
  uint8_t plat_id;       /**< Host OS/firmware ID (OMNI_PLAT_* constant; byte offset 1). */                          // | || [O.6] F_PLAT    ||
  uint8_t ptr_bits;      /**< Native pointer bit width (32 or 64; byte offset 2). */                                 // | || [O.6] F_PTR     ||
  uint8_t endian_little; /**< Byte order flag (1=little-endian, 0=big-endian; byte offset 3). */                     // | || [O.6] F_END     ||
  uint8_t c_std_tier;    /**< Active ISO C tier (23/17/11/9 or 0 in C++; byte offset 4). */                          // | || [O.6] F_CSTD    ||
  uint8_t cxx_std_tier;  /**< Active ISO C++ tier (23/20/17/11 or 0 in C; byte offset 5). */                         // | || [O.6] F_CXXSTD  ||
  uint8_t hosted_env;    /**< Host flag (1=hosted OS, 0=bare/UEFI; byte offset 6). */                                // | || [O.6] F_HOSTED  ||
  uint8_t default_tier;  /**< Boot elasticity tier (OMNI_TIER_MIN at t=0; byte offset 7). */                         // | || [O.6] F_TIER    ||
  uint16_t view_cols_min;/**< Safe narrowest operator view column ceiling (80; bytes 8..9). */                       // | || [O.6] F_VMIN    ||
  uint16_t view_cols_max;/**< Wide Option A Sovereign Vault ceiling (143; bytes 10..11). */                          // | || [O.6] F_VMAX    ||
};                                                                                                                   // | || [O.6] END_STR   ||
typedef struct omnicode_chassis_probe omnicode_chassis_probe_t;                                                      // | || [O.6] TYPEDEF   ||
// || +-------------------------------------------------------------------------------------------------------------====+ ||                 ||
/// @brief Forward declaration of Block 5 C.1 compile-time 12B host chassis probe procedure.                         // | || [O.6] FWD_DOC1  ||
/// @note Systems: Enables top-down C/C++ Block 4 audits while C.1 definitions live in Block 5.                      // | || [O.6] FWD_DOC2  ||
OMNI_NODISCARD static inline omnicode_chassis_probe_t                                                                // | || [O.6] FWD_RET   ||
omni_chassis_probe_compile_time(void) OMNI_NOEXCEPT;                                                                 // | || [O.6] FWD_DECL  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.7: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.7 MODEL||
// ||   : For Everyday Builders: Groups hardware limits, screen budgets (80..143) & host IDs on Floor 1 above prelude.h.: || [O.7] HUMAN     ||
// ||   : For Systems Programmers & Architects: Moves 260+ lines of silicon constants, C/C++ align/fallthrough ladders, : || [O.7] ENGINE    ||
// ||   :   and 12B omnicode_chassis_probe_t out of orchestrator bedrock.h onto Floor 1 while sharing Floor 0 prelude.h.: ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.8: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.8 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.8] POSTURE1  ||
// ||   : @intake_posture+ polyglot=true|extern_c=true|asm_safe=true|chambers=O.1..O.8|omit=none                        : || [O.8] POSTURE2  ||
// ||   : Floor 1 Static Hemisphere X (ISA/OS pins + 12B POD + C/C++ ladder) settled; yielding cleanly to Block 3 Body. : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Viewports & Silicon Resonance Rules       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Viewports | [B.2] Classifiers | [B.3] Slab+Stride | [B.4] Contract           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.N) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Viewport Stepdown  : `omni_chassis_select_view_cols` clamps 143/121/100/80 operator widths.  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Silicon Classifiers: `omni_silicon_classify_{cacheline,simd}` map widths to -1/0/+1/NULL.    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Slab & Stride Calc : `omni_silicon_slab_bytes` (9-line) & `omni_silicon_regbank_stride`.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   WHY & Contract     : Pure Y-Space protocol boundary; live [EXEC] probes dwell in Block 5.    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Elastic Viewport Selector Protocol | Z=0 VIEWPORT RULE ]--------------------------------------+ || [B.1] VIEWPORT  ||
// ||   + - [ DOC: Elastic 143 / 121 / 100 / 80 Operator Column Stepdown ] - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Picks the widest safe screen layout (143/121/100/80) cleanly without failing on narrow serial TTYs. : ||                 ||
// ||   : Systems : Branchless pure Y-Space monotonic stepdown across OMNI_VIEW_COLS_{SOVEREIGN,CONTENT,COMPACT,RESCUE}.: ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
/// @brief Select canonical 143/121/100/80 operator viewport width for measured term_cols.                           // | || [B.1] DOC_VW1   ||
/// @note Everyday: Keeps Sovereign frames sharp on wide screens and steps down to 80.                               // | || [B.1] DOC_VW2   ||
/// @note Systems: Monotonic step-down across VIEW_COLS_{SOVEREIGN,CONTENT,COMPACT,RESCUE}.                          // | || [B.1] DOC_VW3   ||
/// @param[in] term_cols Available display or terminal column count measured on the host.                            // | || [B.1] DOC_VW4   ||
/// @return Canonical column budget cleanly clamped to {143, 121, 100, 80}.                                          // | || [B.1] DOC_VW5   ||
/// @retval 143 Sovereign Option A vault room when term_cols >= 143.                                                 // | || [B.1] DOC_VW6   ||
/// @retval 121 Inner content column budget when 121 <= term_cols < 143.                                             // | || [B.1] DOC_VW7   ||
/// @retval 100 Compact code/TTY width when 100 <= term_cols < 121.                                                  // | || [B.1] DOC_VW8   ||
/// @retval 80 Rescue/serial TTY minimum safe floor when term_cols < 100.                                            // | || [B.1] DOC_VW9   ||
OMNI_NODISCARD static inline uint16_t                                                                                // | || [B.1] FN_VW1    ||
omni_chassis_select_view_cols(uint16_t term_cols) OMNI_NOEXCEPT {                                                    // | || [B.1] FN_VW2    ||
  if (term_cols >= (uint16_t)OMNI_VIEW_COLS_SOVEREIGN) {                                                             // | || [B.1] IF_143    ||
    return (uint16_t)OMNI_VIEW_COLS_SOVEREIGN;                                                                       // | || [B.1] RET_143   ||
  }                                                                                                                  // | || [B.1] END_143   ||
  if (term_cols >= (uint16_t)OMNI_VIEW_COLS_CONTENT) {                                                               // | || [B.1] IF_121    ||
    return (uint16_t)OMNI_VIEW_COLS_CONTENT;                                                                         // | || [B.1] RET_121   ||
  }                                                                                                                  // | || [B.1] END_121   ||
  if (term_cols >= (uint16_t)OMNI_VIEW_COLS_COMPACT) {                                                               // | || [B.1] IF_100    ||
    return (uint16_t)OMNI_VIEW_COLS_COMPACT;                                                                         // | || [B.1] RET_100   ||
  }                                                                                                                  // | || [B.1] END_100   ||
  return (uint16_t)OMNI_VIEW_COLS_RESCUE;                                                                            // | || [B.1] RET_80    ||
}                                                                                                                    // | || [B.1] END_VW    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: <Triangle> Silicon-Cell Resonance Classifiers | Z=0 CLASSIFIER ]---------------------------------------+ || [B.2] CLASSIFY  ||
// ||   + - [ DOC: Cacheline (32/64/128 B) & SIMD (8/16/32/64 B) Tier Evaluators ] - - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Labels hardware cache and SIMD vector sizes cleanly as minimum (0), ideal (1), wide (2), or bad.    : ||                 ||
// ||   : Systems : Pure Y-Space selectors returning OMNI_TIER_{MIN,IDEAL,MAX,NULL} (0xFF trap on unaligned widths).    : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
/// @brief Classify L1/L2 cache line width (32/64/128 B) into elasticity tier or TIER_NULL.                          // | || [B.2] DOC_CL1   ||
/// @note Everyday: Rates CPU cache line width as small fallback (0), ideal (1), wide (2), or bad.                   // | || [B.2] DOC_CL2   ||
/// @note Systems: Maps 32->MIN(0), 64->IDEAL(1), 128->MAX(2), unaligned widths->TIER_NULL (0xFF).                   // | || [B.2] DOC_CL3   ||
/// @param[in] line_bytes Measured or configured hardware cache line width in bytes.                                 // | || [B.2] DOC_CL4   ||
/// @return Elasticity tier in {0, 1, 2} or 0xFF trap sentinel on unrecognized widths.                               // | || [B.2] DOC_CL5   ||
/// @retval 0 OMNI_TIER_MIN (-1 lens): 32 B narrow cacheline fallback.                                               // | || [B.2] DOC_CL6   ||
/// @retval 1 OMNI_TIER_IDEAL (0 lens): 64 B balanced workstation cache line.                                        // | || [B.2] DOC_CL7   ||
/// @retval 2 OMNI_TIER_MAX (+1 lens): 128 B wide spatial cache line.                                                // | || [B.2] DOC_CL8   ||
/// @retval 0xFF OMNI_TIER_NULL: invalid or non-power-of-two cacheline width (trap).                                 // | || [B.2] DOC_CL9   ||
OMNI_NODISCARD static inline uint8_t                                                                                 // | || [B.2] FN_CL1    ||
omni_silicon_classify_cacheline(uint16_t line_bytes) OMNI_NOEXCEPT {                                                 // | || [B.2] FN_CL2    ||
  if (line_bytes == (uint16_t)OMNI_CACHELINE_BYTES_MIN) {                                                            // | || [B.2] CL_IF32   ||
    return (uint8_t)OMNI_TIER_MIN;                                                                                   // | || [B.2] CL_RMIN   ||
  }                                                                                                                  // | || [B.2] CL_E32    ||
  if (line_bytes == (uint16_t)OMNI_CACHELINE_BYTES) {                                                                // | || [B.2] CL_IF64   ||
    return (uint8_t)OMNI_TIER_IDEAL;                                                                                 // | || [B.2] CL_RIDE   ||
  }                                                                                                                  // | || [B.2] CL_E64    ||
  if (line_bytes == (uint16_t)OMNI_CACHELINE_BYTES_MAX) {                                                            // | || [B.2] CL_IF128  ||
    return (uint8_t)OMNI_TIER_MAX;                                                                                   // | || [B.2] CL_RMAX   ||
  }                                                                                                                  // | || [B.2] CL_E128   ||
  /* Signal unknown hardware widths with FaithNet-aligned 0xFF trap instead of guessing a tier. */                   // | || [B.2] WHY_CLNUL ||
  return (uint8_t)OMNI_TIER_NULL;                                                                                    // | || [B.2] CL_RNULL  ||
}                                                                                                                    // | || [B.2] END_CL    ||
/// @brief Classify SIMD vector width (8/16/32/64 B) into elasticity tier or TIER_NULL (0xFF).                       // | || [B.2] DOC_SM1   ||
/// @note Everyday: Rates CPU vector width: base 8/16 B, AVX2 32 B, AVX-512 64 B.                                    // | || [B.2] DOC_SM2   ||
/// @note Systems: Maps 8|16->MIN(0), 32->IDEAL(1), 64->MAX(2), invalid widths->TIER_NULL (0xFF).                    // | || [B.2] DOC_SM3   ||
/// @param[in] simd_bytes Hardware SIMD register width in bytes.                                                     // | || [B.2] DOC_SM4   ||
/// @return Elasticity tier in {0, 1, 2} or 0xFF trap sentinel on unrecognized widths.                               // | || [B.2] DOC_SM5   ||
/// @retval 0 OMNI_TIER_MIN (-1 lens): 8 B scalar or 16 B SSE2/NEON baseline.                                        // | || [B.2] DOC_SM6   ||
/// @retval 1 OMNI_TIER_IDEAL (0 lens): 32 B AVX2 balanced workstation SIMD.                                         // | || [B.2] DOC_SM7   ||
/// @retval 2 OMNI_TIER_MAX (+1 lens): 64 B AVX-512 full-cacheline SIMD ceiling.                                     // | || [B.2] DOC_SM8   ||
/// @retval 0xFF OMNI_TIER_NULL: invalid vector width rejected before lane scheduling.                               // | || [B.2] DOC_SM9   ||
OMNI_NODISCARD static inline uint8_t                                                                                 // | || [B.2] FN_SM1    ||
omni_silicon_classify_simd(uint16_t simd_bytes) OMNI_NOEXCEPT {                                                      // | || [B.2] FN_SM2    ||
  if (simd_bytes == (uint16_t)OMNI_SIMD_BYTES_MIN ||                                                                 // | || [B.2] SM_IF8    ||
      simd_bytes == (uint16_t)OMNI_SIMD_BYTES_BASE) {                                                                // | || [B.2] SM_IF16   ||
    return (uint8_t)OMNI_TIER_MIN;                                                                                   // | || [B.2] SM_RMIN   ||
  }                                                                                                                  // | || [B.2] SM_E16    ||
  if (simd_bytes == (uint16_t)OMNI_SIMD_BYTES_IDEAL) {                                                               // | || [B.2] SM_IF32   ||
    return (uint8_t)OMNI_TIER_IDEAL;                                                                                 // | || [B.2] SM_RIDE   ||
  }                                                                                                                  // | || [B.2] SM_E32    ||
  if (simd_bytes == (uint16_t)OMNI_SIMD_BYTES_MAX) {                                                                 // | || [B.2] SM_IF64   ||
    return (uint8_t)OMNI_TIER_MAX;                                                                                   // | || [B.2] SM_RMAX   ||
  }                                                                                                                  // | || [B.2] SM_E64    ||
  return (uint8_t)OMNI_TIER_NULL;                                                                                    // | || [B.2] SM_RNULL  ||
}                                                                                                                    // | || [B.2] END_SM    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.3: {Circle} Cache-Aligned Vault Slab & RegBank Stride Calculators | Z=0 CALCULATOR ]----------------------+ || [B.3] DISPATCH  ||
// ||   + - [ DOC: 9-Cache-Line Vault Slabs (288/576/1152 B) & 208 B RegBank Stride (224/256 B) ] - - - - - - - - - - - + ||                 ||
// ||   : Everyday: Computes cache-friendly slab and register-bank step sizes for 32B, 64B, and 128B CPUs cleanly.      : ||                 ||
// ||   : Systems : Pure arithmetic selectors returning 0 on non-power-of-two cacheline inputs for safe trap gating.    : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
/// @brief Return aligned 9-cacheline Vault slab span (288/576/1152 B) or 0 on invalid width.                        // | || [B.3] DOC_SB1   ||
/// @note Everyday: Sizes whole Option A record batches so they line up cleanly on CPU cache lines.                  // | || [B.3] DOC_SB2   ||
/// @note Systems: Exact 9 * line_bytes = {2, 4, 8} * 144 B; returns 0U on unsupported line_bytes.                   // | || [B.3] DOC_SB3   ||
/// @param[in] line_bytes Supported hardware cache line byte width (32, 64, or 128).                                 // | || [B.3] DOC_SB4   ||
/// @return Aligned slab byte count or 0U on unrecognized cacheline width.                                           // | || [B.3] DOC_SB5   ||
/// @retval 288 2 x 144 B records aligned across 9 x 32 B cache lines.                                               // | || [B.3] DOC_SB6   ||
/// @retval 576 4 x 144 B records aligned across 9 x 64 B ideal workstation lines.                                   // | || [B.3] DOC_SB7   ||
/// @retval 1152 8 x 144 B records aligned across 9 x 128 B wide spatial lines.                                      // | || [B.3] DOC_SB8   ||
/// @retval 0 Invalid or unsupported cache line width rejected cleanly without allocation.                           // | || [B.3] DOC_SB9   ||
OMNI_NODISCARD static inline uint16_t                                                                                // | || [B.3] FN_SB1    ||
omni_silicon_slab_bytes(uint16_t line_bytes) OMNI_NOEXCEPT {                                                         // | || [B.3] FN_SB2    ||
  if (line_bytes == (uint16_t)OMNI_CACHELINE_BYTES_MIN) {                                                            // | || [B.3] SB_IF32   ||
    return (uint16_t)OMNI_VAULT_SLAB_BYTES_MIN;                                                                      // | || [B.3] SB_288    ||
  }                                                                                                                  // | || [B.3] SB_E32    ||
  if (line_bytes == (uint16_t)OMNI_CACHELINE_BYTES) {                                                                // | || [B.3] SB_IF64   ||
    return (uint16_t)OMNI_VAULT_SLAB_BYTES_IDEAL;                                                                    // | || [B.3] SB_576    ||
  }                                                                                                                  // | || [B.3] SB_E64    ||
  if (line_bytes == (uint16_t)OMNI_CACHELINE_BYTES_MAX) {                                                            // | || [B.3] SB_IF128  ||
    return (uint16_t)OMNI_VAULT_SLAB_BYTES_MAX;                                                                      // | || [B.3] SB_1152   ||
  }                                                                                                                  // | || [B.3] SB_E128   ||
  return OMNI_U_CONST(0);                                                                                            // | || [B.3] SB_NULL   ||
}                                                                                                                    // | || [B.3] END_SB    ||
/// @brief Return cache-aligned stride in bytes for 208 B RegBank (224 at 32B, 256 at 64/128B).                      // | || [B.3] DOC_RB1   ||
/// @note Everyday: Leaves zero cache-sharing interference between adjacent CPU register banks.                      // | || [B.3] DOC_RB2   ||
/// @note Systems: Computes smallest multiple of line_bytes >= 208 B; 0U signals invalid line_bytes.                 // | || [B.3] DOC_RB3   ||
/// @param[in] line_bytes Supported hardware cache line byte width (32, 64, or 128).                                 // | || [B.3] DOC_RB4   ||
/// @return Cache-aligned RegBank stride (224 or 256) or 0U on unrecognized line_bytes.                              // | || [B.3] DOC_RB5   ||
/// @retval 224 7 x 32 B cache lines cleanly housing 208 B RegBank.                                                  // | || [B.3] DOC_RB6   ||
/// @retval 256 4 x 64 B or 2 x 128 B cache lines cleanly housing 208 B RegBank.                                     // | || [B.3] DOC_RB7   ||
/// @retval 0 Invalid or unsupported cache line width rejected cleanly without division.                             // | || [B.3] DOC_RB8   ||
OMNI_NODISCARD static inline uint16_t                                                                                // | || [B.3] FN_RB1    ||
omni_silicon_regbank_stride(uint16_t line_bytes) OMNI_NOEXCEPT {                                                     // | || [B.3] FN_RB2    ||
  if (line_bytes == (uint16_t)OMNI_CACHELINE_BYTES_MIN) {                                                            // | || [B.3] RB_IF32   ||
    return (uint16_t)OMNI_U_CONST(224);                                                                              // | || [B.3] RB_224    ||
  }                                                                                                                  // | || [B.3] RB_E32    ||
  /* Both 64B (4x64) & 128B (2x128) share exact 256B aligned stride for 208B bank. */                                // | || [B.3] WHY_RB256 ||
  if (line_bytes == (uint16_t)OMNI_CACHELINE_BYTES ||                                                                // | || [B.3] RB_IF64   ||
      line_bytes == (uint16_t)OMNI_CACHELINE_BYTES_MAX) {                                                            // | || [B.3] RB_IF128  ||
    return (uint16_t)OMNI_REGBANK_STRIDE_BYTES;                                                                      // | || [B.3] RB_256B   ||
  }                                                                                                                  // | || [B.3] RB_E128   ||
  return OMNI_U_CONST(0);                                                                                            // | || [B.3] RB_NULL   ||
}                                                                                                                    // | || [B.3] END_RB    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps pure sizing & classification rules cleanly in Block 3 using Opening constants,   : || [B.4] HUMAN     ||
// ||   :   while self-checks stay in Block 4 and live [EXEC] probe procedures stay isolated in Block 5.                : ||                 ||
// ||   : For Systems Programmers & Architects: Establishes Floor 1 Y-Space pure rules atop Floor 0                     : || [B.4] ENGINE    ||
// ||   :   OMNI_NODISCARD/OMNI_NOEXCEPT without static_assert checks (Block 4) or Block 5 C.1 [EXEC] procedures.       : ||                 ||
// ||   : @body_contract archetype=operational|subsystems=4|zero_heap=true|omni_null=true|no_leak=true                  : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Chassis ABI & Cell DAR  | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] QA Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] Signal Triad | [A.4] Emergence & Edge  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & Chassis DAR Cell Map (A.0 -> A.1..A.N) | Z=0 BENCH ]----------------------------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Static ABI Calipers   : 7 OMNI_STATIC_ASSERT pins locking Rev 5, 12B POD & 9-line slabs.     | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Non-Destructive Audit : `omni_chassis_self_audit` proves probe, viewports, slabs & stride.   | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Catch/Throw/Tripwire  : Live OMNI_TRIPWIRE & `omni_chassis_triad_gate` (+1/0/-1/-2 T4).      | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Edge Probe & Contract : Boundary falsification, A.4..A.N seam & @audit_contract truth.       | || [A.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Seven Compile-Time Chassis, Viewport & Silicon Cell Pins | Z=0 CALIBERS ]---------------------+ || [A.1] PINS      ||
// ||   + - [ DOC: Static Invariants Anchored to Opening O.3..O.6 ] - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||   : Everyday: Stops compiles upfront if 12B chassis cards, screen widths, or 32/64/128B math drift apart.         : ||                 ||
// ||   : Systems : Zero-cost compile-time calipers pinning Rev 5, 12B POD, 143+1 Vault, 9-line slabs & 6T SRAM.        : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
OMNI_STATIC_ASSERT(OMNI_CHASSIS_INTERFACE_REV == OMNI_U_CONST(5), chassis_rev5_pin, "Rev 5 ABI");                    // | || [A.1] PIN_REV5  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_chassis_probe_t) == 12U, chassis_pod_12b, "12B POD");                             // | || [A.1] PIN_CP12  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_VW_A  ||
    (OMNI_VIEW_COLS_RESCUE == OMNI_U_CONST(80)) && (OMNI_VIEW_COLS_COMPACT == OMNI_U_CONST(100))                     // | || [A.1] PIN_VW_B  ||
        && (OMNI_VIEW_COLS_CONTENT == OMNI_U_CONST(121))                                                             // | || [A.1] PIN_VW_C  ||
        && (OMNI_VIEW_COLS_SOVEREIGN == OMNI_U_CONST(143))                                                           // | || [A.1] PIN_VW_C2 ||
        && (OMNI_VAULT_RECORD_BYTES == OMNI_U_CONST(144)),                                                           // | || [A.1] PIN_VW_D  ||
    chassis_option_a_viewports_pin, "80/100/121/143 viewports & 144B Vault"                                          // | || [A.1] PIN_VW_M  ||
);                                                                                                                 // ==| || [A.1] PIN_VW_E  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_SL_A  ||
    ((OMNI_VAULT_SLAB_CACHELINES * OMNI_CACHELINE_BYTES_MIN) == OMNI_VAULT_SLAB_BYTES_MIN)                           // | || [A.1] PIN_SL_B  ||
        && ((OMNI_VAULT_SLAB_CACHELINES * OMNI_CACHELINE_BYTES) == OMNI_VAULT_SLAB_BYTES_IDEAL)                      // | || [A.1] PIN_SL_C  ||
        && ((OMNI_VAULT_SLAB_CACHELINES * OMNI_CACHELINE_BYTES_MAX) == OMNI_VAULT_SLAB_BYTES_MAX),                   // | || [A.1] PIN_SL_D  ||
    chassis_nine_cacheline_slab_pin, "9 cache lines (32/64/128B) must equal 288/576/1152B slabs"                     // | || [A.1] PIN_SL_M  ||
);                                                                                                                 // ==| || [A.1] PIN_SL_E  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_RB_A  ||
    (OMNI_VAULT_SLAB_BYTES_IDEAL == (OMNI_U_CONST(4) * OMNI_VAULT_RECORD_BYTES))                                     // | || [A.1] PIN_RB_B  ||
        && ((OMNI_REGBANK_CACHELINES_IDEAL * OMNI_CACHELINE_BYTES) == OMNI_REGBANK_STRIDE_BYTES),                    // | || [A.1] PIN_RB_C  ||
    chassis_slab_and_regbank_stride, "576B slab must equal 4x144B records & RegBank stride 256B"                     // | || [A.1] PIN_RB_M  ||
);                                                                                                                 // ==| || [A.1] PIN_RB_E  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_PG_A  ||
    ((OMNI_PAGE_SIZE_BYTES % OMNI_CACHELINE_BYTES) == OMNI_U_CONST(0)) &&                                            // | || [A.1] PIN_PG_B  ||
        ((OMNI_SRAM_6T_TRANSISTORS_PER_BIT * OMNI_U_CONST(8) * OMNI_CACHELINE_BYTES) == 3072U),                      // | || [A.1] PIN_PG_C  ||
    chassis_page_and_6t_sram_pin, "4 KiB page divides 64B cache line & 6T SRAM = 3072 T/line"                        // | || [A.1] PIN_PG_M  ||
);                                                                                                                 // ==| || [A.1] PIN_PG_E  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_TR_A  ||
    (OMNI_TIER_MIN < OMNI_TIER_IDEAL) && (OMNI_TIER_IDEAL < OMNI_TIER_MAX)                                           // | || [A.1] PIN_TR_B  ||
        && (OMNI_TIER_NULL == OMNI_U_CONST(0xFF)),                                                                   // | || [A.1] PIN_TR_C  ||
    chassis_tier_ladder_and_null_pin, "MIN < IDEAL < MAX tiers & TIER_NULL=0xFF must hold"                           // | || [A.1] PIN_TR_M  ||
);                                                                                                                 // ==| || [A.1] PIN_TR_E  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Non-Destructive Chassis Self-Audit Probe | Z=0 RUNTIME PROBE ]------------------------------+ || [A.2] AUDIT     ||
// ||   + - [ DOC: Stack-Only Pass & Falsification Self-Check ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||   : Everyday: Tests both when the cell works cleanly and when bad inputs should fail safely without crashing.     : ||                 ||
// ||   : Systems : Non-destructive stack-only self-audit returning bool cleanly for bedrock.h PREFLIGHT_OK && chains.  : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
/// @brief Run non-destructive Floor 1 self-audit verifying probe, viewports, slabs & stride.                        // | || [A.2] DOC_SA1   ||
/// @note Everyday: Checks host card bounds, screen limits & memory math before boot.                                // | || [A.2] DOC_SA2   ||
/// @note Systems: Stack-only audit invoked by bedrock.h OMNI_BEDROCK_AUDIT_CORE via OMNI_THROW_IF.                  // | || [A.2] DOC_SA3   ||
/// @return Boolean verdict true on clean Floor 1 calibration, false on any invariant drift.                         // | || [A.2] DOC_SA4   ||
/// @retval true Host pointers, viewport steps, cache/SIMD classes & slabs verify cleanly.                           // | || [A.2] DOC_SA5   ||
/// @retval false One or more silicon/ABI checks failed; triggers caller -1/HALT safety gate.                        // | || [A.2] DOC_SA6   ||
OMNI_NODISCARD static inline bool omni_chassis_self_audit(void) OMNI_NOEXCEPT {                                      // | || [A.2] FN_SELF   ||
  const omnicode_chassis_probe_t probe = omni_chassis_probe_compile_time();                                          // | || [A.2] GET_PRB   ||
  /* Fail early via OMNI_THROW_IF on first drifted invariant instead of masking multiple faults. */                  // | || [A.2] WHY_FAST  ||
  OMNI_THROW_IF(probe.ptr_bits != (uint8_t)32U && probe.ptr_bits != (uint8_t)64U, false);                            // | || [A.2] TH_PTR    ||
  OMNI_THROW_IF(probe.view_cols_min != (uint16_t)OMNI_VIEW_COLS_RESCUE, false);                                      // | || [A.2] TH_VMIN   ||
  OMNI_THROW_IF(probe.view_cols_max != (uint16_t)OMNI_VIEW_COLS_SOVEREIGN, false);                                   // | || [A.2] TH_VMAX   ||
  OMNI_THROW_IF(omni_chassis_select_view_cols(143U) != (uint16_t)OMNI_VIEW_COLS_SOVEREIGN, false);                   // | || [A.2] TH_V143   ||
  OMNI_THROW_IF(omni_chassis_select_view_cols(121U) != (uint16_t)OMNI_VIEW_COLS_CONTENT, false);                     // | || [A.2] TH_V121   ||
  OMNI_THROW_IF(omni_chassis_select_view_cols(100U) != (uint16_t)OMNI_VIEW_COLS_COMPACT, false);                     // | || [A.2] TH_V100   ||
  OMNI_THROW_IF(omni_chassis_select_view_cols(79U) != (uint16_t)OMNI_VIEW_COLS_RESCUE, false);                       // | || [A.2] TH_V79    ||
  OMNI_THROW_IF(omni_silicon_classify_cacheline(64U) != (uint8_t)OMNI_TIER_IDEAL, false);                            // | || [A.2] TH_CL64   ||
  OMNI_THROW_IF(omni_silicon_classify_cacheline(48U) != (uint8_t)OMNI_TIER_NULL, false);                             // | || [A.2] TH_CL48   ||
  OMNI_THROW_IF(omni_silicon_classify_simd(32U) != (uint8_t)OMNI_TIER_IDEAL, false);                                 // | || [A.2] TH_SM32   ||
  OMNI_THROW_IF(omni_silicon_classify_simd(24U) != (uint8_t)OMNI_TIER_NULL, false);                                  // | || [A.2] TH_SM24   ||
  OMNI_THROW_IF(omni_silicon_slab_bytes(64U) != (uint16_t)OMNI_VAULT_SLAB_BYTES_IDEAL, false);                       // | || [A.2] TH_SL64   ||
  OMNI_THROW_IF(omni_silicon_slab_bytes(48U) != OMNI_U_CONST(0), false);                                             // | || [A.2] TH_SL48   ||
  OMNI_THROW_IF(omni_silicon_regbank_stride(64U) != (uint16_t)OMNI_REGBANK_STRIDE_BYTES, false);                     // | || [A.2] TH_RB64   ||
  OMNI_THROW_IF(omni_silicon_regbank_stride(96U) != OMNI_U_CONST(0), false);                                         // | || [A.2] TH_RB96   ||
  return true;                                                                                                       // | || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] END_SELF  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Catch / Throw / Tripwire Signal Triad & T4 Interlock | AUDIT --> CLOSING ]---------------------+ || [A.3] TRIAD     ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_CHASSIS_IDEAL_CACHELINE >= OMNI_CACHELINE_BYTES_MIN)                                                       // | || [A.3] WIRE_2A   ||
        && (OMNI_CHASSIS_IDEAL_CACHELINE <= OMNI_CACHELINE_BYTES_MAX)                                                // | || [A.3] WIRE_2B   ||
        && (OMNI_CHASSIS_ELASTIC_TIER <= OMNI_TIER_MAX),                                                             // | || [A.3] WIRE_2C   ||
    chassis_triad_envelope_wire,                                                                                     // | || [A.3] WIRE_3    ||
    "Tripwire: Floor 1 cacheline fallback & tier must sit in MIN..MAX envelope"                                      // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/// @brief Evaluate hardware cacheline width via Floor 1 Catch / Throw / Tripwire triad gate.                        // | || [A.3] DOC_TG1   ||
/// @note Everyday: Rates cacheline size as ideal (+1), fallback (0), bad (-1), or halt.                             // | || [A.3] DOC_TG2   ||
/// @note Systems: Runs OMNI_TRIPWIRE_GATE -> OMNI_THROW_IF -> OMNI_CATCH_OR cleanly.                                // | || [A.3] DOC_TG3   ||
/// @param[in] line_bytes Target CPU L1/L2 cache line width in bytes (32, 64, or 128).                               // | || [A.3] DOC_TG4   ||
/// @return Enumerated quad-state omnicode_chassis_status T4 gate verdict.                                           // | || [A.3] DOC_TG5   ||
/// @retval OMNI_CHAS_PROCEED (+1): Ideal 64 B cacheline ready at full workstation speed.                            // | || [A.3] DOC_TG6   ||
/// @retval OMNI_CHAS_AWAIT (0): Supported 32 B MIN or 128 B MAX fallback caught gracefully.                         // | || [A.3] DOC_TG7   ||
/// @retval OMNI_CHAS_ROLLBACK (-1): Invalid cacheline width rejected cleanly via OMNI_THROW_IF.                     // | || [A.3] DOC_TG8   ||
/// @retval OMNI_CHAS_HALT (-2): omni_chassis_self_audit failed on tripwire gate.                                    // | || [A.3] DOC_TG9   ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [A.3] TRIAD_RET ||
omni_chassis_triad_gate(uint16_t line_bytes) OMNI_NOEXCEPT {                                                         // | || [A.3] TRIAD_FN  ||
  uint8_t cls;                                                                                                       // | || [A.3] VAR_CLS   ||
  /* Guard baseline chassis health via fail-closed tripwire before trusting caller width input. */                   // | || [A.3] WHY_TRIP  ||
  OMNI_TRIPWIRE_GATE(omni_chassis_self_audit(), OMNI_CHAS_HALT);                                                     // | || [A.3] GATE_WIRE ||
  cls = omni_silicon_classify_cacheline(line_bytes);                                                                 // | || [A.3] GET_CLS   ||
  OMNI_THROW_IF(cls == (uint8_t)OMNI_TIER_NULL, OMNI_CHAS_ROLLBACK);                                                 // | || [A.3] THROW_BAD ||
  return OMNI_CATCH_OR(cls == (uint8_t)OMNI_TIER_IDEAL, OMNI_CHAS_PROCEED, OMNI_CHAS_AWAIT);                         // | || [A.3] CATCH_OR  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// ||   + - [ Signal Triad & DAR Interlock | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] TRIAD    ||
// ||   : Catch  (+1 / 0 adapt)     : OMNI_CATCH_OR yields PROCEED (+1) or AWAIT (0) on fallback/degraded MIN rung.     : || [A.3] CATCH     ||
// ||   : Throw  (-1:ROLLBACK)      : OMNI_THROW_IF rejects non-power-of-two cache/SIMD widths cleanly with -1 return.  : || [A.3] THROW     ||
// ||   : Tripwire (NULL:HALT)      : OMNI_TRIPWIRE (build) + OMNI_TRIPWIRE_GATE (-2 halt) lock broken chassis states.  : || [A.3] TRIPWIRE  ||
// ||   : T4 Gate (+1/0/-1/NULL)    : AUDIT --> CLOSING clears Block 5 only after 8 static pins + self_audit hold.      : || [A.3] T4_GATE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] Edge Cases, A.4..A.N Seam, Dual WHY & @audit_contract | Z=0 EMERGENCE ]-----------------------+ || [A.4] EMERGE    ||
// ||   + - [ DOC: Viewport Stepdowns, Silicon Tiers & Triad Boundary Probe ] - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||   : Everyday: Stress-checks off-by-one screen columns, cacheline sizes, and SIMD fallback bounds in one call.     : ||                 ||
// ||   : Systems : Stress-probes 79/80/100/120/121/142/143/220 viewports & 32/64/128/48B slabs before AUDIT-->CLOSING. : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
/// @brief Run non-destructive boundary edge probe across viewport steps, slabs & triad gate.                        // | || [A.4] DOC_EG1   ||
/// @note Everyday: Tests off-by-one screen columns (79/120/142) and bad memory widths.                              // | || [A.4] DOC_EG2   ||
/// @note Systems: Probes 4 view rungs, 32/128B slabs/strides & triad +1/0/-1 convergence.                           // | || [A.4] DOC_EG3   ||
/// @return Enumerated quad-state verdict OMNI_CHAS_PROCEED (+1) or OMNI_CHAS_ROLLBACK (-1).                         // | || [A.4] DOC_EG4   ||
/// @retval OMNI_CHAS_PROCEED (+1): All view, SIMD/slab & triad gates passed cleanly.                                // | || [A.4] DOC_EG5   ||
/// @retval OMNI_CHAS_ROLLBACK (-1): One or more edge checks or invariants failed.                                   // | || [A.4] DOC_EG6   ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [A.4] EDGE_RET  ||
omni_chassis_edge_probe(void) OMNI_NOEXCEPT {                                                                        // | || [A.4] EDGE      ||
  /* Probe x-1/x boundary cuts (79/80, 120/121, 142/143) so stepdowns cannot drift. */                               // | || [A.4] WHY_VIEW  ||
  const bool views_ok = (omni_chassis_select_view_cols(0U) == 80U)                                                   // | || [A.4] VW_0      ||
      && (omni_chassis_select_view_cols(79U) == 80U)                                                                 // | || [A.4] VW_79     ||
      && (omni_chassis_select_view_cols(100U) == 100U)                                                               // | || [A.4] VW_100    ||
      && (omni_chassis_select_view_cols(120U) == 100U)                                                               // | || [A.4] VW_120    ||
      && (omni_chassis_select_view_cols(121U) == 121U)                                                               // | || [A.4] VW_121    ||
      && (omni_chassis_select_view_cols(142U) == 121U)                                                               // | || [A.4] VW_142    ||
      && (omni_chassis_select_view_cols(143U) == 143U)                                                               // | || [A.4] VW_143    ||
      && (omni_chassis_select_view_cols(220U) == 143U);                                                              // | || [A.4] VW_220    ||
  const bool simd_ok = (omni_silicon_classify_simd(8U) == (uint8_t)OMNI_TIER_MIN)                                    // | || [A.4] SM_8      ||
      && (omni_silicon_classify_simd(16U) == (uint8_t)OMNI_TIER_MIN)                                                 // | || [A.4] SM_16     ||
      && (omni_silicon_classify_simd(64U) == (uint8_t)OMNI_TIER_MAX);                                                // | || [A.4] SM_64     ||
  const bool slabs_ok = (omni_silicon_slab_bytes(32U) == 288U)                                                       // | || [A.4] SB_32     ||
      && (omni_silicon_slab_bytes(128U) == 1152U)                                                                    // | || [A.4] SB_128    ||
      && (omni_silicon_regbank_stride(32U) == 224U)                                                                  // | || [A.4] RB_32     ||
      && (omni_silicon_regbank_stride(128U) == 256U);                                                                // | || [A.4] RB_128    ||
  const bool triad_ok = (omni_chassis_triad_gate(64U) == OMNI_CHAS_PROCEED)                                          // | || [A.4] TR_64     ||
      && (omni_chassis_triad_gate(32U) == OMNI_CHAS_AWAIT)                                                           // | || [A.4] TR_32     ||
      && (omni_chassis_triad_gate(128U) == OMNI_CHAS_AWAIT)                                                          // | || [A.4] TR_128    ||
      && (omni_chassis_triad_gate(48U) == OMNI_CHAS_ROLLBACK);                                                       // | || [A.4] TR_48     ||
  return (views_ok && simd_ok && slabs_ok && triad_ok && omni_chassis_self_audit())                                // ==| || [A.4] EDGE_GATE ||
      ? OMNI_CHAS_PROCEED : OMNI_CHAS_ROLLBACK;                                                                      // | || [A.4] EDGE_RET2 ||
}                                                                                                                    // | || [A.4] EDGE_END  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||   + - [ Dual WHY & @audit_contract Handshake | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Runs compile-time and runtime self-checks on all host chassis bounds cleanly before    : || [A.4] HUMAN     ||
// ||   :   any downstream header builds on top of Floor 1.                                                             : ||                 ||
// ||   : For Systems Programmers & Architects: Floor 1 DAR membrane locking 8 static calipers, omni_chassis_self_audit : || [A.4] ENGINE    ||
// ||   :   & T4 triad/edge gates cleanly without heap, raw NULL, or execution leakage prior to AUDIT --> CLOSING.      : ||                 ||
// ||   : @audit_contract archetype=c_header_abi|verify=static_asserts|validate=self_audit|static_asserts=8             : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                              : || [A.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] EXEC PORT, T4 SWITCH & WEB ECHO | AUDIT --> CLOSING          | [Z:+1] CLOSE         || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Exec | [C.2] Seal & T4 | [C.3] Polyglot Close | [C.4] WHY | [C.5] WEB            || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.5) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] [EXEC] Exec Procedures             : `omni_chassis_probe_compile_time`, `omni_chassis_execute_probe`.   | || [C.0] ITEM_1    ||
// || | - [C.2] Header Seal & Quad-State T4 Switch : OMNI_CHASSIS_HEADER_ID, 4 T4 states (+1/0/-1/NULL) & consumers.    | || [C.0] ITEM_2    ||
// || | - [C.3] Polyglot Extern-C & ASM Guard Pop  : Closes O.2 extern "C" cleanly inside !__ASSEMBLER__ before EOF.    | || [C.0] ITEM_3    ||
// || | - [C.4] Dual WHY & @closing_contract       : Readable sign-off, @closing_contract & zero Block 1..4 leakage.    | || [C.0] ITEM_4    ||
// || | - [C.5] Outward WEB Echo & EOF Guard Close : Exodus 36:20 WEB echo; final #endif at logical EOF below hull.     | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: [EXEC] Host Chassis Probing & Audit-Gated Execution Procedures | Z=0 EXEC ]----------------------------+ || [C.1] EXEC      ||
// ||   + - [ DOC: Stack-Only Sandwich-Effect Host Probe & Audited Execution Port ] - - - - - - - - - - - - - - - - - - + ||                 ||
// ||   : Everyday: Fills the 12B hardware card cleanly and checks Floor 1 safety limits before handing output up.      : ||                 ||
// ||   : Systems : Block 5 [EXEC] procedures consuming Block 3 rules & Block 4 self_audit with zero DAR macro leaks.   : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_EXEC1   ||
/// @brief Capture host ISA, OS, C/C++ std & view bounds into 12B POD at compile time.                               // | || [C.1] DOC_PR1   ||
/// @note Everyday: Fills the 12-byte hardware card with CPU, OS & safe screen bounds.                               // | || [C.1] DOC_PR2   ||
/// @note Systems: Pure inline procedure reading O.3/O.4 pins across C99..23 & C++20..23.                            // | || [C.1] DOC_PR3   ||
/// @return Fixed 12-byte omnicode_chassis_probe_t with ISA/OS/view limits.                                          // | || [C.1] DOC_PR4   ||
/// @retval omnicode_chassis_probe_t POD with zero heap I/O and default_tier=MIN (0).                                // | || [C.1] DOC_PR5   ||
OMNI_NODISCARD static inline omnicode_chassis_probe_t                                                                // | || [C.1] FN_PR1    ||
omni_chassis_probe_compile_time(void) OMNI_NOEXCEPT {                                                                // | || [C.1] FN_PR2    ||
  omnicode_chassis_probe_t p;                                                                                        // | || [C.1] VAR_P     ||
  p.arch_id = (uint8_t)OMNI_ARCH_ID;                                                                                 // | || [C.1] SET_ARCH  ||
  p.plat_id = (uint8_t)OMNI_PLAT_ID;                                                                                 // | || [C.1] SET_PLAT  ||
  p.ptr_bits = (uint8_t)OMNI_PTR_BITS;                                                                               // | || [C.1] SET_PTR   ||
  p.endian_little = (uint8_t)OMNI_ENDIAN_LITTLE;                                                                     // | || [C.1] SET_END   ||
  p.c_std_tier = (uint8_t)OMNI_C_STD_TIER;                                                                           // | || [C.1] SET_C     ||
  p.cxx_std_tier = (uint8_t)OMNI_CXX_STD_TIER;                                                                       // | || [C.1] SET_CXX   ||
  p.hosted_env = (uint8_t)OMNI_HOSTED;                                                                               // | || [C.1] SET_HOST  ||
  /* Boot at MIN (-1 lens) so upper tracks scale up only after host checks pass. */                                  // | || [C.1] WHY_TIER  ||
  p.default_tier = (uint8_t)OMNI_TIER_MIN;                                                                           // | || [C.1] SET_TIER  ||
  p.view_cols_min = (uint16_t)OMNI_VIEW_COLS_RESCUE;                                                                 // | || [C.1] SET_VMIN  ||
  p.view_cols_max = (uint16_t)OMNI_VIEW_COLS_SOVEREIGN;                                                              // | || [C.1] SET_VMAX  ||
  return p;                                                                                                          // | || [C.1] RET_P     ||
}                                                                                                                    // | || [C.1] END_PR    ||
/// @brief Execute audit-gated Floor 1 chassis probe writing 12B descriptor to out_probe.                            // | || [C.1] DOC_EX1   ||
/// @note Everyday: Checks Floor 1 safety limits first, then fills the caller's 12B hardware card.                   // | || [C.1] DOC_EX2   ||
/// @note Systems: Block 5 [EXEC] procedure calling Block 4 self_audit with zero DAR macro leaks.                    // | || [C.1] DOC_EX3   ||
/// @param[out] out_probe Caller-owned non-null 12B omnicode_chassis_probe_t output destination.                     // | || [C.1] DOC_EX4   ||
/// @return Quad-state omnicode_chassis_status verdict (+1 PROCEED, -1 ROLLBACK, or -2 HALT).                        // | || [C.1] DOC_EX5   ||
/// @retval OMNI_CHAS_PROCEED (+1): Floor 1 self-audit passed and out_probe populated cleanly.                       // | || [C.1] DOC_EX6   ||
/// @retval OMNI_CHAS_ROLLBACK (-1): Caller passed OMNI_NULL destination pointer.                                    // | || [C.1] DOC_EX7   ||
/// @retval OMNI_CHAS_HALT (-2): Block 4 omni_chassis_self_audit() failed; hardware gate closed.                     // | || [C.1] DOC_EX8   ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [C.1] FN_EX1    ||
omni_chassis_execute_probe(omnicode_chassis_probe_t *out_probe) OMNI_NOEXCEPT {                                      // | || [C.1] FN_EX2    ||
  if (out_probe == OMNI_NULL) {                                                                                      // | || [C.1] EX_NULL   ||
    return OMNI_CHAS_ROLLBACK;                                                                                       // | || [C.1] EX_RB     ||
  }                                                                                                                  // | || [C.1] EX_ENDN   ||
  /* Sandwich Effect: invoke Block 4 self-audit gate before writing live probe output. */                            // | || [C.1] WHY_SAND  ||
  if (!omni_chassis_self_audit()) {                                                                                  // | || [C.1] EX_GATE   ||
    return OMNI_CHAS_HALT;                                                                                           // | || [C.1] EX_HALT   ||
  }                                                                                                                  // | || [C.1] EX_ENDG   ||
  *out_probe = omni_chassis_probe_compile_time();                                                                    // | || [C.1] EX_STORE  ||
  return OMNI_CHAS_PROCEED;                                                                                          // | || [C.1] EX_OK     ||
}                                                                                                                    // | || [C.1] END_EX    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_EXEC2   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: Header Identity Seal, Quad-State T4 Switch & Batons | Z=0 PORT ]---------------------------------------+ || [C.2] PORT      ||
// ||   + - [ DOC: Floor 1 Module Identity & Quad-State Switch Positions ] - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Stamps Floor 1 with one clear pass/wait/rollback/halt badge before upper Bedrock layers mount it.   : ||                 ||
// ||   : Systems : Pairs OMNI_CHASSIS_HEADER_ID & OMNI_CHASSIS_SEALED with 4 T4 states; zero static_assert/tripwire.   : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
/** @brief Canonical Track 0 Floor 1 module identity macro matching Block 1 @id. */                                  // | ||                 ||
#define OMNI_CHASSIS_HEADER_ID "omnicode.track0.bedrock.chassis.h"                                                   // | || [C.2] SEAL_ID   ||
/** @brief Canonical Track 0 Floor 1 active seal flag (1U). */                                                       // | ||                 ||
#define OMNI_CHASSIS_SEALED OMNI_U_CONST(1)                                                                          // | || [C.2] SEAL_FLAG ||
// || | - proceed  : +1:PROCEED   ( Verified +1:STANDARD header: C99..C23 + C++20..23 + ASM clean, self_audit passed )  | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Clean degraded MIN 32B/80-col fallback active; awaiting Pass-2 capability probe )   | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Invalid cacheline/SIMD width, leaked DAR check, or dishonest @closing_contract )    | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken 12B ChassisProbe ABI, 6T SRAM skew, or __ASSEMBLER__ C token leak )          | || [C.2] POS_4     ||
// || | - batons   : bedrock.h | tablet_reader.h | capabilities.h (Pass 2) | bedrock/chassis.rs | Track 0..7 callers    | || [C.2] CONSUMERS ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.3: Polyglot Extern-C & Assembler Firewall Closure | Z=0 CLOSURE ]-----------------------------------------+ || [C.3] CPP_ASM   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_OPEN    ||
#ifdef __cplusplus                                                                                                   // | || [C.3] EXTERN_IF ||
}                                                                                                                    // | || [C.3] EXTERN_CL ||
#endif /* __cplusplus */                                                                                             // | || [C.3] EXTERN_EN ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_CLOSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.4: Dual-Audience Closing WHY & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - + || [C.4] WHY_SEAL  ||
// ||   : For Everyday Builders: Confirms Floor 1 host chassis frame, screen budgets, and cell sizes seal cleanly.      : || [C.4] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Closes extern "C", hosts C.1 [EXEC] probe ports & leaks zero Block 1..4. : || [C.4] ENGINE    ||
// ||   : @closing_contract archetype=c_header|seal_macro=true|guard_close=true|extern_c_close=true                     : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                  : || [C.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.5: TRIADIC 3RD KEY WITNESS (OPEN:WEB)    | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - --+ || [C.5] 3RD_KEY   ||
// ||   : @scripture_third_key Ephesians 4:8 (open:WEB) [C120.129[00+0-]]                                               : || [C.5] 3RD_KEY   ||
// ||   :   "Therefore he says, "When he ascended on high, he led captivity captive, and gave gifts to men.""           : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_CHASSIS_H */
