/*
================================================================================
BLOCK 1: METADATA BLOCK
( Freestanding Polyglot C/C++ Umbrella Facade For Track 0 Dual Readers )
================================================================================
@project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
@file          include/bedrock/tablet_reader.h
@id            omnicode.track0.bedrock.tablet_reader.h
@layer         Track 0 Layer 1 - Polyglot C/C++ Dual-Format ABI Umbrella
@archetype     bedrock_header | zero_heap_dual_reader_facade
@version       0.1.3-dev
@coordinate    13% of Cycle 0 toward 1.0.0
@interface_rev Rev 5
@created       2026-11-21
@updated       2026-11-21
@author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
@repository    https://github.com/Novaking34/OmniCode_Framework
@system        OmniCode Track 0 Silicon & Hardware Foundation
@role          Umbrella Facade Re-Exporting scan, sentinels/reader & registers/reader
@maturity      Leg 0 Pass 1 Polyglot C/C++ Modular Header Umbrella (ALLOC_ZERO_HEAP)
@chassis       zero-deps | C99/C11/C17/C23 + C++20/C++23 Freestanding
@seams         includes: include/bedrock/{scan,sentinels/reader,registers/reader}.h
@invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
               2. Zero <stdio.h>, <stdlib.h>, or <string.h>; ALLOC_ZERO_HEAP.
               3. Preserves exact symbol compatibility with modular 1:1 split.
================================================================================
*/

#ifndef OMNICODE_TRACK0_BEDROCK_TABLET_READER_H
#define OMNICODE_TRACK0_BEDROCK_TABLET_READER_H

/*
================================================================================
BLOCK 2: OPENING BLOCK
( Delegate Through Modular Split-Guard Orchestrator bedrock.h )
================================================================================
*/

#ifndef OMNI_BEDROCK_NEED_READERS
#define OMNI_BEDROCK_NEED_READERS 1
#endif
#include "bedrock/bedrock.h"

#ifdef __cplusplus
extern "C" {
#endif

/*
================================================================================
BLOCK 3: BODY BLOCK
( Unified Umbrella Contract Note )
================================================================================
*/

/* All implementation symbols reside cleanly in their 1:1 Rust-mirrored
 * freestanding headers (`include/bedrock/scan.h`,
 * `include/bedrock/sentinels/reader.h`, and `include/bedrock/registers/reader.h`)
 * included above under C99..23 / C++20..23 with `-I include`.
 */

/*
================================================================================
BLOCK 4: AUDIT PROCEDURES BLOCK
( Compile-Time Cross-Header Size & Provenance Verification )
================================================================================
*/

OMNI_STATIC_ASSERT(
    sizeof(omnicode_regbank_t) == OMNI_REGBANK_SIZE_BYTES,
    tablet_reader_regbank_sizeof_check,
    "Umbrella RegBank struct size must match 208 bytes across split headers"
);

/*
================================================================================
BLOCK 5: CLOSING BLOCK
( Identity Macro & Umbrella Header Guard Closure )
================================================================================
*/

#define OMNI_TABLET_READER_HEADER_ID "omnicode.track0.bedrock.tablet_reader.h"

#ifdef __cplusplus
}
#endif

#endif /* OMNICODE_TRACK0_BEDROCK_TABLET_READER_H */
