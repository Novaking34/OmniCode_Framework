/*
================================================================================
BLOCK 1: METADATA BLOCK
( Track 0 Polyglot C/C++ Tryte5 Control & Hardware Trap Sentinels 243..255 )
================================================================================
@project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
@file          include/bedrock/sentinels/sentinels.h
@id            omnicode.track0.bedrock.sentinels.h
@layer         Track 0 Layer 1 - Polyglot C/C++ Bedrock Header (Sentinels)
@archetype     bedrock_header | zero_heap_tryte5_abi
@version       0.1.3-dev
@coordinate    13% of Cycle 0 toward 1.0.0
@interface_rev Rev 5
@created       2026-11-21
@updated       2026-11-21
@author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
@repository    https://github.com/Novaking34/OmniCode_Framework
@system        OmniCode Tryte5 Control Plane (`243..255` / `0xF3..0xFF`)
@role          Expose Zero-Collision Control Bytes Across C99..C23 & C++20..23
@maturity      Leg 0 Pass 1 Polyglot C/C++ ABI Header (ALLOC_ZERO_HEAP)
@chassis       zero-deps | C99/C11/C17/C23 + C++20/C++23 Freestanding
@invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
               2. Zero <stdio.h>, <stdlib.h>, or <string.h>; ALLOC_ZERO_HEAP.
               3. Explicit non-anonymous tags + extern "C" linkage guards.
               4. Byte 255 (0xFF) locked 1:1 to FaithNet TritNullSentinel.
================================================================================
*/

#ifndef OMNICODE_TRACK0_BEDROCK_SENTINELS_H
#define OMNICODE_TRACK0_BEDROCK_SENTINELS_H

/*
================================================================================
BLOCK 2: OPENING BLOCK
( Freestanding Standard Headers, Polyglot Assert Macro & Radix Constants )
================================================================================
*/

/* Tier 1: Strictly freestanding ISO C headers (zero stdio/stdlib/malloc). */
#include <stddef.h>
#include <stdint.h>
#if !defined(__cplusplus)
#include <stdbool.h>
#endif

