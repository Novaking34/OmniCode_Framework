// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Tryte5 Sentinels ABI (243..255 / 0xF3..0xFF)                  | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          include/bedrock/sentinels/sentinels.h                                                            | || [M.1] FILE      ||
// || | @id            omnicode.track0.bedrock.sentinels.h                                                              | || [M.2] IDENTITY  ||
// || | @layer         Track 0 Layer 1 - Polyglot ASM/C/C++ Bedrock Header (Sentinels)                                  | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | zero_heap_tryte5_abi                                                            | || [M.2] KIND      ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-11-25                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [Z:0] M.4..M.6  ||
// || | @system        OmniCode Tryte5 Control Plane (`243..255` / `0xF3..0xFF`)                                        | || [M.4] SYSTEM    ||
// || | @role          Expose Zero-Collision Control Bytes Across ASM, C99..C23 & C++20..23                             | || [M.4] ROLE      ||
// || | @maturity      Option A Active (+1:STANDARD = 143+1 LF = 144 B; ALLOC_ZERO_HEAP ABI)                            | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | ASM + C99/C11/C17/C23 + C++20/C++23 Freestanding                                     | || [M.5] CHASSIS   ||
// || | @scale         O(1) 13 contiguous control slots (`243..255`) indexed directly via `b - 243U`                    | || [M.5] SCALE     ||
// || | @seams         mirrors: bedrock/sentinels/mod.rs, FaithNet/engine/trit.go (0xFF)                                | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100-col C/ASM active lines).  | || [M.6] INVAR 1   ||
// || |                2. Zero <stdio.h>/<stdlib.h>/<string.h>; ALLOC_ZERO_HEAP; OMNI_NULL pointer guards.              | || [M.6] INVAR 2   ||
// || |                3. Payload `0..242` disjoint from `243..255`; byte `255` (`0xFF`) = FaithNet NULL.               | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Job 38:11                                                                                      : || [Z:-1] KJV (0)  ||
// ||   :   "And said, Hitherto shalt thou come, but no further: and here shall thy proud waves be stayed?"             : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Psalms 121:7                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "Yahweh will keep you from all evil. He will keep your soul." [C66.50]                                      : || [Z:-1] LIGHT    ||
// ||   : @principle     Hard sentinel bounds guard silicon faults without colliding with data                          : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:2218beed5156bdf518fb94a3:c4603b5372ae0a2eb4b8bfccd0b03c819dff986b482cbb91      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Five balanced three-way signals fill bytes 0..242, leaving 243..255 reserved         : || [Z:-1] HUMAN    ||
// ||   :     exclusively as unambiguous stop signs, escapes, and hardware fault beacons across every layer.            : || [Z:-1] HUMAN2   ||
// ||   :   For Systems Programmers & Architects: Exposes __ASSEMBLER__ constants cleanly alongside freestanding        : || [Z:-1] ENGINE   ||
// ||   :     C/C++ POD specs, O(1) lookup helpers, FaithNet 0xFF parity checks, and zero-heap self-audits.             : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Sentinels ABI Constants & POD Schema               || [Z:+1] OPENING  ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Header Guard & Polyglot Backslash-Free Fallbacks | Z=0 MACHINE SURFACE ]-------------------------------+ || [O.1] Z=0 BOX   ||
// || | Safe whether included standalone or via bedrock.h; __ASSEMBLER__ exposes numeric constants cleanly.             | || [O.1] INTENT    ||
#ifndef OMNICODE_TRACK0_BEDROCK_SENTINELS_H                                                                          // | || [O.1] GUARD     ||
#define OMNICODE_TRACK0_BEDROCK_SENTINELS_H                                                                          // | || [O.1] DEFINE    ||
#ifndef OMNI_U_CONST                                                                                                 // | || [O.1] CHK_LIT   ||
#ifdef __ASSEMBLER__                                                                                                 // | || [O.1] ASM_MODE  ||
#define OMNI_U_CONST(v) (v)                                                                                          // | || [O.1] ASM_LIT   ||
#else                                                                                                                // | || [O.1] C_MODE    ||
#define OMNI_U_CONST(v) (v##U)                                                                                       // | || [O.1] C_LIT     ||
#endif                                                                                                               // | || [O.1] END_MODE  ||
#endif /* OMNI_U_CONST */                                                                                            // | || [O.1] END_LIT   ||
#ifndef OMNI_NOEXCEPT                                                                                                // | || [O.1] CHK_NOEX  ||
#if defined(__cplusplus)                                                                                             // | || [O.1] CXX_NOEX  ||
#define OMNI_NOEXCEPT noexcept                                                                                       // | || [O.1] NOEX_ON   ||
#else                                                                                                                // | || [O.1] C_NOEX    ||
#define OMNI_NOEXCEPT                                                                                                // | || [O.1] NOEX_OFF  ||
#endif                                                                                                               // | || [O.1] END_CNOEX ||
#endif /* OMNI_NOEXCEPT */                                                                                           // | || [O.1] END_NOEX  ||
#ifndef OMNI_NODISCARD                                                                                               // | || [O.1] CHK_ND    ||
#if defined(__cplusplus) || (defined(__STDC_VERSION__) && (__STDC_VERSION__ >= 202311L))                             // | || [O.1] ND_STD    ||
#define OMNI_NODISCARD [[nodiscard]]                                                                                 // | || [O.1] ND_23     ||
#elif defined(__GNUC__) || defined(__clang__)                                                                        // | || [O.1] ND_GNUIF  ||
#define OMNI_NODISCARD __attribute__((warn_unused_result))                                                           // | || [O.1] ND_GNU    ||
#else                                                                                                                // | || [O.1] ND_ELSE   ||
#define OMNI_NODISCARD                                                                                               // | || [O.1] ND_OFF    ||
#endif                                                                                                               // | || [O.1] ND_END    ||
#endif /* OMNI_NODISCARD */                                                                                          // | || [O.1] END_ND    ||
#ifndef OMNI_NULL                                                                                                    // | || [O.1] CHK_NULL  ||
#if defined(__cplusplus) || (defined(__STDC_VERSION__) && (__STDC_VERSION__ >= 202311L))                             // | || [O.1] NULL_STD  ||
#define OMNI_NULL nullptr                                                                                            // | || [O.1] NULL_23   ||
#else                                                                                                                // | || [O.1] NULL_OLD  ||
#define OMNI_NULL ((void *)0)                                                                                        // | || [O.1] NULL_C99  ||
#endif                                                                                                               // | || [O.1] NULL_END  ||
#endif /* OMNI_NULL */                                                                                               // | || [O.1] END_NULL  ||
#ifndef OMNI_STATIC_ASSERT                                                                                           // | || [O.1] CHK_SA    ||
#if defined(__cplusplus) || (defined(__STDC_VERSION__) && (__STDC_VERSION__ >= 202311L))                             // | || [O.1] SA_STD    ||
#define OMNI_STATIC_ASSERT(cond, uid, msg) static_assert((cond), msg)                                                // | || [O.1] SA_23     ||
#elif defined(__STDC_VERSION__) && (__STDC_VERSION__ >= 201112L)                                                     // | || [O.1] SA_C11IF  ||
#define OMNI_STATIC_ASSERT(cond, uid, msg) _Static_assert((cond), msg)                                               // | || [O.1] SA_C11    ||
#else                                                                                                                // | || [O.1] SA_C99EL  ||
#define OMNI_STATIC_ASSERT(cond, uid, msg) typedef char omni_static_assert_##uid[(cond) ? 1 : -1]                    // | || [O.1] SA_C99    ||
#endif                                                                                                               // | || [O.1] SA_END    ||
#endif /* OMNI_STATIC_ASSERT */                                                                                      // | || [O.1] END_SA    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Intake Dependencies, Zero-Libc Firewall & Extern C Baton | Z=0 FIREWALL ]------------------------------+ || [O.2] Z=0 BOX   ||
// || | Tier 1: Strictly freestanding ISO C headers (<stddef.h>, <stdint.h>, <stdbool.h>); ZERO stdio/stdlib/string.    | || [O.2] FIREWALL  ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.2] C_GUARD   ||
#include <stddef.h>                                                                                                  // | || [O.2] TIER1_DEF ||
#include <stdint.h>                                                                                                  // | || [O.2] TIER1_INT ||
#if !defined(__cplusplus)                                                                                            // | || [O.2] C_BOOL_IF ||
#include <stdbool.h>                                                                                                 // | || [O.2] TIER1_BL  ||
#endif                                                                                                               // | || [O.2] C_BOOL_EN ||
#ifdef __cplusplus                                                                                                   // | || [O.2] CPP_OPEN  ||
extern "C" {                                                                                                         // | || [O.2] EXTERN_C  ||
#endif                                                                                                               // | || [O.2] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] END_C     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: ASM-Safe Tryte5 Radix, Band Bounds & Sentinel Byte Constants | Z=0 BOUNDS ]----------------------------+ || [O.3] Z=0 BOX   ||
// || | Visible to both .S assembly and C/C++: payload 0..242 (3^5), sentinels 243..255, FaithNet NULL 0xFF.            | || [O.3] BOUNDS    ||
/** @brief Balanced trits packed per Tryte5 byte (5). */                                                             // | || [O.3] DOC_TRITS ||
#define OMNI_TRYTE5_TRITS OMNI_U_CONST(5)                                                                            // | || [O.3] TRITS     ||
/** @brief Payload states per Tryte5 byte (3^5 = 243). */                                                            // | || [O.3] DOC_RADIX ||
#define OMNI_TRYTE5_RADIX OMNI_U_CONST(243)                                                                          // | || [O.3] RADIX     ||
/** @brief Minimum signed balanced 5-trit value (-121). */                                                           // | || [O.3] DOC_SMIN  ||
#define OMNI_TRYTE5_SIGNED_MIN (-121)                                                                                // | || [O.3] SMIN      ||
/** @brief Maximum signed balanced 5-trit value (+121). */                                                           // | || [O.3] DOC_SMAX  ||
#define OMNI_TRYTE5_SIGNED_MAX 121                                                                                   // | || [O.3] SMAX      ||
/** @brief Lowest Tryte5 data payload byte (0). */                                                                   // | || [O.3] DOC_DMIN  ||
#define OMNI_TRYTE5_DATA_MIN OMNI_U_CONST(0)                                                                         // | || [O.3] DMIN      ||
/** @brief Highest Tryte5 data payload byte (242). */                                                                // | || [O.3] DOC_DMAX  ||
#define OMNI_TRYTE5_DATA_MAX OMNI_U_CONST(242)                                                                       // | || [O.3] DMAX      ||
/** @brief Lowest reserved sentinel control byte (243 / 0xF3). */                                                    // | || [O.3] DOC_STMIN ||
#define OMNI_TRYTE5_SENTINEL_MIN OMNI_U_CONST(243)                                                                   // | || [O.3] STMIN     ||
/** @brief Highest reserved sentinel control byte (255 / 0xFF). */                                                   // | || [O.3] DOC_STMAX ||
#define OMNI_TRYTE5_SENTINEL_MAX OMNI_U_CONST(255)                                                                   // | || [O.3] STMAX     ||
/** @brief Total contiguous out-of-band sentinel bytes (13). */                                                      // | || [O.3] DOC_SCNT  ||
#define OMNI_TRYTE5_SENTINEL_COUNT OMNI_U_CONST(13)                                                                  // | || [O.3] SCNT      ||
/** @brief Count of contiguous functional sentinel sub-bands (4). */                                                 // | || [O.3] DOC_BCNT  ||
#define OMNI_TRYTE5_BAND_COUNT OMNI_U_CONST(4)                                                                       // | || [O.3] BCNT      ||
/** @brief Balanced trits needed for lossless binary bridge (6). */                                                  // | || [O.3] DOC_BRTR  ||
#define OMNI_TRYTE5_BRIDGE_TRITS OMNI_U_CONST(6)                                                                     // | || [O.3] BRTR      ||
/** @brief Balanced states in 6-trit lossless binary bridge (3^6 = 729). */                                          // | || [O.3] DOC_BRST  ||
#define OMNI_TRYTE5_BRIDGE_STATES OMNI_U_CONST(729)                                                                  // | || [O.3] BRST      ||
/** @brief Fixed capacity (24 B) for sentinel symbolic identifier string. */                                         // | || [O.3] DOC_SYMC  ||
#define OMNI_SENTINEL_SYMBOL_CAP OMNI_U_CONST(24)                                                                    // | || [O.3] SYMCAP    ||
/** @brief Fixed capacity (32 B) for sentinel C macro identifier string. */                                          // | || [O.3] DOC_MACC  ||
#define OMNI_SENTINEL_MACRO_CAP OMNI_U_CONST(32)                                                                     // | || [O.3] MACCAP    ||
/** @brief First byte of T4 Verdict sub-band (243). */                                                               // | || [O.3] DOC_BT40  ||
#define OMNI_BAND_T4_MIN OMNI_U_CONST(243)                                                                           // | || [O.3] BT4_MIN   ||
/** @brief Last byte of T4 Verdict sub-band (246). */                                                                // | || [O.3] DOC_BT41  ||
#define OMNI_BAND_T4_MAX OMNI_U_CONST(246)                                                                           // | || [O.3] BT4_MAX   ||
/** @brief Slot count inside T4 Verdict sub-band (4). */                                                             // | || [O.3] DOC_BT4C  ||
#define OMNI_BAND_T4_COUNT OMNI_U_CONST(4)                                                                           // | || [O.3] BT4_CNT   ||
/** @brief Byte assigned to cross-domain escape sub-band (247). */                                                   // | || [O.3] DOC_BESC  ||
#define OMNI_BAND_ESCAPE_BYTE OMNI_U_CONST(247)                                                                      // | || [O.3] BESC_BYT  ||
/** @brief Slot count inside cross-domain escape sub-band (1). */                                                    // | || [O.3] DOC_BESCC ||
#define OMNI_BAND_ESCAPE_COUNT OMNI_U_CONST(1)                                                                       // | || [O.3] BESC_CNT  ||
/** @brief First byte of Hardware Trap sub-band (248). */                                                            // | || [O.3] DOC_BTR0  ||
#define OMNI_BAND_TRAPS_MIN OMNI_U_CONST(248)                                                                        // | || [O.3] BTR_MIN   ||
/** @brief Last byte of Hardware Trap sub-band (254). */                                                             // | || [O.3] DOC_BTR1  ||
#define OMNI_BAND_TRAPS_MAX OMNI_U_CONST(254)                                                                        // | || [O.3] BTR_MAX   ||
/** @brief Slot count inside Hardware Trap sub-band (7). */                                                          // | || [O.3] DOC_BTRC  ||
#define OMNI_BAND_TRAPS_COUNT OMNI_U_CONST(7)                                                                        // | || [O.3] BTR_CNT   ||
/** @brief Byte assigned to universal FaithNet NULL anchor (255). */                                                 // | || [O.3] DOC_BNUL  ||
#define OMNI_BAND_NULL_BYTE OMNI_U_CONST(255)                                                                        // | || [O.3] BNUL_BYT  ||
/** @brief Slot count inside universal NULL anchor sub-band (1). */                                                  // | || [O.3] DOC_BNULC ||
#define OMNI_BAND_NULL_COUNT OMNI_U_CONST(1)                                                                         // | || [O.3] BNUL_CNT  ||
/** @brief Sentinel 243 (0xF3): immediate protective halt on unrecoverable breach. */                                // | || [O.3] DOC_F3    ||
#define OMNI_SENTINEL_HALT OMNI_U_CONST(0xF3)                                                                        // | || [O.3] CODE_F3   ||
/** @brief Sentinel 244 (0xF4): active contradiction; revert step and repair. */                                     // | || [O.3] DOC_F4    ||
#define OMNI_SENTINEL_ROLLBACK OMNI_U_CONST(0xF4)                                                                    // | || [O.3] CODE_F4   ||
/** @brief Sentinel 245 (0xF5): neutral pause awaiting review or clock alignment. */                                 // | || [O.3] DOC_F5    ||
#define OMNI_SENTINEL_AWAIT OMNI_U_CONST(0xF5)                                                                       // | || [O.3] CODE_F5   ||
/** @brief Sentinel 246 (0xF6): prerequisites verified; forward progression cleared. */                              // | || [O.3] DOC_F6    ||
#define OMNI_SENTINEL_PROCEED OMNI_U_CONST(0xF6)                                                                     // | || [O.3] CODE_F6   ||
/** @brief Sentinel 247 (0xF7): cross-domain escape guarding VX02/UTF-8 headers. */                                  // | || [O.3] DOC_F7    ||
#define OMNI_SENTINEL_ESCAPE_DOMAIN OMNI_U_CONST(0xF7)                                                               // | || [O.3] CODE_F7   ||
/** @brief Trap 248 (0xF8): MMIO, PCI, UART, or bus alignment/ack fault. */                                          // | || [O.3] DOC_F8    ||
#define OMNI_TRAP_BUS OMNI_U_CONST(0xF8)                                                                             // | || [O.3] CODE_F8   ||
/** @brief Trap 249 (0xF9): arena, ring-queue, or register bounds ceiling breach. */                                 // | || [O.3] DOC_F9    ||
#define OMNI_TRAP_BOUNDS OMNI_U_CONST(0xF9)                                                                          // | || [O.3] CODE_F9   ||
/** @brief Trap 250 (0xFA): asynchronous hardware IRQ or cooperative yield. */                                       // | || [O.3] DOC_FA    ||
#define OMNI_TRAP_IRQ_PREEMPT OMNI_U_CONST(0xFA)                                                                     // | || [O.3] CODE_FA   ||
/** @brief Trap 251 (0xFB): FNV-1a checksum, ECC, or wire-sector CRC failure. */                                     // | || [O.3] DOC_FB    ||
#define OMNI_TRAP_PARITY_CRC OMNI_U_CONST(0xFB)                                                                      // | || [O.3] CODE_FB   ||
/** @brief Trap 252 (0xFC): monotonic clock stall or watchdog loop trip. */                                          // | || [O.3] DOC_FC    ||
#define OMNI_TRAP_WATCHDOG OMNI_U_CONST(0xFC)                                                                        // | || [O.3] CODE_FC   ||
/** @brief Trap 253 (0xFD): battery critical, thermal ceiling, or power throttle. */                                 // | || [O.3] DOC_FD    ||
#define OMNI_TRAP_THERMAL_POWER OMNI_U_CONST(0xFD)                                                                   // | || [O.3] CODE_FD   ||
/** @brief Trap 254 (0xFE): reserved future hardware fault slot. */                                                  // | || [O.3] DOC_FE    ||
#define OMNI_TRAP_RESERVED OMNI_U_CONST(0xFE)                                                                        // | || [O.3] CODE_FE   ||
/** @brief Sentinel 255 (0xFF): universal Void/NULL matching FaithNet 0xFF. */                                       // | || [O.3] DOC_FF    ||
#define OMNI_SENTINEL_NULL OMNI_U_CONST(0xFF)                                                                        // | || [O.3] CODE_FF   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: Non-Anonymous Enums & Zero-Heap Sentinel Table POD Schema | Z=0 SURFACE ]------------------------------+ || [O.4] Z=0 BOX   ||
// || | C/C++ types guarded cleanly by !__ASSEMBLER__ through Block 5 C.3 closure.                                      | || [O.4] SURFACE   ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4] C_GUARD   ||
/** @brief Balanced ternary quad-state execution verdict tokens (T4). */                                             // | || [O.4] DOC_T4E   ||
enum omnicode_t4_state {                                                                                             // | || [O.4] EN_T4     ||
    OMNI_T4_HALT = 0,                                                                                                // | || [O.4] T4_HALT   ||
    OMNI_T4_ROLLBACK = 1,                                                                                            // | || [O.4] T4_ROLL   ||
    OMNI_T4_AWAIT = 2,                                                                                               // | || [O.4] T4_AWAIT  ||
    OMNI_T4_PROCEED = 3                                                                                              // | || [O.4] T4_PROC   ||
};                                                                                                                   // | || [O.4] EN_T4_END ||
/** @brief Contiguous functional sub-band classification within 243..255. */                                         // | || [O.4] DOC_BNDE  ||
enum omnicode_sentinel_band {                                                                                        // | || [O.4] EN_BAND   ||
    OMNI_BAND_T4_VERDICTS = 0,                                                                                       // | || [O.4] BN_T4     ||
    OMNI_BAND_DOMAIN_ESCAPE = 1,                                                                                     // | || [O.4] BN_ESC    ||
    OMNI_BAND_HARDWARE_TRAPS = 2,                                                                                    // | || [O.4] BN_TRAP   ||
    OMNI_BAND_NULL_ANCHOR = 3                                                                                        // | || [O.4] BN_NULL   ||
};                                                                                                                   // | || [O.4] EN_BND_EN ||
/** @brief Declarative sub-band descriptor covering [byte_min, byte_max]. */                                         // | || [O.4] DOC_BSPEC ||
struct omnicode_sentinel_band_spec {                                                                                 // | || [O.4] ST_BSPEC  ||
    uint8_t band;                                                                                                    // | || [O.4] BS_BAND   ||
    uint8_t byte_min;                                                                                                // | || [O.4] BS_MIN    ||
    uint8_t byte_max;                                                                                                // | || [O.4] BS_MAX    ||
    uint8_t slot_count;                                                                                              // | || [O.4] BS_CNT    ||
};                                                                                                                   // | || [O.4] ST_BS_END ||
typedef struct omnicode_sentinel_band_spec omnicode_sentinel_band_spec_t;                                            // | || [O.4] TD_BSPEC  ||
/** @brief Fixed-capacity descriptor record for one Tryte5 sentinel slot. */                                         // | || [O.4] DOC_SSPEC ||
struct omnicode_sentinel_spec {                                                                                      // | || [O.4] ST_SSPEC  ||
    uint8_t byte_dec;                                                                                                // | || [O.4] SS_DEC    ||
    uint8_t band;                                                                                                    // | || [O.4] SS_BAND   ||
    uint8_t t4_state;                                                                                                // | || [O.4] SS_T4     ||
    bool recoverable;                                                                                                // | || [O.4] SS_REC    ||
    uint8_t symbol_len;                                                                                              // | || [O.4] SS_SYMLEN ||
    char symbol[OMNI_SENTINEL_SYMBOL_CAP];                                                                           // | || [O.4] SS_SYM    ||
    uint8_t c_macro_len;                                                                                             // | || [O.4] SS_MACLEN ||
    char c_macro[OMNI_SENTINEL_MACRO_CAP];                                                                           // | || [O.4] SS_MAC    ||
};                                                                                                                   // | || [O.4] ST_SS_END ||
typedef struct omnicode_sentinel_spec omnicode_sentinel_spec_t;                                                      // | || [O.4] TD_SSPEC  ||
/** @brief Complete 13-slot Tryte5 sentinel contract mirroring Rust SentinelTable. */                                // | || [O.4] DOC_STBL  ||
struct omnicode_sentinel_table {                                                                                     // | || [O.4] ST_STBL   ||
    uint8_t trits_per_tryte;                                                                                         // | || [O.4] ST_TRITS  ||
    uint16_t radix_states;                                                                                           // | || [O.4] ST_RADIX  ||
    uint8_t data_byte_min;                                                                                           // | || [O.4] ST_DMIN   ||
    uint8_t data_byte_max;                                                                                           // | || [O.4] ST_DMAX   ||
    uint8_t sentinel_byte_min;                                                                                       // | || [O.4] ST_SMIN   ||
    uint8_t sentinel_byte_max;                                                                                       // | || [O.4] ST_SMAX   ||
    uint8_t binary_bridge_trits;                                                                                     // | || [O.4] ST_BTRIT  ||
    uint16_t binary_bridge_states;                                                                                   // | || [O.4] ST_BSTAT  ||
    omnicode_sentinel_band_spec_t bands[OMNI_TRYTE5_BAND_COUNT];                                                     // | || [O.4] ST_BANDS  ||
    omnicode_sentinel_spec_t entries[OMNI_TRYTE5_SENTINEL_COUNT];                                                    // | || [O.4] ST_ENTS   ||
};                                                                                                                   // | || [O.4] ST_TB_END ||
typedef struct omnicode_sentinel_table omnicode_sentinel_table_t;                                                    // | || [O.4] TD_STBL   ||
/** @brief Compact ROM seed row driving canonical fill and O(1) lookup without duplication. */                       // | || [O.4] DOC_SEED  ||
struct omnicode_sentinel_seed {                                                                                      // | || [O.4] ST_SEED   ||
    uint8_t byte_dec;                                                                                                // | || [O.4] SD_DEC    ||
    uint8_t band;                                                                                                    // | || [O.4] SD_BAND   ||
    uint8_t t4_state;                                                                                                // | || [O.4] SD_T4     ||
    bool recoverable;                                                                                                // | || [O.4] SD_REC    ||
    const char *symbol;                                                                                              // | || [O.4] SD_SYM    ||
    const char *c_macro;                                                                                             // | || [O.4] SD_MAC    ||
};                                                                                                                   // | || [O.4] ST_SD_END ||
typedef struct omnicode_sentinel_seed omnicode_sentinel_seed_t;                                                      // | || [O.4] TD_SEED   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Tryte5 payload text/numbers fill 0..242, so bytes 243..255 work like dedicated         : || [O.5] HUMAN     ||
// ||   :   circuit-breaker beacons that user input can never forge or disguise itself as.                              : || [O.5] HUMAN2    ||
// ||   : For Systems Programmers & Architects: Keeps O.3 hexadecimal constants available to .S trap handlers while     : || [O.5] ENGINE    ||
// ||   :   guarding C/C++ structs, FaithNet 0xFF NULL parity, and O(1) dispatch cleanly under !__ASSEMBLER__.          : || [O.5] ENGINE2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.6] PROMISE1  ||
// ||   : @intake_posture polyglot=true|extern_c=true|asm_safe=true                                                     : || [O.6] PROMISE2  ||
// ||   : Radix bounds, 0xF3..0xFF pinout, and POD table types anchored; yielding custody to Block 3 logic.             : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [EXEC] SYNTYNE | BODY --> AUDIT | Seed LUT, Table Builders & Invariant Verifier               || [Z:+1] BODY     ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Body Map | Z=0 COGS ]-------------------------------------------------------------------------+ || [B.0] Z=0 BOX   ||
// || | B.1 Seed LUT & O(1) Predicates | B.2 OMNI_NULL-Safe Copy/Init | B.3 Table Verifier | B.4..B.5 WHY & Contract.   | || [B.0] MAP       ||
// || | @body_contract archetype=operational|zero_heap=true|omni_null=true|no_leak=true                                 | || [B.0] CONTRACT  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: {Square} Single-Source Seed Table & O(1) Classification Predicates | Z=0 COGS ]------------------------+ || [B.1] Z=0 BOX   ||
// || | Derives recoverability, T4 state, band, and canonical initialization from one 13-slot ROM table cleanly.        | || [B.1] ROLE      ||
/** @brief Returns true when byte_val falls in the packed Tryte5 payload range (0..242). */                          // | || [B.1] DOC_DATA  ||
OMNI_NODISCARD static inline bool omni_is_tryte5_data(uint8_t byte_val) OMNI_NOEXCEPT {                              // | || [B.1] FN_DATA   ||
  return byte_val <= (uint8_t)OMNI_TRYTE5_DATA_MAX;                                                                  // | || [B.1] RET_DATA  ||
}                                                                                                                    // | || [B.1] END_DATA  ||
/** @brief Returns true when byte_val belongs to the out-of-band sentinel plane (243..255). */                       // | || [B.1] DOC_SENT  ||
OMNI_NODISCARD static inline bool omni_is_sentinel_byte(uint8_t byte_val) OMNI_NOEXCEPT {                            // | || [B.1] FN_SENT   ||
  return byte_val >= (uint8_t)OMNI_TRYTE5_SENTINEL_MIN;                                                              // | || [B.1] RET_SENT  ||
}                                                                                                                    // | || [B.1] END_SENT  ||
/** @brief Returns ROM seed descriptor for sentinel byte 243..255, or OMNI_NULL if payload. */                       // | || [B.1] DOC_SEED  ||
OMNI_NODISCARD static inline const omnicode_sentinel_seed_t *omni_sentinel_seed_at(                                  // | || [B.1] FN_SEED   ||
    uint8_t byte_val) OMNI_NOEXCEPT {                                                                                // | || [B.1] SD_ARG    ||
  static const omnicode_sentinel_seed_t seeds[OMNI_TRYTE5_SENTINEL_COUNT] = {                                        // | || [B.1] SD_ARR    ||
      {243U, (uint8_t)OMNI_BAND_T4_VERDICTS, (uint8_t)OMNI_T4_HALT, false,                                           // | || [B.1] SD_F3A    ||
       "HALT", "OMNI_SENTINEL_HALT"},                                                                                // | || [B.1] SD_F3B    ||
      {244U, (uint8_t)OMNI_BAND_T4_VERDICTS, (uint8_t)OMNI_T4_ROLLBACK, true,                                        // | || [B.1] SD_F4A    ||
       "ROLLBACK", "OMNI_SENTINEL_ROLLBACK"},                                                                        // | || [B.1] SD_F4B    ||
      {245U, (uint8_t)OMNI_BAND_T4_VERDICTS, (uint8_t)OMNI_T4_AWAIT, true,                                           // | || [B.1] SD_F5A    ||
       "AWAIT", "OMNI_SENTINEL_AWAIT"},                                                                              // | || [B.1] SD_F5B    ||
      {246U, (uint8_t)OMNI_BAND_T4_VERDICTS, (uint8_t)OMNI_T4_PROCEED, true,                                         // | || [B.1] SD_F6A    ||
       "PROCEED", "OMNI_SENTINEL_PROCEED"},                                                                          // | || [B.1] SD_F6B    ||
      {247U, (uint8_t)OMNI_BAND_DOMAIN_ESCAPE, (uint8_t)OMNI_T4_AWAIT, true,                                         // | || [B.1] SD_F7A    ||
       "ESCAPE_DOMAIN", "OMNI_SENTINEL_ESCAPE_DOMAIN"},                                                              // | || [B.1] SD_F7B    ||
      {248U, (uint8_t)OMNI_BAND_HARDWARE_TRAPS, (uint8_t)OMNI_T4_ROLLBACK, true,                                     // | || [B.1] SD_F8A    ||
       "TRAP_BUS", "OMNI_TRAP_BUS"},                                                                                 // | || [B.1] SD_F8B    ||
      {249U, (uint8_t)OMNI_BAND_HARDWARE_TRAPS, (uint8_t)OMNI_T4_ROLLBACK, true,                                     // | || [B.1] SD_F9A    ||
       "TRAP_BOUNDS", "OMNI_TRAP_BOUNDS"},                                                                           // | || [B.1] SD_F9B    ||
      {250U, (uint8_t)OMNI_BAND_HARDWARE_TRAPS, (uint8_t)OMNI_T4_AWAIT, true,                                        // | || [B.1] SD_FAA    ||
       "TRAP_IRQ_PREEMPT", "OMNI_TRAP_IRQ_PREEMPT"},                                                                 // | || [B.1] SD_FAB    ||
      {251U, (uint8_t)OMNI_BAND_HARDWARE_TRAPS, (uint8_t)OMNI_T4_ROLLBACK, true,                                     // | || [B.1] SD_FBA    ||
       "TRAP_PARITY_CRC", "OMNI_TRAP_PARITY_CRC"},                                                                   // | || [B.1] SD_FBB    ||
      {252U, (uint8_t)OMNI_BAND_HARDWARE_TRAPS, (uint8_t)OMNI_T4_HALT, false,                                        // | || [B.1] SD_FCA    ||
       "TRAP_WATCHDOG", "OMNI_TRAP_WATCHDOG"},                                                                       // | || [B.1] SD_FCB    ||
      {253U, (uint8_t)OMNI_BAND_HARDWARE_TRAPS, (uint8_t)OMNI_T4_AWAIT, true,                                        // | || [B.1] SD_FDA    ||
       "TRAP_THERMAL_POWER", "OMNI_TRAP_THERMAL_POWER"},                                                             // | || [B.1] SD_FDB    ||
      {254U, (uint8_t)OMNI_BAND_HARDWARE_TRAPS, (uint8_t)OMNI_T4_AWAIT, true,                                        // | || [B.1] SD_FEA    ||
       "TRAP_RESERVED", "OMNI_TRAP_RESERVED"},                                                                       // | || [B.1] SD_FEB    ||
      {255U, (uint8_t)OMNI_BAND_NULL_ANCHOR, (uint8_t)OMNI_T4_HALT, false,                                           // | || [B.1] SD_FFA    ||
       "TRIT_NULL_SENTINEL", "OMNI_SENTINEL_NULL"}                                                                   // | || [B.1] SD_FFB    ||
  };                                                                                                                 // | || [B.1] SD_END    ||
  if (byte_val < (uint8_t)OMNI_TRYTE5_SENTINEL_MIN) {                                                                // | || [B.1] SD_CHK    ||
    return OMNI_NULL;                                                                                                // | || [B.1] SD_NULL   ||
  }                                                                                                                  // | || [B.1] SD_ECHK   ||
  return &seeds[(size_t)(byte_val - (uint8_t)OMNI_TRYTE5_SENTINEL_MIN)];                                             // | || [B.1] SD_RET    ||
}                                                                                                                    // | || [B.1] END_SEED  ||
/** @brief Returns true when sentinel byte_val admits recovery/rollback without hard HALT. */                        // | || [B.1] DOC_REC   ||
OMNI_NODISCARD static inline bool omni_sentinel_is_recoverable(uint8_t byte_val) OMNI_NOEXCEPT {                     // | || [B.1] FN_REC    ||
  const omnicode_sentinel_seed_t *s = omni_sentinel_seed_at(byte_val);                                               // | || [B.1] REC_LK    ||
  return (s != OMNI_NULL) && s->recoverable;                                                                         // | || [B.1] REC_RET   ||
}                                                                                                                    // | || [B.1] END_REC   ||
/** @brief Maps sentinel byte_val (243..255) to its associated T4 verdict enum byte in O(1). */                      // | || [B.1] DOC_T4FN  ||
OMNI_NODISCARD static inline uint8_t omni_sentinel_t4_state(uint8_t byte_val) OMNI_NOEXCEPT {                        // | || [B.1] FN_T4     ||
  const omnicode_sentinel_seed_t *s = omni_sentinel_seed_at(byte_val);                                               // | || [B.1] T4_LK     ||
  return (s != OMNI_NULL) ? s->t4_state : (uint8_t)OMNI_T4_HALT;                                                     // | || [B.1] T4_RET    ||
}                                                                                                                    // | || [B.1] END_T4FN  ||
/** @brief Maps sentinel byte_val (243..255) to owning band (0..3), or NULL_ANCHOR on payload. */                    // | || [B.1] DOC_BFN   ||
OMNI_NODISCARD static inline uint8_t omni_sentinel_band_for_byte(uint8_t byte_val) OMNI_NOEXCEPT {                   // | || [B.1] FN_BND    ||
  const omnicode_sentinel_seed_t *s = omni_sentinel_seed_at(byte_val);                                               // | || [B.1] BND_LK    ||
  return (s != OMNI_NULL) ? s->band : (uint8_t)OMNI_BAND_NULL_ANCHOR;                                                // | || [B.1] BND_RET   ||
}                                                                                                                    // | || [B.1] END_BFN   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: {Square} OMNI_NULL-Safe Fixed Copy & Canonical SentinelTable Builders | Z=0 COGS ]---------------------+ || [B.2] Z=0 BOX   ||
// || | Zeroes/fills buffers safely under OMNI_NULL guards with zero heap and zero double-zeroing churn.                | || [B.2] ROLE      ||
/** @brief Copies src into zero-padded fixed dst[cap] cleanly; safe when dst or src is NULL. */                      // | || [B.2] DOC_CPY   ||
static inline uint8_t omni_copy_cstr_fixed(char *dst, size_t cap, const char *src) OMNI_NOEXCEPT {                   // | || [B.2] FN_CPY    ||
  size_t i = 0U;                                                                                                     // | || [B.2] CPY_I     ||
  size_t len = 0U;                                                                                                   // | || [B.2] CPY_LEN   ||
  if (dst == OMNI_NULL) {                                                                                            // | || [B.2] CPY_NULL  ||
    return 0U;                                                                                                       // | || [B.2] CPY_RET0  ||
  }                                                                                                                  // | || [B.2] CPY_ENDN  ||
  while (src != OMNI_NULL && src[len] != '\0' && len < cap) {                                                        // | || [B.2] CPY_LOOP  ||
    dst[len] = src[len];                                                                                             // | || [B.2] CPY_CHR   ||
    len += 1U;                                                                                                       // | || [B.2] CPY_INC   ||
  }                                                                                                                  // | || [B.2] CPY_ELOOP ||
  for (i = len; i < cap; ++i) {                                                                                      // | || [B.2] CPY_ZLP   ||
    dst[i] = '\0';                                                                                                   // | || [B.2] CPY_ZERO  ||
  }                                                                                                                  // | || [B.2] CPY_EZLP  ||
  return (uint8_t)len;                                                                                               // | || [B.2] CPY_RET   ||
}                                                                                                                    // | || [B.2] END_CPY   ||
/** @brief Populates one sentinel spec slot safely (returns immediately when dst == OMNI_NULL). */                   // | || [B.2] DOC_SET   ||
static inline void omni_set_sentinel_entry(                                                                          // | || [B.2] FN_SET    ||
    omnicode_sentinel_spec_t *dst,                                                                                   // | || [B.2] ST_P1     ||
    uint8_t byte_dec,                                                                                                // | || [B.2] ST_P2     ||
    uint8_t band,                                                                                                    // | || [B.2] ST_P3     ||
    const char *symbol,                                                                                              // | || [B.2] ST_P4     ||
    const char *c_macro,                                                                                             // | || [B.2] ST_P5     ||
    uint8_t t4_state,                                                                                                // | || [B.2] ST_P6     ||
    bool recoverable) OMNI_NOEXCEPT {                                                                                // | || [B.2] ST_P7     ||
  if (dst == OMNI_NULL) {                                                                                            // | || [B.2] ST_NULL   ||
    return;                                                                                                          // | || [B.2] ST_RET0   ||
  }                                                                                                                  // | || [B.2] ST_ENDN   ||
  dst->byte_dec = byte_dec;                                                                                          // | || [B.2] ST_DEC    ||
  dst->band = band;                                                                                                  // | || [B.2] ST_BAND   ||
  dst->t4_state = t4_state;                                                                                          // | || [B.2] ST_T4     ||
  dst->recoverable = recoverable;                                                                                    // | || [B.2] ST_REC    ||
  dst->symbol_len = omni_copy_cstr_fixed(dst->symbol, OMNI_SENTINEL_SYMBOL_CAP, symbol);                             // | || [B.2] ST_SYM    ||
  dst->c_macro_len = omni_copy_cstr_fixed(dst->c_macro, OMNI_SENTINEL_MACRO_CAP, c_macro);                           // | || [B.2] ST_MAC    ||
}                                                                                                                    // | || [B.2] END_SET   ||
/** @brief Zero-initializes a complete 13-slot SentinelTable safely (ignores OMNI_NULL cleanly). */                  // | || [B.2] DOC_ZERO  ||
static inline void omni_sentinel_table_zero(omnicode_sentinel_table_t *out) OMNI_NOEXCEPT {                          // | || [B.2] FN_ZERO   ||
  size_t i = 0U;                                                                                                     // | || [B.2] ZR_I      ||
  if (out == OMNI_NULL) {                                                                                            // | || [B.2] ZR_NULL   ||
    return;                                                                                                          // | || [B.2] ZR_RET0   ||
  }                                                                                                                  // | || [B.2] ZR_ENDN   ||
  out->trits_per_tryte = 0U;                                                                                         // | || [B.2] ZR_TRIT   ||
  out->radix_states = 0U;                                                                                            // | || [B.2] ZR_RAD    ||
  out->data_byte_min = 0U;                                                                                           // | || [B.2] ZR_DMIN   ||
  out->data_byte_max = 0U;                                                                                           // | || [B.2] ZR_DMAX   ||
  out->sentinel_byte_min = 0U;                                                                                       // | || [B.2] ZR_SMIN   ||
  out->sentinel_byte_max = 0U;                                                                                       // | || [B.2] ZR_SMAX   ||
  out->binary_bridge_trits = 0U;                                                                                     // | || [B.2] ZR_BRTR   ||
  out->binary_bridge_states = 0U;                                                                                    // | || [B.2] ZR_BRST   ||
  for (i = 0U; i < OMNI_TRYTE5_BAND_COUNT; ++i) {                                                                    // | || [B.2] ZR_BLP    ||
    out->bands[i].band = 0U;                                                                                         // | || [B.2] ZR_BB     ||
    out->bands[i].byte_min = 0U;                                                                                     // | || [B.2] ZR_BMN    ||
    out->bands[i].byte_max = 0U;                                                                                     // | || [B.2] ZR_BMX    ||
    out->bands[i].slot_count = 0U;                                                                                   // | || [B.2] ZR_BSC    ||
  }                                                                                                                  // | || [B.2] ZR_EBLP   ||
  for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                                // | || [B.2] ZR_ELP    ||
    omni_set_sentinel_entry(&out->entries[i], 0U, 0U, OMNI_NULL, OMNI_NULL, 0U, false);                              // | || [B.2] ZR_ECALL  ||
  }                                                                                                                  // | || [B.2] ZR_EELP   ||
}                                                                                                                    // | || [B.2] END_ZERO  ||
/** @brief Fills out with the canonical 13-slot Tryte5 sentinel contract without double-zeroing. */                  // | || [B.2] DOC_CANON ||
static inline void omni_sentinel_table_canonical(omnicode_sentinel_table_t *out) OMNI_NOEXCEPT {                     // | || [B.2] FN_CANON  ||
  static const omnicode_sentinel_band_spec_t band_seeds[OMNI_TRYTE5_BAND_COUNT] = {                                  // | || [B.2] CN_BARR   ||
      {(uint8_t)OMNI_BAND_T4_VERDICTS, (uint8_t)OMNI_BAND_T4_MIN,                                                    // | || [B.2] CN_B0A    ||
       (uint8_t)OMNI_BAND_T4_MAX, (uint8_t)OMNI_BAND_T4_COUNT},                                                      // | || [B.2] CN_B0B    ||
      {(uint8_t)OMNI_BAND_DOMAIN_ESCAPE, (uint8_t)OMNI_BAND_ESCAPE_BYTE,                                             // | || [B.2] CN_B1A    ||
       (uint8_t)OMNI_BAND_ESCAPE_BYTE, (uint8_t)OMNI_BAND_ESCAPE_COUNT},                                             // | || [B.2] CN_B1B    ||
      {(uint8_t)OMNI_BAND_HARDWARE_TRAPS, (uint8_t)OMNI_BAND_TRAPS_MIN,                                              // | || [B.2] CN_B2A    ||
       (uint8_t)OMNI_BAND_TRAPS_MAX, (uint8_t)OMNI_BAND_TRAPS_COUNT},                                                // | || [B.2] CN_B2B    ||
      {(uint8_t)OMNI_BAND_NULL_ANCHOR, (uint8_t)OMNI_BAND_NULL_BYTE,                                                 // | || [B.2] CN_B3A    ||
       (uint8_t)OMNI_BAND_NULL_BYTE, (uint8_t)OMNI_BAND_NULL_COUNT}                                                  // | || [B.2] CN_B3B    ||
  };                                                                                                                 // | || [B.2] CN_BEND   ||
  size_t i = 0U;                                                                                                     // | || [B.2] CN_I      ||
  if (out == OMNI_NULL) {                                                                                            // | || [B.2] CN_NULL   ||
    return;                                                                                                          // | || [B.2] CN_RET0   ||
  }                                                                                                                  // | || [B.2] CN_ENDN   ||
  out->trits_per_tryte = (uint8_t)OMNI_TRYTE5_TRITS;                                                                 // | || [B.2] CN_TRIT   ||
  out->radix_states = (uint16_t)OMNI_TRYTE5_RADIX;                                                                   // | || [B.2] CN_RAD    ||
  out->data_byte_min = (uint8_t)OMNI_TRYTE5_DATA_MIN;                                                                // | || [B.2] CN_DMIN   ||
  out->data_byte_max = (uint8_t)OMNI_TRYTE5_DATA_MAX;                                                                // | || [B.2] CN_DMAX   ||
  out->sentinel_byte_min = (uint8_t)OMNI_TRYTE5_SENTINEL_MIN;                                                        // | || [B.2] CN_SMIN   ||
  out->sentinel_byte_max = (uint8_t)OMNI_TRYTE5_SENTINEL_MAX;                                                        // | || [B.2] CN_SMAX   ||
  out->binary_bridge_trits = (uint8_t)OMNI_TRYTE5_BRIDGE_TRITS;                                                      // | || [B.2] CN_BRTR   ||
  out->binary_bridge_states = (uint16_t)OMNI_TRYTE5_BRIDGE_STATES;                                                   // | || [B.2] CN_BRST   ||
  for (i = 0U; i < OMNI_TRYTE5_BAND_COUNT; ++i) {                                                                    // | || [B.2] CN_BLP    ||
    out->bands[i] = band_seeds[i];                                                                                   // | || [B.2] CN_BSET   ||
  }                                                                                                                  // | || [B.2] CN_EBLP   ||
  for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                                // | || [B.2] CN_ELP    ||
    uint8_t code = (uint8_t)(OMNI_TRYTE5_SENTINEL_MIN + i);                                                          // | || [B.2] CN_CODE   ||
    const omnicode_sentinel_seed_t *s = omni_sentinel_seed_at(code);                                                 // | || [B.2] CN_SEED   ||
    if (s == OMNI_NULL) {                                                                                            // | || [B.2] CN_CHK    ||
      continue;                                                                                                      // | || [B.2] CN_CONT   ||
    }                                                                                                                // | || [B.2] CN_ECHK   ||
    omni_set_sentinel_entry(&out->entries[i], s->byte_dec, s->band, s->symbol,                                       // | || [B.2] CN_SET1   ||
                            s->c_macro, s->t4_state, s->recoverable);                                                // | || [B.2] CN_SET2   ||
  }                                                                                                                  // | || [B.2] CN_EELP   ||
}                                                                                                                    // | || [B.2] END_CANON ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||                                                                                                                     || [B.3] OPEN      ||
// || +---[ B.3: {Circle} Rust-Parity SentinelTable Invariant Verifier | Z=0 COGS ]-------------------------------------+ || [B.3] Z=0 BOX   ||
// || | Matches Rust SentinelTable::validate_invariants(): ceiling 255, band ownership, uniqueness & 0xFF anchor.       | || [B.3] ROLE      ||
/** @brief Compares two bounded POD byte spans up to len without calling <string.h>. */                              // | || [B.3] DOC_BEQ   ||
OMNI_NODISCARD static inline bool omni_sent_bytes_eq(                                                                // | || [B.3] FN_BEQ    ||
    const char *a,                                                                                                   // | || [B.3] BEQ_P1    ||
    uint8_t alen,                                                                                                    // | || [B.3] BEQ_P2    ||
    const char *b,                                                                                                   // | || [B.3] BEQ_P3    ||
    uint8_t blen) OMNI_NOEXCEPT {                                                                                    // | || [B.3] BEQ_P4    ||
  size_t i = 0U;                                                                                                     // | || [B.3] BEQ_I     ||
  if (a == OMNI_NULL || b == OMNI_NULL || alen != blen) {                                                            // | || [B.3] BEQ_CHK   ||
    return false;                                                                                                    // | || [B.3] BEQ_RET0  ||
  }                                                                                                                  // | || [B.3] BEQ_ECHK  ||
  for (i = 0U; i < (size_t)alen; ++i) {                                                                              // | || [B.3] BEQ_LP    ||
    if (a[i] != b[i]) {                                                                                              // | || [B.3] BEQ_DIFF  ||
      return false;                                                                                                  // | || [B.3] BEQ_RET1  ||
    }                                                                                                                // | || [B.3] BEQ_EDIF  ||
  }                                                                                                                  // | || [B.3] BEQ_ELP   ||
  return true;                                                                                                       // | || [B.3] BEQ_OK    ||
}                                                                                                                    // | || [B.3] END_BEQ   ||
/** @brief Verifies NUL-terminated literal matches fixed-length string slice cleanly. */                             // | || [B.3] DOC_LIT   ||
OMNI_NODISCARD static inline bool omni_sent_matches_lit(                                                             // | || [B.3] FN_LIT    ||
    const char *buf,                                                                                                 // | || [B.3] LIT_P1    ||
    uint8_t len,                                                                                                     // | || [B.3] LIT_P2    ||
    const char *lit) OMNI_NOEXCEPT {                                                                                 // | || [B.3] LIT_P3    ||
  size_t i = 0U;                                                                                                     // | || [B.3] LIT_I     ||
  if (buf == OMNI_NULL || lit == OMNI_NULL) {                                                                        // | || [B.3] LIT_NULL  ||
    return false;                                                                                                    // | || [B.3] LIT_RET0  ||
  }                                                                                                                  // | || [B.3] LIT_ENULL ||
  for (i = 0U; i < (size_t)len; ++i) {                                                                               // | || [B.3] LIT_LP    ||
    if (lit[i] == '\0' || buf[i] != lit[i]) {                                                                        // | || [B.3] LIT_CMP   ||
      return false;                                                                                                  // | || [B.3] LIT_RET1  ||
    }                                                                                                                // | || [B.3] LIT_ECMP  ||
  }                                                                                                                  // | || [B.3] LIT_ELP   ||
  return lit[len] == '\0';                                                                                           // | || [B.3] LIT_OK    ||
}                                                                                                                    // | || [B.3] END_LIT   ||
/** @brief Verifies full Rust-parity SentinelTable invariants cleanly (NULL-safe). */                                // | || [B.3] DOC_VAL   ||
OMNI_NODISCARD static inline bool omni_sentinel_table_is_valid(                                                      // | || [B.3] FN_VAL    ||
    const omnicode_sentinel_table_t *t) OMNI_NOEXCEPT {                                                              // | || [B.3] VAL_P1    ||
  size_t i = 0U;                                                                                                     // | || [B.3] VAL_I     ||
  size_t j = 0U;                                                                                                     // | || [B.3] VAL_J     ||
  uint8_t cursor = (uint8_t)OMNI_TRYTE5_SENTINEL_MIN;                                                                // | || [B.3] VAL_CUR   ||
  const omnicode_sentinel_spec_t *null_slot = OMNI_NULL;                                                             // | || [B.3] VAL_NSLT  ||
  if (t == OMNI_NULL) {                                                                                              // | || [B.3] VAL_NULL  ||
    return false;                                                                                                    // | || [B.3] VAL_RET0  ||
  }                                                                                                                  // | || [B.3] VAL_ENULL ||
  if (t->trits_per_tryte != OMNI_TRYTE5_TRITS ||                                                                     // | || [B.3] VAL_H1    ||
      t->radix_states != OMNI_TRYTE5_RADIX ||                                                                        // | || [B.3] VAL_H2    ||
      t->data_byte_min != OMNI_TRYTE5_DATA_MIN ||                                                                    // | || [B.3] VAL_H3    ||
      t->data_byte_max != OMNI_TRYTE5_DATA_MAX ||                                                                    // | || [B.3] VAL_H4    ||
      t->sentinel_byte_min != OMNI_TRYTE5_SENTINEL_MIN ||                                                            // | || [B.3] VAL_H5    ||
      t->sentinel_byte_max != OMNI_TRYTE5_SENTINEL_MAX ||                                                            // | || [B.3] VAL_H6    ||
      t->binary_bridge_trits != OMNI_TRYTE5_BRIDGE_TRITS ||                                                          // | || [B.3] VAL_H7    ||
      t->binary_bridge_states != OMNI_TRYTE5_BRIDGE_STATES) {                                                        // | || [B.3] VAL_H8    ||
    return false;                                                                                                    // | || [B.3] VAL_HRET  ||
  }                                                                                                                  // | || [B.3] VAL_HEND  ||
  for (i = 0U; i < OMNI_TRYTE5_BAND_COUNT; ++i) {                                                                    // | || [B.3] VAL_BLP   ||
    const omnicode_sentinel_band_spec_t *b = &t->bands[i];                                                           // | || [B.3] VAL_BPTR  ||
    if (b->band != (uint8_t)i || b->byte_min != cursor || b->byte_max < b->byte_min) {                               // | || [B.3] VAL_BCHK  ||
      return false;                                                                                                  // | || [B.3] VAL_BRET  ||
    }                                                                                                                // | || [B.3] VAL_BECK  ||
    if ((uint8_t)(b->byte_max - b->byte_min + 1U) != b->slot_count) {                                                // | || [B.3] VAL_BCNT  ||
      return false;                                                                                                  // | || [B.3] VAL_BCRET ||
    }                                                                                                                // | || [B.3] VAL_BECNT ||
    if (i + 1U < OMNI_TRYTE5_BAND_COUNT) {                                                                           // | || [B.3] VAL_BADV  ||
      if (b->byte_max == OMNI_TRYTE5_SENTINEL_MAX) {                                                                 // | || [B.3] VAL_BWRP  ||
        return false;                                                                                                // | || [B.3] VAL_BWRET ||
      }                                                                                                              // | || [B.3] VAL_BEWRP ||
      cursor = (uint8_t)(b->byte_max + 1U);                                                                          // | || [B.3] VAL_BINC  ||
    } else if (b->byte_max != OMNI_TRYTE5_SENTINEL_MAX) {                                                            // | || [B.3] VAL_BMAX  ||
      return false;                                                                                                  // | || [B.3] VAL_BMRET ||
    }                                                                                                                // | || [B.3] VAL_BEADV ||
  }                                                                                                                  // | || [B.3] VAL_EBLP  ||
  for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                                // | || [B.3] VAL_ELP   ||
    const omnicode_sentinel_spec_t *e = &t->entries[i];                                                              // | || [B.3] VAL_EPTR  ||
    uint8_t expected = (uint8_t)(OMNI_TRYTE5_SENTINEL_MIN + i);                                                      // | || [B.3] VAL_EEXP  ||
    if (e->byte_dec != expected || e->band >= OMNI_TRYTE5_BAND_COUNT ||                                              // | || [B.3] VAL_E1    ||
        e->symbol_len == 0U || e->symbol_len > OMNI_SENTINEL_SYMBOL_CAP ||                                           // | || [B.3] VAL_E2    ||
        e->c_macro_len == 0U || e->c_macro_len > OMNI_SENTINEL_MACRO_CAP) {                                          // | || [B.3] VAL_E3    ||
      return false;                                                                                                  // | || [B.3] VAL_ERET  ||
    }                                                                                                                // | || [B.3] VAL_EE1   ||
    if (expected < t->bands[e->band].byte_min || expected > t->bands[e->band].byte_max) {                            // | || [B.3] VAL_EBND  ||
      return false;                                                                                                  // | || [B.3] VAL_EBRET ||
    }                                                                                                                // | || [B.3] VAL_EEBND ||
    for (j = i + 1U; j < OMNI_TRYTE5_SENTINEL_COUNT; ++j) {                                                          // | || [B.3] VAL_ULP   ||
      const omnicode_sentinel_spec_t *o = &t->entries[j];                                                            // | || [B.3] VAL_OPTR  ||
      if (omni_sent_bytes_eq(e->symbol, e->symbol_len, o->symbol, o->symbol_len) ||                                  // | || [B.3] VAL_USYM  ||
          omni_sent_bytes_eq(e->c_macro, e->c_macro_len, o->c_macro, o->c_macro_len)) {                              // | || [B.3] VAL_UMAC  ||
        return false;                                                                                                // | || [B.3] VAL_URET  ||
      }                                                                                                              // | || [B.3] VAL_EUNQ  ||
    }                                                                                                                // | || [B.3] VAL_EULP  ||
  }                                                                                                                  // | || [B.3] VAL_EELP  ||
  null_slot = &t->entries[OMNI_TRYTE5_SENTINEL_COUNT - 1U];                                                          // | || [B.3] VAL_NGET  ||
  if (null_slot->byte_dec != OMNI_SENTINEL_NULL || null_slot->recoverable ||                                         // | || [B.3] VAL_N1    ||
      null_slot->t4_state != (uint8_t)OMNI_T4_HALT ||                                                                // | || [B.3] VAL_N2    ||
      !omni_sent_matches_lit(null_slot->symbol, null_slot->symbol_len, "TRIT_NULL_SENTINEL") ||                      // | || [B.3] VAL_N3    ||
      !omni_sent_matches_lit(null_slot->c_macro, null_slot->c_macro_len, "OMNI_SENTINEL_NULL")) {                    // | || [B.3] VAL_N4    ||
    return false;                                                                                                    // | || [B.3] VAL_NRET  ||
  }                                                                                                                  // | || [B.3] VAL_NEND  ||
  return true;                                                                                                       // | || [B.3] VAL_OK    ||
}                                                                                                                    // | || [B.3] END_VAL   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||                                                                                                                     || [B.4] OPEN      ||
// ||   + - [ B.4: Dual-Audience Synthesis & Body Handoff (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps one master list of the 13 stop/trap signals so lookups, table checks, and        : || [Z:-1] HUMAN    ||
// ||   :   FaithNet safety anchors never disagree behind the scenes.                                                   : || [Z:-1] HUMAN2   ||
// ||   : For Systems Programmers & Architects: Collapses triplicate switches into O(1) ROM seed indexing, prevents     : || [Z:-1] ENGINE   ||
// ||   :   uint8_t wrap on band ceilings, and enforces symbol/c_macro uniqueness & 0xFF non-recoverability cleanly.    : || [Z:-1] ENGINE2  ||
// ||   : BODY --> AUDIT: Yielding verified sentinel table & O(1) predicates cleanly to Block 4 QA proofs.              : || [B.5] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [EXEC] SYNTYNE | AUDIT --> CLOSING | Static, Parity & Null-Guard Audits           || [Z:+1] AUDIT    ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: {Circle} Audit Contract | Z=-1 SHELL ]-----------------------------------------------------------------+ || [A.0] Z=-1 BOX  ||
// || | @audit_contract archetype=c_header_abi|verify=static_asserts|validate=self_audit                                | || [A.0] CONTRACT  ||
// || | @audit_layers   static_asserts=5|self_audit=true|signal_triad=true|t4_tripwires=true                            | || [A.0] LAYERS    ||
// || | @audit_guarantees zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                               | || [A.0] GUARANT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: {Square} Compile-Time Tryte5 & Sentinel Partition Asserts | Z=0 RIGS ]---------------------------------+ || [A.1] Z=0 BOX   ||
// || | Five layered static asserts lock 0..242 vs 243..255 split, 256-slot byte fill, symmetry, and 0xFF anchor.       | || [A.1] STATIC    ||
/** @brief Verifies Tryte5 payload 0..242 abuts sentinel plane 243..255 with zero gap. */                            // | || [A.1] DOC_SA1   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA1_OPEN  ||
    (OMNI_TRYTE5_DATA_MAX + 1U) == OMNI_TRYTE5_SENTINEL_MIN,                                                         // | || [A.1] SA1_COND  ||
    tryte5_disjoint_split,                                                                                           // | || [A.1] SA1_NAME  ||
    "Tryte5 payload range 0..242 must abut sentinel range 243..255 with zero gap"                                    // | || [A.1] SA1_MSG   ||
);                                                                                                                   // | || [A.1] SA1_END   ||
/** @brief Verifies sentinel plane 243..255 spans exactly 13 bytes cleanly. */                                       // | || [A.1] DOC_SA2   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA2_OPEN  ||
    (OMNI_TRYTE5_SENTINEL_MAX - OMNI_TRYTE5_SENTINEL_MIN + 1U) == OMNI_TRYTE5_SENTINEL_COUNT,                        // | || [A.1] SA2_COND  ||
    tryte5_sentinel_span,                                                                                            // | || [A.1] SA2_NAME  ||
    "Sentinel plane 243..255 must occupy exactly 13 bytes"                                                           // | || [A.1] SA2_MSG   ||
);                                                                                                                   // | || [A.1] SA2_END   ||
/** @brief Verifies byte 255 (0xFF) matches FaithNet TritNullSentinel cleanly. */                                    // | || [A.1] DOC_SA3   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA3_OPEN  ||
    OMNI_SENTINEL_NULL == 0xFFU,                                                                                     // | || [A.1] SA3_COND  ||
    tryte5_faithnet_null_parity,                                                                                     // | || [A.1] SA3_NAME  ||
    "Sentinel 255 (0xFF) must match FaithNet TritNullSentinel exactly"                                               // | || [A.1] SA3_MSG   ||
);                                                                                                                   // | || [A.1] SA3_END   ||
/** @brief Verifies Tryte5 data states plus 13 sentinels partition all 256 byte values. */                           // | || [A.1] DOC_SA4   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA4_OPEN  ||
    (OMNI_TRYTE5_RADIX + OMNI_TRYTE5_SENTINEL_COUNT) == 256U,                                                        // | || [A.1] SA4_COND  ||
    tryte5_full_byte_partition,                                                                                      // | || [A.1] SA4_NAME  ||
    "Tryte5 243 data states plus 13 sentinels must partition all 256 byte slots"                                     // | || [A.1] SA4_MSG   ||
);                                                                                                                   // | || [A.1] SA4_END   ||
/** @brief Verifies signed balanced Tryte5 bounds [-121, +121] match 3^5 = 243 states. */                            // | || [A.1] DOC_SA5   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA5_OPEN  ||
    (OMNI_TRYTE5_SIGNED_MAX - OMNI_TRYTE5_SIGNED_MIN + 1) == (int)OMNI_TRYTE5_RADIX,                                 // | || [A.1] SA5_COND  ||
    tryte5_signed_symmetry,                                                                                          // | || [A.1] SA5_NAME  ||
    "Balanced Tryte5 signed bounds [-121..+121] must span 243 states cleanly"                                        // | || [A.1] SA5_MSG   ||
);                                                                                                                   // | || [A.1] SA5_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: {Square} Runtime Sentinels Self-Audit | Z=0 BENCH ]----------------------------------------------------+ || [A.2] Z=0 BOX   ||
// || | Exercises canonical validity, OMNI_NULL guards, O(1) lookup parity, & mutation rejection in zero heap.          | || [A.2] SELF_HDR  ||
/** @brief Runs non-destructive self-audit of SentinelTable invariants, lookups & NULL guards. */                    // | || [A.2] DOC_AUDIT ||
OMNI_NODISCARD static inline bool omni_sentinels_self_audit(void) OMNI_NOEXCEPT {                                    // | || [A.2] FN_AUDIT  ||
  omnicode_sentinel_table_t tbl;                                                                                     // | || [A.2] AUD_TBL   ||
  omnicode_sentinel_table_t bad;                                                                                     // | || [A.2] AUD_BAD   ||
  size_t i = 0U;                                                                                                     // | || [A.2] AUD_I     ||
  if (omni_copy_cstr_fixed(OMNI_NULL, 8U, "x") != 0U) {                                                              // | || [A.2] AUD_CPYN  ||
    return false;                                                                                                    // | || [A.2] AUD_CPYR  ||
  }                                                                                                                  // | || [A.2] AUD_CPYE  ||
  omni_sentinel_table_zero(OMNI_NULL);                                                                               // | || [A.2] AUD_ZNUL  ||
  omni_sentinel_table_canonical(OMNI_NULL);                                                                          // | || [A.2] AUD_CNUL  ||
  if (omni_sentinel_table_is_valid(OMNI_NULL)) {                                                                     // | || [A.2] AUD_VNUL  ||
    return false;                                                                                                    // | || [A.2] AUD_VNR0  ||
  }                                                                                                                  // | || [A.2] AUD_VNEN  ||
  omni_sentinel_table_canonical(&tbl);                                                                               // | || [A.2] AUD_CAN   ||
  if (!omni_sentinel_table_is_valid(&tbl)) {                                                                         // | || [A.2] AUD_VAL   ||
    return false;                                                                                                    // | || [A.2] AUD_VRET  ||
  }                                                                                                                  // | || [A.2] AUD_VEND  ||
  if (!omni_is_tryte5_data(242U) || omni_is_tryte5_data(243U) || !omni_is_sentinel_byte(255U)) {                     // | || [A.2] AUD_PART  ||
    return false;                                                                                                    // | || [A.2] AUD_PRET  ||
  }                                                                                                                  // | || [A.2] AUD_PEND  ||
  for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                                // | || [A.2] AUD_LP    ||
    uint8_t code = tbl.entries[i].byte_dec;                                                                          // | || [A.2] AUD_CODE  ||
    if (omni_sentinel_is_recoverable(code) != tbl.entries[i].recoverable ||                                          // | || [A.2] AUD_P1    ||
        omni_sentinel_t4_state(code) != tbl.entries[i].t4_state ||                                                   // | || [A.2] AUD_P2    ||
        omni_sentinel_band_for_byte(code) != tbl.entries[i].band) {                                                  // | || [A.2] AUD_P3    ||
      return false;                                                                                                  // | || [A.2] AUD_PRE2  ||
    }                                                                                                                // | || [A.2] AUD_ECHK  ||
  }                                                                                                                  // | || [A.2] AUD_ELP   ||
  bad = tbl;                                                                                                         // | || [A.2] AUD_M1CPY ||
  bad.entries[12].recoverable = true;                                                                                // | || [A.2] AUD_M1SET ||
  if (omni_sentinel_table_is_valid(&bad)) {                                                                          // | || [A.2] AUD_M1CHK ||
    return false;                                                                                                    // | || [A.2] AUD_M1RET ||
  }                                                                                                                  // | || [A.2] AUD_M1END ||
  bad = tbl;                                                                                                         // | || [A.2] AUD_M2CPY ||
  bad.entries[1].c_macro_len = bad.entries[0].c_macro_len;                                                           // | || [A.2] AUD_M2LEN ||
  (void)omni_copy_cstr_fixed(bad.entries[1].c_macro, OMNI_SENTINEL_MACRO_CAP, "OMNI_SENTINEL_HALT");                 // | || [A.2] AUD_M2SET ||
  if (omni_sentinel_table_is_valid(&bad)) {                                                                          // | || [A.2] AUD_M2CHK ||
    return false;                                                                                                    // | || [A.2] AUD_M2RET ||
  }                                                                                                                  // | || [A.2] AUD_M2END ||
  return true;                                                                                                       // | || [A.2] AUD_OK    ||
}                                                                                                                    // | || [A.2] END_AUDIT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// ||   + - [ A.3: Signal Handling, Tripwire Circuitry & Dual-Audience WHY | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [A.3] Z=-1 BOX  ||
// ||   : Catch: Out-of-range bytes, uint8_t ceiling wraps, duplicate symbols/macros, and 0xFF tampering fail.          : || [A.3] CATCH     ||
// ||   : Throw: Returns boolean invalid/false cleanly via OMNI_NULL guards and bounds checks without crashing.         : || [A.3] THROW     ||
// ||   : Tripwire: 5 OMNI_STATIC_ASSERTs + omni_sentinels_self_audit() verify ROM table, lookups & FaithNet 0xFF.      : || [A.3] TRIPWIRE  ||
// ||   : For Everyday Builders: Checks at compile and wake-up time that control codes never collide with data.         : || [A.3] HUMAN     ||
// ||   : For Systems Programmers & Architects: Five compile-time pins + non-destructive audit lock ABI invariants.     : || [A.3] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.3] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [EXEC] HANDOFF | CLOSING --> LINKER | Header Seal, T4 Routing & Polyglot Guard Closure     || [Z:+1] CLOSING  ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: {Circle} Closing Contract (AUDIT --> CLOSING) | Z=-1 SHELL ]-------------------------------------------+ || [C.0] Z=-1 BOX  ||
// || | @closing_contract header_id=omnicode.track0.bedrock.sentinels.h|guard=dual|t4_positions=4                       | || [C.0] CONTRACT  ||
// || | @closing_routing  next=sentinels/reader.h|t4_modes=asm+c99..23+cpp20..23|baton=extern_c_pop                     | || [C.0] ROUTING   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: {Square} Sovereign Header Identity Seal | Z=0 ANCHOR ]-------------------------------------------------+ || [C.1] Z=0 BOX   ||
// || | Canonical reverse-DNS header identifier anchoring sentinels.h inside the Track 0 substrate ledger.              | || [C.1] ID_INFO   ||
/** @brief Canonical sovereign header identifier for bedrock/sentinels/sentinels.h. */                               // | || [C.1] DOC_ID    ||
#define OMNI_SENTINELS_HEADER_ID "omnicode.track0.bedrock.sentinels.h"                                               // | || [C.1] HDR_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// ||   + - [ C.2: T4 Switch Positions & Dual-Audience WHY | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - + || [C.2] Z=-1 BOX  ||
// ||   : T4 +1:PROCEED  : Exposes O.3 bytes (243..255), POD SentinelTable & O(1) lookup cleanly across ASM/C/C++.      : || [C.2] T4_POS1   ||
// ||   : T4 0:AWAIT     : Holds compilation baton paused cleanly for sentinels/reader.h and bedrock.h consumers.       : || [C.2] T4_AWAIT  ||
// ||   : T4 -1:ROLLBACK : Rejects band ceiling wrap, overlapping payload/sentinel bytes, & duplicate C macros.         : || [C.2] T4_ROLL   ||
// ||   : T4 NULL:HALT   : Traps null table/buffer pointers cleanly via OMNI_NULL guards and locks 0xFF as fatal.       : || [C.2] T4_HALT   ||
// ||   : For Everyday Builders: Leaves four clear exit lights (+1 go, 0 pause, -1 reject, NULL halt) at handoff.       : || [C.2] HUMAN     ||
// ||   : For Systems Programmers & Architects: Pops extern "C" before !__ASSEMBLER__ closure back to bedrock.h.        : || [C.2] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.2] FLOOR     ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: {Square} Baton Handshake & Polyglot Guard Closure | Z=0 GATE ]-----------------------------------------+ || [C.3] Z=0 BOX   ||
// || | Pops extern "C" cleanly before closing !__ASSEMBLER__, handing compilation baton back to bedrock.h.             | || [C.3] BATON     ||
#ifdef __cplusplus                                                                                                   // | || [C.3] CPP_CHK   ||
}                                                                                                                    // | || [C.3] EXTERN_END||
#endif                                                                                                               // | || [C.3] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.3] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// ||   + - [ C.4: Dual-Witness Closing Echo & Sovereign Sentinel Pop | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - -+ || [C.4] Z=-1 BOX  ||
// ||   : @scripture_third_key John 11:38 (open:WEB) [C109.82[0---0]]                                                   : || [C.4] 3RD_KEY   ||
// ||   :   "Jesus therefore, again groaning in himself, came to the tomb. Now it was a cave, and a stone lay against   : || [C.4] 3RD_TXT   ||
// ||   :    it."                                                                                                       : || [C.4] 3RD_TXT+  ||
#endif /* OMNICODE_TRACK0_BEDROCK_SENTINELS_H */                                                                     // | || [C.4] SENTINEL  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// +======================================================================================================================+===================+
