// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 5 Leaf 0 Stage-0 TOML & Pre-Seed .tablet Stream (C)     | [Z:+1] OUTER HULL || [Z:+1] METADATA ||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/readers/tablet.h                   | || [M.1] FILE      ||
// || | @id            omnicode.track0.bedrock.tablet_reader.h                                                          | || [M.2] IDENTITY  ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 5 Leaf 0 Stage-0 TOML & Pre-Seed OmniCode Surface Stream (C ABI)         | || [M.2] LAYER     ||
// || | @archetype     operational | c_header | generic_fallback_reader                                                 | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <operational> [ c_header ] | Option A 143+1 LF = 144 B | Fallback Reader                | || [M.2] ONTOLOGY  ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-28                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-11                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [Z:0] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation                                                   | || [M.4] SYSTEM    ||
// || | @role          Floor 5 Leaf 0 Stage-0 TOML & Pre-Seed .tablet Surface Stream (Not a Domain Catch-All)           | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; 6-std C99..C23 / C++17..23 / __ASSEMBLER__ clean)             | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | zero libc headers | ALLOC_ZERO_HEAP | OMNI_NULL-safe | stack-bounded POD             | || [M.5] CHASSIS   ||
// || | @scale         O(N) streaming record visitor + 32-slot bounded generic document & [schema] probe                | || [M.5] SCALE     ||
// || | @seams         in: prelude.h, scan/scan.h | out: readers/readers.h, bedrock/bedrock.h, readers/tablet.rs        | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=94-col active code; zero `\`).      | || [M.6] INVAR 1   ||
// || |                2. Strictly enforces 7-bit ASCII, #! W^X halt on TOML/tablet, and 143/140/100 Vault walls.       | || [M.6] INVAR 2   ||
// || |                3. Preserves omnicode.track0.bedrock.tablet_reader.h & compat guard cleanly across C/ASM callers.| || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Proverbs 9:1                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "Wisdom hath builded her house, she hath hewn out her seven pillars:" [C72.18]                              : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Nehemiah 8:8                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "They read in the book, in the law of God, distinctly; and they gave the sense, so that they understood"    : || [Z:-1] LIGHT    ||
// ||   :   "the reading." [C91.42]                                                                                     : || [Z:-1] LIGHT+   ||
// ||   : @principle     Measured pillars read any TOML or carved tablet distinctly when specialists step aside         : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:8813cc08f8d3120002b82b98:76bb55c2e22004cc7ae21213af06113b0057f1dc4769b46b      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Floor 5 Leaf 0 reads Stage-0 .toml and pre-seed .tablet surfaces as uniform          : || [Z:-1] HUMAN    ||
// ||   :     records (never a domain catch-all; domain decoders live in dedicated sibling readers).                    : || [Z:-1] HUMAN2   ||
// ||   :   For Systems Programmers & Architects: Pure zero-heap POD surface stream over scan/scan.h yielding keys,     : || [Z:-1] ENGINE   ||
// ||   :     cells & rows ahead of dedicated domain decoders and future OmniCode dogfooding syntax translation.        : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Guards, Bounds Constants & Scanner Intake          || [Z:+1] OPENING  ||
// || Chambers: O.1 Guards/ID | O.2 Generic Caps | O.3 C Scanner Intake | O.4 OMIT | O.5 Model | O.6 Intake Posture       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Header Guard, Lineage Compat Alias & Movement-Resilient ID | Z=0 GATES ]-------------------------------+ || [O.1] Z=0 BOX   ||
#ifndef OMNICODE_TRACK0_BEDROCK_READERS_TABLET_H                                                                     // | || [O.1] GUARD_IF  ||
/** @brief Header guard for Track 0 Floor 5 Leaf 0 Stage-0 TOML and .tablet surface stream. */                       // | || [O.1] DOC_GUARD ||
#define OMNICODE_TRACK0_BEDROCK_READERS_TABLET_H 1                                                                   // | || [O.1] GUARD_SET ||
#ifndef OMNICODE_TRACK0_BEDROCK_TABLET_READER_H                                                                      // | || [O.1] COMPAT_IF ||
/** @brief Legacy compat macro preserved from `bedrock/tablet_reader.h` path. */                                     // | || [O.1] DOC_CMPT  ||
#define OMNICODE_TRACK0_BEDROCK_TABLET_READER_H 1                                                                    // | || [O.1] COMPAT_DF ||
#endif                                                                                                               // | || [O.1] COMPAT_EN ||
/** @brief Movement-resilient canonical header identifier preserved across umbrella promotion. */                    // | || [O.1] DOC_HID   ||
#define OMNI_TABLET_READER_HEADER_ID "omnicode.track0.bedrock.tablet_reader.h"                                       // | || [O.1] HDR_ID    ||
/** @brief Floor 5 alias resolving to @ref OMNI_TABLET_READER_HEADER_ID cleanly. */                                  // | || [O.1] DOC_AL    ||
#define OMNI_READERS_TABLET_HEADER_ID OMNI_TABLET_READER_HEADER_ID                                                   // | || [O.1] ALIAS_ID  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Prelude Config Intake & Generic Fallback Field & Record Bounds | Z=0 CONSTANTS ]-----------------------+ || [O.2] Z=0 BOX   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] INC_PREL  ||
#ifndef OMNI_GENERIC_SEC_CAP                                                                                         // | || [O.2] IF_SCAP   ||
/** @brief Fixed capacity (bytes incl. NUL) for parsed fallback section names (default 64). */                       // | || [O.2] DOC_SCAP  ||
#define OMNI_GENERIC_SEC_CAP 64U                                                                                     // | || [O.2] SEC_CAP   ||
#endif /* OMNI_GENERIC_SEC_CAP */                                                                                    // | || [O.2] EN_SCAP   ||
#ifndef OMNI_GENERIC_KEY_CAP                                                                                         // | || [O.2] IF_KCAP   ||
/** @brief Fixed capacity (bytes incl. NUL) for parsed fallback record keys (default 64). */                         // | || [O.2] DOC_KCAP  ||
#define OMNI_GENERIC_KEY_CAP 64U                                                                                     // | || [O.2] KEY_CAP   ||
#endif /* OMNI_GENERIC_KEY_CAP */                                                                                    // | || [O.2] EN_KCAP   ||
#ifndef OMNI_GENERIC_VAL_CAP                                                                                         // | || [O.2] IF_VCAP   ||
/** @brief Fixed capacity (bytes incl. NUL) for parsed fallback record values (default 128). */                      // | || [O.2] DOC_VCAP  ||
#define OMNI_GENERIC_VAL_CAP 128U                                                                                    // | || [O.2] VAL_CAP   ||
#endif /* OMNI_GENERIC_VAL_CAP */                                                                                    // | || [O.2] EN_VCAP   ||
#ifndef OMNI_GENERIC_MAX_RECORDS                                                                                     // | || [O.2] IF_MREC   ||
/** @brief Max inline generic records stored inside @ref omnicode_generic_doc_t (default 64). */                     // | || [O.2] DOC_MREC  ||
#define OMNI_GENERIC_MAX_RECORDS 64U                                                                                 // | || [O.2] MAX_REC   ||
#endif /* OMNI_GENERIC_MAX_RECORDS */                                                                                // | || [O.2] EN_MREC   ||
#ifndef OMNI_GENERIC_MAX_COLS                                                                                        // | || [O.2] IF_MCOL   ||
/** @brief Maximum pipe-delimited columns scanned on one .tablet data row cleanly (default 24). */                   // | || [O.2] DOC_MCOL  ||
#define OMNI_GENERIC_MAX_COLS 24U                                                                                    // | || [O.2] MAX_COL   ||
#endif /* OMNI_GENERIC_MAX_COLS */                                                                                   // | || [O.2] EN_MCOL   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Floor 2B Scanner Intake (#ifndef __ASSEMBLER__) | Z=0 INTAKE ]-----------------------------------------+ || [O.3] Z=0 BOX   ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3] NOASM     ||
#include "bedrock/scan/scan.h"                                                                                       // | || [O.3] INC_SCAN  ||
#ifdef __cplusplus                                                                                                   // | || [O.3] CPP_IF    ||
extern "C" {                                                                                                         // | || [O.3] CPP_OPEN  ||
#endif                                                                                                               // | || [O.3] CPP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: [OMITTED] Domain Schemas Stay in Dedicated Sibling Readers (Not Catch-All) | Z=0 BOUNDARY ]------------+ || [O.4] Z=0 BOX   ||
// || | NOTE: Floor 5 Leaf 0 emits Stage-0 pre-seed surface records; domain semantics live in sibling readers.          | || [O.4] NOTE      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: When domain-specific readers pass, tablet.h extracts sections, keys, cells, and rows.  : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Streaming callback handles arbitrarily large configs with fixed stack;  : || [Z:-1] ENGINE   ||
// ||   :   doc storage pins the first 32 records + total_records_seen while never corrupting or overflowing buffers.   : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture zero_deps=true|zero_heap=true|no_libc=true|omni_null=true|wx_safe=true|asm_safe=true          : || [O.6] PROMISE   ||
// ||   : Header IDs, record caps & scan.h facade staged; yielding to Block 3 generic POD, TOML, and .tablet readers.   : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Generic POD, Format Detector & Dual Fallback Parsers       || [Z:+1] BODY     ||
// || Chambers: B.0 Map | B.1 Generic Record & Doc POD | B.2 TOML Fallback Parser | B.3 Tablet/Any Fallback | B.4 WHY     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Architecture Map (Floor 5 Leaf 0 Surface Stream) | Z=0 ATLAS ]--------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]  Generic Record Kinds, Zero-Heap Document POD & Bounded Copy/Bracket Helpers                   | || [B.0] MAP_1     ||
// || | - [B.2] [Square]  Format Detector & Generic Quote-Aware `.toml` Stream / Document Fallback Parser               | || [B.0] MAP_2     ||
// || | - [B.3] <Triangle> Geometric Option A `.tablet` Fallback Parser, Unified Dispatch & Key Lookup                  | || [B.0] MAP_3     ||
// || | - [B.4] {Circle}  Dual-Audience Fallback Rationale & @body_contract Sanctuary (No Domain Lock-In)               | || [B.0] MAP_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] Generic Record Kinds, Document POD & Clamped Copy Helpers | Z=0 COGS ]------------------------+ || [B.1] Z=0 BOX   ||
/** @brief Classifies how a fallback record was parsed from `.toml` or `.tablet`. */                                 // | || [B.1] DOC_KIND  ||
enum omnicode_generic_record_kind {                                                                                  // | || [B.1] EN_KIND   ||
  OMNI_GENERIC_REC_TOML_KV = 1,                                                                                      // | || [B.1] EK_TOML   ||
  OMNI_GENERIC_REC_TABLET_CELL = 2,                                                                                  // | || [B.1] EK_CELL   ||
  OMNI_GENERIC_REC_TABLET_ROW = 3                                                                                    // | || [B.1] EK_ROW    ||
};                                                                                                                   // | || [B.1] EN_END    ||
/** @brief Fixed-capacity C99 POD holding one normalized fallback record. */                                         // | || [B.1] DOC_REC   ||
struct omnicode_generic_record {                                                                                     // | || [B.1] ST_REC    ||
  uint8_t kind;                                                                                                      // | || [B.1] F_KIND    ||
  uint8_t block;                                                                                                     // | || [B.1] F_BLK     ||
  uint8_t room_major;                                                                                                // | || [B.1] F_RMAJ    ||
  uint8_t room_minor;                                                                                                // | || [B.1] F_RMIN    ||
  uint32_t line_no;                                                                                                  // | || [B.1] F_LNO     ||
  uint8_t key_len;                                                                                                   // | || [B.1] F_KLEN    ||
  uint8_t val_len;                                                                                                   // | || [B.1] F_VLEN    ||
  uint8_t section_len;                                                                                               // | || [B.1] F_SLEN    ||
  uint8_t truncated;                                                                                                 // | || [B.1] F_TRUNC   ||
  char section[OMNI_GENERIC_SEC_CAP];                                                                                // | || [B.1] F_SEC     ||
  char key[OMNI_GENERIC_KEY_CAP];                                                                                    // | || [B.1] F_KEY     ||
  char value[OMNI_GENERIC_VAL_CAP];                                                                                  // | || [B.1] F_VAL     ||
};                                                                                                                   // | || [B.1] ST_REC_E  ||
/** @brief Public typedef for @ref omnicode_generic_record. */                                                       // | || [B.1] DOC_RECT  ||
typedef struct omnicode_generic_record omnicode_generic_record_t;                                                    // | || [B.1] TY_REC    ||
/** @brief Stack-bounded doc holding format, identity & up to 32 records. */                                         // | || [B.1] DOC_DOC   ||
struct omnicode_generic_doc {                                                                                        // | || [B.1] ST_DOC    ||
  uint8_t format;                                                                                                    // | || [B.1] D_FMT     ||
  uint8_t has_identity;                                                                                              // | || [B.1] D_HASID   ||
  uint8_t truncated;                                                                                                 // | || [B.1] D_TRUNC   ||
  uint8_t reserved;                                                                                                  // | || [B.1] D_RES     ||
  uint16_t section_count;                                                                                            // | || [B.1] D_SECS    ||
  uint16_t record_count;                                                                                             // | || [B.1] D_RCNT    ||
  uint32_t total_records_seen;                                                                                       // | || [B.1] D_TOT     ||
  uint32_t lines_scanned;                                                                                            // | || [B.1] D_LSCAN   ||
  omnicode_data_identity_t identity;                                                                                 // | || [B.1] D_ID      ||
  omnicode_generic_record_t records[OMNI_GENERIC_MAX_RECORDS];                                                       // | || [B.1] D_RECS    ||
};                                                                                                                   // | || [B.1] ST_DOC_E  ||
/** @brief Public typedef for @ref omnicode_generic_doc. */                                                          // | || [B.1] DOC_DOCT  ||
typedef struct omnicode_generic_doc omnicode_generic_doc_t;                                                          // | || [B.1] TY_DOC    ||
/** @brief Streaming callback; returns true to continue or false to stop early. */                                   // | || [B.1] DOC_CB    ||
typedef bool (*omni_generic_record_cb_t)(const omnicode_generic_record_t *rec, void *ctx);                           // | || [B.1] TY_CB     ||
/** @brief Zero-initializes a generic document POD cleanly without libc `memset`. */                                 // | || [B.1] DOC_ZERO  ||
static inline void omni_generic_doc_zero(omnicode_generic_doc_t *doc, uint8_t fmt) OMNI_NOEXCEPT {                   // | || [B.1] FN_ZERO   ||
  size_t i = 0U;                                                                                                     // | || [B.1] Z_I       ||
  if (doc == OMNI_NULL) {                                                                                            // | || [B.1] Z_NULL    ||
    return;                                                                                                          // | || [B.1] Z_RET     ||
  }                                                                                                                  // | || [B.1] Z_ENDN    ||
  doc->format = fmt;                                                                                                 // | || [B.1] Z_FMT     ||
  doc->has_identity = 0U;                                                                                            // | || [B.1] Z_HID     ||
  doc->truncated = 0U;                                                                                               // | || [B.1] Z_TRN     ||
  doc->reserved = 0U;                                                                                                // | || [B.1] Z_RES     ||
  doc->section_count = 0U;                                                                                           // | || [B.1] Z_SCNT    ||
  doc->record_count = 0U;                                                                                            // | || [B.1] Z_RCNT    ||
  doc->total_records_seen = 0U;                                                                                      // | || [B.1] Z_TOT     ||
  doc->lines_scanned = 0U;                                                                                           // | || [B.1] Z_LSCN    ||
  omni_data_identity_zero(&doc->identity);                                                                           // | || [B.1] Z_IDZ     ||
  for (i = 0U; i < OMNI_GENERIC_MAX_RECORDS; ++i) {                                                                  // | || [B.1] Z_LOOP    ||
    omnicode_generic_record_t *r = &doc->records[i];                                                                 // | || [B.1] Z_RP      ||
    r->kind = 0U;                                                                                                    // | || [B.1] Z_RK      ||
    r->block = 0U;                                                                                                   // | || [B.1] Z_RB      ||
    r->room_major = 0U;                                                                                              // | || [B.1] Z_RMJ     ||
    r->room_minor = 0U;                                                                                              // | || [B.1] Z_RMN     ||
    r->line_no = 0U;                                                                                                 // | || [B.1] Z_RLN     ||
    r->key_len = 0U;                                                                                                 // | || [B.1] Z_RKL     ||
    r->val_len = 0U;                                                                                                 // | || [B.1] Z_RVL     ||
    r->section_len = 0U;                                                                                             // | || [B.1] Z_RSL     ||
    r->truncated = 0U;                                                                                               // | || [B.1] Z_RTR     ||
    r->section[0] = '\0';                                                                                            // | || [B.1] Z_RS0     ||
    r->key[0] = '\0';                                                                                                // | || [B.1] Z_RK0     ||
    r->value[0] = '\0';                                                                                              // | || [B.1] Z_RV0     ||
  }                                                                                                                  // | || [B.1] Z_ELOOP   ||
}                                                                                                                    // | || [B.1] FN_ZEROE  ||
/** @brief Copies a slice into a fixed buffer, NUL-terminating and flagging truncation safely. */                    // | || [B.1] DOC_CLMP  ||
static inline void omni_copy_clamped(                                                                                // | || [B.1] FN_CLMP   ||
    char *dst,                                                                                                       // | || [B.1] CL_P1     ||
    size_t cap,                                                                                                      // | || [B.1] CL_P2     ||
    omni_slice_t src,                                                                                                // | || [B.1] CL_P3     ||
    uint8_t *out_len,                                                                                                // | || [B.1] CL_P4     ||
    uint8_t *trunc_flag) OMNI_NOEXCEPT {                                                                             // | || [B.1] CL_P5     ||
  size_t copy_n = 0U;                                                                                                // | || [B.1] CL_N      ||
  size_t i = 0U;                                                                                                     // | || [B.1] CL_I      ||
  if (dst == OMNI_NULL || cap == 0U) {                                                                               // | || [B.1] CL_NULL   ||
    return;                                                                                                          // | || [B.1] CL_RET    ||
  }                                                                                                                  // | || [B.1] CL_ENDN   ||
  copy_n = (src.len < (cap - 1U)) ? src.len : (cap - 1U);                                                            // | || [B.1] CL_MIN    ||
  if (src.len >= cap && trunc_flag != OMNI_NULL) {                                                                   // | || [B.1] CL_TRN    ||
    *trunc_flag = 1U;                                                                                                // | || [B.1] CL_TRF    ||
  }                                                                                                                  // | || [B.1] CL_ETRN   ||
  for (i = 0U; i < copy_n; ++i) {                                                                                    // | || [B.1] CL_CPY    ||
    dst[i] = src.ptr[i];                                                                                             // | || [B.1] CL_CH     ||
  }                                                                                                                  // | || [B.1] CL_ECPY   ||
  dst[copy_n] = '\0';                                                                                                // | || [B.1] CL_NUL    ||
  if (out_len != OMNI_NULL) {                                                                                        // | || [B.1] CL_OLIF   ||
    *out_len = (uint8_t)copy_n;                                                                                      // | || [B.1] CL_OL     ||
  }                                                                                                                  // | || [B.1] CL_EOL    ||
}                                                                                                                    // | || [B.1] FN_CLMPE  ||
/** @brief Appends `" | "` + piece into a fixed value buffer safely without exceeding capacity. */                   // | || [B.1] DOC_APND  ||
static inline void omni_append_clamped_sep(                                                                          // | || [B.1] FN_APND   ||
    char *dst,                                                                                                       // | || [B.1] AP_P1     ||
    size_t cap,                                                                                                      // | || [B.1] AP_P2     ||
    uint8_t *cur_len,                                                                                                // | || [B.1] AP_P3     ||
    const char *sep,                                                                                                 // | || [B.1] AP_P4     ||
    omni_slice_t piece,                                                                                              // | || [B.1] AP_P5     ||
    uint8_t *trunc_flag) OMNI_NOEXCEPT {                                                                             // | || [B.1] AP_P6     ||
  size_t pos = 0U;                                                                                                   // | || [B.1] AP_POS    ||
  size_t s_i = 0U;                                                                                                   // | || [B.1] AP_SI     ||
  size_t p_i = 0U;                                                                                                   // | || [B.1] AP_PI     ||
  if (dst == OMNI_NULL || cur_len == OMNI_NULL || cap == 0U) {                                                       // | || [B.1] AP_NULL   ||
    return;                                                                                                          // | || [B.1] AP_RET    ||
  }                                                                                                                  // | || [B.1] AP_ENDN   ||
  pos = (size_t)(*cur_len);                                                                                          // | || [B.1] AP_GP     ||
  if (sep != OMNI_NULL && pos > 0U) {                                                                                // | || [B.1] AP_SEPIF  ||
    while (sep[s_i] != '\0') {                                                                                       // | || [B.1] AP_SW     ||
      if (pos < (cap - 1U)) {                                                                                        // | || [B.1] AP_SFIT   ||
        dst[pos++] = sep[s_i];                                                                                       // | || [B.1] AP_SCH    ||
      } else if (trunc_flag != OMNI_NULL) {                                                                          // | || [B.1] AP_STEL   ||
        *trunc_flag = 1U;                                                                                            // | || [B.1] AP_STF    ||
      }                                                                                                              // | || [B.1] AP_ESF    ||
      s_i += 1U;                                                                                                     // | || [B.1] AP_SINC   ||
    }                                                                                                                // | || [B.1] AP_ESW    ||
  }                                                                                                                  // | || [B.1] AP_ESEP   ||
  while (p_i < piece.len) {                                                                                          // | || [B.1] AP_PW     ||
    if (pos < (cap - 1U)) {                                                                                          // | || [B.1] AP_PFIT   ||
      dst[pos++] = piece.ptr[p_i];                                                                                   // | || [B.1] AP_PCH    ||
    } else if (trunc_flag != OMNI_NULL) {                                                                            // | || [B.1] AP_PTEL   ||
      *trunc_flag = 1U;                                                                                              // | || [B.1] AP_PTF    ||
    }                                                                                                                // | || [B.1] AP_EPF    ||
    p_i += 1U;                                                                                                       // | || [B.1] AP_PINC   ||
  }                                                                                                                  // | || [B.1] AP_EPW    ||
  dst[pos] = '\0';                                                                                                   // | || [B.1] AP_NUL    ||
  *cur_len = (uint8_t)pos;                                                                                           // | || [B.1] AP_SETL   ||
}                                                                                                                    // | || [B.1] FN_APNDE  ||
/** @brief Tracks quote-aware `[` vs `]` depth across multi-line TOML array assignments cleanly. */                  // | || [B.1] DOC_BRK   ||
static inline void omni_update_toml_brackets(omni_slice_t s, int32_t *depth) OMNI_NOEXCEPT {                         // | || [B.1] FN_BRK    ||
  bool in_dq = false;                                                                                                // | || [B.1] BK_DQ     ||
  bool in_sq = false;                                                                                                // | || [B.1] BK_SQ     ||
  bool esc = false;                                                                                                  // | || [B.1] BK_ESC    ||
  size_t i = 0U;                                                                                                     // | || [B.1] BK_I      ||
  if (depth == OMNI_NULL) {                                                                                          // | || [B.1] BK_NULL   ||
    return;                                                                                                          // | || [B.1] BK_RET    ||
  }                                                                                                                  // | || [B.1] BK_ENDN   ||
  for (i = 0U; i < s.len; ++i) {                                                                                     // | || [B.1] BK_LP     ||
    char ch = s.ptr[i];                                                                                              // | || [B.1] BK_CH     ||
    if (esc) {                                                                                                       // | || [B.1] BK_ESCIF  ||
      esc = false;                                                                                                   // | || [B.1] BK_ESCF   ||
      continue;                                                                                                      // | || [B.1] BK_ECONT  ||
    }                                                                                                                // | || [B.1] BK_EES    ||
    if (in_dq) {                                                                                                     // | || [B.1] BK_INDQ   ||
      if (ch == '\\') {                                                                                              // | || [B.1] BK_BS     ||
        esc = true;                                                                                                  // | || [B.1] BK_ESCT   ||
      } else if (ch == '"') {                                                                                        // | || [B.1] BK_DQE    ||
        in_dq = false;                                                                                               // | || [B.1] BK_DQF    ||
      }                                                                                                              // | || [B.1] BK_EDQ    ||
      continue;                                                                                                      // | || [B.1] BK_DQCT   ||
    }                                                                                                                // | || [B.1] BK_EINDQ  ||
    if (in_sq) {                                                                                                     // | || [B.1] BK_INSQ   ||
      if (ch == '\'') {                                                                                              // | || [B.1] BK_SQE    ||
        in_sq = false;                                                                                               // | || [B.1] BK_SQF    ||
      }                                                                                                              // | || [B.1] BK_ESQ    ||
      continue;                                                                                                      // | || [B.1] BK_SQCT   ||
    }                                                                                                                // | || [B.1] BK_EINSQ  ||
    if (ch == '"') {                                                                                                 // | || [B.1] BK_ODQ    ||
      in_dq = true;                                                                                                  // | || [B.1] BK_ODQT   ||
    } else if (ch == '\'') {                                                                                         // | || [B.1] BK_OSQ    ||
      in_sq = true;                                                                                                  // | || [B.1] BK_OSQT   ||
    } else if (ch == '[') {                                                                                          // | || [B.1] BK_LB     ||
      *depth += 1;                                                                                                   // | || [B.1] BK_LBINC  ||
    } else if (ch == ']' && *depth > 0) {                                                                            // | || [B.1] BK_RB     ||
      *depth -= 1;                                                                                                   // | || [B.1] BK_RBDEC  ||
    }                                                                                                                // | || [B.1] BK_EBR    ||
  }                                                                                                                  // | || [B.1] BK_ELP    ||
}                                                                                                                    // | || [B.1] FN_BRKE   ||
/** @brief Emits one fallback record into bounded doc and callback safely. */                                        // | || [B.1] DOC_EMIT  ||
static inline bool omni_generic_emit_record(                                                                         // | || [B.1] FN_EMIT   ||
    const omnicode_generic_record_t *rec,                                                                            // | || [B.1] EM_P1     ||
    omnicode_generic_doc_t *doc_out,                                                                                 // | || [B.1] EM_P2     ||
    omni_generic_record_cb_t cb,                                                                                     // | || [B.1] EM_P3     ||
    void *ctx,                                                                                                       // | || [B.1] EM_P4     ||
    bool *stop_requested) OMNI_NOEXCEPT {                                                                            // | || [B.1] EM_P5     ||
  if (rec == OMNI_NULL) {                                                                                            // | || [B.1] EM_NULL   ||
    return false;                                                                                                    // | || [B.1] EM_RET    ||
  }                                                                                                                  // | || [B.1] EM_ENDN   ||
  if (doc_out != OMNI_NULL) {                                                                                        // | || [B.1] EM_DOC    ||
    doc_out->total_records_seen += 1U;                                                                               // | || [B.1] EM_TOT    ||
    if (doc_out->record_count < (uint16_t)OMNI_GENERIC_MAX_RECORDS) {                                                // | || [B.1] EM_FIT    ||
      doc_out->records[doc_out->record_count] = *rec;                                                                // | || [B.1] EM_PUT    ||
      doc_out->record_count += 1U;                                                                                   // | || [B.1] EM_INC    ||
    } else {                                                                                                         // | || [B.1] EM_OVER   ||
      doc_out->truncated = 1U;                                                                                       // | || [B.1] EM_TRF    ||
    }                                                                                                                // | || [B.1] EM_EFIT   ||
  }                                                                                                                  // | || [B.1] EM_EDOC   ||
  if (cb != OMNI_NULL && !cb(rec, ctx)) {                                                                            // | || [B.1] EM_CB     ||
    if (stop_requested != OMNI_NULL) {                                                                               // | || [B.1] EM_STPIF  ||
      *stop_requested = true;                                                                                        // | || [B.1] EM_STP    ||
    }                                                                                                                // | || [B.1] EM_ESTP   ||
    return false;                                                                                                    // | || [B.1] EM_CBF    ||
  }                                                                                                                  // | || [B.1] EM_ECB    ||
  return true;                                                                                                       // | || [B.1] EM_OK     ||
}                                                                                                                    // | || [B.1] FN_EMITE  ||
/** @brief Returns true if slice starts cleanly with `#!` executable shebang prefix. */                              // | || [B.1] DOC_SHB   ||
static inline bool omni_is_wx_shebang_slice(omni_slice_t s) OMNI_NOEXCEPT {                                          // | || [B.1] FN_SHB    ||
  omni_slice_t t = omni_slice_trim(s);                                                                               // | || [B.1] SHB_T     ||
  return (t.len >= 2U && t.ptr[0] == '#' && t.ptr[1] == '!');                                                        // | || [B.1] SHB_RET   ||
}                                                                                                                    // | || [B.1] FN_SHBE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: [Square] Format Auto-Detector & Generic `.toml` Fallback Parser | Z=0 COGS ]---------------------------+ || [B.2] Z=0 BOX   ||
/** @brief Auto-detects whether raw text looks like Option A `.tablet` or traditional `.toml`. */                    // | || [B.2] DOC_DET   ||
OMNI_NODISCARD static inline uint8_t omni_detect_document_format(                                                    // | || [B.2] FN_DET    ||
    const char *buf,                                                                                                 // | || [B.2] DT_P1     ||
    size_t len) OMNI_NOEXCEPT {                                                                                      // | || [B.2] DT_P2     ||
  size_t cursor = 0U;                                                                                                // | || [B.2] DT_CUR    ||
  omni_slice_t line;                                                                                                 // | || [B.2] DT_LINE   ||
  if (buf == OMNI_NULL || len == 0U) {                                                                               // | || [B.2] DT_NULL   ||
    return (uint8_t)OMNI_FMT_TOML;                                                                                   // | || [B.2] DT_RETD   ||
  }                                                                                                                  // | || [B.2] DT_ENDN   ||
  while (omni_next_line(buf, len, &cursor, &line)) {                                                                 // | || [B.2] DT_LP     ||
    omni_slice_t t = omni_slice_trim(line);                                                                          // | || [B.2] DT_TRM    ||
    if (t.len == 0U || t.ptr[0] == '#') {                                                                            // | || [B.2] DT_SKP    ||
      continue;                                                                                                      // | || [B.2] DT_CONT   ||
    }                                                                                                                // | || [B.2] DT_ESKP   ||
    if (omni_slice_starts_with(t, "+===") || omni_slice_starts_with(t, "+---") ||                                    // | || [B.2] DT_T1     ||
        omni_slice_starts_with(t, "||") || t.ptr[0] == '|') {                                                        // | || [B.2] DT_T2     ||
      return (uint8_t)OMNI_FMT_TABLET;                                                                               // | || [B.2] DT_RETT   ||
    }                                                                                                                // | || [B.2] DT_ET     ||
    return (uint8_t)OMNI_FMT_TOML;                                                                                   // | || [B.2] DT_RETTOM ||
  }                                                                                                                  // | || [B.2] DT_ELP    ||
  return (uint8_t)OMNI_FMT_TOML;                                                                                     // | || [B.2] DT_DEF    ||
}                                                                                                                    // | || [B.2] FN_DETE   ||
/** @brief Extracts clean section name from `[sec]` or `[[tbl]]` slice and copies into cur_sec. */                   // | || [B.2] DOC_SEC   ||
static inline bool omni_parse_toml_section_hdr(                                                                      // | || [B.2] FN_SEC    ||
    omni_slice_t line,                                                                                               // | || [B.2] SC_P1     ||
    char *cur_sec,                                                                                                   // | || [B.2] SC_P2     ||
    uint8_t *cur_sec_len) OMNI_NOEXCEPT {                                                                            // | || [B.2] SC_P3     ||
  omni_slice_t inner;                                                                                                // | || [B.2] SC_IN     ||
  uint8_t trunc = 0U;                                                                                                // | || [B.2] SC_TR     ||
  if (line.len < 2U || line.ptr[0] != '[' || line.ptr[line.len - 1U] != ']') {                                       // | || [B.2] SC_CHK    ||
    return false;                                                                                                    // | || [B.2] SC_RET0   ||
  }                                                                                                                  // | || [B.2] SC_ECHK   ||
  inner.ptr = line.ptr + 1U;                                                                                         // | || [B.2] SC_P      ||
  inner.len = line.len - 2U;                                                                                         // | || [B.2] SC_L      ||
  if (inner.len >= 2U && inner.ptr[0] == '[' && inner.ptr[inner.len - 1U] == ']') {                                  // | || [B.2] SC_ARR    ||
    inner.ptr += 1U;                                                                                                 // | || [B.2] SC_AP     ||
    inner.len -= 2U;                                                                                                 // | || [B.2] SC_AL     ||
  }                                                                                                                  // | || [B.2] SC_EARR   ||
  inner = omni_slice_trim(inner);                                                                                    // | || [B.2] SC_TRM    ||
  omni_copy_clamped(cur_sec, OMNI_GENERIC_SEC_CAP, inner, cur_sec_len, &trunc);                                      // | || [B.2] SC_CPY    ||
  return true;                                                                                                       // | || [B.2] SC_OK     ||
}                                                                                                                    // | || [B.2] FN_SECE   ||
/** @brief Parses any 7-bit ASCII `.toml` stream into records and doc summary. */                                    // | || [B.2] DOC_TOMLS ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_generic_toml_stream(                               // | || [B.2] FN_TOMLS  ||
    const char *buf,                                                                                                 // | || [B.2] TS_P1     ||
    size_t len,                                                                                                      // | || [B.2] TS_P2     ||
    omnicode_generic_doc_t *doc_out,                                                                                 // | || [B.2] TS_P3     ||
    omni_generic_record_cb_t cb,                                                                                     // | || [B.2] TS_P4     ||
    void *ctx) OMNI_NOEXCEPT {                                                                                       // | || [B.2] TS_P5     ||
  size_t cursor = 0U;                                                                                                // | || [B.2] TS_CUR    ||
  size_t line_no = 0U;                                                                                               // | || [B.2] TS_LNO    ||
  omni_slice_t line;                                                                                                 // | || [B.2] TS_LINE   ||
  omni_slice_t k;                                                                                                    // | || [B.2] TS_KEY    ||
  omni_slice_t v;                                                                                                    // | || [B.2] TS_VALS   ||
  int32_t brk_depth = 0;                                                                                             // | || [B.2] TS_BRK    ||
  uint16_t sec_cnt = 0U;                                                                                             // | || [B.2] TS_SCNT   ||
  uint32_t seen_cnt = 0U;                                                                                            // | || [B.2] TS_TOT    ||
  char cur_sec[OMNI_GENERIC_SEC_CAP];                                                                                // | || [B.2] TS_SEC    ||
  uint8_t cur_sec_len = 0U;                                                                                          // | || [B.2] TS_SECL   ||
  bool stop_req = false;                                                                                             // | || [B.2] TS_STP    ||
  omnicode_data_identity_t probed_id;                                                                                // | || [B.2] TS_PID    ||
  if (!omni_validate_ascii_span(buf, len) || len == 0U) {                                                            // | || [B.2] TS_VAL    ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.2] TS_RET0   ||
  }                                                                                                                  // | || [B.2] TS_EVAL   ||
  if (doc_out != OMNI_NULL) {                                                                                        // | || [B.2] TS_DOCZ   ||
    omni_generic_doc_zero(doc_out, (uint8_t)OMNI_FMT_TOML);                                                          // | || [B.2] TS_DZ     ||
    omni_data_identity_zero(&probed_id);                                                                             // | || [B.2] TS_IDZ    ||
    if (omni_parse_schema_identity_toml(buf, len, &probed_id) == OMNI_SCAN_OK) {                                     // | || [B.2] TS_PRB    ||
      doc_out->identity = probed_id;                                                                                 // | || [B.2] TS_SETID  ||
      doc_out->has_identity = 1U;                                                                                    // | || [B.2] TS_HID    ||
    }                                                                                                                // | || [B.2] TS_EPRB   ||
  }                                                                                                                  // | || [B.2] TS_EDOCZ  ||
  cur_sec[0] = '\0';                                                                                                 // | || [B.2] TS_ZSEC   ||
  while (omni_next_line(buf, len, &cursor, &line)) {                                                                 // | || [B.2] TS_LOOP   ||
    omni_slice_t raw_t = omni_slice_trim(line);                                                                      // | || [B.2] TS_RTRM   ||
    line_no += 1U;                                                                                                   // | || [B.2] TS_LINC   ||
    if (doc_out != OMNI_NULL) {                                                                                      // | || [B.2] TS_LSCNIF ||
      doc_out->lines_scanned = (uint32_t)line_no;                                                                    // | || [B.2] TS_LSCN   ||
    }                                                                                                                // | || [B.2] TS_ELSCN  ||
    if (omni_is_wx_shebang_slice(raw_t)) {                                                                           // | || [B.2] TS_SHB    ||
      return OMNI_SCAN_ERR_WX_HALT;                                                                                  // | || [B.2] TS_SHBR   ||
    }                                                                                                                // | || [B.2] TS_ESHB   ||
    line = omni_slice_trim(omni_strip_toml_comment(line));                                                           // | || [B.2] TS_CLN    ||
    if (line.len == 0U) {                                                                                            // | || [B.2] TS_EMP    ||
      continue;                                                                                                      // | || [B.2] TS_CONT1  ||
    }                                                                                                                // | || [B.2] TS_EEMP   ||
    if (brk_depth > 0) {                                                                                             // | || [B.2] TS_BKD    ||
      omni_update_toml_brackets(line, &brk_depth);                                                                   // | || [B.2] TS_BKUP   ||
      continue;                                                                                                      // | || [B.2] TS_BKCT   ||
    }                                                                                                                // | || [B.2] TS_EBKD   ||
    if (omni_parse_toml_section_hdr(line, cur_sec, &cur_sec_len)) {                                                  // | || [B.2] TS_SECIF  ||
      sec_cnt += 1U;                                                                                                 // | || [B.2] TS_SCINC  ||
      if (doc_out != OMNI_NULL) {                                                                                    // | || [B.2] TS_SDIF   ||
        doc_out->section_count = sec_cnt;                                                                            // | || [B.2] TS_SDSET  ||
      }                                                                                                              // | || [B.2] TS_ESD    ||
      continue;                                                                                                      // | || [B.2] TS_CONT2  ||
    }                                                                                                                // | || [B.2] TS_ESECIF ||
    if (omni_split_once_char(line, '=', &k, &v)) {                                                                   // | || [B.2] TS_KVIF   ||
      omnicode_generic_record_t rec;                                                                                 // | || [B.2] TS_REC    ||
      omni_slice_t uq;                                                                                               // | || [B.2] TS_UQ     ||
      omni_slice_t sec_slice;                                                                                        // | || [B.2] TS_SS     ||
      uint8_t dummy_len = 0U;                                                                                        // | || [B.2] TS_DL     ||
      k = omni_slice_trim(k);                                                                                        // | || [B.2] TS_KT     ||
      v = omni_slice_trim(v);                                                                                        // | || [B.2] TS_VT     ||
      if (!omni_unquote_toml(v, &uq)) {                                                                              // | || [B.2] TS_UQIF   ||
        uq = v;                                                                                                      // | || [B.2] TS_UQFB   ||
      }                                                                                                              // | || [B.2] TS_EUQ    ||
      rec.kind = (uint8_t)OMNI_GENERIC_REC_TOML_KV;                                                                  // | || [B.2] TS_RKND   ||
      rec.block = 0U;                                                                                                // | || [B.2] TS_RBLK   ||
      rec.room_major = 0U;                                                                                           // | || [B.2] TS_RMJ    ||
      rec.room_minor = 0U;                                                                                           // | || [B.2] TS_RMN    ||
      rec.line_no = (uint32_t)line_no;                                                                               // | || [B.2] TS_RLN    ||
      rec.truncated = 0U;                                                                                            // | || [B.2] TS_RTRN   ||
      sec_slice.ptr = cur_sec;                                                                                       // | || [B.2] TS_SP     ||
      sec_slice.len = (size_t)cur_sec_len;                                                                           // | || [B.2] TS_SL     ||
      omni_copy_clamped(                                                                                             // | || [B.2] TS_SCP1   ||
          rec.section, OMNI_GENERIC_SEC_CAP, sec_slice, &rec.section_len, &dummy_len);                               // | || [B.2] TS_SCP2   ||
      omni_copy_clamped(rec.key, OMNI_GENERIC_KEY_CAP, k, &rec.key_len, &rec.truncated);                             // | || [B.2] TS_KCP    ||
      omni_copy_clamped(rec.value, OMNI_GENERIC_VAL_CAP, uq, &rec.val_len, &rec.truncated);                          // | || [B.2] TS_VCP    ||
      seen_cnt += 1U;                                                                                                // | || [B.2] TS_SEEN   ||
      omni_update_toml_brackets(v, &brk_depth);                                                                      // | || [B.2] TS_VBK    ||
      if (!omni_generic_emit_record(&rec, doc_out, cb, ctx, &stop_req) && stop_req) {                                // | || [B.2] TS_EMIT   ||
        break;                                                                                                       // | || [B.2] TS_BRK1   ||
      }                                                                                                              // | || [B.2] TS_EEMIT  ||
    }                                                                                                                // | || [B.2] TS_EKVIF  ||
  }                                                                                                                  // | || [B.2] TS_ELOOP  ||
  if (sec_cnt == 0U && seen_cnt == 0U && !stop_req) {                                                                // | || [B.2] TS_ECHK   ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.2] TS_ERET   ||
  }                                                                                                                  // | || [B.2] TS_EECHK  ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.2] TS_OK     ||
}                                                                                                                    // | || [B.2] FN_TOMLSE ||
/** @brief Parses any valid `.toml` bytes into bounded generic doc cleanly. */                                       // | || [B.2] DOC_TOML  ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_generic_toml(                                      // | || [B.2] FN_TOML   ||
    const char *buf,                                                                                                 // | || [B.2] TM_P1     ||
    size_t len,                                                                                                      // | || [B.2] TM_P2     ||
    omnicode_generic_doc_t *out) OMNI_NOEXCEPT {                                                                     // | || [B.2] TM_P3     ||
  if (out == OMNI_NULL) {                                                                                            // | || [B.2] TM_NULL   ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.2] TM_RET0   ||
  }                                                                                                                  // | || [B.2] TM_ENULL  ||
  return omni_parse_generic_toml_stream(buf, len, out, OMNI_NULL, OMNI_NULL);                                        // | || [B.2] TM_CALL   ||
}                                                                                                                    // | || [B.2] FN_TOMLE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||                                                                                                                     || [B.3] OPEN      ||
// || +---[ B.3: <Triangle> Geometric `.tablet` Fallback Parser, Dispatch & Key Lookup | Z=0 COGS ]---------------------+ || [B.3] Z=0 BOX   ||
/** @brief Returns true if slice is a compact identifier usable in `.tablet` cells. */                               // | || [B.3] DOC_IDK   ||
static inline bool omni_is_tablet_ident_key(omni_slice_t s) OMNI_NOEXCEPT {                                          // | || [B.3] FN_IDK    ||
  size_t i = 0U;                                                                                                     // | || [B.3] IK_I      ||
  if (s.len == 0U || s.len > 36U ||                                                                                  // | || [B.3] IK_PRE1   ||
      omni_slice_starts_with(s, "http") || omni_slice_starts_with(s, "//")) {                                        // | || [B.3] IK_PRE2   ||
    return false;                                                                                                    // | || [B.3] IK_RET0   ||
  }                                                                                                                  // | || [B.3] IK_EPRE   ||
  for (i = 0U; i < s.len; ++i) {                                                                                     // | || [B.3] IK_LP     ||
    unsigned char ch = (unsigned char)s.ptr[i];                                                                      // | || [B.3] IK_CH     ||
    bool is_alpha = (ch >= 'a' && ch <= 'z') || (ch >= 'A' && ch <= 'Z');                                            // | || [B.3] IK_ALP    ||
    bool is_num = (ch >= '0' && ch <= '9');                                                                          // | || [B.3] IK_NUM    ||
    bool is_sym = (ch == '_' || ch == '.' || ch == '-' || ch == '@');                                                // | || [B.3] IK_SYM    ||
    if (!is_alpha && !is_num && !is_sym) {                                                                           // | || [B.3] IK_CHK    ||
      return false;                                                                                                  // | || [B.3] IK_BAD    ||
    }                                                                                                                // | || [B.3] IK_ECHK   ||
  }                                                                                                                  // | || [B.3] IK_ELP    ||
  return true;                                                                                                       // | || [B.3] IK_OK     ||
}                                                                                                                    // | || [B.3] FN_IDKE   ||
/** @brief Filters decorative dividers and ROOM headers from fallback rows cleanly. */                               // | || [B.3] DOC_SKP   ||
static inline bool omni_should_skip_tablet_inner(omni_slice_t s) OMNI_NOEXCEPT {                                     // | || [B.3] FN_SKP    ||
  return (s.len == 0U || s.ptr[0] == '+' || omni_slice_starts_with(s, "---") ||                                      // | || [B.3] SK_1      ||
          omni_slice_starts_with(s, "===") || omni_slice_starts_with(s, "ROOM "));                                   // | || [B.3] SK_2      ||
}                                                                                                                    // | || [B.3] FN_SKPE   ||
/** @brief Formats `"ROOM X.Y"` or `"BLOCK M"` cleanly into a fixed buffer. */                                       // | || [B.3] DOC_RMFMT ||
static inline void omni_format_room_label(                                                                           // | || [B.3] FN_RMFMT  ||
    uint8_t block,                                                                                                   // | || [B.3] RF_P1     ||
    uint8_t rmaj,                                                                                                    // | || [B.3] RF_P2     ||
    uint8_t rmin,                                                                                                    // | || [B.3] RF_P3     ||
    char *dst,                                                                                                       // | || [B.3] RF_P4     ||
    uint8_t *out_len) OMNI_NOEXCEPT {                                                                                // | || [B.3] RF_P5     ||
  size_t pos = 0U;                                                                                                   // | || [B.3] RF_POS    ||
  const char *pfx = (rmaj > 0U) ? "ROOM " : "BLOCK ";                                                                // | || [B.3] RF_PFX    ||
  uint8_t primary = (rmaj > 0U) ? rmaj : block;                                                                      // | || [B.3] RF_PRM    ||
  size_t i = 0U;                                                                                                     // | || [B.3] RF_I      ||
  if (dst == OMNI_NULL || out_len == OMNI_NULL) {                                                                    // | || [B.3] RF_NULL   ||
    return;                                                                                                          // | || [B.3] RF_RET    ||
  }                                                                                                                  // | || [B.3] RF_ENULL  ||
  while (pfx[i] != '\0' && pos < (OMNI_GENERIC_SEC_CAP - 8U)) {                                                      // | || [B.3] RF_LP     ||
    dst[pos++] = pfx[i++];                                                                                           // | || [B.3] RF_CH     ||
  }                                                                                                                  // | || [B.3] RF_ELP    ||
  if (primary >= 10U) {                                                                                              // | || [B.3] RF_D10    ||
    dst[pos++] = (char)('0' + (primary / 10U));                                                                      // | || [B.3] RF_C10    ||
  }                                                                                                                  // | || [B.3] RF_ED10   ||
  dst[pos++] = (char)('0' + (primary % 10U));                                                                        // | || [B.3] RF_C1     ||
  if (rmaj > 0U) {                                                                                                   // | || [B.3] RF_MINIF  ||
    dst[pos++] = '.';                                                                                                // | || [B.3] RF_DOT    ||
    if (rmin >= 10U) {                                                                                               // | || [B.3] RF_M10    ||
      dst[pos++] = (char)('0' + (rmin / 10U));                                                                       // | || [B.3] RF_MC10   ||
    }                                                                                                                // | || [B.3] RF_EM10   ||
    dst[pos++] = (char)('0' + (rmin % 10U));                                                                         // | || [B.3] RF_MC1    ||
  }                                                                                                                  // | || [B.3] RF_EMIN   ||
  dst[pos] = '\0';                                                                                                   // | || [B.3] RF_NUL    ||
  *out_len = (uint8_t)pos;                                                                                           // | || [B.3] RF_LEN    ||
}                                                                                                                    // | || [B.3] FN_RMFMTE ||
/** @brief Splits trimmed inner tablet line on `|` dividers into non-empty tokens cleanly. */                        // | || [B.3] DOC_SPL   ||
static inline size_t omni_split_generic_pipes(                                                                       // | || [B.3] FN_SPL    ||
    omni_slice_t inner,                                                                                              // | || [B.3] SP_P1     ||
    omni_slice_t *cols,                                                                                              // | || [B.3] SP_P2     ||
    size_t cap) OMNI_NOEXCEPT {                                                                                      // | || [B.3] SP_P3     ||
  omni_slice_t rem = omni_slice_trim(inner);                                                                         // | || [B.3] SP_REM    ||
  size_t count = 0U;                                                                                                 // | || [B.3] SP_CNT    ||
  omni_slice_t left;                                                                                                 // | || [B.3] SP_L      ||
  omni_slice_t right;                                                                                                // | || [B.3] SP_R      ||
  if (cols == OMNI_NULL || cap == 0U) {                                                                              // | || [B.3] SP_NULL   ||
    return 0U;                                                                                                       // | || [B.3] SP_RET0   ||
  }                                                                                                                  // | || [B.3] SP_ENULL  ||
  if (rem.len > 0U && rem.ptr[0] == '|') {                                                                           // | || [B.3] SP_LBAR   ||
    rem.ptr += 1U;                                                                                                   // | || [B.3] SP_LP     ||
    rem.len -= 1U;                                                                                                   // | || [B.3] SP_LL     ||
    rem = omni_slice_trim(rem);                                                                                      // | || [B.3] SP_LT     ||
  }                                                                                                                  // | || [B.3] SP_ELBAR  ||
  if (rem.len > 0U && rem.ptr[rem.len - 1U] == '|') {                                                                // | || [B.3] SP_RBAR   ||
    rem.len -= 1U;                                                                                                   // | || [B.3] SP_RL     ||
    rem = omni_slice_trim(rem);                                                                                      // | || [B.3] SP_RT     ||
  }                                                                                                                  // | || [B.3] SP_ERBAR  ||
  while (omni_split_once_char(rem, '|', &left, &right)) {                                                            // | || [B.3] SP_LOOP   ||
    omni_slice_t tok = omni_slice_trim(left);                                                                        // | || [B.3] SP_TOK    ||
    if (tok.len > 0U && count < cap) {                                                                               // | || [B.3] SP_ADD    ||
      cols[count++] = tok;                                                                                           // | || [B.3] SP_PUT    ||
    }                                                                                                                // | || [B.3] SP_EADD   ||
    rem = right;                                                                                                     // | || [B.3] SP_NEXT   ||
  }                                                                                                                  // | || [B.3] SP_ELOOP  ||
  rem = omni_slice_trim(rem);                                                                                        // | || [B.3] SP_TAIL   ||
  if (rem.len > 0U && count < cap) {                                                                                 // | || [B.3] SP_TADD   ||
    cols[count++] = rem;                                                                                             // | || [B.3] SP_TPUT   ||
  }                                                                                                                  // | || [B.3] SP_ETADD  ||
  return count;                                                                                                      // | || [B.3] SP_RET    ||
}                                                                                                                    // | || [B.3] FN_SPLE   ||
/** @brief Parses one Option A `.tablet` data row into cell or row records. */                                       // | || [B.3] DOC_TROW  ||
static inline bool omni_process_generic_tablet_row(                                                                  // | || [B.3] FN_TROW   ||
    omni_slice_t inner,                                                                                              // | || [B.3] TR_P1     ||
    uint8_t block,                                                                                                   // | || [B.3] TR_P2     ||
    uint8_t rmaj,                                                                                                    // | || [B.3] TR_P3     ||
    uint8_t rmin,                                                                                                    // | || [B.3] TR_P4     ||
    uint32_t line_no,                                                                                                // | || [B.3] TR_P5     ||
    omnicode_generic_doc_t *doc_out,                                                                                 // | || [B.3] TR_P6     ||
    omni_generic_record_cb_t cb,                                                                                     // | || [B.3] TR_P7     ||
    void *ctx,                                                                                                       // | || [B.3] TR_P8     ||
    bool *stop_req) OMNI_NOEXCEPT {                                                                                  // | || [B.3] TR_P9     ||
  omni_slice_t trimmed = omni_slice_trim(inner);                                                                     // | || [B.3] TR_TRM    ||
  omnicode_generic_record_t base;                                                                                    // | || [B.3] TR_BASE   ||
  if (omni_should_skip_tablet_inner(trimmed)) {                                                                      // | || [B.3] TR_SKP    ||
    return true;                                                                                                     // | || [B.3] TR_SKPR   ||
  }                                                                                                                  // | || [B.3] TR_ESKP   ||
  base.block = block;                                                                                                // | || [B.3] TR_BBLK   ||
  base.room_major = rmaj;                                                                                            // | || [B.3] TR_BRMJ   ||
  base.room_minor = rmin;                                                                                            // | || [B.3] TR_BRMN   ||
  base.line_no = line_no;                                                                                            // | || [B.3] TR_BLN    ||
  base.truncated = 0U;                                                                                               // | || [B.3] TR_BTRN   ||
  omni_format_room_label(block, rmaj, rmin, base.section, &base.section_len);                                        // | || [B.3] TR_BSEC   ||
  if (omni_slice_find_char(trimmed, '|') >= 0) {                                                                     // | || [B.3] TR_PIPIF  ||
    omni_slice_t cols[OMNI_GENERIC_MAX_COLS];                                                                        // | || [B.3] TR_COLS   ||
    size_t n = omni_split_generic_pipes(trimmed, cols, OMNI_GENERIC_MAX_COLS);                                       // | || [B.3] TR_N      ||
    bool all_kv = true;                                                                                              // | || [B.3] TR_AKV    ||
    size_t i = 0U;                                                                                                   // | || [B.3] TR_I      ||
    if (n == 0U || omni_should_skip_tablet_inner(cols[0])) {                                                         // | || [B.3] TR_N0     ||
      return true;                                                                                                   // | || [B.3] TR_N0R    ||
    }                                                                                                                // | || [B.3] TR_EN0    ||
    for (i = 0U; i < n; ++i) {                                                                                       // | || [B.3] TR_CHKLP  ||
      omni_slice_t ck;                                                                                               // | || [B.3] TR_CK     ||
      omni_slice_t cv;                                                                                               // | || [B.3] TR_CV     ||
      if (!omni_split_once_char(cols[i], ':', &ck, &cv)) {                                                           // | || [B.3] TR_CSPL   ||
        all_kv = false;                                                                                              // | || [B.3] TR_AKVF1  ||
        break;                                                                                                       // | || [B.3] TR_CBRK1  ||
      }                                                                                                              // | || [B.3] TR_ECSPL  ||
      ck = omni_slice_trim(ck);                                                                                      // | || [B.3] TR_CKT    ||
      cv = omni_slice_trim(cv);                                                                                      // | || [B.3] TR_CVT    ||
      if (!omni_is_tablet_ident_key(ck) || cv.len == 0U) {                                                           // | || [B.3] TR_CKV    ||
        all_kv = false;                                                                                              // | || [B.3] TR_AKVF2  ||
        break;                                                                                                       // | || [B.3] TR_CBRK2  ||
      }                                                                                                              // | || [B.3] TR_ECKV   ||
    }                                                                                                                // | || [B.3] TR_ECHKLP ||
    if (all_kv) {                                                                                                    // | || [B.3] TR_AKVIF  ||
      for (i = 0U; i < n; ++i) {                                                                                     // | || [B.3] TR_KLP    ||
        omni_slice_t ck;                                                                                             // | || [B.3] TR_KK     ||
        omni_slice_t cv;                                                                                             // | || [B.3] TR_KV     ||
        omnicode_generic_record_t rec = base;                                                                        // | || [B.3] TR_KREC   ||
        if (!omni_split_once_char(cols[i], ':', &ck, &cv)) {                                                         // | || [B.3] TR_KSPL   ||
          continue;                                                                                                  // | || [B.3] TR_KCONT  ||
        }                                                                                                            // | || [B.3] TR_EKSPL  ||
        ck = omni_slice_trim(ck);                                                                                    // | || [B.3] TR_KKT    ||
        cv = omni_slice_trim(cv);                                                                                    // | || [B.3] TR_KVT    ||
        rec.kind = (uint8_t)OMNI_GENERIC_REC_TABLET_CELL;                                                            // | || [B.3] TR_KKND   ||
        omni_copy_clamped(rec.key, OMNI_GENERIC_KEY_CAP, ck, &rec.key_len, &rec.truncated);                          // | || [B.3] TR_KKCP   ||
        omni_copy_clamped(rec.value, OMNI_GENERIC_VAL_CAP, cv, &rec.val_len, &rec.truncated);                        // | || [B.3] TR_KVCP   ||
        if (!omni_generic_emit_record(&rec, doc_out, cb, ctx, stop_req)) {                                           // | || [B.3] TR_KEMT   ||
          return false;                                                                                              // | || [B.3] TR_KEMTR  ||
        }                                                                                                            // | || [B.3] TR_EKEMT  ||
      }                                                                                                              // | || [B.3] TR_EKLP   ||
      return true;                                                                                                   // | || [B.3] TR_AKVOK  ||
    }                                                                                                                // | || [B.3] TR_EAKV   ||
    base.kind = (uint8_t)OMNI_GENERIC_REC_TABLET_ROW;                                                                // | || [B.3] TR_RKND   ||
    omni_copy_clamped(base.key, OMNI_GENERIC_KEY_CAP, cols[0], &base.key_len, &base.truncated);                      // | || [B.3] TR_RKCP   ||
    base.val_len = 0U;                                                                                               // | || [B.3] TR_RVL0   ||
    base.value[0] = '\0';                                                                                            // | || [B.3] TR_RV0    ||
    for (i = 1U; i < n; ++i) {                                                                                       // | || [B.3] TR_JLP    ||
      omni_append_clamped_sep(                                                                                       // | || [B.3] TR_JAP1   ||
          base.value, OMNI_GENERIC_VAL_CAP, &base.val_len, " | ", cols[i], &base.truncated);                         // | || [B.3] TR_JAP2   ||
    }                                                                                                                // | || [B.3] TR_EJLP   ||
    return omni_generic_emit_record(&base, doc_out, cb, ctx, stop_req);                                              // | || [B.3] TR_REMT   ||
  }                                                                                                                  // | || [B.3] TR_EPIPIF ||
  if (trimmed.len > 0U && trimmed.ptr[0] == ':') {                                                                   // | || [B.3] TR_SCNL   ||
    trimmed.ptr += 1U;                                                                                               // | || [B.3] TR_SCNLP  ||
    trimmed.len -= 1U;                                                                                               // | || [B.3] TR_SCNLL  ||
    trimmed = omni_slice_trim(trimmed);                                                                              // | || [B.3] TR_SCNLT  ||
  }                                                                                                                  // | || [B.3] TR_ESCNL  ||
  if (trimmed.len > 0U && trimmed.ptr[trimmed.len - 1U] == ':') {                                                    // | || [B.3] TR_SCNR   ||
    trimmed.len -= 1U;                                                                                               // | || [B.3] TR_SCNRL  ||
    trimmed = omni_slice_trim(trimmed);                                                                              // | || [B.3] TR_SCNRT  ||
  }                                                                                                                  // | || [B.3] TR_ESCNR  ||
  {                                                                                                                  // | || [B.3] TR_BLK    ||
    omni_slice_t ck;                                                                                                 // | || [B.3] TR_CK2    ||
    omni_slice_t cv;                                                                                                 // | || [B.3] TR_CV2    ||
    if (omni_split_once_char(trimmed, ':', &ck, &cv) ||                                                              // | || [B.3] TR_CSPL2A ||
        omni_split_once_char(trimmed, '=', &ck, &cv)) {                                                              // | || [B.3] TR_CSPL2B ||
      ck = omni_slice_trim(ck);                                                                                      // | || [B.3] TR_CK2T   ||
      cv = omni_slice_trim(cv);                                                                                      // | || [B.3] TR_CV2T   ||
      if (ck.len > 0U && cv.len > 0U) {                                                                              // | || [B.3] TR_CKV2   ||
        base.kind = (uint8_t)OMNI_GENERIC_REC_TABLET_CELL;                                                           // | || [B.3] TR_CKND2  ||
        omni_copy_clamped(                                                                                           // | || [B.3] TR_KKCP2A ||
            base.key, OMNI_GENERIC_KEY_CAP, ck, &base.key_len, &base.truncated);                                     // | || [B.3] TR_KKCP2B ||
        omni_copy_clamped(                                                                                           // | || [B.3] TR_KVCP2A ||
            base.value, OMNI_GENERIC_VAL_CAP, cv, &base.val_len, &base.truncated);                                   // | || [B.3] TR_KVCP2B ||
        return omni_generic_emit_record(&base, doc_out, cb, ctx, stop_req);                                          // | || [B.3] TR_CEMT2  ||
      }                                                                                                              // | || [B.3] TR_ECKV2  ||
    }                                                                                                                // | || [B.3] TR_ECSPL2 ||
  }                                                                                                                  // | || [B.3] TR_EBLK   ||
  return true;                                                                                                       // | || [B.3] TR_RET    ||
}                                                                                                                    // | || [B.3] FN_TROWE  ||
/** @brief Parses any Option A `.tablet` vault stream via callback and optional document summary. */                 // | || [B.3] DOC_TABS  ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_generic_tablet_stream(                             // | || [B.3] FN_TABS   ||
    const char *buf,                                                                                                 // | || [B.3] TB_P1     ||
    size_t len,                                                                                                      // | || [B.3] TB_P2     ||
    omnicode_generic_doc_t *doc_out,                                                                                 // | || [B.3] TB_P3     ||
    omni_generic_record_cb_t cb,                                                                                     // | || [B.3] TB_P4     ||
    void *ctx) OMNI_NOEXCEPT {                                                                                       // | || [B.3] TB_P5     ||
  size_t cursor = 0U;                                                                                                // | || [B.3] TB_CUR    ||
  size_t line_no = 0U;                                                                                               // | || [B.3] TB_LNO    ||
  omni_slice_t line;                                                                                                 // | || [B.3] TB_LINE   ||
  omnicode_tablet_vault_cursor_t vcur;                                                                               // | || [B.3] TB_VCUR   ||
  uint8_t last_blk = 0U;                                                                                             // | || [B.3] TB_LBLK   ||
  uint8_t last_rmj = 0U;                                                                                             // | || [B.3] TB_LRMJ   ||
  uint8_t last_rmn = 0U;                                                                                             // | || [B.3] TB_LRMN   ||
  bool stop_req = false;                                                                                             // | || [B.3] TB_STP    ||
  omnicode_data_identity_t probed_id;                                                                                // | || [B.3] TB_PID    ||
  if (!omni_validate_ascii_span(buf, len) || len == 0U) {                                                            // | || [B.3] TB_VAL    ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.3] TB_RET0   ||
  }                                                                                                                  // | || [B.3] TB_EVAL   ||
  if (doc_out != OMNI_NULL) {                                                                                        // | || [B.3] TB_DOCZ   ||
    omni_generic_doc_zero(doc_out, (uint8_t)OMNI_FMT_TABLET);                                                        // | || [B.3] TB_DZ     ||
    omni_data_identity_zero(&probed_id);                                                                             // | || [B.3] TB_IDZ    ||
    if (omni_parse_schema_identity_tablet(buf, len, &probed_id) == OMNI_SCAN_OK) {                                   // | || [B.3] TB_PRB    ||
      doc_out->identity = probed_id;                                                                                 // | || [B.3] TB_SETID  ||
      doc_out->has_identity = 1U;                                                                                    // | || [B.3] TB_HID    ||
    }                                                                                                                // | || [B.3] TB_EPRB   ||
  }                                                                                                                  // | || [B.3] TB_EDOCZ  ||
  omni_tablet_vault_cursor_init(&vcur);                                                                              // | || [B.3] TB_VINIT  ||
  while (omni_next_line(buf, len, &cursor, &line)) {                                                                 // | || [B.3] TB_LOOP   ||
    omni_slice_t inner;                                                                                              // | || [B.3] TB_INR    ||
    omni_slice_t gutter;                                                                                             // | || [B.3] TB_GTR    ||
    bool is_data_row = false;                                                                                        // | || [B.3] TB_DROW   ||
    enum omnicode_scan_status st;                                                                                    // | || [B.3] TB_ST     ||
    line_no += 1U;                                                                                                   // | || [B.3] TB_LINC   ||
    if (doc_out != OMNI_NULL) {                                                                                      // | || [B.3] TB_LSCNIF ||
      doc_out->lines_scanned = (uint32_t)line_no;                                                                    // | || [B.3] TB_LSCN   ||
    }                                                                                                                // | || [B.3] TB_ELSCN  ||
    st = omni_tablet_vault_cursor_step(&vcur, line, line_no, &inner, &gutter, &is_data_row);                         // | || [B.3] TB_VSTEP  ||
    if (st != OMNI_SCAN_OK) {                                                                                        // | || [B.3] TB_STCHK  ||
      return st;                                                                                                     // | || [B.3] TB_STRET  ||
    }                                                                                                                // | || [B.3] TB_EST    ||
    if (!is_data_row) {                                                                                              // | || [B.3] TB_NDROW  ||
      continue;                                                                                                      // | || [B.3] TB_CONT   ||
    }                                                                                                                // | || [B.3] TB_ENDROW ||
    if (vcur.cur_block != last_blk || vcur.rmaj != last_rmj || vcur.rmin != last_rmn) {                              // | || [B.3] TB_RMIF   ||
      last_blk = vcur.cur_block;                                                                                     // | || [B.3] TB_LBS    ||
      last_rmj = vcur.rmaj;                                                                                          // | || [B.3] TB_LRJS   ||
      last_rmn = vcur.rmin;                                                                                          // | || [B.3] TB_LRNS   ||
      if (doc_out != OMNI_NULL) {                                                                                    // | || [B.3] TB_SDIF   ||
        doc_out->section_count += 1U;                                                                                // | || [B.3] TB_SCINC  ||
      }                                                                                                              // | || [B.3] TB_ESDIF  ||
    }                                                                                                                // | || [B.3] TB_ERMIF  ||
    if (!stop_req) {                                                                                                 // | || [B.3] TB_STPIF  ||
      uint32_t ln32 = (uint32_t)line_no;                                                                             // | || [B.3] TB_LN32   ||
      (void)omni_process_generic_tablet_row(                                                                         // | || [B.3] TB_PRC1   ||
          inner, vcur.cur_block, vcur.rmaj, vcur.rmin, ln32, doc_out, cb, ctx, &stop_req);                           // | || [B.3] TB_PRC2   ||
    }                                                                                                                // | || [B.3] TB_ESTP   ||
  }                                                                                                                  // | || [B.3] TB_ELOOP  ||
  if (omni_tablet_vault_cursor_finish(&vcur) != OMNI_SCAN_OK) {                                                      // | || [B.3] TB_VFIN   ||
    return OMNI_SCAN_ERR_WX_HALT;                                                                                    // | || [B.3] TB_WXRET  ||
  }                                                                                                                  // | || [B.3] TB_EVFIN  ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.3] TB_OK     ||
}                                                                                                                    // | || [B.3] FN_TABSE  ||
/** @brief Parses any Option A `.tablet` file into bounded @ref omnicode_generic_doc_t cleanly. */                   // | || [B.3] DOC_TAB   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_generic_tablet(                                    // | || [B.3] FN_TAB    ||
    const char *buf,                                                                                                 // | || [B.3] TB2_P1    ||
    size_t len,                                                                                                      // | || [B.3] TB2_P2    ||
    omnicode_generic_doc_t *out) OMNI_NOEXCEPT {                                                                     // | || [B.3] TB2_P3    ||
  if (out == OMNI_NULL) {                                                                                            // | || [B.3] TB2_NULL  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.3] TB2_RET0  ||
  }                                                                                                                  // | || [B.3] TB2_ENULL ||
  return omni_parse_generic_tablet_stream(buf, len, out, OMNI_NULL, OMNI_NULL);                                      // | || [B.3] TB2_CALL  ||
}                                                                                                                    // | || [B.3] FN_TABE   ||
/** @brief Auto-detects `.toml` vs `.tablet` and parses any fallback stream cleanly via callback. */                 // | || [B.3] DOC_ANYS  ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_any_document_stream(                               // | || [B.3] FN_ANYS   ||
    const char *buf,                                                                                                 // | || [B.3] AN_P1     ||
    size_t len,                                                                                                      // | || [B.3] AN_P2     ||
    omnicode_generic_doc_t *doc_out,                                                                                 // | || [B.3] AN_P3     ||
    omni_generic_record_cb_t cb,                                                                                     // | || [B.3] AN_P4     ||
    void *ctx) OMNI_NOEXCEPT {                                                                                       // | || [B.3] AN_P5     ||
  if (omni_detect_document_format(buf, len) == (uint8_t)OMNI_FMT_TABLET) {                                           // | || [B.3] AN_MAT    ||
    return omni_parse_generic_tablet_stream(buf, len, doc_out, cb, ctx);                                             // | || [B.3] AN_TB     ||
  }                                                                                                                  // | || [B.3] AN_ELSE   ||
  return omni_parse_generic_toml_stream(buf, len, doc_out, cb, ctx);                                                 // | || [B.3] AN_TM     ||
}                                                                                                                    // | || [B.3] FN_ANYSE  ||
/** @brief Auto-detects format and parses any `.toml`/`.tablet` into bounded doc. */                                 // | || [B.3] DOC_ANY   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_any_document(                                      // | || [B.3] FN_ANY    ||
    const char *buf,                                                                                                 // | || [B.3] AN2_P1    ||
    size_t len,                                                                                                      // | || [B.3] AN2_P2    ||
    omnicode_generic_doc_t *out) OMNI_NOEXCEPT {                                                                     // | || [B.3] AN2_P3    ||
  if (out == OMNI_NULL) {                                                                                            // | || [B.3] AN2_NULL  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.3] AN2_RET0  ||
  }                                                                                                                  // | || [B.3] AN2_ENULL ||
  return omni_parse_any_document_stream(buf, len, out, OMNI_NULL, OMNI_NULL);                                        // | || [B.3] AN2_CALL  ||
}                                                                                                                    // | || [B.3] FN_ANYE   ||
/** @brief Finds first retained record matching `key` and optional `section_opt`. */                                 // | || [B.3] DOC_FIND  ||
OMNI_NODISCARD static inline const omnicode_generic_record_t *omni_generic_doc_find_key(                             // | || [B.3] FN_FIND   ||
    const omnicode_generic_doc_t *doc,                                                                               // | || [B.3] FN_P1     ||
    const char *section_opt,                                                                                         // | || [B.3] FN_P2     ||
    const char *key) OMNI_NOEXCEPT {                                                                                 // | || [B.3] FN_P3     ||
  uint16_t i = 0U;                                                                                                   // | || [B.3] FN_I      ||
  if (doc == OMNI_NULL || key == OMNI_NULL) {                                                                        // | || [B.3] FN_NULL   ||
    return OMNI_NULL;                                                                                                // | || [B.3] FN_RET0   ||
  }                                                                                                                  // | || [B.3] FN_ENULL  ||
  for (i = 0U; i < doc->record_count && i < (uint16_t)OMNI_GENERIC_MAX_RECORDS; ++i) {                               // | || [B.3] FN_LP     ||
    const omnicode_generic_record_t *r = &doc->records[i];                                                           // | || [B.3] FN_REC    ||
    omni_slice_t rk;                                                                                                 // | || [B.3] FN_RK     ||
    rk.ptr = r->key;                                                                                                 // | || [B.3] FN_RKP    ||
    rk.len = (size_t)r->key_len;                                                                                     // | || [B.3] FN_RKL    ||
    if (!omni_slice_eq(rk, key)) {                                                                                   // | || [B.3] FN_KM     ||
      continue;                                                                                                      // | || [B.3] FN_KCT    ||
    }                                                                                                                // | || [B.3] FN_EKM    ||
    if (section_opt != OMNI_NULL && section_opt[0] != '\0') {                                                        // | || [B.3] FN_SIF    ||
      omni_slice_t rs;                                                                                               // | || [B.3] FN_RS     ||
      rs.ptr = r->section;                                                                                           // | || [B.3] FN_RSP    ||
      rs.len = (size_t)r->section_len;                                                                               // | || [B.3] FN_RSL    ||
      if (!omni_slice_eq(rs, section_opt)) {                                                                         // | || [B.3] FN_SM     ||
        continue;                                                                                                    // | || [B.3] FN_SCT    ||
      }                                                                                                              // | || [B.3] FN_ESM    ||
    }                                                                                                                // | || [B.3] FN_ESIF   ||
    return r;                                                                                                        // | || [B.3] FN_HIT    ||
  }                                                                                                                  // | || [B.3] FN_ELP    ||
  return OMNI_NULL;                                                                                                  // | || [B.3] FN_MISS   ||
}                                                                                                                    // | || [B.3] FN_FINDE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||                                                                                                                     || [B.4] OPEN      ||
// || +---[ B.4: {Circle} Generic Fallback Rationale & @body_contract Sanctuary | Z=-1 SANCTUARY ]----------------------+ || [B.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Parses any unknown or newly authored .toml/.tablet schema when specialist hubs pause.  : || [B.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Fixed POD arrays keep worst-case stack deterministic while streaming    : || [B.4] ENGINE    ||
// ||   :   callbacks inspect every record in arbitrarily long files without malloc or libc dependencies.               : || [B.4] ENGINE2   ||
// ||   : @body_contract archetype=operational|subsystems=4|no_leak=true|zero_heap=true|omni_null=true                  : || [B.4] PROMISE   ||
// ||   : BODY --> AUDIT hands checked format auto-detection and generic TOML/tablet readers to Block 4 QA checks.      : || [B.4] READY     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.4] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Static, Generic Fallback & Guard Audits  || [Z:+1] AUDIT    ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: {Circle} Audit Index, Dual-Audience WHY & @audit_contract | Z=-1 SHELL ]-------------------------------+ || [A.0] Z=-1 BOX  ||
// || | - [A.1] [VERIFY] Static Generic Capacity & Vault Dimension Asserts                                              | || [A.0] MAP_1     ||
// || | - [A.2] [VALIDATE] Runtime Self-Audit (W^X Shebang, Wall Fracture & Multi-Line TOML Arrays)                     | || [A.0] MAP_2     ||
// || | - [A.3] [TRIAD] Live T4 Signal Triad Gate (omni_tablet_reader_triad_gate & OMNI_TRIPWIRE)                       | || [A.0] MAP_3     ||
// || | - [A.4] [EMERGE] Cross-Format Fallback Handshake Into readers/readers.h Umbrella                                | || [A.0] MAP_4     ||
// || | WHY Everyday: Confirms empty files, scripts, and broken borders fail before unknown TOML/tablets load.          | || [A.0] HUMAN     ||
// || | WHY Systems: Static bounds + self_audit + T4 triad lock fallback C POD parity with bedrock/readers/tablet.rs.   | || [A.0] ENGINE    ||
// || | Signal Triad: Catch=GenericRecord | Throw=OMNI_SCAN_ERR_* | Tripwire=W^X/Wall/POD_ASSERT (+1/0/-1/NULL T4)      | || [A.0] TRIAD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: [VERIFY] {Square} Compile-Time Generic Fallback & POD Layout Asserts | Z=0 RIGS ]----------------------+ || [A.1] Z=0 BOX   ||
/** @brief Verifies inline fallback document record/column caps lie within O.3 corridor. */                          // | || [A.1] DOC_SA1   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA1_OPEN  ||
    (OMNI_GENERIC_MAX_RECORDS >= 8U) && (OMNI_GENERIC_MAX_RECORDS <= 128U)                                           // | || [A.1] SA1_CND1  ||
        && (OMNI_GENERIC_MAX_COLS >= 4U) && (OMNI_GENERIC_MAX_COLS <= 32U),                                          // | || [A.1] SA1_COND  ||
    tablet_reader_record_cap_match,                                                                                  // | || [A.1] SA1_NAME  ||
    "Generic fallback doc must store [8..128] inline records and scan [4..32] columns"                               // | || [A.1] SA1_MSG   ||
);                                                                                                                   // | || [A.1] SA1_END   ||
/** @brief Verifies fixed string field capacities fit aligned O.3 corridor bounds cleanly. */                        // | || [A.1] DOC_SA2   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA2_OPEN  ||
    (OMNI_GENERIC_SEC_CAP >= 16U) && (OMNI_GENERIC_SEC_CAP <= 128U)                                                  // | || [A.1] SA2_CND1  ||
        && (OMNI_GENERIC_KEY_CAP >= 16U) && (OMNI_GENERIC_KEY_CAP <= 128U)                                           // | || [A.1] SA2_CND2  ||
        && (OMNI_GENERIC_VAL_CAP >= 32U) && (OMNI_GENERIC_VAL_CAP <= 255U),                                          // | || [A.1] SA2_COND  ||
    tablet_reader_field_caps_match,                                                                                  // | || [A.1] SA2_NAME  ||
    "Generic fallback sec/key caps must stay [16..128]B and value cap [32..255]B"                                    // | || [A.1] SA2_MSG   ||
);                                                                                                                   // | || [A.1] SA2_END   ||
/** @brief Verifies generic document storage holds OMNI_GENERIC_MAX_RECORDS inline structs. */                       // | || [A.1] DOC_SA3   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA3_OPEN  ||
    sizeof(omnicode_generic_doc_t)                                                                                   // | || [A.1] SA3_CND1  ||
        >= (sizeof(omnicode_generic_record_t) * OMNI_GENERIC_MAX_RECORDS),                                           // | || [A.1] SA3_COND  ||
    tablet_reader_doc_pod_size,                                                                                      // | || [A.1] SA3_NAME  ||
    "Generic document struct must contain OMNI_GENERIC_MAX_RECORDS record structs"                                   // | || [A.1] SA3_MSG   ||
);                                                                                                                   // | || [A.1] SA3_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: [VALIDATE] {Square} Runtime Generic Fallback Reader Self-Audit | Z=0 BENCH ]---------------------------+ || [A.2] Z=0 BOX   ||
/** @brief Probes W^X shebangs, empty traps, TOML array scope & dispatch cleanly. */                                 // | || [A.2] DOC_AUDIT ||
OMNI_NODISCARD static inline bool omni_tablet_reader_self_audit(void) OMNI_NOEXCEPT {                                // | || [A.2] FN_AUDIT  ||
  static const char k_toml[] = "# || BLOCK 1 ||\n[trit]\n"                                                           // | || [A.2] SA_TOML1  ||
      "arr = [\n  \"[fake]\",\n]\nrung = 5\n";                                                                       // | || [A.2] SA_TOML2  ||
  static const char k_shb[] = "#!/bin/sh\n";                                                                         // | || [A.2] SA_SHB    ||
  static const char k_wall[] = "| bad_width |\n";                                                                    // | || [A.2] SA_WALL   ||
  omnicode_generic_doc_t doc;                                                                                        // | || [A.2] SA_DOC    ||
  const omnicode_generic_record_t *found = OMNI_NULL;                                                                // | || [A.2] SA_FOUND  ||
  if (omni_parse_generic_toml(OMNI_NULL, 0U, &doc) != OMNI_SCAN_ERR_PARITY ||                                        // | || [A.2] SA_E1A    ||
      omni_parse_generic_toml("", 0U, OMNI_NULL) != OMNI_SCAN_ERR_PARITY ||                                          // | || [A.2] SA_E1B    ||
      omni_parse_generic_tablet(k_shb, sizeof(k_shb) - 1U, &doc) !=                                                  // | || [A.2] SA_WX1A   ||
          OMNI_SCAN_ERR_WX_HALT ||                                                                                   // | || [A.2] SA_WX1B   ||
      omni_parse_any_document(k_shb, sizeof(k_shb) - 1U, &doc) !=                                                    // | || [A.2] SA_WX2A   ||
          OMNI_SCAN_ERR_WX_HALT ||                                                                                   // | || [A.2] SA_WX2B   ||
      omni_parse_any_document(k_wall, sizeof(k_wall) - 1U, &doc) !=                                                  // | || [A.2] SA_WALLA  ||
          OMNI_SCAN_ERR_BOUNDS) {                                                                                    // | || [A.2] SA_WALLB  ||
    return false;                                                                                                    // | || [A.2] SA_RETF1  ||
  }                                                                                                                  // | || [A.2] SA_EE1    ||
  if (omni_detect_document_format(k_toml, sizeof(k_toml) - 1U) !=                                                    // | || [A.2] SA_DFCHK1 ||
      (uint8_t)OMNI_FMT_TOML) {                                                                                      // | || [A.2] SA_DFCHK2 ||
    return false;                                                                                                    // | || [A.2] SA_RETF2  ||
  }                                                                                                                  // | || [A.2] SA_EDF    ||
  if (omni_parse_any_document(k_toml, sizeof(k_toml) - 1U, &doc) != OMNI_SCAN_OK) {                                  // | || [A.2] SA_PRS    ||
    return false;                                                                                                    // | || [A.2] SA_RETF3  ||
  }                                                                                                                  // | || [A.2] SA_EPRS   ||
  found = omni_generic_doc_find_key(&doc, "trit", "rung");                                                           // | || [A.2] SA_FND    ||
  if (doc.section_count != 1U || found == OMNI_NULL ||                                                               // | || [A.2] SA_CHK1   ||
      found->value[0] != '5' || found->val_len != 1U) {                                                              // | || [A.2] SA_CHK2   ||
    return false;                                                                                                    // | || [A.2] SA_RETF4  ||
  }                                                                                                                  // | || [A.2] SA_ECHK   ||
  return true;                                                                                                       // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_AUDITE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: [TRIAD] Live T4 Signal Triad Gate & OMNI_TRIPWIRE | AUDIT --> CLOSING ]--------------------------------+ || [A.3] Z=0 BOX   ||
// ||   + - [ Signal Triad & DAR Cell (+1/0/-1/NULL) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] TRIAD    ||
// ||   : Catch: OMNI_SCAN_OK (+1) | Await: unused (0) | Throw: PARITY/BOUNDS (-1) | Tripwire: WX_HALT/audit (-2)       : || [A.3] SIGNALS   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.3] TRD_FLR   ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_GENERIC_MAX_RECORDS >= 8U) && (OMNI_GENERIC_VAL_CAP >= 32U),                                               // | || [A.3] WIRE_2    ||
    tablet_reader_caps_wire,                                                                                         // | || [A.3] WIRE_3    ||
    "Tripwire: Floor 5 Leaf 0 surface caps must remain inside O.3 corridor bounds"                                   // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/** @brief Evaluates fallback @ref omnicode_scan_status cleanly (+1, -1, -2). */                                     // | || [A.3] DOC_TRIAD ||
OMNI_NODISCARD static inline int                                                                                     // | || [A.3] FN_TRD_A  ||
omni_tablet_reader_triad_gate(enum omnicode_scan_status st) OMNI_NOEXCEPT {                                          // | || [A.3] FN_TRD_B  ||
  OMNI_TRIPWIRE_GATE(omni_tablet_reader_self_audit(), -2);                                                           // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(st == OMNI_SCAN_ERR_WX_HALT, -2);                                                                    // | || [A.3] TG_HALT   ||
  return OMNI_CATCH_OR(st == OMNI_SCAN_OK, 1, -1);                                                                   // | || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] FN_TRIADE ||
/** @brief Compile-and-runtime T4 tripwire macro gating fallback dispatch cleanly. */                                // | || [A.3] DOC_TRIP  ||
#define OMNI_READERS_TABLET_TRIPWIRE() omni_tablet_reader_triad_gate(OMNI_SCAN_OK)                                   // | || [A.3] MAC_TRIP  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// ||                                                                                                                     || [A.4] OPEN      ||
// || +---[ A.4: [EMERGE] Fallback Handshake Into readers/readers.h Umbrella | Z=-1 SANCTUARY ]-------------------------+ || [A.4] Z=-1 BOX  ||
// ||   : Emergence: When sentinels.h or registers.h returns status != OMNI_SCAN_OK, callers invoke                     : || [A.4] EM_1      ||
// ||   :   omni_parse_any_document(_stream) to extract uniform records, schema ID & sections safely without halt.      : || [A.4] EM_2      ||
// ||   : @audit_contract archetype=c_header_abi|verify=static_asserts|validate=self_audit|static_asserts=4             : || [A.4] CTR_1     ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CTR_2     ||
// ||   : @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                              : || [A.4] CTR_3     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | AUDIT --> CLOSING | Fallback Batons, 4 T4 Switch States & Proverbs 9:1 Seal                || [Z:+1] CLOSING  ||
// || Chambers: C.0 Index | C.1 [OMIT] | C.2 Seal & T4 | C.3 Guard Closure | C.4 WHY & Contract | C.5 3rd Key             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.5) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] [EXEC] [OMITTED] Pure Leaf Header  : Exports zero-heap fallback parsers; no standalone main().          | || [C.0] ITEM_1    ||
// || | - [C.2] Header Seal, T4 Switch & Batons    : OMNI_TABLET_READER_SEALED, ID pin & downstream consumers.          | || [C.0] ITEM_2    ||
// || | - [C.3] Polyglot Guard Closure             : Closes O.3 !__ASSEMBLER__ and extern "C" cleanly ahead of EOF.     | || [C.0] ITEM_3    ||
// || | - [C.4] Dual WHY & @closing_contract       : Readable sign-off & zero Block 1..4 leakage.                       | || [C.0] ITEM_4    ||
// || | - [C.5] Outward 3rd Key & EOF Guard Close  : Proverbs 9:1 + Nehemiah 8:8 third key seal when minted.            | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: [EXEC] [OMITTED] Pure Atomic Floor 5 Leaf 0 Stream | Z=0 EXEC ]----------------------------------------+ || [C.1] Z=0 OMIT  ||
// || | NOTE (Drivers & Pure Headers): Floor 5 Leaf 0 omits runtime entrypoints & passes cleanly to readers.h hub.      | || [C.1] NOTE      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Header Identity Seal, Quad-State T4 Switch & Batons | Z=0 PORT ]---------------------------------------+ || [C.2] Z=0 BOX   ||
/** @brief Sealing flag affirming generic fallback TOML & `.tablet` reader readiness cleanly. */                     // | || [C.2] DOC_SEAL  ||
#define OMNI_TABLET_READER_SEALED OMNI_U_CONST(1)                                                                    // | || [C.2] SEAL_MAC  ||
// || | - proceed  : +1:PROCEED  -> 3 static pins + omni_tablet_reader_self_audit green; generic fallback active.       | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT     -> Fallback reader standing by whenever specialized readers decline unknown files.     | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK -> Empty bytes, comment-only TOML, OMNI_NULL, or short wall returns OMNI_SCAN_ERR_*.   | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT   -> W^X #! shebang or missing BLOCK 1..5 in .tablet returns OMNI_SCAN_ERR_WX_HALT.      | || [C.2] POS_4     ||
// || | - batons   : readers/readers.h | bedrock.h | readers/tablet.rs | playtest_abi.rs | c_dual_reader_parity.c       | || [C.2] CONSUMERS ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Polyglot Extern-C & Assembler Firewall Closure | Z=0 CLOSURE ]-----------------------------------------+ || [C.3] Z=0 CLSE  ||
#ifdef __cplusplus                                                                                                   // | || [C.3] CPP_IF    ||
}                                                                                                                    // | || [C.3] CPP_CL    ||
#endif /* __cplusplus */                                                                                             // | || [C.3] CPP_EN    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.3] ASM_EN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// ||   + - [ C.4: Dual-Audience Closing WHY & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - + || [C.4] WHY_SEAL  ||
// ||   : For Everyday Builders: Confirms any future .toml or .tablet file has a safe checked fallback reader ready.    : || [C.4] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Exposes C99..23 PODs, streaming visitors & OMNI_TABLET_READER_HEADER_ID. : || [C.4] ENGINE    ||
// ||   : @closing_contract archetype=c_header|seal_macro=true|guard_close=true|extern_c_close=true                     : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                  : || [C.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||                                                                                                                     || [C.5] OPEN      ||
// ||   + - [ C.5: OUTWARD 3RD KEY WITNESS (FROM M.7 PROVERBS 9:1 + NEHEMIAH 8:8) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [C.5] THIRD_KEY ||
// ||   : @scripture_third_key Matthew 17:22 (open:WEB) [C97.159[0+++-]]                                                : || [C.5] THIRD_REF ||
// ||   :   "While they were staying in Galilee, Jesus said to them, \"The Son of Man is about to be delivered up into" : || [C.5] THIRD_TX1 ||
// ||   :   "the hands of men,\""                                                                                       : || [C.5] THIRD_TX2 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// ||                                                                                                                     || [C.5] END_BOX   ||
#endif /* OMNICODE_TRACK0_BEDROCK_READERS_TABLET_H */                                                                // | || [C.5] END_GUARD ||
// +======================================================================================================================+===================+
