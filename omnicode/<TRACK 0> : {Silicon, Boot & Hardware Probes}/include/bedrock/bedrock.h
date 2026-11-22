/*
================================================================================
BLOCK 1: METADATA BLOCK
( Demand-Driven, Re-Entrant Modular Orchestrator For Track 0 Bedrock Headers )
================================================================================
@project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
@file          include/bedrock/bedrock.h
@id            omnicode.track0.bedrock.orchestrator.h
@layer         Track 0 Layer 1 - Modular Split-Guard C/C++ Bedrock Orchestrator
@archetype     orchestrator_header | split_guard_reentrant_dispatcher
@version       0.1.3-dev
@coordinate    13% of Cycle 0 toward 1.0.0
@interface_rev Rev 5
@created       2026-11-21
@updated       2026-11-21
@author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
@repository    https://github.com/Novaking34/OmniCode_Framework
@system        OmniCode Track 0 Silicon & Hardware Foundation
@role          Selective Demand-Driven Dependency Routing & Capability Probing
@maturity      Leg 0 Pass 1 Polyglot C/C++ Split-Guard Orchestrator (ALLOC_ZERO_HEAP)
@chassis       zero-deps | C99/C11/C17/C23 + C++20/C++23 Freestanding
@seams         routes: bedrock/{sentinels,scan,registers} + future Leg 0 Pass 2
@invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
               2. Zero <stdio.h>, <stdlib.h>, or <string.h>; ALLOC_ZERO_HEAP.
               3. Split-Guard Law: core definitions guarded once; OMNI_BEDROCK_NEED_*
                  dispatcher stays re-entrant on every #include so callers import
                  strictly what they ask for without monolithic header collisions.
================================================================================
*/

/*
================================================================================
BLOCK 2: OPENING BLOCK
( Once-Guarded Core Capability Macros, Bitmasks & Coherence Probes )
================================================================================
*/

#ifndef OMNICODE_TRACK0_BEDROCK_H
#define OMNICODE_TRACK0_BEDROCK_H

/* Tier 1: Strictly freestanding ISO C headers (zero stdio/stdlib/malloc). */
#include <stddef.h>
#include <stdint.h>
#if !defined(__cplusplus)
#include <stdbool.h>
#endif

/**
 * @def OMNI_BEDROCK_AVAIL_CAPABILITIES
 * @brief Non-zero when optional Leg 0 Pass 2 capabilities header is present.
 * @note Builders: Lets Track 0 grow new limb folders safely without breaking
 *       existing C/C++ translation units while limbs are staged.
 * @note Systems: Uses standard `__has_include` directly rather than macro-wrapping
 *       `__has_include`, staying strict under `-Wall -Wextra -Wpedantic -Werror`.
 */
#if defined(__has_include)
#define OMNI_HAS_INCLUDE_SUPPORTED 1
#if __has_include("bedrock/capabilities/capabilities.h")
#define OMNI_BEDROCK_AVAIL_CAPABILITIES 1
#else
#define OMNI_BEDROCK_AVAIL_CAPABILITIES 0
#endif
#if __has_include("bedrock/landmarks/landmarks.h")
#define OMNI_BEDROCK_AVAIL_LANDMARKS 1
#else
#define OMNI_BEDROCK_AVAIL_LANDMARKS 0
#endif
#else
#define OMNI_HAS_INCLUDE_SUPPORTED 0
#define OMNI_BEDROCK_AVAIL_CAPABILITIES 0
#define OMNI_BEDROCK_AVAIL_LANDMARKS 0
#endif

