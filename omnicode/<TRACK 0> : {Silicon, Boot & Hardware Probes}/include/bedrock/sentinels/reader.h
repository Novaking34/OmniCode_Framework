// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Dual .toml & .tablet Sentinels Reader                         | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          include/bedrock/sentinels/reader.h                                                               | || [M.1] FILE      ||
// || | @id            omnicode.track0.bedrock.sentinels.reader.h                                                       | || [M.2] IDENTITY  ||
// || | @layer         Track 0 Layer 1 - Polyglot C/C++ Dual Sentinels Parser                                           | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | zero_heap_dual_reader                                                           | || [M.2] KIND      ||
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
// || | @role          Parse Both sentinels.toml & sentinels.tablet Into C/C++ SentinelTable                            | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Dual Reader)                                  | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | ASM (masks) + C99/C11/C17/C23 + C++20/C++23 Freestanding                             | || [M.5] CHASSIS   ||
// || | @scale         O(N) single-pass TOML & .tablet scan across 4 bands & 13 sentinel slots                          | || [M.5] SCALE     ||
// || | @seams         mirrors: bedrock/sentinels/reader.rs | deps: scan.h, sentinels.h                                 | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100-col C/ASM active).              | || [M.6] INVAR 1   ||
// || |                2. Zero <stdio.h>/<stdlib.h>/<string.h>; ALLOC_ZERO_HEAP; OMNI_NULL pointer guards.              | || [M.6] INVAR 2   ||
// || |                3. Produces byte-identical SentinelTable across .toml, .tablet & canonical ABI.                  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Isaiah 30:8                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "Now go, write it before them in a table, and note it in a book, that it may be for the time to come..."    : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Proverbs 16:17                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "The highway of the upright is to depart from evil. He who keeps his way preserves his soul." [C69.90]      : || [Z:-1] LIGHT    ||
// ||   : @principle     Dual TOML and tablet sentinel readers enforce one unyielding truth                             : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:ed1b0bb7fdd7b93a29795d49:e0f3e91d2dae24599cd86a023c89f762155b304f1d66c7d8      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Reads both the sentinels text config (.toml) and walled stone diagram (.tablet)      : || [Z:-1] HUMAN    ||
// ||   :     and proves they describe the exact same 13 fault/control signals before silicon boots.                    : || [Z:-1] HUMAN2   ||
// ||   :   For Systems Programmers & Architects: Zero-heap passive parsers share bitmasks, extracted flush cogs,       : || [Z:-1] ENGINE   ||
// ||   :     W^X shebang/wall halts, OMNI_NULL pointer checks, and full Rust-parity invariant validation.              : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Masks, Dependencies & Trace POD Surface            || [Z:+1] OPENING  ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Header Guard & Polyglot Macro Fallbacks | Z=0 MACHINE SURFACE ]----------------------------------------+ || [O.1] Z=0 BOX   ||
// || | Safe whether included standalone or via bedrock.h; __ASSEMBLER__ exposes parser masks cleanly.                  | || [O.1] INTENT    ||
#ifndef OMNICODE_TRACK0_BEDROCK_SENTINELS_READER_H                                                                   // | || [O.1] GUARD     ||
#define OMNICODE_TRACK0_BEDROCK_SENTINELS_READER_H                                                                   // | || [O.1] DEFINE    ||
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
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Intake Dependencies, Zero-Libc Firewall & Leaf Anchors | Z=0 FIREWALL ]--------------------------------+ || [O.2] Z=0 BOX   ||
// || | Tier 1/2 External: NONE (0 stdio/stdlib/string/malloc); Tier 3: scan.h + sentinels.h (C/C++ mode only).         | || [O.2] FIREWALL  ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.2] C_GUARD   ||
#include "bedrock/scan.h"                                                                                            // | || [O.2] TIER3_SCN ||
#include "bedrock/sentinels/sentinels.h"                                                                             // | || [O.2] TIER3_SNT ||
#ifdef __cplusplus                                                                                                   // | || [O.2] CPP_OPEN  ||
extern "C" {                                                                                                         // | || [O.2] EXTERN_C  ||
#endif                                                                                                               // | || [O.2] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] END_C     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Parser Completeness Masks & TOML Section State Constants | Z=0 BOUNDS ]--------------------------------+ || [O.3] Z=0 BOX   ||
// || | Bitmask pins verify all 4 band fields and all 7 sentinel entry fields arrived cleanly before flush.             | || [O.3] BOUNDS    ||
/** @brief Bitmask proving all 4 [[bands]] fields (id, byte_min, byte_max, slot_count) arrived. */                   // | || [O.3] DOC_BMSK  ||
#define OMNI_SENT_BAND_FIELD_MASK OMNI_U_CONST(0x0F)                                                                 // | || [O.3] BMSK      ||
/** @brief Bitmask proving all 7 [[sentinels]] fields arrived cleanly before flush. */                               // | || [O.3] DOC_EMSK  ||
#define OMNI_SENT_ENTRY_FIELD_MASK OMNI_U_CONST(0x7F)                                                                // | || [O.3] EMSK      ||
/** @brief TOML section state when scanning outside [tryte5], [[bands]], and [[sentinels]]. */                       // | || [O.3] DOC_SO    ||
#define OMNI_SENT_TOML_SEC_OTHER 0                                                                                   // | || [O.3] SEC_OTHER ||
/** @brief TOML section state while scanning [tryte5] radix bounds. */                                               // | || [O.3] DOC_ST    ||
#define OMNI_SENT_TOML_SEC_TRYTE5 1                                                                                  // | || [O.3] SEC_TRYT5 ||
/** @brief TOML section state while accumulating one [[bands]] record. */                                            // | || [O.3] DOC_SB    ||
#define OMNI_SENT_TOML_SEC_BANDS 2                                                                                   // | || [O.3] SEC_BANDS ||
/** @brief TOML section state while accumulating one [[sentinels]] record. */                                        // | || [O.3] DOC_SS    ||
#define OMNI_SENT_TOML_SEC_SENTINELS 3                                                                               // | || [O.3] SEC_SENTS ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: Read-Provenance Trace POD & Zero-Init Helper | Z=0 SURFACE ]-------------------------------------------+ || [O.4] Z=0 BOX   ||
// || | C/C++ trace structs guarded cleanly by !__ASSEMBLER__ through C.3 closure.                                      | || [O.4] SURFACE   ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4] C_GUARD   ||
/** @brief Zero-heap trace storing source spans for Tryte5, 4 bands & 13 sentinels. */                               // | || [O.4] DOC_TRC   ||
struct omnicode_sentinel_trace {                                                                                     // | || [O.4] ST_TRC    ||
  uint8_t format;                                                                                                    // | || [O.4] TRC_FMT   ||
  uint16_t lines_scanned;                                                                                            // | || [O.4] TRC_LINES ||
  omnicode_source_origin_t header_origin;                                                                            // | || [O.4] TRC_HDR   ||
  omnicode_source_origin_t band_origins[OMNI_TRYTE5_BAND_COUNT];                                                     // | || [O.4] TRC_BNDS  ||
  omnicode_source_origin_t entry_origins[OMNI_TRYTE5_SENTINEL_COUNT];                                                // | || [O.4] TRC_ENTS  ||
};                                                                                                                   // | || [O.4] TRC_END   ||
typedef struct omnicode_sentinel_trace omnicode_sentinel_trace_t;                                                    // | || [O.4] TD_TRC    ||
/** @brief Zero-initializes a sentinel provenance trace stamped with source fmt. */                                  // | || [O.4] DOC_TZERO ||
static inline void omni_sentinel_trace_zero(                                                                         // | || [O.4] FN_TZ1    ||
    omnicode_sentinel_trace_t *t, uint8_t fmt) OMNI_NOEXCEPT {                                                       // | || [O.4] FN_TZ2    ||
  size_t i = 0U;                                                                                                     // | || [O.4] TZ_I      ||
  if (t == OMNI_NULL) {                                                                                              // | || [O.4] TZ_NULL   ||
    return;                                                                                                          // | || [O.4] TZ_RET    ||
  }                                                                                                                  // | || [O.4] TZ_ENDN   ||
  t->format = fmt;                                                                                                   // | || [O.4] TZ_FMT    ||
  t->lines_scanned = 0U;                                                                                             // | || [O.4] TZ_LINES  ||
  t->header_origin = omni_origin_empty(fmt);                                                                         // | || [O.4] TZ_HDR    ||
  for (i = 0U; i < OMNI_TRYTE5_BAND_COUNT; ++i) {                                                                    // | || [O.4] TZ_BLP    ||
    t->band_origins[i] = omni_origin_empty(fmt);                                                                     // | || [O.4] TZ_BND    ||
  }                                                                                                                  // | || [O.4] TZ_BEND   ||
  for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                                // | || [O.4] TZ_ELP    ||
    t->entry_origins[i] = omni_origin_empty(fmt);                                                                    // | || [O.4] TZ_ENT    ||
  }                                                                                                                  // | || [O.4] TZ_EEND   ||
}                                                                                                                    // | || [O.4] END_TZERO ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Treats both sentinels.toml and sentinels.tablet as two independent witnesses that      : || [O.5] HUMAN     ||
// ||   :   must spell the exact same 13 fault codes and 0xFF anchor without missing a single field.                    : || [O.5] HUMAN2    ||
// ||   : For Systems Programmers & Architects: Completeness masks (0x0F / 0x7F), W^X vault scanning, and line          : || [O.5] ENGINE    ||
// ||   :   provenance traces verify TOML == Tablet == canonical SentinelTable with zero dynamic heap memory.           : || [O.5] ENGINE2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.6] PROMISE1  ||
// ||   : @intake_posture polyglot=true|extern_c=true|asm_safe=true                                                     : || [O.6] PROMISE2  ||
// ||   : Dependencies, field masks, and trace PODs anchored cleanly; yielding custody to Block 3 dual parsers.         : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [EXEC] SYNTYNE | BODY --> AUDIT | Decoders, Dual Readers & Comparators                        || [Z:+1] BODY     ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Body Map | Z=0 COGS ]-------------------------------------------------------------------------+ || [B.0] Z=0 BOX   ||
// || | B.1 Verdict/Band Decoders & Flush Cogs | B.2 TOML Reader | B.3 .tablet Reader | B.4 Bitwise Eq | B.5 Handoff    | || [B.0] MAP       ||
// || | @body_contract archetype=operational|zero_heap=true|omni_null=true|no_leak=true                                 | || [B.0] CONTRACT  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: {Square} Verdict/Band Decoders, Table Validation & Flush Helpers | Z=0 COGS ]--------------------------+ || [B.1] Z=0 BOX   ||
// || | Parses T4 verdict strings, band names, delegates validation, and flushes TOML records cleanly.                  | || [B.1] ROLE      ||
/** @brief Parses T4 verdict token string ("NULL:HALT".."+1:PROCEED") into enum byte cleanly. */                     // | || [B.1] DOC_T4P   ||
OMNI_NODISCARD static inline bool omni_parse_t4_token(omni_slice_t s, uint8_t *out) OMNI_NOEXCEPT {                  // | || [B.1] FN_T4P    ||
  if (out == OMNI_NULL) {                                                                                            // | || [B.1] T4_NULL   ||
    return false;                                                                                                    // | || [B.1] T4_RET0   ||
  }                                                                                                                  // | || [B.1] T4_ENDN   ||
  s = omni_slice_trim(s);                                                                                            // | || [B.1] T4_TRIM   ||
  if (omni_slice_eq(s, "NULL:HALT")) {                                                                               // | || [B.1] T4_HALT   ||
    *out = (uint8_t)OMNI_T4_HALT;                                                                                    // | || [B.1] T4_SETH   ||
    return true;                                                                                                     // | || [B.1] T4_RETH   ||
  }                                                                                                                  // | || [B.1] T4_ENDH   ||
  if (omni_slice_eq(s, "-1:ROLLBACK")) {                                                                             // | || [B.1] T4_ROLL   ||
    *out = (uint8_t)OMNI_T4_ROLLBACK;                                                                                // | || [B.1] T4_SETR   ||
    return true;                                                                                                     // | || [B.1] T4_RETR   ||
  }                                                                                                                  // | || [B.1] T4_ENDR   ||
  if (omni_slice_eq(s, "0:AWAIT")) {                                                                                 // | || [B.1] T4_AWAIT  ||
    *out = (uint8_t)OMNI_T4_AWAIT;                                                                                   // | || [B.1] T4_SETA   ||
    return true;                                                                                                     // | || [B.1] T4_RETA   ||
  }                                                                                                                  // | || [B.1] T4_ENDA   ||
  if (omni_slice_eq(s, "+1:PROCEED")) {                                                                              // | || [B.1] T4_PROC   ||
    *out = (uint8_t)OMNI_T4_PROCEED;                                                                                 // | || [B.1] T4_SETP   ||
    return true;                                                                                                     // | || [B.1] T4_RETP   ||
  }                                                                                                                  // | || [B.1] T4_ENDP   ||
  return false;                                                                                                      // | || [B.1] T4_BAD    ||
}                                                                                                                    // | || [B.1] END_T4P   ||
/** @brief Parses schema sentinel sub-band identifier string into enum byte cleanly. */                              // | || [B.1] DOC_BID   ||
OMNI_NODISCARD static inline bool omni_parse_band_id(omni_slice_t s, uint8_t *out) OMNI_NOEXCEPT {                   // | || [B.1] FN_BID    ||
  if (out == OMNI_NULL) {                                                                                            // | || [B.1] BID_NULL  ||
    return false;                                                                                                    // | || [B.1] BID_RET0  ||
  }                                                                                                                  // | || [B.1] BID_ENDN  ||
  s = omni_slice_trim(s);                                                                                            // | || [B.1] BID_TRIM  ||
  if (omni_slice_eq(s, "t4_verdicts")) {                                                                             // | || [B.1] BID_T4    ||
    *out = (uint8_t)OMNI_BAND_T4_VERDICTS;                                                                           // | || [B.1] BID_ST4   ||
    return true;                                                                                                     // | || [B.1] BID_RT4   ||
  }                                                                                                                  // | || [B.1] BID_ET4   ||
  if (omni_slice_eq(s, "domain_escape")) {                                                                           // | || [B.1] BID_ESC   ||
    *out = (uint8_t)OMNI_BAND_DOMAIN_ESCAPE;                                                                         // | || [B.1] BID_SESC  ||
    return true;                                                                                                     // | || [B.1] BID_RESC  ||
  }                                                                                                                  // | || [B.1] BID_EESC  ||
  if (omni_slice_eq(s, "hardware_traps")) {                                                                          // | || [B.1] BID_TRP   ||
    *out = (uint8_t)OMNI_BAND_HARDWARE_TRAPS;                                                                        // | || [B.1] BID_STRP  ||
    return true;                                                                                                     // | || [B.1] BID_RTRP  ||
  }                                                                                                                  // | || [B.1] BID_ETRP  ||
  if (omni_slice_eq(s, "null_anchor")) {                                                                             // | || [B.1] BID_NUL   ||
    *out = (uint8_t)OMNI_BAND_NULL_ANCHOR;                                                                           // | || [B.1] BID_SNUL  ||
    return true;                                                                                                     // | || [B.1] BID_RNUL  ||
  }                                                                                                                  // | || [B.1] BID_ENUL  ||
  return false;                                                                                                      // | || [B.1] BID_BAD   ||
}                                                                                                                    // | || [B.1] END_BID   ||
/** @brief Delegates full SentinelTable invariant validation cleanly to sentinels.h. */                              // | || [B.1] DOC_VALC  ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_validate_sentinel_table_c(                               // | || [B.1] FN_VALC   ||
    const omnicode_sentinel_table_t *t) OMNI_NOEXCEPT {                                                              // | || [B.1] VLC_P1    ||
  return omni_sentinel_table_is_valid(t) ? OMNI_SCAN_OK : OMNI_SCAN_ERR_PARITY;                                      // | || [B.1] VLC_RET   ||
}                                                                                                                    // | || [B.1] END_VALC  ||
/** @brief Flushes one completed [[bands]] accumulator into table and trace cleanly. */                              // | || [B.1] DOC_FLB   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_sent_flush_band(                                         // | || [B.1] FN_FLB    ||
    const omnicode_sentinel_band_spec_t *bcur,                                                                       // | || [B.1] FLB_P1    ||
    uint8_t bmask,                                                                                                   // | || [B.1] FLB_P2    ||
    omnicode_source_origin_t borig,                                                                                  // | || [B.1] FLB_P3    ||
    bool bands_seen[OMNI_TRYTE5_BAND_COUNT],                                                                         // | || [B.1] FLB_P4    ||
    omnicode_sentinel_table_t *out,                                                                                  // | || [B.1] FLB_P5    ||
    omnicode_sentinel_trace_t *trace) OMNI_NOEXCEPT {                                                                // | || [B.1] FLB_P6    ||
  if (bcur == OMNI_NULL || bands_seen == OMNI_NULL || out == OMNI_NULL || trace == OMNI_NULL) {                      // | || [B.1] FLB_NULL  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.1] FLB_RET0  ||
  }                                                                                                                  // | || [B.1] FLB_ENDN  ||
  if (bmask != (uint8_t)OMNI_SENT_BAND_FIELD_MASK ||                                                                 // | || [B.1] FLB_CHK1  ||
      bcur->band >= OMNI_TRYTE5_BAND_COUNT ||                                                                        // | || [B.1] FLB_CHK2  ||
      bands_seen[bcur->band]) {                                                                                      // | || [B.1] FLB_CHK3  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.1] FLB_ERR   ||
  }                                                                                                                  // | || [B.1] FLB_E1    ||
  bands_seen[bcur->band] = true;                                                                                     // | || [B.1] FLB_MARK  ||
  out->bands[bcur->band] = *bcur;                                                                                    // | || [B.1] FLB_COPY  ||
  trace->band_origins[bcur->band] = borig;                                                                           // | || [B.1] FLB_ORIG  ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.1] FLB_OK    ||
}                                                                                                                    // | || [B.1] END_FLB   ||
/** @brief Flushes one completed [[sentinels]] accumulator into table and trace cleanly. */                          // | || [B.1] DOC_FLE   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_sent_flush_entry(                                        // | || [B.1] FN_FLE    ||
    const omnicode_sentinel_spec_t *scur,                                                                            // | || [B.1] FLE_P1    ||
    uint8_t smask,                                                                                                   // | || [B.1] FLE_P2    ||
    uint8_t shex,                                                                                                    // | || [B.1] FLE_P3    ||
    omnicode_source_origin_t sorig,                                                                                  // | || [B.1] FLE_P4    ||
    bool sents_seen[OMNI_TRYTE5_SENTINEL_COUNT],                                                                     // | || [B.1] FLE_P5    ||
    omnicode_sentinel_table_t *out,                                                                                  // | || [B.1] FLE_P6    ||
    omnicode_sentinel_trace_t *trace) OMNI_NOEXCEPT {                                                                // | || [B.1] FLE_P7    ||
  size_t slot = 0U;                                                                                                  // | || [B.1] FLE_SLOT  ||
  if (scur == OMNI_NULL || sents_seen == OMNI_NULL || out == OMNI_NULL || trace == OMNI_NULL) {                      // | || [B.1] FLE_NULL  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.1] FLE_RET0  ||
  }                                                                                                                  // | || [B.1] FLE_ENDN  ||
  if (smask != (uint8_t)OMNI_SENT_ENTRY_FIELD_MASK || scur->byte_dec != shex ||                                      // | || [B.1] FLE_CHK1  ||
      scur->byte_dec < (uint8_t)OMNI_TRYTE5_SENTINEL_MIN) {                                                          // | || [B.1] FLE_CHK2  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.1] FLE_ERR1  ||
  }                                                                                                                  // | || [B.1] FLE_E1    ||
  slot = (size_t)(scur->byte_dec - (uint8_t)OMNI_TRYTE5_SENTINEL_MIN);                                               // | || [B.1] FLE_SIDX  ||
  if (slot >= OMNI_TRYTE5_SENTINEL_COUNT || sents_seen[slot]) {                                                      // | || [B.1] FLE_CHK3  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.1] FLE_ERR2  ||
  }                                                                                                                  // | || [B.1] FLE_E2    ||
  sents_seen[slot] = true;                                                                                           // | || [B.1] FLE_MARK  ||
  out->entries[slot] = *scur;                                                                                        // | || [B.1] FLE_COPY  ||
  trace->entry_origins[slot] = sorig;                                                                                // | || [B.1] FLE_ORIG  ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.1] FLE_OK    ||
}                                                                                                                    // | || [B.1] END_FLE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: {Square} Single-Pass sentinels.toml Reader | Z=0 COGS ]------------------------------------------------+ || [B.2] Z=0 BOX   ||
// || | Scans [tryte5], 4 [[bands]], and 13 [[sentinels]] blocks with trace spans and zero heap memory.                 | || [B.2] ROLE      ||
/** @brief Parses sentinels.toml into out and optional trace_out with zero heap allocation. */                       // | || [B.2] DOC_TOMLT ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_sentinels_toml_with_trace(                         // | || [B.2] FN_TOMLT  ||
    const char *buf,                                                                                                 // | || [B.2] TM_P1     ||
    size_t len,                                                                                                      // | || [B.2] TM_P2     ||
    omnicode_sentinel_table_t *out,                                                                                  // | || [B.2] TM_P3     ||
    omnicode_sentinel_trace_t *trace_out) OMNI_NOEXCEPT {                                                            // | || [B.2] TM_P4     ||
  size_t cursor = 0U;                                                                                                // | || [B.2] TM_CUR    ||
  size_t line_no = 0U;                                                                                               // | || [B.2] TM_LNO    ||
  omni_slice_t line;                                                                                                 // | || [B.2] TM_LINE   ||
  int sec = OMNI_SENT_TOML_SEC_OTHER;                                                                                // | || [B.2] TM_SEC    ||
  bool band_open = false;                                                                                            // | || [B.2] TM_BOPEN  ||
  bool sent_open = false;                                                                                            // | || [B.2] TM_SOPEN  ||
  bool bands_seen[OMNI_TRYTE5_BAND_COUNT] = {false, false, false, false};                                            // | || [B.2] TM_BSEEN  ||
  bool sents_seen[OMNI_TRYTE5_SENTINEL_COUNT] = {false};                                                             // | || [B.2] TM_SSEEN  ||
  omnicode_sentinel_band_spec_t bcur = {0U, 0U, 0U, 0U};                                                             // | || [B.2] TM_BCUR   ||
  uint8_t bmask = 0U;                                                                                                // | || [B.2] TM_BMASK  ||
  omnicode_sentinel_spec_t scur;                                                                                     // | || [B.2] TM_SCUR   ||
  uint8_t smask = 0U;                                                                                                // | || [B.2] TM_SMASK  ||
  uint8_t shex = 0U;                                                                                                 // | || [B.2] TM_SHEX   ||
  omnicode_sentinel_trace_t trace;                                                                                   // | || [B.2] TM_TRACE  ||
  omnicode_source_origin_t borig = omni_origin_empty((uint8_t)OMNI_FMT_TOML);                                        // | || [B.2] TM_BORIG  ||
  omnicode_source_origin_t sorig = omni_origin_empty((uint8_t)OMNI_FMT_TOML);                                        // | || [B.2] TM_SORIG  ||
  enum omnicode_scan_status vst;                                                                                     // | || [B.2] TM_VST    ||
  size_t i = 0U;                                                                                                     // | || [B.2] TM_I      ||
  if (!omni_validate_ascii_span(buf, len) || out == OMNI_NULL) {                                                     // | || [B.2] TM_NULL   ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.2] TM_RET0   ||
  }                                                                                                                  // | || [B.2] TM_ENDN   ||
  omni_sentinel_table_zero(out);                                                                                     // | || [B.2] TM_ZOUT   ||
  omni_sentinel_trace_zero(&trace, (uint8_t)OMNI_FMT_TOML);                                                          // | || [B.2] TM_ZTRC   ||
  trace.header_origin.zone = (uint8_t)OMNI_ZONE_TOML_SECTION;                                                        // | || [B.2] TM_HZONE  ||
  omni_set_sentinel_entry(&scur, 0U, 0U, OMNI_NULL, OMNI_NULL, 0U, false);                                           // | || [B.2] TM_ZSCUR  ||
  while (omni_next_line(buf, len, &cursor, &line)) {                                                                 // | || [B.2] TM_LOOP   ||
    omni_slice_t k;                                                                                                  // | || [B.2] TM_KEY    ||
    omni_slice_t v;                                                                                                  // | || [B.2] TM_VAL    ||
    omni_slice_t uq;                                                                                                 // | || [B.2] TM_UQ     ||
    line_no += 1U;                                                                                                   // | || [B.2] TM_LINC   ||
    trace.lines_scanned = (line_no > 65535U) ? 65535U : (uint16_t)line_no;                                           // | || [B.2] TM_LSCAN  ||
    line = omni_strip_toml_comment(line);                                                                            // | || [B.2] TM_STRIP  ||
    if (line.len == 0U) {                                                                                            // | || [B.2] TM_EMP    ||
      continue;                                                                                                      // | || [B.2] TM_CONT1  ||
    }                                                                                                                // | || [B.2] TM_EEMP   ||
    if (line.ptr[0] == '[' && line.ptr[line.len - 1U] == ']') {                                                      // | || [B.2] TM_HDR    ||
      if (band_open) {                                                                                               // | || [B.2] TM_BF1    ||
        if (omni_sent_flush_band(&bcur, bmask, borig, bands_seen, out, &trace) !=                                    // | || [B.2] TM_BF1C1  ||
            OMNI_SCAN_OK) {                                                                                          // | || [B.2] TM_BF1C2  ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.2] TM_BF1R   ||
        }                                                                                                            // | || [B.2] TM_BF1E   ||
        band_open = false;                                                                                           // | || [B.2] TM_BF1CL  ||
      }                                                                                                              // | || [B.2] TM_EBF1   ||
      if (sent_open) {                                                                                               // | || [B.2] TM_SF1    ||
        if (omni_sent_flush_entry(&scur, smask, shex, sorig, sents_seen, out, &trace) !=                             // | || [B.2] TM_SF1C1  ||
            OMNI_SCAN_OK) {                                                                                          // | || [B.2] TM_SF1C2  ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.2] TM_SF1R   ||
        }                                                                                                            // | || [B.2] TM_SF1E   ||
        sent_open = false;                                                                                           // | || [B.2] TM_SF1CL  ||
      }                                                                                                              // | || [B.2] TM_ESF1   ||
      if (omni_slice_eq(line, "[tryte5]")) {                                                                         // | || [B.2] TM_ST5    ||
        sec = OMNI_SENT_TOML_SEC_TRYTE5;                                                                             // | || [B.2] TM_SET5   ||
        trace.header_origin = omni_origin_toml(line_no, line_no);                                                    // | || [B.2] TM_OR5    ||
      } else if (omni_slice_eq(line, "[[bands]]")) {                                                                 // | || [B.2] TM_SBN    ||
        sec = OMNI_SENT_TOML_SEC_BANDS;                                                                              // | || [B.2] TM_SEBN   ||
        band_open = true;                                                                                            // | || [B.2] TM_BOP    ||
        bmask = 0U;                                                                                                  // | || [B.2] TM_BMSK0  ||
        borig = omni_origin_toml(line_no, line_no);                                                                  // | || [B.2] TM_BOR    ||
      } else if (omni_slice_eq(line, "[[sentinels]]")) {                                                             // | || [B.2] TM_SSN    ||
        sec = OMNI_SENT_TOML_SEC_SENTINELS;                                                                          // | || [B.2] TM_SESN   ||
        sent_open = true;                                                                                            // | || [B.2] TM_SOP    ||
        smask = 0U;                                                                                                  // | || [B.2] TM_SMSK0  ||
        shex = 0U;                                                                                                   // | || [B.2] TM_SHEX0  ||
        sorig = omni_origin_toml(line_no, line_no);                                                                  // | || [B.2] TM_SOR    ||
        omni_set_sentinel_entry(&scur, 0U, 0U, OMNI_NULL, OMNI_NULL, 0U, false);                                     // | || [B.2] TM_SCRST  ||
      } else {                                                                                                       // | || [B.2] TM_SOTH   ||
        sec = OMNI_SENT_TOML_SEC_OTHER;                                                                              // | || [B.2] TM_SEOT   ||
      }                                                                                                              // | || [B.2] TM_EHDR   ||
      continue;                                                                                                      // | || [B.2] TM_CONT2  ||
    }                                                                                                                // | || [B.2] TM_EHDIF  ||
    if (!omni_split_once_char(line, '=', &k, &v)) {                                                                  // | || [B.2] TM_KVSP   ||
      continue;                                                                                                      // | || [B.2] TM_CONT3  ||
    }                                                                                                                // | || [B.2] TM_EKV    ||
    k = omni_slice_trim(k);                                                                                          // | || [B.2] TM_KTRM   ||
    v = omni_slice_trim(v);                                                                                          // | || [B.2] TM_VTRM   ||
    if (sec == OMNI_SENT_TOML_SEC_TRYTE5) {                                                                          // | || [B.2] TM_C1     ||
      omni_origin_record_line(&trace.header_origin, line_no);                                                        // | || [B.2] TM_C1REC  ||
      if (omni_slice_eq(k, "trits_per_tryte") &&                                                                     // | || [B.2] TM_T1A    ||
          !omni_parse_u8_slice(v, &out->trits_per_tryte)) {                                                          // | || [B.2] TM_T1B    ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_T1R    ||
      } else if (omni_slice_eq(k, "radix_states") &&                                                                 // | || [B.2] TM_T2A    ||
                 !omni_parse_u16_slice(v, &out->radix_states)) {                                                     // | || [B.2] TM_T2B    ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_T2R    ||
      } else if (omni_slice_eq(k, "data_byte_min") &&                                                                // | || [B.2] TM_T3A    ||
                 !omni_parse_u8_slice(v, &out->data_byte_min)) {                                                     // | || [B.2] TM_T3B    ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_T3R    ||
      } else if (omni_slice_eq(k, "data_byte_max") &&                                                                // | || [B.2] TM_T4A    ||
                 !omni_parse_u8_slice(v, &out->data_byte_max)) {                                                     // | || [B.2] TM_T4B    ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_T4R    ||
      } else if (omni_slice_eq(k, "sentinel_byte_min") &&                                                            // | || [B.2] TM_T5A    ||
                 !omni_parse_u8_slice(v, &out->sentinel_byte_min)) {                                                 // | || [B.2] TM_T5B    ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_T5R    ||
      } else if (omni_slice_eq(k, "sentinel_byte_max") &&                                                            // | || [B.2] TM_T6A    ||
                 !omni_parse_u8_slice(v, &out->sentinel_byte_max)) {                                                 // | || [B.2] TM_T6B    ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_T6R    ||
      } else if (omni_slice_eq(k, "binary_bridge_trits_per_byte") &&                                                 // | || [B.2] TM_T7A    ||
                 !omni_parse_u8_slice(v, &out->binary_bridge_trits)) {                                               // | || [B.2] TM_T7B    ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_T7R    ||
      } else if (omni_slice_eq(k, "binary_bridge_states") &&                                                         // | || [B.2] TM_T8A    ||
                 !omni_parse_u16_slice(v, &out->binary_bridge_states)) {                                             // | || [B.2] TM_T8B    ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_T8R    ||
      }                                                                                                              // | || [B.2] TM_EC1K   ||
    } else if (sec == OMNI_SENT_TOML_SEC_BANDS) {                                                                    // | || [B.2] TM_C2     ||
      omni_origin_record_line(&borig, line_no);                                                                      // | || [B.2] TM_C2REC  ||
      if (omni_slice_eq(k, "id")) {                                                                                  // | || [B.2] TM_B1     ||
        if (!omni_unquote_toml(v, &uq) || !omni_parse_band_id(uq, &bcur.band)) {                                     // | || [B.2] TM_B1C    ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.2] TM_B1R    ||
        }                                                                                                            // | || [B.2] TM_B1E    ||
        bmask |= 0x01U;                                                                                              // | || [B.2] TM_B1M    ||
      } else if (omni_slice_eq(k, "byte_min")) {                                                                     // | || [B.2] TM_B2     ||
        if (!omni_parse_u8_slice(v, &bcur.byte_min)) {                                                               // | || [B.2] TM_B2C    ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.2] TM_B2R    ||
        }                                                                                                            // | || [B.2] TM_B2E    ||
        bmask |= 0x02U;                                                                                              // | || [B.2] TM_B2M    ||
      } else if (omni_slice_eq(k, "byte_max")) {                                                                     // | || [B.2] TM_B3     ||
        if (!omni_parse_u8_slice(v, &bcur.byte_max)) {                                                               // | || [B.2] TM_B3C    ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.2] TM_B3R    ||
        }                                                                                                            // | || [B.2] TM_B3E    ||
        bmask |= 0x04U;                                                                                              // | || [B.2] TM_B3M    ||
      } else if (omni_slice_eq(k, "slot_count")) {                                                                   // | || [B.2] TM_B4     ||
        if (!omni_parse_u8_slice(v, &bcur.slot_count)) {                                                             // | || [B.2] TM_B4C    ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.2] TM_B4R    ||
        }                                                                                                            // | || [B.2] TM_B4E    ||
        bmask |= 0x08U;                                                                                              // | || [B.2] TM_B4M    ||
      }                                                                                                              // | || [B.2] TM_EC2K   ||
    } else if (sec == OMNI_SENT_TOML_SEC_SENTINELS) {                                                                // | || [B.2] TM_C3     ||
      omni_origin_record_line(&sorig, line_no);                                                                      // | || [B.2] TM_C3REC  ||
      if (omni_slice_eq(k, "byte_dec")) {                                                                            // | || [B.2] TM_S1     ||
        if (!omni_parse_u8_slice(v, &scur.byte_dec)) {                                                               // | || [B.2] TM_S1C    ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.2] TM_S1R    ||
        }                                                                                                            // | || [B.2] TM_S1E    ||
        smask |= 0x01U;                                                                                              // | || [B.2] TM_S1M    ||
      } else if (omni_slice_eq(k, "byte_hex")) {                                                                     // | || [B.2] TM_S2     ||
        if (!omni_unquote_toml(v, &uq) || !omni_parse_hex_u8_slice(uq, &shex)) {                                     // | || [B.2] TM_S2C    ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.2] TM_S2R    ||
        }                                                                                                            // | || [B.2] TM_S2E    ||
        smask |= 0x02U;                                                                                              // | || [B.2] TM_S2M    ||
      } else if (omni_slice_eq(k, "band")) {                                                                         // | || [B.2] TM_S3     ||
        if (!omni_unquote_toml(v, &uq) || !omni_parse_band_id(uq, &scur.band)) {                                     // | || [B.2] TM_S3C    ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.2] TM_S3R    ||
        }                                                                                                            // | || [B.2] TM_S3E    ||
        smask |= 0x04U;                                                                                              // | || [B.2] TM_S3M    ||
      } else if (omni_slice_eq(k, "symbol")) {                                                                       // | || [B.2] TM_S4     ||
        if (!omni_unquote_toml(v, &uq)) {                                                                            // | || [B.2] TM_S4C    ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.2] TM_S4R    ||
        }                                                                                                            // | || [B.2] TM_S4E    ||
        scur.symbol_len = omni_copy_slice_fixed(scur.symbol, OMNI_SENTINEL_SYMBOL_CAP, uq);                          // | || [B.2] TM_S4CP   ||
        if (scur.symbol_len == 0U) {                                                                                 // | || [B.2] TM_S4Z    ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.2] TM_S4ZR   ||
        }                                                                                                            // | || [B.2] TM_S4ZE   ||
        smask |= 0x08U;                                                                                              // | || [B.2] TM_S4M    ||
      } else if (omni_slice_eq(k, "c_macro")) {                                                                      // | || [B.2] TM_S5     ||
        if (!omni_unquote_toml(v, &uq)) {                                                                            // | || [B.2] TM_S5C    ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.2] TM_S5R    ||
        }                                                                                                            // | || [B.2] TM_S5E    ||
        scur.c_macro_len = omni_copy_slice_fixed(scur.c_macro, OMNI_SENTINEL_MACRO_CAP, uq);                         // | || [B.2] TM_S5CP   ||
        if (scur.c_macro_len == 0U) {                                                                                // | || [B.2] TM_S5Z    ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.2] TM_S5ZR   ||
        }                                                                                                            // | || [B.2] TM_S5ZE   ||
        smask |= 0x10U;                                                                                              // | || [B.2] TM_S5M    ||
      } else if (omni_slice_eq(k, "t4_state")) {                                                                     // | || [B.2] TM_S6     ||
        if (!omni_unquote_toml(v, &uq) || !omni_parse_t4_token(uq, &scur.t4_state)) {                                // | || [B.2] TM_S6C    ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.2] TM_S6R    ||
        }                                                                                                            // | || [B.2] TM_S6E    ||
        smask |= 0x20U;                                                                                              // | || [B.2] TM_S6M    ||
      } else if (omni_slice_eq(k, "recoverable")) {                                                                  // | || [B.2] TM_S7     ||
        if (!omni_parse_bool_slice(v, &scur.recoverable)) {                                                          // | || [B.2] TM_S7C    ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.2] TM_S7R    ||
        }                                                                                                            // | || [B.2] TM_S7E    ||
        smask |= 0x40U;                                                                                              // | || [B.2] TM_S7M    ||
      }                                                                                                              // | || [B.2] TM_EC3K   ||
    }                                                                                                                // | || [B.2] TM_ESEC   ||
  }                                                                                                                  // | || [B.2] TM_ENDLP  ||
  if (band_open &&                                                                                                   // | || [B.2] TM_EOFB   ||
      omni_sent_flush_band(&bcur, bmask, borig, bands_seen, out, &trace) != OMNI_SCAN_OK) {                          // | || [B.2] TM_EOFB1  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.2] TM_EOFBR  ||
  }                                                                                                                  // | || [B.2] TM_EOFBE  ||
  if (sent_open &&                                                                                                   // | || [B.2] TM_EOFS   ||
      omni_sent_flush_entry(&scur, smask, shex, sorig, sents_seen, out, &trace) != OMNI_SCAN_OK) {                   // | || [B.2] TM_EOFS1  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.2] TM_EOFSR  ||
  }                                                                                                                  // | || [B.2] TM_EOFSE  ||
  for (i = 0U; i < OMNI_TRYTE5_BAND_COUNT; ++i) {                                                                    // | || [B.2] TM_BCHKLP ||
    if (!bands_seen[i]) {                                                                                            // | || [B.2] TM_BCHK   ||
      return OMNI_SCAN_ERR_PARITY;                                                                                   // | || [B.2] TM_BCHKR  ||
    }                                                                                                                // | || [B.2] TM_BCHKE  ||
  }                                                                                                                  // | || [B.2] TM_BENDLP ||
  for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                                // | || [B.2] TM_SCHKLP ||
    if (!sents_seen[i]) {                                                                                            // | || [B.2] TM_SCHK   ||
      return OMNI_SCAN_ERR_PARITY;                                                                                   // | || [B.2] TM_SCHKR  ||
    }                                                                                                                // | || [B.2] TM_SCHKE  ||
  }                                                                                                                  // | || [B.2] TM_SENDLP ||
  vst = omni_validate_sentinel_table_c(out);                                                                         // | || [B.2] TM_VAL    ||
  if (vst == OMNI_SCAN_OK && trace_out != OMNI_NULL) {                                                               // | || [B.2] TM_OUTIF  ||
    *trace_out = trace;                                                                                              // | || [B.2] TM_OUT    ||
  }                                                                                                                  // | || [B.2] TM_OUTEND ||
  return vst;                                                                                                        // | || [B.2] TM_RET    ||
}                                                                                                                    // | || [B.2] END_TOMLT ||
/** @brief Parses sentinels.toml into omnicode_sentinel_table_t without trace output. */                             // | || [B.2] DOC_TOML  ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_sentinels_toml(                                    // | || [B.2] FN_TOML   ||
    const char *buf,                                                                                                 // | || [B.2] TM2_P1    ||
    size_t len,                                                                                                      // | || [B.2] TM2_P2    ||
    omnicode_sentinel_table_t *out) OMNI_NOEXCEPT {                                                                  // | || [B.2] TM2_P3    ||
  return omni_parse_sentinels_toml_with_trace(buf, len, out, OMNI_NULL);                                             // | || [B.2] TM2_CALL  ||
}                                                                                                                    // | || [B.2] END_TOML  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||                                                                                                                     || [B.3] OPEN      ||
// || +---[ B.3: {Square} Geometric sentinels.tablet Vault Reader | Z=0 COGS ]------------------------------------------+ || [B.3] Z=0 BOX   ||
// || | Enforces 5-Block order, W^X passive marker, ROOM 2.2/2.3 bounds, & 3.1..3.4 gutter T4 tokens.                   | || [B.3] ROLE      ||
/** @brief Parses one ROOM 2.2 Tryte5 scalar or byte-range cell pair cleanly (NULL-safe). */                         // | || [B.3] DOC_R22   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_sent_r22(                                          // | || [B.3] FN_R22    ||
    omni_slice_t pair,                                                                                               // | || [B.3] R22_P1    ||
    omnicode_sentinel_table_t *out) OMNI_NOEXCEPT {                                                                  // | || [B.3] R22_P2    ||
  omni_slice_t k;                                                                                                    // | || [B.3] R22_K     ||
  omni_slice_t v;                                                                                                    // | || [B.3] R22_V     ||
  omni_slice_t lo;                                                                                                   // | || [B.3] R22_LO    ||
  omni_slice_t hi;                                                                                                   // | || [B.3] R22_HI    ||
  if (out == OMNI_NULL) {                                                                                            // | || [B.3] R22_NULL  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.3] R22_RET0  ||
  }                                                                                                                  // | || [B.3] R22_ENDN  ||
  if (!omni_split_once_char(pair, ':', &k, &v)) {                                                                    // | || [B.3] R22_SP    ||
    return OMNI_SCAN_OK;                                                                                             // | || [B.3] R22_SP_OK ||
  }                                                                                                                  // | || [B.3] R22_ESP   ||
  k = omni_slice_trim(k);                                                                                            // | || [B.3] R22_KTRM  ||
  v = omni_slice_trim(v);                                                                                            // | || [B.3] R22_VTRM  ||
  if (omni_slice_eq(k, "trits_per_tryte") && !omni_parse_u8_slice(v, &out->trits_per_tryte)) {                       // | || [B.3] R22_F1    ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.3] R22_F1R   ||
  } else if (omni_slice_eq(k, "radix_states") && !omni_parse_u16_slice(v, &out->radix_states)) {                     // | || [B.3] R22_F2    ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.3] R22_F2R   ||
  } else if (omni_slice_eq(k, "binary_bridge_trits") &&                                                              // | || [B.3] R22_F3A   ||
             !omni_parse_u8_slice(v, &out->binary_bridge_trits)) {                                                   // | || [B.3] R22_F3B   ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.3] R22_F3R   ||
  } else if (omni_slice_eq(k, "binary_bridge_states") &&                                                             // | || [B.3] R22_F4A   ||
             !omni_parse_u16_slice(v, &out->binary_bridge_states)) {                                                 // | || [B.3] R22_F4B   ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.3] R22_F4R   ||
  } else if (omni_slice_eq(k, "data_byte_range")) {                                                                  // | || [B.3] R22_F5    ||
    if (!omni_split_once_dots(v, &lo, &hi) ||                                                                        // | || [B.3] R22_F5C1  ||
        !omni_parse_u8_slice(lo, &out->data_byte_min) ||                                                             // | || [B.3] R22_F5C2  ||
        !omni_parse_u8_slice(hi, &out->data_byte_max)) {                                                             // | || [B.3] R22_F5C3  ||
      return OMNI_SCAN_ERR_PARITY;                                                                                   // | || [B.3] R22_F5R   ||
    }                                                                                                                // | || [B.3] R22_F5E   ||
  } else if (omni_slice_eq(k, "sentinel_byte_range")) {                                                              // | || [B.3] R22_F6    ||
    if (!omni_split_once_dots(v, &lo, &hi) ||                                                                        // | || [B.3] R22_F6C1  ||
        !omni_parse_u8_slice(lo, &out->sentinel_byte_min) ||                                                         // | || [B.3] R22_F6C2  ||
        !omni_parse_u8_slice(hi, &out->sentinel_byte_max)) {                                                         // | || [B.3] R22_F6C3  ||
      return OMNI_SCAN_ERR_PARITY;                                                                                   // | || [B.3] R22_F6R   ||
    }                                                                                                                // | || [B.3] R22_F6E   ||
  }                                                                                                                  // | || [B.3] R22_EF    ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.3] R22_OK    ||
}                                                                                                                    // | || [B.3] END_R22   ||
/** @brief Parses geometric sentinels.tablet into out and optional trace_out cleanly. */                             // | || [B.3] DOC_TABT  ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_sentinels_tablet_with_trace(                       // | || [B.3] FN_TABT   ||
    const char *buf,                                                                                                 // | || [B.3] TB_P1     ||
    size_t len,                                                                                                      // | || [B.3] TB_P2     ||
    omnicode_sentinel_table_t *out,                                                                                  // | || [B.3] TB_P3     ||
    omnicode_sentinel_trace_t *trace_out) OMNI_NOEXCEPT {                                                            // | || [B.3] TB_P4     ||
  size_t cursor = 0U;                                                                                                // | || [B.3] TB_CUR    ||
  size_t line_no = 0U;                                                                                               // | || [B.3] TB_LNO    ||
  omni_slice_t line;                                                                                                 // | || [B.3] TB_LINE   ||
  uint8_t next_block = 1U;                                                                                           // | || [B.3] TB_NBLK   ||
  uint8_t cur_block = 0U;                                                                                            // | || [B.3] TB_CBLK   ||
  uint8_t rmaj = 0U;                                                                                                 // | || [B.3] TB_RMAJ   ||
  uint8_t rmin = 0U;                                                                                                 // | || [B.3] TB_RMIN   ||
  bool wx_safe = false;                                                                                              // | || [B.3] TB_WX     ||
  bool bands_seen[OMNI_TRYTE5_BAND_COUNT] = {false, false, false, false};                                            // | || [B.3] TB_BSEEN  ||
  bool sents_seen[OMNI_TRYTE5_SENTINEL_COUNT] = {false};                                                             // | || [B.3] TB_SSEEN  ||
  omnicode_sentinel_trace_t trace;                                                                                   // | || [B.3] TB_TRACE  ||
  enum omnicode_scan_status vst;                                                                                     // | || [B.3] TB_VST    ||
  size_t i = 0U;                                                                                                     // | || [B.3] TB_I      ||
  if (!omni_validate_ascii_span(buf, len) || out == OMNI_NULL) {                                                     // | || [B.3] TB_NULL   ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.3] TB_RET0   ||
  }                                                                                                                  // | || [B.3] TB_ENDN   ||
  omni_sentinel_table_zero(out);                                                                                     // | || [B.3] TB_ZOUT   ||
  omni_sentinel_trace_zero(&trace, (uint8_t)OMNI_FMT_TABLET);                                                        // | || [B.3] TB_ZTRC   ||
  while (omni_next_line(buf, len, &cursor, &line)) {                                                                 // | || [B.3] TB_LOOP   ||
    omni_slice_t inner;                                                                                              // | || [B.3] TB_INR    ||
    omni_slice_t gutter;                                                                                             // | || [B.3] TB_GTR    ||
    bool is_body = false;                                                                                            // | || [B.3] TB_BODY   ||
    enum omnicode_scan_status st;                                                                                    // | || [B.3] TB_ST     ||
    uint8_t bno = 0U;                                                                                                // | || [B.3] TB_BNO    ||
    uint8_t tmaj = 0U;                                                                                               // | || [B.3] TB_TMAJ   ||
    uint8_t tmin = 0U;                                                                                               // | || [B.3] TB_TMIN   ||
    line_no += 1U;                                                                                                   // | || [B.3] TB_LINC   ||
    trace.lines_scanned = (line_no > 65535U) ? 65535U : (uint16_t)line_no;                                           // | || [B.3] TB_LSCAN  ||
    if (line.len == 0U && cursor > len) {                                                                            // | || [B.3] TB_EOFNL  ||
      continue;                                                                                                      // | || [B.3] TB_CONT1  ||
    }                                                                                                                // | || [B.3] TB_EEOF   ||
    st = omni_validate_tablet_row(line, line_no, &inner, &gutter, &is_body);                                         // | || [B.3] TB_VROW   ||
    if (st != OMNI_SCAN_OK) {                                                                                        // | || [B.3] TB_STCHK  ||
      return st;                                                                                                     // | || [B.3] TB_STRET  ||
    }                                                                                                                // | || [B.3] TB_STEN   ||
    if (!is_body) {                                                                                                  // | || [B.3] TB_NBODY  ||
      continue;                                                                                                      // | || [B.3] TB_CONT2  ||
    }                                                                                                                // | || [B.3] TB_ENBDY  ||
    if (omni_parse_block_marker(inner, &bno)) {                                                                      // | || [B.3] TB_BMKR   ||
      if (bno != next_block) {                                                                                       // | || [B.3] TB_BCHK   ||
        return OMNI_SCAN_ERR_WX_HALT;                                                                                // | || [B.3] TB_BRET   ||
      }                                                                                                              // | || [B.3] TB_BEND   ||
      cur_block = bno;                                                                                               // | || [B.3] TB_CSET   ||
      next_block += 1U;                                                                                              // | || [B.3] TB_NINC   ||
      rmaj = 0U;                                                                                                     // | || [B.3] TB_RMR0   ||
      rmin = 0U;                                                                                                     // | || [B.3] TB_RMN0   ||
      continue;                                                                                                      // | || [B.3] TB_CONT3  ||
    }                                                                                                                // | || [B.3] TB_EBMK   ||
    if (cur_block == 1U &&                                                                                           // | || [B.3] TB_WX1    ||
        (omni_slice_contains(gutter, "wx_safe") ||                                                                   // | || [B.3] TB_WX2    ||
         omni_slice_contains(gutter, "pure_data") ||                                                                 // | || [B.3] TB_WX3    ||
         omni_slice_contains(inner, "wx_safe"))) {                                                                   // | || [B.3] TB_WX4    ||
      wx_safe = true;                                                                                                // | || [B.3] TB_WXSET  ||
    }                                                                                                                // | || [B.3] TB_EWX    ||
    if (omni_parse_room_marker(inner, &tmaj, &tmin)) {                                                               // | || [B.3] TB_RMKR   ||
      rmaj = tmaj;                                                                                                   // | || [B.3] TB_RMS    ||
      rmin = tmin;                                                                                                   // | || [B.3] TB_RNS    ||
      continue;                                                                                                      // | || [B.3] TB_CONT4  ||
    }                                                                                                                // | || [B.3] TB_ERMK   ||
    if (cur_block == 2U && rmaj == 2U && rmin == 2U) {                                                               // | || [B.3] TB_R22    ||
      omni_slice_t c[2];                                                                                             // | || [B.3] TB_C2     ||
      if (omni_split_pipes(inner, c, 2U)) {                                                                          // | || [B.3] TB_C2SP   ||
        if (omni_parse_sent_r22(c[0], out) != OMNI_SCAN_OK ||                                                        // | || [B.3] TB_R22A   ||
            omni_parse_sent_r22(c[1], out) != OMNI_SCAN_OK) {                                                        // | || [B.3] TB_R22B   ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.3] TB_R22R   ||
        }                                                                                                            // | || [B.3] TB_R22E   ||
        if (trace.header_origin.line_start == 0U) {                                                                  // | || [B.3] TB_H0IF   ||
          trace.header_origin = omni_origin_tablet(                                                                  // | || [B.3] TB_HOR1   ||
              (uint8_t)OMNI_ZONE_TABLET_INNER, cur_block, rmaj, rmin, line_no);                                      // | || [B.3] TB_HOR2   ||
        } else {                                                                                                     // | || [B.3] TB_H0EL   ||
          omni_origin_record_line(&trace.header_origin, line_no);                                                    // | || [B.3] TB_HREC   ||
        }                                                                                                            // | || [B.3] TB_H0EN   ||
      }                                                                                                              // | || [B.3] TB_EC2    ||
    } else if (cur_block == 2U && rmaj == 2U && rmin == 3U) {                                                        // | || [B.3] TB_R23    ||
      omni_slice_t c[4];                                                                                             // | || [B.3] TB_C4     ||
      if (omni_split_pipes(inner, c, 4U)) {                                                                          // | || [B.3] TB_C4SP   ||
        uint8_t b_id = 0U;                                                                                           // | || [B.3] TB_BID    ||
        omni_slice_t lo;                                                                                             // | || [B.3] TB_BLO    ||
        omni_slice_t hi;                                                                                             // | || [B.3] TB_BHI    ||
        uint8_t bmin = 0U;                                                                                           // | || [B.3] TB_BMIN   ||
        uint8_t bmax = 0U;                                                                                           // | || [B.3] TB_BMAX   ||
        uint8_t scnt = 0U;                                                                                           // | || [B.3] TB_BCNT   ||
        if (omni_slice_eq(c[0], "BAND")) {                                                                           // | || [B.3] TB_BHDR   ||
          continue;                                                                                                  // | || [B.3] TB_BCT    ||
        }                                                                                                            // | || [B.3] TB_BHDE   ||
        if (!omni_parse_band_id(c[0], &b_id) || !omni_split_once_dots(c[1], &lo, &hi) ||                             // | || [B.3] TB_BP1    ||
            !omni_parse_u8_slice(lo, &bmin) || !omni_parse_u8_slice(hi, &bmax) ||                                    // | || [B.3] TB_BP2    ||
            !omni_parse_u8_slice(c[2], &scnt) || b_id >= OMNI_TRYTE5_BAND_COUNT ||                                   // | || [B.3] TB_BP3    ||
            bands_seen[b_id]) {                                                                                      // | || [B.3] TB_BP4    ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.3] TB_BPRE   ||
        }                                                                                                            // | || [B.3] TB_BPEN   ||
        bands_seen[b_id] = true;                                                                                     // | || [B.3] TB_BSEEN1 ||
        out->bands[b_id].band = b_id;                                                                                // | || [B.3] TB_SETB   ||
        out->bands[b_id].byte_min = bmin;                                                                            // | || [B.3] TB_SETMN  ||
        out->bands[b_id].byte_max = bmax;                                                                            // | || [B.3] TB_SETMX  ||
        out->bands[b_id].slot_count = scnt;                                                                          // | || [B.3] TB_SETSC  ||
        trace.band_origins[b_id] = omni_origin_tablet(                                                               // | || [B.3] TB_BOR1   ||
            (uint8_t)OMNI_ZONE_TABLET_INNER, cur_block, rmaj, rmin, line_no);                                        // | || [B.3] TB_BOR2   ||
      }                                                                                                              // | || [B.3] TB_BROW   ||
    } else if (cur_block == 3U && rmaj == 3U && rmin >= 1U && rmin <= 4U) {                                          // | || [B.3] TB_R3     ||
      omni_slice_t c6[6];                                                                                            // | || [B.3] TB_C6     ||
      omni_slice_t c[5];                                                                                             // | || [B.3] TB_C5     ||
      bool has_row = omni_split_pipes(inner, c6, 6U);                                                                // | || [B.3] TB_C6SP   ||
      if (has_row) {                                                                                                 // | || [B.3] TB_HAS6   ||
        size_t ci = 0U;                                                                                              // | || [B.3] TB_CI     ||
        for (ci = 0U; ci < 5U; ++ci) {                                                                               // | || [B.3] TB_CILOOP ||
          c[ci] = c6[ci];                                                                                            // | || [B.3] TB_CICOPY ||
        }                                                                                                            // | || [B.3] TB_CIE    ||
      } else {                                                                                                       // | || [B.3] TB_NO6    ||
        has_row = omni_split_pipes(inner, c, 5U);                                                                    // | || [B.3] TB_C5SP   ||
      }                                                                                                              // | || [B.3] TB_EHAS   ||
      if (has_row) {                                                                                                 // | || [B.3] TB_ROWIF  ||
        uint8_t dec = 0U;                                                                                            // | || [B.3] TB_DEC    ||
        uint8_t hex = 0U;                                                                                            // | || [B.3] TB_HEX    ||
        uint8_t t4 = 0U;                                                                                             // | || [B.3] TB_T4     ||
        bool rec = false;                                                                                            // | || [B.3] TB_REC    ||
        omni_slice_t gtok;                                                                                           // | || [B.3] TB_GTOK   ||
        omnicode_sentinel_spec_t sp;                                                                                 // | || [B.3] TB_SP     ||
        size_t slot = 0U;                                                                                            // | || [B.3] TB_SLOT   ||
        if (omni_slice_eq(c[0], "DEC")) {                                                                            // | || [B.3] TB_RHDR   ||
          continue;                                                                                                  // | || [B.3] TB_RCT    ||
        }                                                                                                            // | || [B.3] TB_RHDE   ||
        if (!omni_parse_u8_slice(c[0], &dec) || !omni_parse_hex_u8_slice(c[1], &hex) ||                              // | || [B.3] TB_RP1    ||
            dec != hex || dec < (uint8_t)OMNI_TRYTE5_SENTINEL_MIN ||                                                 // | || [B.3] TB_RP2    ||
            !omni_extract_gutter_bracket(gutter, &gtok) || !omni_parse_t4_token(gtok, &t4) ||                        // | || [B.3] TB_RP3    ||
            !omni_parse_bool_slice(c[4], &rec)) {                                                                    // | || [B.3] TB_RP4    ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.3] TB_RPRE   ||
        }                                                                                                            // | || [B.3] TB_RPEN   ||
        slot = (size_t)(dec - (uint8_t)OMNI_TRYTE5_SENTINEL_MIN);                                                    // | || [B.3] TB_RSLOT  ||
        if (slot >= OMNI_TRYTE5_SENTINEL_COUNT || sents_seen[slot]) {                                                // | || [B.3] TB_RSCHK  ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.3] TB_RSRET  ||
        }                                                                                                            // | || [B.3] TB_RSEND  ||
        sents_seen[slot] = true;                                                                                     // | || [B.3] TB_RSEEN1 ||
        omni_set_sentinel_entry(&sp, dec, (uint8_t)(rmin - 1U),                                                      // | || [B.3] TB_SPSET1 ||
                                OMNI_NULL, OMNI_NULL, t4, rec);                                                      // | || [B.3] TB_SPSET2 ||
        sp.symbol_len = omni_copy_slice_fixed(sp.symbol, OMNI_SENTINEL_SYMBOL_CAP, c[2]);                            // | || [B.3] TB_S_SYM  ||
        sp.c_macro_len = omni_copy_slice_fixed(sp.c_macro, OMNI_SENTINEL_MACRO_CAP, c[3]);                           // | || [B.3] TB_S_MAC  ||
        if (sp.symbol_len == 0U || sp.c_macro_len == 0U) {                                                           // | || [B.3] TB_LCHK1  ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.3] TB_LRET   ||
        }                                                                                                            // | || [B.3] TB_LEND   ||
        out->entries[slot] = sp;                                                                                     // | || [B.3] TB_RSET   ||
        trace.entry_origins[slot] = omni_origin_tablet(                                                              // | || [B.3] TB_ROR1   ||
            (uint8_t)OMNI_ZONE_TABLET_INNER_GUTTER, cur_block, rmaj, rmin, line_no);                                 // | || [B.3] TB_ROR2   ||
      }                                                                                                              // | || [B.3] TB_ROWEND ||
    }                                                                                                                // | || [B.3] TB_R3END  ||
  }                                                                                                                  // | || [B.3] TB_ENDLP  ||
  if (next_block <= 5U || !wx_safe) {                                                                                // | || [B.3] TB_WXCHK  ||
    return OMNI_SCAN_ERR_WX_HALT;                                                                                    // | || [B.3] TB_WXRET  ||
  }                                                                                                                  // | || [B.3] TB_WXE    ||
  for (i = 0U; i < OMNI_TRYTE5_BAND_COUNT; ++i) {                                                                    // | || [B.3] TB_BCHKLP ||
    if (!bands_seen[i]) {                                                                                            // | || [B.3] TB_BCHK   ||
      return OMNI_SCAN_ERR_PARITY;                                                                                   // | || [B.3] TB_BCHKR  ||
    }                                                                                                                // | || [B.3] TB_BCHKE  ||
  }                                                                                                                  // | || [B.3] TB_BENDLP ||
  for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                                // | || [B.3] TB_RCHKLP ||
    if (!sents_seen[i]) {                                                                                            // | || [B.3] TB_RCHK   ||
      return OMNI_SCAN_ERR_PARITY;                                                                                   // | || [B.3] TB_RCHKR  ||
    }                                                                                                                // | || [B.3] TB_RCHKE  ||
  }                                                                                                                  // | || [B.3] TB_RENDLP ||
  vst = omni_validate_sentinel_table_c(out);                                                                         // | || [B.3] TB_VAL    ||
  if (vst == OMNI_SCAN_OK && trace_out != OMNI_NULL) {                                                               // | || [B.3] TB_OUTIF  ||
    *trace_out = trace;                                                                                              // | || [B.3] TB_OUT    ||
  }                                                                                                                  // | || [B.3] TB_OUTEND ||
  return vst;                                                                                                        // | || [B.3] TB_RET    ||
}                                                                                                                    // | || [B.3] END_TABT  ||
/** @brief Parses geometric sentinels.tablet into omnicode_sentinel_table_t without trace output. */                 // | || [B.3] DOC_TAB   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_sentinels_tablet(                                  // | || [B.3] FN_TAB    ||
    const char *buf,                                                                                                 // | || [B.3] TB2_P1    ||
    size_t len,                                                                                                      // | || [B.3] TB2_P2    ||
    omnicode_sentinel_table_t *out) OMNI_NOEXCEPT {                                                                  // | || [B.3] TB2_P3    ||
  return omni_parse_sentinels_tablet_with_trace(buf, len, out, OMNI_NULL);                                           // | || [B.3] TB2_CALL  ||
}                                                                                                                    // | || [B.3] END_TAB   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||                                                                                                                     || [B.4] OPEN      ||
// || +---[ B.4: {Square} Sentinel Entry & Table Bitwise Equality Comparators | Z=0 COGS ]------------------------------+ || [B.4] Z=0 BOX   ||
// || | Checks active lengths before byte spans and guards all pointers against OMNI_NULL cleanly.                      | || [B.4] ROLE      ||
/** @brief Compares two omnicode_sentinel_spec_t slots over fields and lengths cleanly. */                           // | || [B.4] DOC_SEQ   ||
OMNI_NODISCARD static inline bool omni_sentinel_spec_equal(                                                          // | || [B.4] FN_SEQ    ||
    const omnicode_sentinel_spec_t *x,                                                                               // | || [B.4] SEQ_P1    ||
    const omnicode_sentinel_spec_t *y) OMNI_NOEXCEPT {                                                               // | || [B.4] SEQ_P2    ||
  if (x == OMNI_NULL || y == OMNI_NULL) {                                                                            // | || [B.4] SEQ_NULL  ||
    return false;                                                                                                    // | || [B.4] SEQ_RET0  ||
  }                                                                                                                  // | || [B.4] SEQ_ENDN  ||
  if (x->byte_dec != y->byte_dec || x->band != y->band ||                                                            // | || [B.4] SEQ_SC1   ||
      x->t4_state != y->t4_state || x->recoverable != y->recoverable) {                                              // | || [B.4] SEQ_SC2   ||
    return false;                                                                                                    // | || [B.4] SEQ_SCRET ||
  }                                                                                                                  // | || [B.4] SEQ_ESC   ||
  if (x->symbol_len != y->symbol_len || x->c_macro_len != y->c_macro_len) {                                          // | || [B.4] SEQ_LEN   ||
    return false;                                                                                                    // | || [B.4] SEQ_LRET  ||
  }                                                                                                                  // | || [B.4] SEQ_ELEN  ||
  return omni_fixed_bytes_equal(x->symbol, y->symbol, OMNI_SENTINEL_SYMBOL_CAP) &&                                   // | || [B.4] SEQ_SYM   ||
         omni_fixed_bytes_equal(x->c_macro, y->c_macro, OMNI_SENTINEL_MACRO_CAP);                                    // | || [B.4] SEQ_MAC   ||
}                                                                                                                    // | || [B.4] END_SEQ   ||
/** @brief Compares two full 13-slot SentinelTables byte-for-byte with OMNI_NULL protection. */                      // | || [B.4] DOC_TEQ   ||
OMNI_NODISCARD static inline bool omni_sentinel_tables_equal(                                                        // | || [B.4] FN_TEQ    ||
    const omnicode_sentinel_table_t *a,                                                                              // | || [B.4] TEQ_P1    ||
    const omnicode_sentinel_table_t *b) OMNI_NOEXCEPT {                                                              // | || [B.4] TEQ_P2    ||
  size_t i = 0U;                                                                                                     // | || [B.4] TEQ_I     ||
  if (a == OMNI_NULL || b == OMNI_NULL) {                                                                            // | || [B.4] TEQ_NULL  ||
    return false;                                                                                                    // | || [B.4] TEQ_RET0  ||
  }                                                                                                                  // | || [B.4] TEQ_ENDN  ||
  if (a->trits_per_tryte != b->trits_per_tryte || a->radix_states != b->radix_states ||                              // | || [B.4] TEQ_H1    ||
      a->data_byte_min != b->data_byte_min || a->data_byte_max != b->data_byte_max ||                                // | || [B.4] TEQ_H2    ||
      a->sentinel_byte_min != b->sentinel_byte_min ||                                                                // | || [B.4] TEQ_H3    ||
      a->sentinel_byte_max != b->sentinel_byte_max ||                                                                // | || [B.4] TEQ_H4    ||
      a->binary_bridge_trits != b->binary_bridge_trits ||                                                            // | || [B.4] TEQ_H5    ||
      a->binary_bridge_states != b->binary_bridge_states) {                                                          // | || [B.4] TEQ_H6    ||
    return false;                                                                                                    // | || [B.4] TEQ_HRET  ||
  }                                                                                                                  // | || [B.4] TEQ_EHD   ||
  for (i = 0U; i < OMNI_TRYTE5_BAND_COUNT; ++i) {                                                                    // | || [B.4] TEQ_BLP   ||
    if (a->bands[i].band != b->bands[i].band ||                                                                      // | || [B.4] TEQ_B1    ||
        a->bands[i].byte_min != b->bands[i].byte_min ||                                                              // | || [B.4] TEQ_B2    ||
        a->bands[i].byte_max != b->bands[i].byte_max ||                                                              // | || [B.4] TEQ_B3    ||
        a->bands[i].slot_count != b->bands[i].slot_count) {                                                          // | || [B.4] TEQ_B4    ||
      return false;                                                                                                  // | || [B.4] TEQ_BRET  ||
    }                                                                                                                // | || [B.4] TEQ_EB    ||
  }                                                                                                                  // | || [B.4] TEQ_EBLP  ||
  for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                                // | || [B.4] TEQ_ELP   ||
    if (!omni_sentinel_spec_equal(&a->entries[i], &b->entries[i])) {                                                 // | || [B.4] TEQ_ECMP  ||
      return false;                                                                                                  // | || [B.4] TEQ_ERET  ||
    }                                                                                                                // | || [B.4] TEQ_EE    ||
  }                                                                                                                  // | || [B.4] TEQ_EELP  ||
  return true;                                                                                                       // | || [B.4] TEQ_OK    ||
}                                                                                                                    // | || [B.4] END_TEQ   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.4] END       ||
// ||                                                                                                                     || [B.5] OPEN      ||
// ||   + - [ B.5: Dual-Audience WHY & Body Handoff (BODY --> AUDIT) | Z=-1 SANCTUARY ] --------------------------------+ || [Z:-1] B.5 BOX  ||
// ||   : For Everyday Builders: Parses both .toml and .tablet sentinel tables into one checked map so neither          : || [Z:-1] HUMAN    ||
// ||   :   witness can silently drop a fault code or shift a byte behind the scenes.                                   : || [Z:-1] HUMAN2   ||
// ||   : For Systems Programmers & Architects: Shared TOML flush helpers, ceiling-safe band validation, and            : || [Z:-1] ENGINE   ||
// ||   :   length-checked equality keep TOML, geometric .tablet, and Rust SentinelTable byte-identical zero-heap.      : || [Z:-1] ENGINE2  ||
// ||   : BODY --> AUDIT: Yielding verified dual-reader cogs and comparators cleanly to Block 4 QA checks.              : || [B.5] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [EXEC] SYNTYNE | AUDIT --> CLOSING | Static, Dual-Reader & Guard Audits           || [Z:+1] AUDIT    ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: {Circle} Audit Contract | Z=-1 SHELL ]-----------------------------------------------------------------+ || [A.0] Z=-1 BOX  ||
// || | @audit_contract archetype=operational|verify=static_asserts|validate=self_audit                                 | || [A.0] CONTRACT  ||
// || | @audit_layers   static_asserts=3|self_audit=true|signal_triad=true|t4_tripwires=true                            | || [A.0] LAYERS    ||
// || | @audit_guarantees zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                               | || [A.0] GUARANT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: {Square} Compile-Time Sentinel Schema & Mask Asserts | Z=0 RIGS ]--------------------------------------+ || [A.1] Z=0 BOX   ||
// || | Three layered static asserts lock 13 slots, 4 bands, TOML bitmasks, and POD struct geometry.                    | || [A.1] STATIC    ||
/** @brief Verifies 13 Tryte5 sentinel slots across 4 contiguous bands at compile time. */                           // | || [A.1] DOC_SA1   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA1_OPEN  ||
    OMNI_TRYTE5_SENTINEL_COUNT == 13U && OMNI_TRYTE5_BAND_COUNT == 4U,                                               // | || [A.1] SA1_COND  ||
    sentinels_reader_slot_bounds,                                                                                    // | || [A.1] SA1_NAME  ||
    "Sentinels reader expects 13 Tryte5 sentinels across 4 bands"                                                    // | || [A.1] SA1_MSG   ||
);                                                                                                                   // | || [A.1] SA1_END   ||
/** @brief Verifies TOML field bitmasks and section discriminators fit dual-reader invariants. */                    // | || [A.1] DOC_SA2   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA2_OPEN  ||
    OMNI_SENT_BAND_FIELD_MASK == 0x0FU && OMNI_SENT_ENTRY_FIELD_MASK == 0x7FU &&                                     // | || [A.1] SA2_C1    ||
        OMNI_SENT_TOML_SEC_SENTINELS == 3,                                                                           // | || [A.1] SA2_C2    ||
    sentinels_reader_masks_match,                                                                                    // | || [A.1] SA2_NAME  ||
    "Sentinels reader bitmasks and TOML section discriminators must match"                                           // | || [A.1] SA2_MSG   ||
);                                                                                                                   // | || [A.1] SA2_END   ||
/** @brief Verifies SentinelTable storage accommodates all 4 band specs and 13 sentinel specs. */                    // | || [A.1] DOC_SA3   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA3_OPEN  ||
    sizeof(omnicode_sentinel_table_t) >= (sizeof(omnicode_sentinel_spec_t) * 13U),                                   // | || [A.1] SA3_COND  ||
    sentinels_reader_pod_size,                                                                                       // | || [A.1] SA3_NAME  ||
    "SentinelTable struct must hold at least 13 sentinel specs"                                                      // | || [A.1] SA3_MSG   ||
);                                                                                                                   // | || [A.1] SA3_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: {Square} Runtime Dual-Reader Self-Audit | Z=0 BENCH ]--------------------------------------------------+ || [A.2] Z=0 BOX   ||
// || | Exercises canonical parity, OMNI_NULL guards, W^X halt, & T4/band decoders cleanly in zero heap.                | || [A.2] SELF_HDR  ||
/** @brief Runs non-destructive self-audit of sentinel readers, decoders & OMNI_NULL guards. */                      // | || [A.2] DOC_AUDIT ||
OMNI_NODISCARD static inline bool omni_sentinels_reader_self_audit(void) OMNI_NOEXCEPT {                             // | || [A.2] FN_AUDIT  ||
  omnicode_sentinel_table_t tbl;                                                                                     // | || [A.2] AUD_TBL   ||
  omnicode_sentinel_trace_t tr;                                                                                      // | || [A.2] AUD_TR    ||
  uint8_t tok = 0U;                                                                                                  // | || [A.2] AUD_TOK   ||
  uint8_t bnd = 0U;                                                                                                  // | || [A.2] AUD_BND   ||
  omni_slice_t s_t4;                                                                                                 // | || [A.2] AUD_ST4   ||
  omni_slice_t s_bnd;                                                                                                // | || [A.2] AUD_SBND  ||
  const char wx_buf[] = "#!/bin/sh\n";                                                                               // | || [A.2] AUD_WX    ||
  const char empty_buf[] = " \n";                                                                                    // | || [A.2] AUD_EMP   ||
  omni_sentinel_table_canonical(&tbl);                                                                               // | || [A.2] AUD_CAN   ||
  if (omni_validate_sentinel_table_c(&tbl) != OMNI_SCAN_OK) {                                                        // | || [A.2] AUD_VAL   ||
    return false;                                                                                                    // | || [A.2] AUD_VR0   ||
  }                                                                                                                  // | || [A.2] AUD_VEN   ||
  if (!omni_sentinel_tables_equal(&tbl, &tbl) || omni_sentinel_tables_equal(&tbl, OMNI_NULL)) {                      // | || [A.2] AUD_EQ    ||
    return false;                                                                                                    // | || [A.2] AUD_ER0   ||
  }                                                                                                                  // | || [A.2] AUD_EEN   ||
  if (omni_validate_sentinel_table_c(OMNI_NULL) == OMNI_SCAN_OK) {                                                   // | || [A.2] AUD_VNUL  ||
    return false;                                                                                                    // | || [A.2] AUD_VNR0  ||
  }                                                                                                                  // | || [A.2] AUD_VNEN  ||
  omni_sentinel_trace_zero(OMNI_NULL, 0U);                                                                           // | || [A.2] AUD_TZ0   ||
  omni_sentinel_trace_zero(&tr, 1U);                                                                                 // | || [A.2] AUD_TZ1   ||
  if (tr.format != 1U || tr.lines_scanned != 0U) {                                                                   // | || [A.2] AUD_TZC   ||
    return false;                                                                                                    // | || [A.2] AUD_TZR   ||
  }                                                                                                                  // | || [A.2] AUD_TZE   ||
  if (omni_parse_sentinels_toml(empty_buf, sizeof(empty_buf) - 1U, &tbl) == OMNI_SCAN_OK) {                          // | || [A.2] AUD_TEMP  ||
    return false;                                                                                                    // | || [A.2] AUD_TEMPR ||
  }                                                                                                                  // | || [A.2] AUD_TEMPE ||
  if (omni_parse_sentinels_tablet(wx_buf, sizeof(wx_buf) - 1U, &tbl) == OMNI_SCAN_OK) {                              // | || [A.2] AUD_TBWX  ||
    return false;                                                                                                    // | || [A.2] AUD_TBWXR ||
  }                                                                                                                  // | || [A.2] AUD_TBWXE ||
  if (omni_parse_sentinels_toml(OMNI_NULL, 0U, &tbl) == OMNI_SCAN_OK) {                                              // | || [A.2] AUD_TNUL  ||
    return false;                                                                                                    // | || [A.2] AUD_TNULR ||
  }                                                                                                                  // | || [A.2] AUD_TNULE ||
  s_t4.ptr = "+1:PROCEED";                                                                                           // | || [A.2] AUD_T41   ||
  s_t4.len = 10U;                                                                                                    // | || [A.2] AUD_T42   ||
  if (!omni_parse_t4_token(s_t4, &tok) || tok != (uint8_t)OMNI_T4_PROCEED) {                                         // | || [A.2] AUD_T4C   ||
    return false;                                                                                                    // | || [A.2] AUD_T4R   ||
  }                                                                                                                  // | || [A.2] AUD_T4E   ||
  if (omni_parse_t4_token(s_t4, OMNI_NULL)) {                                                                        // | || [A.2] AUD_T4N   ||
    return false;                                                                                                    // | || [A.2] AUD_T4NR  ||
  }                                                                                                                  // | || [A.2] AUD_T4NE  ||
  s_bnd.ptr = "hardware_traps";                                                                                      // | || [A.2] AUD_BN1   ||
  s_bnd.len = 14U;                                                                                                   // | || [A.2] AUD_BN2   ||
  if (!omni_parse_band_id(s_bnd, &bnd) || bnd != (uint8_t)OMNI_BAND_HARDWARE_TRAPS) {                                // | || [A.2] AUD_BNC   ||
    return false;                                                                                                    // | || [A.2] AUD_BNR   ||
  }                                                                                                                  // | || [A.2] AUD_BNE   ||
  if (omni_parse_band_id(s_bnd, OMNI_NULL)) {                                                                        // | || [A.2] AUD_BNN   ||
    return false;                                                                                                    // | || [A.2] AUD_BNNR  ||
  }                                                                                                                  // | || [A.2] AUD_BNNE  ||
  return true;                                                                                                       // | || [A.2] AUD_OK    ||
}                                                                                                                    // | || [A.2] END_AUDIT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// ||   + - [ A.3: Signal Handling, Tripwire Circuitry & Dual-Audience WHY | Z=-1 SANCTUARY ] --------------------------+ || [A.3] Z=-1 BOX  ||
// ||   : Catch: NULL pointers, incomplete TOML masks (0x0F / 0x7F), W^X shebangs, and ceiling wraps halt.              : || [A.3] CATCH     ||
// ||   : Throw: Returns structured OMNI_SCAN_ERR_* codes (WX_HALT / PARITY / BOUNDS) cleanly in zero heap.             : || [A.3] THROW     ||
// ||   : Tripwire: omni_sentinels_reader_self_audit() checks TOML/tablet rejection, decoders, & OMNI_NULL safety.      : || [A.3] TRIPWIRE  ||
// ||   : For Everyday Builders: Confirms at compile and load time that broken sentinel files fail before harm.         : || [A.3] HUMAN     ||
// ||   : For Systems Programmers & Architects: Three static asserts and runtime self-audit lock masks & zero heap.     : || [A.3] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.3] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [EXEC] HANDOFF | CLOSING --> LINKER | Header Seal, T4 Routing & Polyglot Guard Closure     || [Z:+1] CLOSING  ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: {Circle} Closing Contract (AUDIT --> CLOSING) | Z=-1 SHELL ]-------------------------------------------+ || [C.0] Z=-1 BOX  ||
// || | @closing_contract header_id=omnicode.track0.bedrock.sentinels.reader.h|guard=dual|t4_positions=4                | || [C.0] CONTRACT  ||
// || | @closing_routing  next=bedrock.h|t4_modes=asm+c99..23+cpp20..23|baton=extern_c_pop                              | || [C.0] ROUTING   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: {Square} Sovereign Header Identity Seal | Z=0 ANCHOR ]-------------------------------------------------+ || [C.1] Z=0 BOX   ||
// || | Canonical reverse-DNS header identifier anchoring sentinels/reader.h inside the Track 0 substrate ledger.       | || [C.1] ID_INFO   ||
/** @brief Canonical sovereign header identifier for bedrock/sentinels/reader.h. */                                  // | || [C.1] DOC_ID    ||
#define OMNI_SENTINELS_READER_HEADER_ID "omnicode.track0.bedrock.sentinels.reader.h"                                 // | || [C.1] HDR_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// ||   + - [ C.2: T4 Switch Positions & Dual-Audience WHY | Z=-1 SANCTUARY ] ------------------------------------------+ || [C.2] Z=-1 BOX  ||
// ||   : T4 +1:PROCEED  : Dual readers, masks & self-audit hold clean under standalone and bedrock builds.             : || [C.2] T4_POS1   ||
// ||   : T4 0:AWAIT     : Holds compilation baton paused cleanly while downstream consumers bind reader.h safely.      : || [C.2] T4_AWAIT  ||
// ||   : T4 -1:ROLLBACK : Rejects W^X shebangs, incomplete TOML masks (0x0F/0x7F), & ceiling wraps cleanly.            : || [C.2] T4_ROLL   ||
// ||   : T4 NULL:HALT   : Traps null buffers and outputs cleanly via OMNI_NULL guards before any memory access.        : || [C.2] T4_HALT   ||
// ||   : For Everyday Builders: Leaves four clear exit lights (+1 go, 0 pause, -1 reject, NULL halt) at handoff.       : || [C.2] HUMAN     ||
// ||   : For Systems Programmers & Architects: Maps T4 positions & extern "C"/!__ASSEMBLER__ closure back to caller.   : || [C.2] ENGINE    ||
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
// ||   + - [ C.4: Dual-Witness Closing Echo & Sovereign Sentinel Pop | Z=-1 SANCTUARY ] -------------------------------+ || [C.4] Z=-1 BOX  ||
// ||   : @scripture_third_key 2 Kings 22:3 (open:WEB) [C41.186[+-++-]]                                                 : || [C.4] 3RD_KEY   ||
// ||   :   "It happened in the eighteenth year of king Josiah, that the king sent Shaphan, the son of Azaliah the son  : || [C.4] 3RD_TXT   ||
// ||   :    of Meshullam, the scribe, to the house of Yahweh, saying,"                                                 : || [C.4] 3RD_TXT+  ||
#endif /* OMNICODE_TRACK0_BEDROCK_SENTINELS_READER_H */                                                              // | || [C.4] SENTINEL  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// +======================================================================================================================+===================+