#ifdef __cplusplus
extern "C" {
#endif

/* -----------------------------------------------------------------------------
 * Sub-Assembly 2.1: Cornerstone Fall-Down Polyglot Static Assert & Radix Pins
 * -------------------------------------------------------------------------- */

#ifndef OMNI_STATIC_ASSERT
#if defined(__cplusplus)
#define OMNI_STATIC_ASSERT(cond, uid, msg) static_assert((cond), msg)
#elif defined(__STDC_VERSION__) && (__STDC_VERSION__ >= 202311L)
#define OMNI_STATIC_ASSERT(cond, uid, msg) static_assert((cond), msg)
#elif defined(__STDC_VERSION__) && (__STDC_VERSION__ >= 201112L)
#define OMNI_STATIC_ASSERT(cond, uid, msg) _Static_assert((cond), msg)
#else
#define OMNI_STATIC_ASSERT(cond, uid, msg) \
    typedef char omni_static_assert_##uid[(cond) ? 1 : -1]
#endif
#endif /* OMNI_STATIC_ASSERT */

#define OMNI_TRYTE5_TRITS              5U
#define OMNI_TRYTE5_RADIX              243U
#define OMNI_TRYTE5_SIGNED_MIN         (-121)
#define OMNI_TRYTE5_SIGNED_MAX         121
#define OMNI_TRYTE5_DATA_MIN           0U
#define OMNI_TRYTE5_DATA_MAX           242U
#define OMNI_TRYTE5_SENTINEL_MIN       243U
#define OMNI_TRYTE5_SENTINEL_MAX       255U
#define OMNI_TRYTE5_SENTINEL_COUNT     13U
#define OMNI_TRYTE5_BAND_COUNT         4U
#define OMNI_TRYTE5_BRIDGE_TRITS       6U
#define OMNI_TRYTE5_BRIDGE_STATES      729U

/* Canonical 13 Tryte5 Control, Escape & Hardware Trap Byte Codes (0xF3..0xFF) */
#define OMNI_SENTINEL_HALT             0xF3U
#define OMNI_SENTINEL_ROLLBACK         0xF4U
#define OMNI_SENTINEL_AWAIT            0xF5U
#define OMNI_SENTINEL_PROCEED          0xF6U
#define OMNI_SENTINEL_ESCAPE_DOMAIN    0xF7U
#define OMNI_TRAP_BUS                  0xF8U
#define OMNI_TRAP_BOUNDS               0xF9U
#define OMNI_TRAP_IRQ_PREEMPT          0xFAU
#define OMNI_TRAP_PARITY_CRC           0xFBU
#define OMNI_TRAP_WATCHDOG             0xFCU
#define OMNI_TRAP_THERMAL_POWER        0xFDU
#define OMNI_TRAP_RESERVED             0xFEU
#define OMNI_SENTINEL_NULL             0xFFU

/* -----------------------------------------------------------------------------
 * Sub-Assembly 2.2: Named Enums & POD Sentinel Table Types (Non-Anonymous)
 * -------------------------------------------------------------------------- */

enum omnicode_t4_state {
    OMNI_T4_HALT = 0,
    OMNI_T4_ROLLBACK = 1,
    OMNI_T4_AWAIT = 2,
    OMNI_T4_PROCEED = 3
};

enum omnicode_sentinel_band {
    OMNI_BAND_T4_VERDICTS = 0,
    OMNI_BAND_DOMAIN_ESCAPE = 1,
    OMNI_BAND_HARDWARE_TRAPS = 2,
    OMNI_BAND_NULL_ANCHOR = 3
};

struct omnicode_sentinel_band_spec {
    uint8_t band;
    uint8_t byte_min;
    uint8_t byte_max;
    uint8_t slot_count;
};
typedef struct omnicode_sentinel_band_spec omnicode_sentinel_band_spec_t;

struct omnicode_sentinel_spec {
    uint8_t byte_dec;
    uint8_t band;
    uint8_t t4_state;
    bool recoverable;
    uint8_t symbol_len;
    char symbol[24];
    uint8_t c_macro_len;
    char c_macro[32];
};
typedef struct omnicode_sentinel_spec omnicode_sentinel_spec_t;

struct omnicode_sentinel_table {
    uint8_t trits_per_tryte;
    uint16_t radix_states;
    uint8_t data_byte_min;
    uint8_t data_byte_max;
    uint8_t sentinel_byte_min;
    uint8_t sentinel_byte_max;
    uint8_t binary_bridge_trits;
    uint16_t binary_bridge_states;
    omnicode_sentinel_band_spec_t bands[OMNI_TRYTE5_BAND_COUNT];
    omnicode_sentinel_spec_t entries[OMNI_TRYTE5_SENTINEL_COUNT];
};
typedef struct omnicode_sentinel_table omnicode_sentinel_table_t;

/*
================================================================================
BLOCK 3: BODY BLOCK
( Zero-Heap Predicates & Canonical Sentinel Table Constructor )
================================================================================
*/

/* -----------------------------------------------------------------------------
 * Sub-Assembly 3.1: Static Inline Payload/Sentinel Classification Predicates
 * -------------------------------------------------------------------------- */

static inline bool omni_is_tryte5_data(uint8_t byte_val) {
    return byte_val <= (uint8_t)OMNI_TRYTE5_DATA_MAX;
}

static inline bool omni_is_sentinel_byte(uint8_t byte_val) {
    return byte_val >= (uint8_t)OMNI_TRYTE5_SENTINEL_MIN;
}

static inline bool omni_sentinel_is_recoverable(uint8_t byte_val) {
    switch (byte_val) {
        case OMNI_SENTINEL_ROLLBACK:
        case OMNI_SENTINEL_AWAIT:
        case OMNI_SENTINEL_PROCEED:
        case OMNI_SENTINEL_ESCAPE_DOMAIN:
        case OMNI_TRAP_BUS:
        case OMNI_TRAP_BOUNDS:
        case OMNI_TRAP_IRQ_PREEMPT:
        case OMNI_TRAP_PARITY_CRC:
        case OMNI_TRAP_THERMAL_POWER:
        case OMNI_TRAP_RESERVED:
            return true;
        default:
            return false;
    }
}

static inline uint8_t omni_sentinel_t4_state(uint8_t byte_val) {
    switch (byte_val) {
        case OMNI_SENTINEL_ROLLBACK:
        case OMNI_TRAP_BUS:
        case OMNI_TRAP_BOUNDS:
        case OMNI_TRAP_PARITY_CRC:
            return (uint8_t)OMNI_T4_ROLLBACK;
        case OMNI_SENTINEL_AWAIT:
        case OMNI_SENTINEL_ESCAPE_DOMAIN:
        case OMNI_TRAP_IRQ_PREEMPT:
        case OMNI_TRAP_THERMAL_POWER:
        case OMNI_TRAP_RESERVED:
            return (uint8_t)OMNI_T4_AWAIT;
        case OMNI_SENTINEL_PROCEED:
            return (uint8_t)OMNI_T4_PROCEED;
        default:
            return (uint8_t)OMNI_T4_HALT;
    }
}

/* -----------------------------------------------------------------------------
 * Sub-Assembly 3.2: Freestanding Fixed-Copy Helpers & Canonical Initializer
 * -------------------------------------------------------------------------- */

static inline uint8_t omni_copy_cstr_fixed(char *dst, size_t cap, const char *src) {
    size_t i = 0U;
    size_t len = 0U;
    while (src != NULL && src[len] != '\0' && len < cap) {
        dst[len] = src[len];
        len += 1U;
    }
    for (i = len; i < cap; ++i) {
        dst[i] = '\0';
    }
    return (uint8_t)len;
}

static inline void omni_set_sentinel_entry(
    omnicode_sentinel_spec_t *dst,
    uint8_t byte_dec,
    uint8_t band,
    const char *symbol,
    const char *c_macro,
    uint8_t t4_state,
    bool recoverable
) {
    dst->byte_dec = byte_dec;
    dst->band = band;
    dst->t4_state = t4_state;
    dst->recoverable = recoverable;
    dst->symbol_len = omni_copy_cstr_fixed(dst->symbol, 24U, symbol);
    dst->c_macro_len = omni_copy_cstr_fixed(dst->c_macro, 32U, c_macro);
}

static inline void omni_sentinel_table_zero(omnicode_sentinel_table_t *out) {
    size_t i = 0U;
    size_t j = 0U;
    out->trits_per_tryte = 0U;
    out->radix_states = 0U;
    out->data_byte_min = 0U;
    out->data_byte_max = 0U;
    out->sentinel_byte_min = 0U;
    out->sentinel_byte_max = 0U;
    out->binary_bridge_trits = 0U;
    out->binary_bridge_states = 0U;
    for (i = 0U; i < OMNI_TRYTE5_BAND_COUNT; ++i) {
        out->bands[i].band = 0U;
        out->bands[i].byte_min = 0U;
        out->bands[i].byte_max = 0U;
        out->bands[i].slot_count = 0U;
    }
    for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {
        out->entries[i].byte_dec = 0U;
        out->entries[i].band = 0U;
        out->entries[i].t4_state = 0U;
        out->entries[i].recoverable = false;
        out->entries[i].symbol_len = 0U;
        out->entries[i].c_macro_len = 0U;
        for (j = 0U; j < 24U; ++j) {
            out->entries[i].symbol[j] = '\0';
        }
        for (j = 0U; j < 32U; ++j) {
            out->entries[i].c_macro[j] = '\0';
        }
    }
}

static inline void omni_sentinel_table_canonical(omnicode_sentinel_table_t *out) {
    omni_sentinel_table_zero(out);
    out->trits_per_tryte = (uint8_t)OMNI_TRYTE5_TRITS;
    out->radix_states = (uint16_t)OMNI_TRYTE5_RADIX;
    out->data_byte_min = (uint8_t)OMNI_TRYTE5_DATA_MIN;
    out->data_byte_max = (uint8_t)OMNI_TRYTE5_DATA_MAX;
    out->sentinel_byte_min = (uint8_t)OMNI_TRYTE5_SENTINEL_MIN;
    out->sentinel_byte_max = (uint8_t)OMNI_TRYTE5_SENTINEL_MAX;
    out->binary_bridge_trits = (uint8_t)OMNI_TRYTE5_BRIDGE_TRITS;
    out->binary_bridge_states = (uint16_t)OMNI_TRYTE5_BRIDGE_STATES;

    out->bands[0].band = (uint8_t)OMNI_BAND_T4_VERDICTS;
    out->bands[0].byte_min = 243U;
    out->bands[0].byte_max = 246U;
    out->bands[0].slot_count = 4U;

    out->bands[1].band = (uint8_t)OMNI_BAND_DOMAIN_ESCAPE;
    out->bands[1].byte_min = 247U;
    out->bands[1].byte_max = 247U;
    out->bands[1].slot_count = 1U;

    out->bands[2].band = (uint8_t)OMNI_BAND_HARDWARE_TRAPS;
    out->bands[2].byte_min = 248U;
    out->bands[2].byte_max = 254U;
    out->bands[2].slot_count = 7U;

    out->bands[3].band = (uint8_t)OMNI_BAND_NULL_ANCHOR;
    out->bands[3].byte_min = 255U;
    out->bands[3].byte_max = 255U;
    out->bands[3].slot_count = 1U;

    omni_set_sentinel_entry(&out->entries[0], 243U, (uint8_t)OMNI_BAND_T4_VERDICTS,
        "HALT", "OMNI_SENTINEL_HALT", (uint8_t)OMNI_T4_HALT, false);
    omni_set_sentinel_entry(&out->entries[1], 244U, (uint8_t)OMNI_BAND_T4_VERDICTS,
        "ROLLBACK", "OMNI_SENTINEL_ROLLBACK", (uint8_t)OMNI_T4_ROLLBACK, true);
    omni_set_sentinel_entry(&out->entries[2], 245U, (uint8_t)OMNI_BAND_T4_VERDICTS,
        "AWAIT", "OMNI_SENTINEL_AWAIT", (uint8_t)OMNI_T4_AWAIT, true);
    omni_set_sentinel_entry(&out->entries[3], 246U, (uint8_t)OMNI_BAND_T4_VERDICTS,
        "PROCEED", "OMNI_SENTINEL_PROCEED", (uint8_t)OMNI_T4_PROCEED, true);
    omni_set_sentinel_entry(&out->entries[4], 247U, (uint8_t)OMNI_BAND_DOMAIN_ESCAPE,
        "ESCAPE_DOMAIN", "OMNI_SENTINEL_ESCAPE_DOMAIN", (uint8_t)OMNI_T4_AWAIT, true);
    omni_set_sentinel_entry(&out->entries[5], 248U, (uint8_t)OMNI_BAND_HARDWARE_TRAPS,
        "TRAP_BUS", "OMNI_TRAP_BUS", (uint8_t)OMNI_T4_ROLLBACK, true);
    omni_set_sentinel_entry(&out->entries[6], 249U, (uint8_t)OMNI_BAND_HARDWARE_TRAPS,
        "TRAP_BOUNDS", "OMNI_TRAP_BOUNDS", (uint8_t)OMNI_T4_ROLLBACK, true);
    omni_set_sentinel_entry(&out->entries[7], 250U, (uint8_t)OMNI_BAND_HARDWARE_TRAPS,
        "TRAP_IRQ_PREEMPT", "OMNI_TRAP_IRQ_PREEMPT", (uint8_t)OMNI_T4_AWAIT, true);
    omni_set_sentinel_entry(&out->entries[8], 251U, (uint8_t)OMNI_BAND_HARDWARE_TRAPS,
        "TRAP_PARITY_CRC", "OMNI_TRAP_PARITY_CRC", (uint8_t)OMNI_T4_ROLLBACK, true);
    omni_set_sentinel_entry(&out->entries[9], 252U, (uint8_t)OMNI_BAND_HARDWARE_TRAPS,
        "TRAP_WATCHDOG", "OMNI_TRAP_WATCHDOG", (uint8_t)OMNI_T4_HALT, false);
    omni_set_sentinel_entry(&out->entries[10], 253U, (uint8_t)OMNI_BAND_HARDWARE_TRAPS,
        "TRAP_THERMAL_POWER", "OMNI_TRAP_THERMAL_POWER", (uint8_t)OMNI_T4_AWAIT, true);
    omni_set_sentinel_entry(&out->entries[11], 254U, (uint8_t)OMNI_BAND_HARDWARE_TRAPS,
        "TRAP_RESERVED", "OMNI_TRAP_RESERVED", (uint8_t)OMNI_T4_AWAIT, true);
    omni_set_sentinel_entry(&out->entries[12], 255U, (uint8_t)OMNI_BAND_NULL_ANCHOR,
        "TRIT_NULL_SENTINEL", "OMNI_SENTINEL_NULL", (uint8_t)OMNI_T4_HALT, false);
}

/*
================================================================================
BLOCK 4: AUDIT PROCEDURES BLOCK
( Compile-Time Tryte5 Disjointness, Sentinel Span & FaithNet 0xFF Proofs )
================================================================================
*/

OMNI_STATIC_ASSERT(
    OMNI_TRYTE5_DATA_MAX + 1U == OMNI_TRYTE5_SENTINEL_MIN,
    tryte5_disjoint_split,
    "Tryte5 payload range 0..242 must abut sentinel range 243..255 with zero gap"
);
OMNI_STATIC_ASSERT(
    (OMNI_TRYTE5_SENTINEL_MAX - OMNI_TRYTE5_SENTINEL_MIN + 1U) == OMNI_TRYTE5_SENTINEL_COUNT,
    tryte5_sentinel_span,
    "Sentinel plane 243..255 must occupy exactly 13 bytes"
);
OMNI_STATIC_ASSERT(
    OMNI_SENTINEL_NULL == 0xFFU,
    tryte5_faithnet_null_parity,
    "Sentinel 255 (0xFF) must match FaithNet TritNullSentinel exactly"
);

/*
================================================================================
BLOCK 5: CLOSING BLOCK
( Polyglot Guard Closure & Identity Macro )
================================================================================
*/

#define OMNI_SENTINELS_HEADER_ID "omnicode.track0.bedrock.sentinels.h"

#ifdef __cplusplus
}
#endif

#endif /* OMNICODE_TRACK0_BEDROCK_SENTINELS_H */