#ifdef __cplusplus
extern "C" {
#endif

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

/* Cornerstone Fall-Down Branch & Linkage Hint Ladder */
#if defined(__GNUC__) || defined(__clang__)
#define OMNI_LIKELY(x) __builtin_expect(!!(x), 1)
#define OMNI_UNLIKELY(x) __builtin_expect(!!(x), 0)
#define OMNI_UNUSED __attribute__((unused))
#else
#define OMNI_LIKELY(x) (x)
#define OMNI_UNLIKELY(x) (x)
#define OMNI_UNUSED
#endif

/* Active Bedrock Limb Bitmask Plane */
#define OMNI_BEDROCK_BIT_SENTINELS       (1U << 0)
#define OMNI_BEDROCK_BIT_SCAN            (1U << 1)
#define OMNI_BEDROCK_BIT_REGISTERS       (1U << 2)
#define OMNI_BEDROCK_BIT_SENTINEL_READER (1U << 3)
#define OMNI_BEDROCK_BIT_REG_READER      (1U << 4)
#define OMNI_BEDROCK_BIT_CAPABILITIES    (1U << 5)
#define OMNI_BEDROCK_BIT_LANDMARKS       (1U << 6)

#define OMNI_BEDROCK_INTERFACE_REV       5U
#define OMNI_BEDROCK_HEADER_ID           "omnicode.track0.bedrock.orchestrator.h"

/**
 * @brief Verify transitive Bedrock DAG invariants for any computed limb bitmask.
 * @note Systems: Ensures readers never claim readiness without their underlying
 *       primitive layers (`sentinels`, `scan`, and `registers`).
 */
static inline bool omni_bedrock_mask_is_coherent(unsigned mask) {
    if ((mask & OMNI_BEDROCK_BIT_SCAN) != 0U &&
        (mask & OMNI_BEDROCK_BIT_SENTINELS) == 0U) {
        return false;
    }
    if ((mask & OMNI_BEDROCK_BIT_REGISTERS) != 0U &&
        (mask & OMNI_BEDROCK_BIT_SENTINELS) == 0U) {
        return false;
    }
    if ((mask & OMNI_BEDROCK_BIT_SENTINEL_READER) != 0U) {
        const unsigned need = OMNI_BEDROCK_BIT_SENTINELS | OMNI_BEDROCK_BIT_SCAN;
        if ((mask & need) != need) {
            return false;
        }
    }
    if ((mask & OMNI_BEDROCK_BIT_REG_READER) != 0U) {
        const unsigned need =
            OMNI_BEDROCK_BIT_SENTINELS | OMNI_BEDROCK_BIT_SCAN | OMNI_BEDROCK_BIT_REGISTERS;
        if ((mask & need) != need) {
            return false;
        }
    }
    return true;
}

#ifdef __cplusplus
}
#endif

#endif /* OMNICODE_TRACK0_BEDROCK_H */

/*
================================================================================
BLOCK 3: RE-ENTRANT UNGUARDED DEMAND-DRIVEN DEPENDENCY DISPATCHER
( Runs On Every #include "bedrock/bedrock.h" Outside extern "C" )
================================================================================
*/

/* Step 1: Expand aggregate limb demand macros before leaf routing. */
#if defined(OMNI_BEDROCK_NEED_ALL) && (OMNI_BEDROCK_NEED_ALL)
#ifndef OMNI_BEDROCK_NEED_READERS
#define OMNI_BEDROCK_NEED_READERS 1
#endif
#ifndef OMNI_BEDROCK_NEED_CAPABILITIES
#define OMNI_BEDROCK_NEED_CAPABILITIES 1
#endif
#ifndef OMNI_BEDROCK_NEED_LANDMARKS
#define OMNI_BEDROCK_NEED_LANDMARKS 1
#endif
#endif

#if defined(OMNI_BEDROCK_NEED_READERS) && (OMNI_BEDROCK_NEED_READERS)
#ifndef OMNI_BEDROCK_NEED_SENTINEL_READER
#define OMNI_BEDROCK_NEED_SENTINEL_READER 1
#endif
#ifndef OMNI_BEDROCK_NEED_REG_READER
#define OMNI_BEDROCK_NEED_REG_READER 1
#endif
#endif

/* Step 2: Transitive downward dependency closure across Bedrock DAG. */
#if defined(OMNI_BEDROCK_NEED_SENTINEL_READER) && (OMNI_BEDROCK_NEED_SENTINEL_READER)
#ifndef OMNI_BEDROCK_NEED_SENTINELS
#define OMNI_BEDROCK_NEED_SENTINELS 1
#endif
#ifndef OMNI_BEDROCK_NEED_SCAN
#define OMNI_BEDROCK_NEED_SCAN 1
#endif
#endif

#if defined(OMNI_BEDROCK_NEED_REG_READER) && (OMNI_BEDROCK_NEED_REG_READER)
#ifndef OMNI_BEDROCK_NEED_REGISTERS
#define OMNI_BEDROCK_NEED_REGISTERS 1
#endif
#ifndef OMNI_BEDROCK_NEED_SCAN
#define OMNI_BEDROCK_NEED_SCAN 1
#endif
#endif

#if defined(OMNI_BEDROCK_NEED_REGISTERS) && (OMNI_BEDROCK_NEED_REGISTERS)
#ifndef OMNI_BEDROCK_NEED_SENTINELS
#define OMNI_BEDROCK_NEED_SENTINELS 1
#endif
#endif

#if defined(OMNI_BEDROCK_NEED_SCAN) && (OMNI_BEDROCK_NEED_SCAN)
#ifndef OMNI_BEDROCK_NEED_SENTINELS
#define OMNI_BEDROCK_NEED_SENTINELS 1
#endif
#endif

/* Step 3: Route requested leaf headers (bottom-up DAG order). */
#if defined(OMNI_BEDROCK_NEED_SENTINELS) && (OMNI_BEDROCK_NEED_SENTINELS)
#include "bedrock/sentinels/sentinels.h"
#endif

#if defined(OMNI_BEDROCK_NEED_SCAN) && (OMNI_BEDROCK_NEED_SCAN)
#include "bedrock/scan.h"
#endif

#if defined(OMNI_BEDROCK_NEED_REGISTERS) && (OMNI_BEDROCK_NEED_REGISTERS)
#include "bedrock/registers/registers.h"
#endif

#if defined(OMNI_BEDROCK_NEED_SENTINEL_READER) && (OMNI_BEDROCK_NEED_SENTINEL_READER)
#include "bedrock/sentinels/reader.h"
#endif

#if defined(OMNI_BEDROCK_NEED_REG_READER) && (OMNI_BEDROCK_NEED_REG_READER)
#include "bedrock/registers/reader.h"
#endif

#if defined(OMNI_BEDROCK_NEED_CAPABILITIES) && (OMNI_BEDROCK_NEED_CAPABILITIES) && \
    OMNI_BEDROCK_AVAIL_CAPABILITIES
#include "bedrock/capabilities/capabilities.h"
#endif

#if defined(OMNI_BEDROCK_NEED_LANDMARKS) && (OMNI_BEDROCK_NEED_LANDMARKS) && \
    OMNI_BEDROCK_AVAIL_LANDMARKS
#include "bedrock/landmarks/landmarks.h"
#endif

/*
================================================================================
BLOCK 4: AUDIT PROCEDURES BLOCK
( Core Bitmask Invariants, Re-Entrant Active Mask & Preflight Telemetry )
================================================================================
*/

#ifndef OMNICODE_TRACK0_BEDROCK_AUDIT_ONCE
#define OMNICODE_TRACK0_BEDROCK_AUDIT_ONCE 1
OMNI_STATIC_ASSERT(
    (OMNI_BEDROCK_BIT_SENTINELS | OMNI_BEDROCK_BIT_SCAN |
     OMNI_BEDROCK_BIT_REGISTERS | OMNI_BEDROCK_BIT_SENTINEL_READER |
     OMNI_BEDROCK_BIT_REG_READER | OMNI_BEDROCK_BIT_CAPABILITIES |
     OMNI_BEDROCK_BIT_LANDMARKS) == 0x7FU,
    bedrock_bitmask_contiguous_7_bits,
    "Bedrock active limb bitmask must form 7 distinct orthogonal bits (0x7F)"
);
OMNI_STATIC_ASSERT(
    OMNI_BEDROCK_INTERFACE_REV == 5U,
    bedrock_rev5_pinned,
    "Track 0 Bedrock orchestrator must declare Rev 5 alignment"
);
#endif /* OMNICODE_TRACK0_BEDROCK_AUDIT_ONCE */

#ifdef OMNI_BEDROCK_HAS_SENTINELS
#undef OMNI_BEDROCK_HAS_SENTINELS
#endif
#ifdef OMNICODE_TRACK0_BEDROCK_SENTINELS_H
#define OMNI_BEDROCK_HAS_SENTINELS 1U
#else
#define OMNI_BEDROCK_HAS_SENTINELS 0U
#endif

#ifdef OMNI_BEDROCK_HAS_SCAN
#undef OMNI_BEDROCK_HAS_SCAN
#endif
#ifdef OMNICODE_TRACK0_BEDROCK_SCAN_H
#define OMNI_BEDROCK_HAS_SCAN 1U
#else
#define OMNI_BEDROCK_HAS_SCAN 0U
#endif

#ifdef OMNI_BEDROCK_HAS_REGISTERS
#undef OMNI_BEDROCK_HAS_REGISTERS
#endif
#ifdef OMNICODE_TRACK0_BEDROCK_REGISTERS_H
#define OMNI_BEDROCK_HAS_REGISTERS 1U
#else
#define OMNI_BEDROCK_HAS_REGISTERS 0U
#endif

#ifdef OMNI_BEDROCK_HAS_SENTINEL_READER
#undef OMNI_BEDROCK_HAS_SENTINEL_READER
#endif
#ifdef OMNICODE_TRACK0_BEDROCK_SENTINELS_READER_H
#define OMNI_BEDROCK_HAS_SENTINEL_READER 1U
#else
#define OMNI_BEDROCK_HAS_SENTINEL_READER 0U
#endif

#ifdef OMNI_BEDROCK_HAS_REG_READER
#undef OMNI_BEDROCK_HAS_REG_READER
#endif
#ifdef OMNICODE_TRACK0_BEDROCK_REGISTERS_READER_H
#define OMNI_BEDROCK_HAS_REG_READER 1U
#else
#define OMNI_BEDROCK_HAS_REG_READER 0U
#endif

#ifdef OMNI_BEDROCK_HAS_CAPABILITIES
#undef OMNI_BEDROCK_HAS_CAPABILITIES
#endif
#ifdef OMNICODE_TRACK0_BEDROCK_CAPABILITIES_H
#define OMNI_BEDROCK_HAS_CAPABILITIES 1U
#else
#define OMNI_BEDROCK_HAS_CAPABILITIES 0U
#endif

#ifdef OMNI_BEDROCK_HAS_LANDMARKS
#undef OMNI_BEDROCK_HAS_LANDMARKS
#endif
#ifdef OMNICODE_TRACK0_BEDROCK_LANDMARKS_H
#define OMNI_BEDROCK_HAS_LANDMARKS 1U
#else
#define OMNI_BEDROCK_HAS_LANDMARKS 0U
#endif

#ifdef OMNI_BEDROCK_ACTIVE_MASK
#undef OMNI_BEDROCK_ACTIVE_MASK
#endif
#define OMNI_BEDROCK_ACTIVE_MASK                                            \
    ((OMNI_BEDROCK_HAS_SENTINELS ? OMNI_BEDROCK_BIT_SENTINELS : 0U) |       \
     (OMNI_BEDROCK_HAS_SCAN ? OMNI_BEDROCK_BIT_SCAN : 0U) |                 \
     (OMNI_BEDROCK_HAS_REGISTERS ? OMNI_BEDROCK_BIT_REGISTERS : 0U) |       \
     (OMNI_BEDROCK_HAS_SENTINEL_READER ? OMNI_BEDROCK_BIT_SENTINEL_READER : 0U) | \
     (OMNI_BEDROCK_HAS_REG_READER ? OMNI_BEDROCK_BIT_REG_READER : 0U) |     \
     (OMNI_BEDROCK_HAS_CAPABILITIES ? OMNI_BEDROCK_BIT_CAPABILITIES : 0U) | \
     (OMNI_BEDROCK_HAS_LANDMARKS ? OMNI_BEDROCK_BIT_LANDMARKS : 0U))

#ifdef OMNI_BEDROCK_PREFLIGHT_OK
#undef OMNI_BEDROCK_PREFLIGHT_OK
#endif
#ifdef OMNICODE_TRACK0_BEDROCK_SCAN_H
#define OMNI_BEDROCK_PREFLIGHT_OK()                                         \
    (omni_bedrock_mask_is_coherent(OMNI_BEDROCK_ACTIVE_MASK) &&             \
     omni_scan_self_audit())
#else
#define OMNI_BEDROCK_PREFLIGHT_OK()                                         \
    omni_bedrock_mask_is_coherent(OMNI_BEDROCK_ACTIVE_MASK)
#endif

/*
================================================================================
BLOCK 5: CLOSING BLOCK
( Re-Entrant Bedrock Orchestrator Seal )
================================================================================
*/

#ifndef OMNICODE_TRACK0_BEDROCK_SEALED
#define OMNICODE_TRACK0_BEDROCK_SEALED 1U
#endif /* OMNICODE_TRACK0_BEDROCK_SEALED */
