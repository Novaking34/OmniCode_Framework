// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Zero-Heap Scanner, Collider & Schema Identity                 | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/scan.h                             | || [M.1] FILE      ||
// || | @id            omnicode.track0.bedrock.scan.h                                                                   | || [M.2] IDENTITY  ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Polyglot C/C++/ASM Scanner & Provenance Primitives                             | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | zero_heap_scanner_primitives                                                    | || [M.2] KIND      ||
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
// || | @role          Freestanding ASCII Slice, 143/140/100 Collider & Schema Identity                                 | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Scanner ABI)                                  | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | C99..C23 + C++20..23 + Rust #[repr(C)] + Go CGO + GAS/NASM Freestanding              | || [M.5] CHASSIS   ||
// || | @scale         O(N) linear pass over caller-owned ASCII spans; O(1) stack structs                               | || [M.5] SCALE     ||
// || | @seams         peers: bedrock/scan.rs, bedrock/omni/scan.{omni,tape} | consumed_by: bedrock.h, readers          | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | || [M.6] INVAR 1   ||
// || |                2. Zero <stdio.h>, <stdlib.h>, or <string.h>; ALLOC_ZERO_HEAP; 7-bit printable ASCII.            | || [M.6] INVAR 2   ||
// || |                3. Operates strictly over NULL-checked (buf, len) spans; maps faults to 0xF3/0xF9/0xFB.          | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Isaiah 28:17                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "Judgment also will I lay to the line, and righteousness to the plummet..."                                 : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Leviticus 19:35                                                                                : || [Z:-1] WEB (+1) ||
// ||   :   "You shall do no unrighteousness in judgment, in measures of length, of weight, or of quantity."            : || [Z:-1] LIGHT    ||
// ||   : @principle     Measure every wall, byte span, and radix bound before interpretation                           : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:ac37bbe1dd1dbddf58646a6d:4a669d54def0dbfc3bf8609a6d9ba318bc934590534e7312      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Checks that every data line inside a visual .tablet or .toml sheet stays straight,   : || [M.8] HUMAN     ||
// ||   :     safe, and cleanly numbered before the operating system ever trusts a single field.                        : || [M.8] HUMAN     ||
// ||   :   For Systems Programmers & Architects: Provides non-owning omni_slice_t spans, 143/140/100 vault geometry,   : || [M.8] ENGINE    ||
// ||   :     omnicode_source_origin_t / omnicode_data_identity_t POD records, and __ASSEMBLER__-safe bounds.           : || [M.8] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Scanner Bounds, POD Types & Origin                 || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Guard | O.2 Sentinels | O.3 143/140/100 View | O.4 POD Types | O.5 Model | O.6 Gate           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Threshold Declarations, Header Guard & Polyglot Macro Fallbacks | Z=0 MACHINE SURFACE ]----------------+ || [O.1] Z=0 BOX   ||
// || | Safe whether included standalone or via bedrock.h; __ASSEMBLER__ exposes numeric constants cleanly.             | || [O.1] INTENT    ||
#ifndef OMNICODE_TRACK0_BEDROCK_SCAN_H                                                                               // | || [O.1] GUARD     ||
#define OMNICODE_TRACK0_BEDROCK_SCAN_H                                                                               // | || [O.1] DEFINE    ||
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
// || +---[ O.2: Intake Dependencies, Zero-Libc Firewall & Sentinels Anchor | Z=0 FIREWALL ]----------------------------+ || [O.2] Z=0 BOX   ||
// || | Tier 1/2 External: NONE (0 stdio/stdlib/string/malloc); Tier 3: sentinels.h (C/C++ mode only).                  | || [O.2] FIREWALL  ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.2] C_GUARD   ||
#include "bedrock/sentinels/sentinels.h"                                                                             // | || [O.2] TIER3_SNT ||
#ifdef __cplusplus                                                                                                   // | || [O.2] CPP_OPEN  ||
extern "C" {                                                                                                         // | || [O.2] EXTERN_C  ||
#endif                                                                                                               // | || [O.2] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] END_C     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Option A 143-Col, Transitional 140 & Legacy 100 Geometry + Schema Bounds | Z=0 BOUNDS ]----------------+ || [O.3] Z=0 BOX   ||
// || | Integer constants active in C99..C23, C++20..C++23, Rust bindgen, Go CGO, and GAS .S assembly.                  | || [O.3] GEOMETRY  ||
/** @brief Canonical byte width of Option A Track 0 .tablet Vault rows (143 + LF). */                                // | || [O.3] DOC_V143  ||
#define OMNI_TABLET_VAULT_COLS OMNI_U_CONST(143)                                                                     // | || [O.3] V143      ||
/** @brief Zero-based byte index (122, cols 123..124) of Option A || central pillar. */                              // | || [O.3] DOC_P143  ||
#define OMNI_TABLET_PILLAR_IDX OMNI_U_CONST(122)                                                                     // | || [O.3] P143      ||
/** @brief Outer wall start index (3) for Option A inner-court .tablet rooms. */                                     // | || [O.3] DOC_RMIN  ||
#define OMNI_TABLET_ROOM_MIN_COL OMNI_U_CONST(3)                                                                     // | || [O.3] RMIN_143  ||
/** @brief Outer wall end index (120, col 121 = L(10)) for Option A room walls. */                                   // | || [O.3] DOC_RMAX  ||
#define OMNI_TABLET_ROOM_MAX_COL OMNI_U_CONST(120)                                                                   // | || [O.3] RMAX_143  ||
/** @brief Transitional 140-col .tablet vault width (0:PASSED_OUTDATED). */                                          // | || [O.3] DOC_V140  ||
#define OMNI_TABLET_TRANSITIONAL_COLS OMNI_U_CONST(140)                                                              // | || [O.3] V140      ||
/** @brief Transitional 140-col central pillar index (119, cols 120..121). */                                        // | || [O.3] DOC_P140  ||
#define OMNI_TABLET_TRANSITIONAL_PILLAR_IDX OMNI_U_CONST(119)                                                        // | || [O.3] P140      ||
/** @brief Transitional 140-col inner room right wall index (117). */                                                // | || [O.3] DOC_TRMAX ||
#define OMNI_TABLET_TRANSITIONAL_ROOM_MAX_COL OMNI_U_CONST(117)                                                      // | || [O.3] RMAX_140  ||
/** @brief Legacy 100-col .tablet compatibility vault width (0:PASSED_OUTDATED). */                                  // | || [O.3] DOC_V100  ||
#define OMNI_TABLET_LEGACY_COLS OMNI_U_CONST(100)                                                                    // | || [O.3] V100      ||
/** @brief Legacy 100-col central pillar index (76, col 77). */                                                      // | || [O.3] DOC_P100  ||
#define OMNI_TABLET_LEGACY_PILLAR_IDX OMNI_U_CONST(76)                                                               // | || [O.3] P100      ||
/** @brief Legacy 100-col inner room left wall index (2). */                                                         // | || [O.3] DOC_LMIN  ||
#define OMNI_TABLET_LEGACY_ROOM_MIN_COL OMNI_U_CONST(2)                                                              // | || [O.3] RMIN_100  ||
/** @brief Legacy 100-col inner room right wall index (74). */                                                       // | || [O.3] DOC_LMAX  ||
#define OMNI_TABLET_LEGACY_ROOM_MAX_COL OMNI_U_CONST(74)                                                             // | || [O.3] RMAX_100  ||
/** @brief Fixed capacity (64 B) for schema id and name POD character arrays. */                                     // | || [O.3] DOC_SCAP  ||
#define OMNI_SCHEMA_STR_CAP OMNI_U_CONST(64)                                                                         // | || [O.3] SCAP      ||
/** @brief Fixed capacity (32 B) for schema layer identifier strings. */                                             // | || [O.3] DOC_LCAP  ||
#define OMNI_SCHEMA_LAYER_CAP OMNI_U_CONST(32)                                                                       // | || [O.3] LCAP      ||
/** @brief Fixed capacity (24 B) for semantic version identifier strings. */                                         // | || [O.3] DOC_VCAP  ||
#define OMNI_SCHEMA_VER_CAP OMNI_U_CONST(24)                                                                         // | || [O.3] VCAP      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: Polyglot POD Types, Slice, Provenance & Origin Helpers | Z=0 SURFACE ]---------------------------------+ || [O.4] Z=0 BOX   ||
// || | Explicit struct/enum tags mirror Rust #[repr(C)] scan.rs and Go CGO cleanly (zero heap).                        | || [O.4] ABI_POD   ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4] C_ONLY    ||
/** @brief Deterministic fault taxonomy mapping scanner errors onto Tryte5 trap sentinels. */                        // | || [O.4] DOC_STAT  ||
enum omnicode_scan_status {                                                                                          // | || [O.4] ENUM_STAT ||
  OMNI_SCAN_OK = 0,                                                                                                  // | || [O.4] ST_OK     ||
  OMNI_SCAN_ERR_WX_HALT = OMNI_SENTINEL_HALT,                                                                        // | || [O.4] ST_HALT   ||
  OMNI_SCAN_ERR_BOUNDS = OMNI_TRAP_BOUNDS,                                                                           // | || [O.4] ST_BOUNDS ||
  OMNI_SCAN_ERR_PARITY = OMNI_TRAP_PARITY_CRC                                                                        // | || [O.4] ST_PARITY ||
};                                                                                                                   // | || [O.4] END_STAT  ||
                                                                                                                     // | || [O.4] GAP_1     ||
/// @brief Non-owning view over a caller-supplied immutable ASCII span (zero allocation).                            // | || [O.4] DOC_SL1   ||
/// @note Everyday: Points to an existing line window on stack or in memory without copying bytes.                   // | || [O.4] DOC_SL2   ||
/// @note Systems: Pair (ptr, len) mirrors Rust &[u8] and C++ std::string_view layouts cleanly.                      // | || [O.4] DOC_SL3   ||
struct omni_slice {                                                                                                  // | || [O.4] SLICE_S   ||
  const char *ptr; /**< Borrowed pointer to immutable 7-bit ASCII bytes (may be NULL if len=0). */                   // | || [O.4] SL_PTR    ||
  size_t len;      /**< Exact byte length valid to dereference from ptr. */                                          // | || [O.4] SL_LEN    ||
};                                                                                                                   // | || [O.4] END_SLICE ||
typedef struct omni_slice omni_slice_t;                                                                              // | || [O.4] SLICE_TD  ||
                                                                                                                     // | || [O.4] GAP_2     ||
/** @brief Source representation tag identifying compiled, TOML, or Sovereign Tablet origin. */                      // | || [O.4] DOC_FMT   ||
enum omnicode_source_format {                                                                                        // | || [O.4] ENUM_FMT  ||
  OMNI_FMT_COMPILED = 0,                                                                                             // | || [O.4] FMT_CMP   ||
  OMNI_FMT_TOML = 1,                                                                                                 // | || [O.4] FMT_TOML  ||
  OMNI_FMT_TABLET = 2                                                                                                // | || [O.4] FMT_TAB   ||
};                                                                                                                   // | || [O.4] END_FMT   ||
                                                                                                                     // | || [O.4] GAP_3     ||
/** @brief Structural sub-region within a parsed source buffer for precise line tracing. */                          // | || [O.4] DOC_ZONE  ||
enum omnicode_source_zone {                                                                                          // | || [O.4] ENUM_ZONE ||
  OMNI_ZONE_WHOLE_FILE = 0,                                                                                          // | || [O.4] ZN_FILE   ||
  OMNI_ZONE_TOML_SECTION = 1,                                                                                        // | || [O.4] ZN_TOML   ||
  OMNI_ZONE_TABLET_INNER = 2,                                                                                        // | || [O.4] ZN_INN    ||
  OMNI_ZONE_TABLET_INNER_GUTTER = 3                                                                                  // | || [O.4] ZN_GUT    ||
};                                                                                                                   // | || [O.4] END_ZONE  ||
                                                                                                                     // | || [O.4] GAP_4     ||
/// @brief Fixed 8-byte provenance coordinate pinpointing format, block, room & line span.                           // | || [O.4] DOC_OR1   ||
/// @note Everyday: Tells builders the exact room and line number where any value came from on disk.                 // | || [O.4] DOC_OR2   ||
struct omnicode_source_origin {                                                                                      // | || [O.4] ORIG_S    ||
  uint8_t format;      /**< Source format enum (omnicode_source_format). */                                          // | || [O.4] OR_FMT    ||
  uint8_t zone;        /**< Structural zone enum (omnicode_source_zone). */                                          // | || [O.4] OR_ZONE   ||
  uint8_t block;       /**< 1-based Block number (1..5), or 0 when unblocked. */                                     // | || [O.4] OR_BLK    ||
  uint8_t room_major;  /**< Room major coordinate (matches Block 1..5 in .tablet). */                                // | || [O.4] OR_RMAJ   ||
  uint8_t room_minor;  /**< Room minor coordinate within the enclosing Block. */                                     // | || [O.4] OR_RMIN   ||
  uint16_t line_start; /**< First 1-based source line contributing to this item. */                                  // | || [O.4] OR_LS     ||
  uint16_t line_end;   /**< Last 1-based source line contributing to this item. */                                   // | || [O.4] OR_LE     ||
};                                                                                                                   // | || [O.4] END_ORIG  ||
typedef struct omnicode_source_origin omnicode_source_origin_t;                                                      // | || [O.4] ORIG_TD   ||
                                                                                                                     // | || [O.4] GAP_5     ||
/// @brief Unified schema identity contract extracted identically from TOML or Tablet twins.                         // | || [O.4] DOC_ID1   ||
/// @note Systems: Bounded char buffers match data/*.toml [schema] and .tablet ROOM 2.1 fields.                      // | || [O.4] DOC_ID2   ||
struct omnicode_data_identity {                                                                                      // | || [O.4] ID_S      ||
  uint8_t rank;                          /**< Track 0 layer rank (0 for passive data contracts). */                  // | || [O.4] ID_RANK   ||
  char id[OMNI_SCHEMA_STR_CAP];          /**< Null-terminated canonical schema @id string. */                        // | || [O.4] ID_ID     ||
  char name[OMNI_SCHEMA_STR_CAP];        /**< Null-terminated short dataset stem name. */                            // | || [O.4] ID_NAME   ||
  char layer[OMNI_SCHEMA_LAYER_CAP];     /**< Null-terminated Track layer identifier. */                             // | || [O.4] ID_LAYER  ||
  char version[OMNI_SCHEMA_VER_CAP];     /**< Null-terminated semantic version string. */                            // | || [O.4] ID_VER    ||
  omnicode_source_origin_t origin;       /**< Disk provenance coordinate where identity parsed. */                   // | || [O.4] ID_ORIG   ||
};                                                                                                                   // | || [O.4] END_ID    ||
typedef struct omnicode_data_identity omnicode_data_identity_t;                                                      // | || [O.4] ID_TD     ||
                                                                                                                     // | || [O.4] GAP_6     ||
/// @brief Constructs an empty source provenance origin for format `fmt`.                                            // | || [O.4] DOC_OEMP  ||
static inline omnicode_source_origin_t omni_origin_empty(uint8_t fmt) OMNI_NOEXCEPT {                                // | || [O.4] FN_OEMP   ||
  omnicode_source_origin_t o;                                                                                        // | || [O.4] EMP_VAR   ||
  o.format = fmt;                                                                                                    // | || [O.4] EMP_FMT   ||
  o.zone = (uint8_t)OMNI_ZONE_WHOLE_FILE;                                                                            // | || [O.4] EMP_ZONE  ||
  o.block = 0U;                                                                                                      // | || [O.4] EMP_BLK   ||
  o.room_major = 0U;                                                                                                 // | || [O.4] EMP_RMAJ  ||
  o.room_minor = 0U;                                                                                                 // | || [O.4] EMP_RMIN  ||
  o.line_start = 0U;                                                                                                 // | || [O.4] EMP_LS    ||
  o.line_end = 0U;                                                                                                   // | || [O.4] EMP_LE    ||
  return o;                                                                                                          // | || [O.4] EMP_RET   ||
}                                                                                                                    // | || [O.4] END_OEMP  ||
                                                                                                                     // | || [O.4] GAP_7     ||
/// @brief Constructs a TOML section provenance span `[start_line, end_line]`.                                       // | || [O.4] DOC_OTOML ||
static inline omnicode_source_origin_t                                                                               // | || [O.4] FN_OTOML1 ||
omni_origin_toml(size_t start_line, size_t end_line) OMNI_NOEXCEPT {                                                 // | || [O.4] FN_OTOML2 ||
  omnicode_source_origin_t o = omni_origin_empty((uint8_t)OMNI_FMT_TOML);                                            // | || [O.4] TOML_INIT ||
  o.zone = (uint8_t)OMNI_ZONE_TOML_SECTION;                                                                          // | || [O.4] TOML_ZN   ||
  o.line_start = (start_line > 65535U) ? 65535U : (uint16_t)start_line;                                              // | || [O.4] TOML_LS   ||
  o.line_end = (end_line > 65535U) ? 65535U : (uint16_t)end_line;                                                    // | || [O.4] TOML_LE   ||
  return o;                                                                                                          // | || [O.4] TOML_RET  ||
}                                                                                                                    // | || [O.4] END_OTOML ||
                                                                                                                     // | || [O.4] GAP_8     ||
/// @brief Constructs a Sovereign `.tablet` provenance coordinate anchored to Block/Room/Line.                       // | || [O.4] DOC_OTAB  ||
static inline omnicode_source_origin_t                                                                               // | || [O.4] FN_OTAB1  ||
omni_origin_tablet(uint8_t zone, uint8_t block, uint8_t rmaj,                                                        // | || [O.4] FN_OTAB2  ||
                   uint8_t rmin, size_t line_no) OMNI_NOEXCEPT {                                                     // | || [O.4] FN_OTAB3  ||
  omnicode_source_origin_t o = omni_origin_empty((uint8_t)OMNI_FMT_TABLET);                                          // | || [O.4] TAB_INIT  ||
  o.zone = zone;                                                                                                     // | || [O.4] TAB_ZN    ||
  o.block = block;                                                                                                   // | || [O.4] TAB_BLK   ||
  o.room_major = rmaj;                                                                                               // | || [O.4] TAB_RMAJ  ||
  o.room_minor = rmin;                                                                                               // | || [O.4] TAB_RMIN  ||
  o.line_start = (line_no > 65535U) ? 65535U : (uint16_t)line_no;                                                    // | || [O.4] TAB_LS    ||
  o.line_end = o.line_start;                                                                                         // | || [O.4] TAB_LE    ||
  return o;                                                                                                          // | || [O.4] TAB_RET   ||
}                                                                                                                    // | || [O.4] END_OTAB  ||
                                                                                                                     // | || [O.4] GAP_9     ||
/// @brief Widens an origin span `[line_start, line_end]` monotonically with `line_no`.                              // | || [O.4] DOC_OREC  ||
static inline void                                                                                                   // | || [O.4] FN_OREC1  ||
omni_origin_record_line(omnicode_source_origin_t *o, size_t line_no) OMNI_NOEXCEPT {                                 // | || [O.4] FN_OREC2  ||
  uint16_t l = (line_no > 65535U) ? 65535U : (uint16_t)line_no;                                                      // | || [O.4] REC_LINE  ||
  if (o == NULL) {                                                                                                   // | || [O.4] REC_NULL  ||
    return;                                                                                                          // | || [O.4] REC_RET   ||
  }                                                                                                                  // | || [O.4] END_NULL  ||
  if (o->line_start == 0U || l < o->line_start) {                                                                    // | || [O.4] REC_MIN   ||
    o->line_start = l;                                                                                               // | || [O.4] SET_MIN   ||
  }                                                                                                                  // | || [O.4] END_MIN   ||
  if (l > o->line_end) {                                                                                             // | || [O.4] REC_MAX   ||
    o->line_end = l;                                                                                                 // | || [O.4] SET_MAX   ||
  }                                                                                                                  // | || [O.4] END_MAX   ||
}                                                                                                                    // | || [O.4] END_OREC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Treats every .tablet or .toml file as an inspected package -- verifying outer walls,   : || [O.5] HUMAN     ||
// ||   :   room corners, and number sizes cleanly before higher OS layers trust a single field.                        : || [O.5] HUMAN     ||
// ||   : For Systems Programmers & Architects: Zero-heap C99..23/C++20..23/Rust/Go/ASM-safe spans and 143/140/100      : || [O.5] ENGINE    ||
// ||   :   geometry keep disk formats and compiled structs bit-identical without dynamic allocation.                   : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.6] PROMISE1  ||
// ||   : @intake_posture polyglot=true|extern_c=true|asm_safe=true                                                     : || [O.6] PROMISE2  ||
// ||   : Geometry bounds, Tryte5 traps & POD types settled at t=0; yielding cleanly to Block 3 decoders.               : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [EXEC] SYNTYNE | BODY --> AUDIT | Freestanding Scanner                                        || [Z:+1] BODY     ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart | Z=0 HEAD ]------------------------------------------------------------------------+ || [B.0] Z=0 BOX   ||
// || | Flow [B.1] Span/Slice (11) -> [B.2] ASCII/Radix (14) -> [B.3] Collider (10) -> [B.4] Identity (5).              | || [B.0] FLOW      ||
// || | Total 40 static inline cogs; every helper uses OMNI_NODISCARD/OMNI_NOEXCEPT/OMNI_NULL without libc.             | || [B.0] CONTRACT  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] ASCII Whitespace, Slice Matching & Bounded Span Splitting | Z=0 COGS ]------------------------+ || [B.1] Z=0 BOX   ||
// || | Non-owning span comparisons, delimiters, token extraction & fixed-byte equality with zero allocation.           | || [B.1] ROLE      ||
/** @brief Return true when `ch` is ASCII horizontal whitespace (`' '`, `'\t'`, or `'\r'`). */                       // | || [B.1] DOC_SPC   ||
OMNI_NODISCARD static inline bool omni_is_space(char ch) OMNI_NOEXCEPT {                                             // | || [B.1] FN_SPC    ||
  return ch == ' ' || ch == '\t' || ch == '\r';                                                                      // | || [B.1] RET_SPC   ||
}                                                                                                                    // | || [B.1] END_SPC   ||
/** @brief Trim leading and trailing ASCII horizontal whitespace from slice `s` in O(N). */                          // | || [B.1] DOC_TRIM  ||
OMNI_NODISCARD static inline omni_slice_t omni_slice_trim(omni_slice_t s) OMNI_NOEXCEPT {                            // | || [B.1] FN_TRIM   ||
  if (s.ptr == OMNI_NULL) {                                                                                          // | || [B.1] TRIM_NULL ||
    s.len = 0U;                                                                                                      // | || [B.1] TRIM_ZERO ||
    return s;                                                                                                        // | || [B.1] TRIM_RN   ||
  }                                                                                                                  // | || [B.1] TRIM_E1   ||
  while (s.len > 0U && omni_is_space(s.ptr[0])) {                                                                    // | || [B.1] TRIM_L    ||
    s.ptr += 1U;                                                                                                     // | || [B.1] TRIM_INC  ||
    s.len -= 1U;                                                                                                     // | || [B.1] TRIM_DEC  ||
  }                                                                                                                  // | || [B.1] TRIM_EL   ||
  while (s.len > 0U && omni_is_space(s.ptr[s.len - 1U])) {                                                           // | || [B.1] TRIM_R    ||
    s.len -= 1U;                                                                                                     // | || [B.1] TRIM_RDEC ||
  }                                                                                                                  // | || [B.1] TRIM_ER   ||
  return s;                                                                                                          // | || [B.1] RET_TRIM  ||
}                                                                                                                    // | || [B.1] END_TRIM  ||
/** @brief Compare bounded slice `s` for exact equality against NUL-terminated ASCII `lit`. */                       // | || [B.1] DOC_EQ    ||
OMNI_NODISCARD static inline bool omni_slice_eq(omni_slice_t s, const char *lit) OMNI_NOEXCEPT {                     // | || [B.1] FN_EQ     ||
  size_t i = 0U;                                                                                                     // | || [B.1] EQ_IDX    ||
  if (lit == OMNI_NULL || (s.len > 0U && s.ptr == OMNI_NULL)) {                                                      // | || [B.1] EQ_NULL   ||
    return false;                                                                                                    // | || [B.1] EQ_FALSE  ||
  }                                                                                                                  // | || [B.1] EQ_E1     ||
  while (lit[i] != '\0') {                                                                                           // | || [B.1] EQ_LOOP   ||
    if (i >= s.len || s.ptr[i] != lit[i]) {                                                                          // | || [B.1] EQ_CMP    ||
      return false;                                                                                                  // | || [B.1] EQ_F2     ||
    }                                                                                                                // | || [B.1] EQ_E2     ||
    ++i;                                                                                                             // | || [B.1] EQ_INC    ||
  }                                                                                                                  // | || [B.1] EQ_ELOOP  ||
  return i == s.len;                                                                                                 // | || [B.1] RET_EQ    ||
}                                                                                                                    // | || [B.1] END_EQ    ||
/** @brief Return true when bounded slice `s` begins with literal prefix `pfx`. */                                   // | || [B.1] DOC_PFX   ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.1] RET_T_PFX ||
omni_slice_starts_with(omni_slice_t s, const char *pfx) OMNI_NOEXCEPT {                                              // | || [B.1] FN_PFX    ||
  size_t i = 0U;                                                                                                     // | || [B.1] PFX_IDX   ||
  if (pfx == OMNI_NULL || (s.len > 0U && s.ptr == OMNI_NULL)) {                                                      // | || [B.1] PFX_NULL  ||
    return false;                                                                                                    // | || [B.1] PFX_FALSE ||
  }                                                                                                                  // | || [B.1] PFX_E1    ||
  while (pfx[i] != '\0') {                                                                                           // | || [B.1] PFX_LOOP  ||
    if (i >= s.len || s.ptr[i] != pfx[i]) {                                                                          // | || [B.1] PFX_CMP   ||
      return false;                                                                                                  // | || [B.1] PFX_F2    ||
    }                                                                                                                // | || [B.1] PFX_E2    ||
    ++i;                                                                                                             // | || [B.1] PFX_INC   ||
  }                                                                                                                  // | || [B.1] PFX_ELOOP ||
  return true;                                                                                                       // | || [B.1] RET_PFX   ||
}                                                                                                                    // | || [B.1] END_PFX   ||
/** @brief Find first index of byte `target` inside slice `s`, or `-1` if absent. */                                 // | || [B.1] DOC_FCHR  ||
OMNI_NODISCARD static inline int                                                                                     // | || [B.1] RET_FCHR  ||
omni_slice_find_char(omni_slice_t s, char target) OMNI_NOEXCEPT {                                                    // | || [B.1] FN_FCHR   ||
  size_t i = 0U;                                                                                                     // | || [B.1] FCHR_IDX  ||
  if (s.ptr == OMNI_NULL) {                                                                                          // | || [B.1] FCHR_NULL ||
    return -1;                                                                                                       // | || [B.1] FCHR_NF   ||
  }                                                                                                                  // | || [B.1] FCHR_E1   ||
  for (i = 0U; i < s.len; ++i) {                                                                                     // | || [B.1] FCHR_LOOP ||
    if (s.ptr[i] == target) {                                                                                        // | || [B.1] FCHR_HIT  ||
      return (int)i;                                                                                                 // | || [B.1] FCHR_POS  ||
    }                                                                                                                // | || [B.1] FCHR_E2   ||
  }                                                                                                                  // | || [B.1] FCHR_EL   ||
  return -1;                                                                                                         // | || [B.1] FCHR_NONE ||
}                                                                                                                    // | || [B.1] END_FCHR  ||
/** @brief Find first byte offset of NUL-terminated `needle` inside slice `s`, or `-1`. */                           // | || [B.1] DOC_FSTR  ||
OMNI_NODISCARD static inline int                                                                                     // | || [B.1] RET_FSTR  ||
omni_slice_find_str(omni_slice_t s, const char *needle) OMNI_NOEXCEPT {                                              // | || [B.1] FN_FSTR   ||
  size_t nlen = 0U;                                                                                                  // | || [B.1] FSTR_NLEN ||
  size_t i = 0U;                                                                                                     // | || [B.1] FSTR_IDX  ||
  if (s.ptr == OMNI_NULL || needle == OMNI_NULL) {                                                                   // | || [B.1] FSTR_NULL ||
    return -1;                                                                                                       // | || [B.1] FSTR_NF1  ||
  }                                                                                                                  // | || [B.1] FSTR_E1   ||
  while (needle[nlen] != '\0') {                                                                                     // | || [B.1] FSTR_LENL ||
    nlen += 1U;                                                                                                      // | || [B.1] FSTR_LINC ||
  }                                                                                                                  // | || [B.1] FSTR_LEN2 ||
  if (nlen == 0U || s.len < nlen) {                                                                                  // | || [B.1] FSTR_CHK  ||
    return -1;                                                                                                       // | || [B.1] FSTR_NF2  ||
  }                                                                                                                  // | || [B.1] FSTR_E2   ||
  for (i = 0U; i <= s.len - nlen; ++i) {                                                                             // | || [B.1] FSTR_OUT  ||
    size_t j = 0U;                                                                                                   // | || [B.1] FSTR_J    ||
    bool matched = true;                                                                                             // | || [B.1] FSTR_OK   ||
    for (j = 0U; j < nlen; ++j) {                                                                                    // | || [B.1] FSTR_IN   ||
      if (s.ptr[i + j] != needle[j]) {                                                                               // | || [B.1] FSTR_DIFF ||
        matched = false;                                                                                             // | || [B.1] FSTR_NO   ||
        break;                                                                                                       // | || [B.1] FSTR_BRK  ||
      }                                                                                                              // | || [B.1] FSTR_E3   ||
    }                                                                                                                // | || [B.1] FSTR_EIN  ||
    if (matched) {                                                                                                   // | || [B.1] FSTR_HIT  ||
      return (int)i;                                                                                                 // | || [B.1] FSTR_POS  ||
    }                                                                                                                // | || [B.1] FSTR_E4   ||
  }                                                                                                                  // | || [B.1] FSTR_EOUT ||
  return -1;                                                                                                         // | || [B.1] FSTR_NONE ||
}                                                                                                                    // | || [B.1] END_FSTR  ||
/** @brief Return true if non-NULL `needle` occurs anywhere inside `hay` (empty matches true). */                    // | || [B.1] DOC_CONT  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.1] RET_CONT  ||
omni_slice_contains(omni_slice_t hay, const char *needle) OMNI_NOEXCEPT {                                            // | || [B.1] FN_CONT   ||
  if (needle == OMNI_NULL || (hay.len > 0U && hay.ptr == OMNI_NULL)) {                                               // | || [B.1] CONT_NULL ||
    return false;                                                                                                    // | || [B.1] CONT_F    ||
  }                                                                                                                  // | || [B.1] CONT_E1   ||
  if (needle[0] == '\0') {                                                                                           // | || [B.1] CONT_EMP  ||
    return true;                                                                                                     // | || [B.1] CONT_T    ||
  }                                                                                                                  // | || [B.1] CONT_E2   ||
  return omni_slice_find_str(hay, needle) >= 0;                                                                      // | || [B.1] RET_CONTV ||
}                                                                                                                    // | || [B.1] END_CONT  ||
/** @brief Split slice `s` once on delimiter byte `delim` into `left` and `right` sub-slices. */                     // | || [B.1] DOC_SPL1  ||
OMNI_NODISCARD static inline bool omni_split_once_char(                                                              // | || [B.1] FN_SPL1A  ||
    omni_slice_t s, char delim, omni_slice_t *left, omni_slice_t *right) OMNI_NOEXCEPT {                             // | || [B.1] FN_SPL1B  ||
  int pos = -1;                                                                                                      // | || [B.1] SPL1_POS  ||
  if (left == OMNI_NULL || right == OMNI_NULL) {                                                                     // | || [B.1] SPL1_NULL ||
    return false;                                                                                                    // | || [B.1] SPL1_F1   ||
  }                                                                                                                  // | || [B.1] SPL1_E1   ||
  pos = omni_slice_find_char(s, delim);                                                                              // | || [B.1] SPL1_FIND ||
  if (pos < 0) {                                                                                                     // | || [B.1] SPL1_CHK  ||
    return false;                                                                                                    // | || [B.1] SPL1_F2   ||
  }                                                                                                                  // | || [B.1] SPL1_E2   ||
  left->ptr = s.ptr;                                                                                                 // | || [B.1] SPL1_LPTR ||
  left->len = (size_t)pos;                                                                                           // | || [B.1] SPL1_LLEN ||
  right->ptr = s.ptr + (size_t)pos + 1U;                                                                             // | || [B.1] SPL1_RPTR ||
  right->len = s.len - (size_t)pos - 1U;                                                                             // | || [B.1] SPL1_RLEN ||
  return true;                                                                                                       // | || [B.1] RET_SPL1  ||
}                                                                                                                    // | || [B.1] END_SPL1  ||
/** @brief Split slice `s` once on `".."` range separator into `left` and `right` sub-slices. */                     // | || [B.1] DOC_SPLD  ||
OMNI_NODISCARD static inline bool omni_split_once_dots(                                                              // | || [B.1] FN_SPLDA  ||
    omni_slice_t s, omni_slice_t *left, omni_slice_t *right) OMNI_NOEXCEPT {                                         // | || [B.1] FN_SPLDB  ||
  int pos = -1;                                                                                                      // | || [B.1] SPLD_POS  ||
  if (left == OMNI_NULL || right == OMNI_NULL) {                                                                     // | || [B.1] SPLD_NULL ||
    return false;                                                                                                    // | || [B.1] SPLD_F1   ||
  }                                                                                                                  // | || [B.1] SPLD_E1   ||
  pos = omni_slice_find_str(s, "..");                                                                                // | || [B.1] SPLD_FIND ||
  if (pos < 0) {                                                                                                     // | || [B.1] SPLD_CHK  ||
    return false;                                                                                                    // | || [B.1] SPLD_F2   ||
  }                                                                                                                  // | || [B.1] SPLD_E2   ||
  left->ptr = s.ptr;                                                                                                 // | || [B.1] SPLD_LPTR ||
  left->len = (size_t)pos;                                                                                           // | || [B.1] SPLD_LLEN ||
  right->ptr = s.ptr + (size_t)pos + 2U;                                                                             // | || [B.1] SPLD_RPTR ||
  right->len = s.len - (size_t)pos - 2U;                                                                             // | || [B.1] SPLD_RLEN ||
  return true;                                                                                                       // | || [B.1] RET_SPLD  ||
}                                                                                                                    // | || [B.1] END_SPLD  ||
/** @brief Extract trimmed leading token before first `' '`, `'('`, or `'\t'` in slice `s`. */                       // | || [B.1] DOC_TOK   ||
OMNI_NODISCARD static inline omni_slice_t omni_leading_token(omni_slice_t s) OMNI_NOEXCEPT {                         // | || [B.1] FN_TOK    ||
  size_t i = 0U;                                                                                                     // | || [B.1] TOK_IDX   ||
  s = omni_slice_trim(s);                                                                                            // | || [B.1] TOK_TRIM  ||
  for (i = 0U; i < s.len; ++i) {                                                                                     // | || [B.1] TOK_LOOP  ||
    if (s.ptr[i] == ' ' || s.ptr[i] == '(' || s.ptr[i] == '\t') {                                                    // | || [B.1] TOK_BRK   ||
      s.len = i;                                                                                                     // | || [B.1] TOK_CUT   ||
      return omni_slice_trim(s);                                                                                     // | || [B.1] TOK_RET1  ||
    }                                                                                                                // | || [B.1] TOK_E1    ||
  }                                                                                                                  // | || [B.1] TOK_ELOOP ||
  return s;                                                                                                          // | || [B.1] RET_TOK   ||
}                                                                                                                    // | || [B.1] END_TOK   ||
/** @brief Constant-length `n`-byte buffer equality check without `<string.h>` dependency. */                        // | || [B.1] DOC_FXEQ  ||
OMNI_NODISCARD static inline bool omni_fixed_bytes_equal(                                                            // | || [B.1] FN_FXEQA  ||
    const char *a, const char *b, size_t n) OMNI_NOEXCEPT {                                                          // | || [B.1] FN_FXEQB  ||
  size_t i = 0U;                                                                                                     // | || [B.1] FXEQ_IDX  ||
  if (a == OMNI_NULL || b == OMNI_NULL) {                                                                            // | || [B.1] FXEQ_NULL ||
    return false;                                                                                                    // | || [B.1] FXEQ_F1   ||
  }                                                                                                                  // | || [B.1] FXEQ_E1   ||
  for (i = 0U; i < n; ++i) {                                                                                         // | || [B.1] FXEQ_LOOP ||
    if (a[i] != b[i]) {                                                                                              // | || [B.1] FXEQ_DIFF ||
      return false;                                                                                                  // | || [B.1] FXEQ_F2   ||
    }                                                                                                                // | || [B.1] FXEQ_E2   ||
  }                                                                                                                  // | || [B.1] FXEQ_EL   ||
  return true;                                                                                                       // | || [B.1] RET_FXEQ  ||
}                                                                                                                    // | || [B.1] END_FXEQ  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: <Triangle> ASCII Validation, Line Cursor & Numeric Decoders | Z=0 COGS ]-------------------------------+ || [B.2] Z=0 BOX   ||
// || | Reject non-ASCII bytes, iterate lines cleanly, and parse overflow-safe 64/32/16/8 decimal/hex/bool values.      | || [B.2] ROLE      ||
/** @brief Verify every byte in `buf[0..len)` is printable 7-bit ASCII or CR/LF/TAB whitespace. */                   // | || [B.2] DOC_ASC   ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2] RET_ASC   ||
omni_validate_ascii_span(const char *buf, size_t len) OMNI_NOEXCEPT {                                                // | || [B.2] FN_ASC    ||
  size_t i = 0U;                                                                                                     // | || [B.2] ASC_IDX   ||
  if (buf == OMNI_NULL) {                                                                                            // | || [B.2] ASC_NULL  ||
    return false;                                                                                                    // | || [B.2] ASC_F1    ||
  }                                                                                                                  // | || [B.2] ASC_E1    ||
  for (i = 0U; i < len; ++i) {                                                                                       // | || [B.2] ASC_LOOP  ||
    unsigned char b = (unsigned char)buf[i];                                                                         // | || [B.2] ASC_BYTE  ||
    if (b == (unsigned char)'\n' || b == (unsigned char)'\r' ||                                                      // | || [B.2] ASC_WS1   ||
        b == (unsigned char)'\t') {                                                                                  // | || [B.2] ASC_WS2   ||
      continue;                                                                                                      // | || [B.2] ASC_CONT  ||
    }                                                                                                                // | || [B.2] ASC_E2    ||
    if (b < 0x20U || b > 0x7EU) {                                                                                    // | || [B.2] ASC_RNG   ||
      return false;                                                                                                  // | || [B.2] ASC_F2    ||
    }                                                                                                                // | || [B.2] ASC_E3    ||
  }                                                                                                                  // | || [B.2] ASC_ELOOP ||
  return true;                                                                                                       // | || [B.2] RET_ASCV  ||
}                                                                                                                    // | || [B.2] END_ASC   ||
/** @brief Advance `*cursor` by one CR/LF-stripped line inside `buf[0..len)` without allocating. */                  // | || [B.2] DOC_LINE  ||
OMNI_NODISCARD static inline bool omni_next_line(                                                                    // | || [B.2] FN_LINEA  ||
    const char *buf, size_t len, size_t *cursor, omni_slice_t *out_line) OMNI_NOEXCEPT {                             // | || [B.2] FN_LINEB  ||
  size_t start = 0U;                                                                                                 // | || [B.2] LN_START  ||
  size_t i = 0U;                                                                                                     // | || [B.2] LN_IDX    ||
  if (buf == OMNI_NULL || cursor == OMNI_NULL || out_line == OMNI_NULL) {                                            // | || [B.2] LN_NULL   ||
    return false;                                                                                                    // | || [B.2] LN_F1     ||
  }                                                                                                                  // | || [B.2] LN_E1     ||
  start = *cursor;                                                                                                   // | || [B.2] LN_CUR    ||
  i = start;                                                                                                         // | || [B.2] LN_SETI   ||
  if (start > len) {                                                                                                 // | || [B.2] LN_PAST   ||
    return false;                                                                                                    // | || [B.2] LN_F2     ||
  }                                                                                                                  // | || [B.2] LN_E2     ||
  if (start == len) {                                                                                                // | || [B.2] LN_EOF    ||
    *cursor = len + 1U;                                                                                              // | || [B.2] LN_ENDC   ||
    return false;                                                                                                    // | || [B.2] LN_F3     ||
  }                                                                                                                  // | || [B.2] LN_E3     ||
  while (i < len && buf[i] != '\n') {                                                                                // | || [B.2] LN_SCAN   ||
    i += 1U;                                                                                                         // | || [B.2] LN_INC    ||
  }                                                                                                                  // | || [B.2] LN_ESCAN  ||
  out_line->ptr = buf + start;                                                                                       // | || [B.2] LN_PTR    ||
  out_line->len = i - start;                                                                                         // | || [B.2] LN_LEN    ||
  if (out_line->len > 0U && out_line->ptr[out_line->len - 1U] == '\r') {                                             // | || [B.2] LN_CR     ||
    out_line->len -= 1U;                                                                                             // | || [B.2] LN_STRIP  ||
  }                                                                                                                  // | || [B.2] LN_ECR    ||
  *cursor = (i < len) ? (i + 1U) : (len + 1U);                                                                       // | || [B.2] LN_ADV    ||
  return true;                                                                                                       // | || [B.2] RET_LINE  ||
}                                                                                                                    // | || [B.2] END_LINE  ||
/** @brief Decode one hexadecimal nibble `'0'..'9'`, `'a'..'f'`, or `'A'..'F'` into `*out_nib`. */                   // | || [B.2] DOC_NIB   ||
OMNI_NODISCARD static inline bool omni_hex_nibble(char ch, uint8_t *out_nib) OMNI_NOEXCEPT {                         // | || [B.2] FN_NIB    ||
  if (out_nib == OMNI_NULL) {                                                                                        // | || [B.2] NIB_NULL  ||
    return false;                                                                                                    // | || [B.2] NIB_F1    ||
  }                                                                                                                  // | || [B.2] NIB_E1    ||
  if (ch >= '0' && ch <= '9') {                                                                                      // | || [B.2] NIB_09    ||
    *out_nib = (uint8_t)(ch - '0');                                                                                  // | || [B.2] NIB_SET1  ||
    return true;                                                                                                     // | || [B.2] NIB_T1    ||
  }                                                                                                                  // | || [B.2] NIB_E2    ||
  if (ch >= 'a' && ch <= 'f') {                                                                                      // | || [B.2] NIB_AF    ||
    *out_nib = (uint8_t)(ch - 'a' + 10);                                                                             // | || [B.2] NIB_SET2  ||
    return true;                                                                                                     // | || [B.2] NIB_T2    ||
  }                                                                                                                  // | || [B.2] NIB_E3    ||
  if (ch >= 'A' && ch <= 'F') {                                                                                      // | || [B.2] NIB_UP    ||
    *out_nib = (uint8_t)(ch - 'A' + 10);                                                                             // | || [B.2] NIB_SET3  ||
    return true;                                                                                                     // | || [B.2] NIB_T3    ||
  }                                                                                                                  // | || [B.2] NIB_E4    ||
  return false;                                                                                                      // | || [B.2] RET_NIB   ||
}                                                                                                                    // | || [B.2] END_NIB   ||
/** @brief Parse unsigned 64-bit decimal ASCII slice into `*out_val` with overflow rejection. */                     // | || [B.2] DOC_U64   ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2] RET_U64   ||
omni_parse_u64_slice(omni_slice_t s, uint64_t *out_val) OMNI_NOEXCEPT {                                              // | || [B.2] FN_U64    ||
  size_t i = 0U;                                                                                                     // | || [B.2] U64_IDX   ||
  uint64_t acc = 0ULL;                                                                                               // | || [B.2] U64_ACC   ||
  if (out_val == OMNI_NULL) {                                                                                        // | || [B.2] U64_NULL  ||
    return false;                                                                                                    // | || [B.2] U64_F1    ||
  }                                                                                                                  // | || [B.2] U64_E1    ||
  s = omni_slice_trim(s);                                                                                            // | || [B.2] U64_TRIM  ||
  if (s.len == 0U || s.ptr == OMNI_NULL) {                                                                           // | || [B.2] U64_EMP   ||
    return false;                                                                                                    // | || [B.2] U64_F2    ||
  }                                                                                                                  // | || [B.2] U64_E2    ||
  for (i = 0U; i < s.len; ++i) {                                                                                     // | || [B.2] U64_LOOP  ||
    char ch = s.ptr[i];                                                                                              // | || [B.2] U64_CH    ||
    uint64_t digit = 0ULL;                                                                                           // | || [B.2] U64_DIG   ||
    if (ch < '0' || ch > '9') {                                                                                      // | || [B.2] U64_BAD   ||
      return false;                                                                                                  // | || [B.2] U64_F3    ||
    }                                                                                                                // | || [B.2] U64_E3    ||
    digit = (uint64_t)(ch - '0');                                                                                    // | || [B.2] U64_CVT   ||
    if (acc > ((~0ULL - digit) / 10ULL)) {                                                                           // | || [B.2] U64_OVF   ||
      return false;                                                                                                  // | || [B.2] U64_F4    ||
    }                                                                                                                // | || [B.2] U64_E4    ||
    acc = (acc * 10ULL) + digit;                                                                                     // | || [B.2] U64_MUL   ||
  }                                                                                                                  // | || [B.2] U64_ELOOP ||
  *out_val = acc;                                                                                                    // | || [B.2] U64_OUT   ||
  return true;                                                                                                       // | || [B.2] RET_U64OK ||
}                                                                                                                    // | || [B.2] END_U64   ||
/** @brief Parse bounded unsigned 32-bit decimal slice (`0..4294967295`) into `*out_val`. */                         // | || [B.2] DOC_U32   ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2] RET_U32   ||
omni_parse_u32_slice(omni_slice_t s, uint32_t *out_val) OMNI_NOEXCEPT {                                              // | || [B.2] FN_U32    ||
  uint64_t v = 0ULL;                                                                                                 // | || [B.2] U32_VAL   ||
  if (out_val == OMNI_NULL || !omni_parse_u64_slice(s, &v) || v > 4294967295ULL) {                                   // | || [B.2] U32_CHK   ||
    return false;                                                                                                    // | || [B.2] U32_F     ||
  }                                                                                                                  // | || [B.2] U32_E     ||
  *out_val = (uint32_t)v;                                                                                            // | || [B.2] U32_OUT   ||
  return true;                                                                                                       // | || [B.2] RET_U32OK ||
}                                                                                                                    // | || [B.2] END_U32   ||
/** @brief Parse bounded unsigned 16-bit decimal slice (`0..65535`) into `*out_val`. */                              // | || [B.2] DOC_U16   ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2] RET_U16   ||
omni_parse_u16_slice(omni_slice_t s, uint16_t *out_val) OMNI_NOEXCEPT {                                              // | || [B.2] FN_U16    ||
  uint32_t v = 0U;                                                                                                   // | || [B.2] U16_VAL   ||
  if (out_val == OMNI_NULL || !omni_parse_u32_slice(s, &v) || v > 65535U) {                                          // | || [B.2] U16_CHK   ||
    return false;                                                                                                    // | || [B.2] U16_F     ||
  }                                                                                                                  // | || [B.2] U16_E     ||
  *out_val = (uint16_t)v;                                                                                            // | || [B.2] U16_OUT   ||
  return true;                                                                                                       // | || [B.2] RET_U16OK ||
}                                                                                                                    // | || [B.2] END_U16   ||
/** @brief Parse bounded unsigned 8-bit decimal slice (`0..255`) into `*out_val`. */                                 // | || [B.2] DOC_U8    ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2] RET_U8    ||
omni_parse_u8_slice(omni_slice_t s, uint8_t *out_val) OMNI_NOEXCEPT {                                                // | || [B.2] FN_U8     ||
  uint16_t v = 0U;                                                                                                   // | || [B.2] U8_VAL    ||
  if (out_val == OMNI_NULL || !omni_parse_u16_slice(s, &v) || v > 255U) {                                            // | || [B.2] U8_CHK    ||
    return false;                                                                                                    // | || [B.2] U8_F      ||
  }                                                                                                                  // | || [B.2] U8_E      ||
  *out_val = (uint8_t)v;                                                                                             // | || [B.2] U8_OUT    ||
  return true;                                                                                                       // | || [B.2] RET_U8OK  ||
}                                                                                                                    // | || [B.2] END_U8    ||
/** @brief Parse signed 16-bit decimal slice (`-32768..32767`) into `*out_val` without UB. */                        // | || [B.2] DOC_I16   ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2] RET_I16   ||
omni_parse_i16_slice(omni_slice_t s, int16_t *out_val) OMNI_NOEXCEPT {                                               // | || [B.2] FN_I16    ||
  size_t i = 0U;                                                                                                     // | || [B.2] I16_IDX   ||
  bool neg = false;                                                                                                  // | || [B.2] I16_NEG   ||
  int32_t acc = 0;                                                                                                   // | || [B.2] I16_ACC   ||
  if (out_val == OMNI_NULL) {                                                                                        // | || [B.2] I16_NULL  ||
    return false;                                                                                                    // | || [B.2] I16_F1    ||
  }                                                                                                                  // | || [B.2] I16_E1    ||
  s = omni_slice_trim(s);                                                                                            // | || [B.2] I16_TRIM  ||
  if (s.len == 0U || s.ptr == OMNI_NULL) {                                                                           // | || [B.2] I16_EMP   ||
    return false;                                                                                                    // | || [B.2] I16_F2    ||
  }                                                                                                                  // | || [B.2] I16_E2    ||
  if (s.ptr[0] == '-') {                                                                                             // | || [B.2] I16_MIN   ||
    neg = true;                                                                                                      // | || [B.2] I16_SETN  ||
    i = 1U;                                                                                                          // | || [B.2] I16_I1    ||
  } else if (s.ptr[0] == '+') {                                                                                      // | || [B.2] I16_PLS   ||
    i = 1U;                                                                                                          // | || [B.2] I16_I2    ||
  }                                                                                                                  // | || [B.2] I16_ESGN  ||
  if (i >= s.len) {                                                                                                  // | || [B.2] I16_NODG  ||
    return false;                                                                                                    // | || [B.2] I16_F3    ||
  }                                                                                                                  // | || [B.2] I16_E3    ||
  for (; i < s.len; ++i) {                                                                                           // | || [B.2] I16_LOOP  ||
    char ch = s.ptr[i];                                                                                              // | || [B.2] I16_CH    ||
    if (ch < '0' || ch > '9') {                                                                                      // | || [B.2] I16_BAD   ||
      return false;                                                                                                  // | || [B.2] I16_F4    ||
    }                                                                                                                // | || [B.2] I16_E4    ||
    acc = (acc * 10) + (int32_t)(ch - '0');                                                                          // | || [B.2] I16_MUL   ||
    if (acc > 32768) {                                                                                               // | || [B.2] I16_OVF   ||
      return false;                                                                                                  // | || [B.2] I16_F5    ||
    }                                                                                                                // | || [B.2] I16_E5    ||
  }                                                                                                                  // | || [B.2] I16_ELOOP ||
  if (neg) {                                                                                                         // | || [B.2] I16_APPLY ||
    acc = -acc;                                                                                                      // | || [B.2] I16_FLIP  ||
  }                                                                                                                  // | || [B.2] I16_ENEG  ||
  if (acc < -32768 || acc > 32767) {                                                                                 // | || [B.2] I16_BND   ||
    return false;                                                                                                    // | || [B.2] I16_F6    ||
  }                                                                                                                  // | || [B.2] I16_E6    ||
  *out_val = (int16_t)acc;                                                                                           // | || [B.2] I16_OUT   ||
  return true;                                                                                                       // | || [B.2] RET_I16OK ||
}                                                                                                                    // | || [B.2] END_I16   ||
/** @brief Parse signed 8-bit decimal slice (`-128..127`) into `*out_val` cleanly. */                                // | || [B.2] DOC_I8    ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2] RET_I8    ||
omni_parse_i8_slice(omni_slice_t s, int8_t *out_val) OMNI_NOEXCEPT {                                                 // | || [B.2] FN_I8     ||
  int16_t v = 0;                                                                                                     // | || [B.2] I8_VAL    ||
  if (out_val == OMNI_NULL || !omni_parse_i16_slice(s, &v) || v < -128 || v > 127) {                                 // | || [B.2] I8_CHK    ||
    return false;                                                                                                    // | || [B.2] I8_F      ||
  }                                                                                                                  // | || [B.2] I8_E      ||
  *out_val = (int8_t)v;                                                                                              // | || [B.2] I8_OUT    ||
  return true;                                                                                                       // | || [B.2] RET_I8OK  ||
}                                                                                                                    // | || [B.2] END_I8    ||
/** @brief Parse 0x/0X-prefixed 64-bit hex slice without wraparound (1..16 nibbles). */                              // | || [B.2] DOC_HX64  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2] RET_HX64  ||
omni_parse_hex_u64_slice(omni_slice_t s, uint64_t *out_val) OMNI_NOEXCEPT {                                          // | || [B.2] FN_HX64   ||
  size_t i = 0U;                                                                                                     // | || [B.2] HX64_IDX  ||
  uint64_t acc = 0ULL;                                                                                               // | || [B.2] HX64_ACC  ||
  if (out_val == OMNI_NULL) {                                                                                        // | || [B.2] HX64_NULL ||
    return false;                                                                                                    // | || [B.2] HX64_F1   ||
  }                                                                                                                  // | || [B.2] HX64_E1   ||
  s = omni_slice_trim(s);                                                                                            // | || [B.2] HX64_TRIM ||
  if (s.len < 3U || s.len > 18U || s.ptr == OMNI_NULL || s.ptr[0] != '0') {                                          // | || [B.2] HX64_HDR  ||
    return false;                                                                                                    // | || [B.2] HX64_F2   ||
  }                                                                                                                  // | || [B.2] HX64_E2   ||
  if (s.ptr[1] != 'x' && s.ptr[1] != 'X') {                                                                          // | || [B.2] HX64_X    ||
    return false;                                                                                                    // | || [B.2] HX64_F3   ||
  }                                                                                                                  // | || [B.2] HX64_E3   ||
  for (i = 2U; i < s.len; ++i) {                                                                                     // | || [B.2] HX64_LOOP ||
    uint8_t nib = 0U;                                                                                                // | || [B.2] HX64_NIB  ||
    if (!omni_hex_nibble(s.ptr[i], &nib)) {                                                                          // | || [B.2] HX64_DEC  ||
      return false;                                                                                                  // | || [B.2] HX64_F4   ||
    }                                                                                                                // | || [B.2] HX64_E4   ||
    acc = (acc << 4U) | (uint64_t)nib;                                                                               // | || [B.2] HX64_ACC2 ||
  }                                                                                                                  // | || [B.2] HX64_EL   ||
  *out_val = acc;                                                                                                    // | || [B.2] HX64_OUT  ||
  return true;                                                                                                       // | || [B.2] RET_HX64V ||
}                                                                                                                    // | || [B.2] END_HX64  ||
/** @brief Parse bounded `0x`-prefixed 16-bit hexadecimal slice (`0..0xFFFF`) into `*out_val`. */                    // | || [B.2] DOC_HX16  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2] RET_HX16  ||
omni_parse_hex_u16_slice(omni_slice_t s, uint16_t *out_val) OMNI_NOEXCEPT {                                          // | || [B.2] FN_HX16   ||
  uint64_t v = 0ULL;                                                                                                 // | || [B.2] HX16_VAL  ||
  s = omni_slice_trim(s);                                                                                            // | || [B.2] HX16_TRIM ||
  if (out_val == OMNI_NULL || s.len > 6U || !omni_parse_hex_u64_slice(s, &v) ||                                      // | || [B.2] HX16_CHK1 ||
      v > 65535ULL) {                                                                                                // | || [B.2] HX16_CHK2 ||
    return false;                                                                                                    // | || [B.2] HX16_F    ||
  }                                                                                                                  // | || [B.2] HX16_E    ||
  *out_val = (uint16_t)v;                                                                                            // | || [B.2] HX16_OUT  ||
  return true;                                                                                                       // | || [B.2] RET_HX16V ||
}                                                                                                                    // | || [B.2] END_HX16  ||
/** @brief Parse bounded `0x`-prefixed 8-bit hexadecimal slice (`0x00..0xFF`) into `*out_val`. */                    // | || [B.2] DOC_HX8   ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2] RET_HX8   ||
omni_parse_hex_u8_slice(omni_slice_t s, uint8_t *out_val) OMNI_NOEXCEPT {                                            // | || [B.2] FN_HX8    ||
  uint16_t v = 0U;                                                                                                   // | || [B.2] HX8_VAL   ||
  s = omni_slice_trim(s);                                                                                            // | || [B.2] HX8_TRIM  ||
  if (out_val == OMNI_NULL || s.len > 4U || !omni_parse_hex_u16_slice(s, &v) ||                                      // | || [B.2] HX8_CHK1  ||
      v > 255U) {                                                                                                    // | || [B.2] HX8_CHK2  ||
    return false;                                                                                                    // | || [B.2] HX8_F     ||
  }                                                                                                                  // | || [B.2] HX8_E     ||
  *out_val = (uint8_t)v;                                                                                             // | || [B.2] HX8_OUT   ||
  return true;                                                                                                       // | || [B.2] RET_HX8V  ||
}                                                                                                                    // | || [B.2] END_HX8   ||
/** @brief Parse strict lowercase `"true"` or `"false"` literal slice into `*out_val`. */                            // | || [B.2] DOC_BOOL  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2] RET_BOOLT ||
omni_parse_bool_slice(omni_slice_t s, bool *out_val) OMNI_NOEXCEPT {                                                 // | || [B.2] FN_BOOL   ||
  if (out_val == OMNI_NULL) {                                                                                        // | || [B.2] BOOL_NULL ||
    return false;                                                                                                    // | || [B.2] BOOL_F1   ||
  }                                                                                                                  // | || [B.2] BOOL_E1   ||
  s = omni_slice_trim(s);                                                                                            // | || [B.2] BOOL_TRIM ||
  if (omni_slice_eq(s, "true")) {                                                                                    // | || [B.2] BOOL_T    ||
    *out_val = true;                                                                                                 // | || [B.2] BOOL_SETT ||
    return true;                                                                                                     // | || [B.2] BOOL_RT   ||
  }                                                                                                                  // | || [B.2] BOOL_ET   ||
  if (omni_slice_eq(s, "false")) {                                                                                   // | || [B.2] BOOL_F    ||
    *out_val = false;                                                                                                // | || [B.2] BOOL_SETF ||
    return true;                                                                                                     // | || [B.2] BOOL_RF   ||
  }                                                                                                                  // | || [B.2] BOOL_EF   ||
  return false;                                                                                                      // | || [B.2] RET_BOOLF ||
}                                                                                                                    // | || [B.2] END_BOOL  ||
/** @brief Copy trimmed slice s into zero-padded dst[0..cap) and return copied length. */                            // | || [B.2] DOC_CPY   ||
OMNI_NODISCARD static inline uint8_t                                                                                 // | || [B.2] RET_CPY   ||
omni_copy_slice_fixed(char *dst, size_t cap, omni_slice_t s) OMNI_NOEXCEPT {                                         // | || [B.2] FN_CPY    ||
  size_t i = 0U;                                                                                                     // | || [B.2] CPY_IDX   ||
  size_t limit = 0U;                                                                                                 // | || [B.2] CPY_LIM   ||
  if (dst == OMNI_NULL || cap == 0U) {                                                                               // | || [B.2] CPY_NULL  ||
    return 0U;                                                                                                       // | || [B.2] CPY_ZERO1 ||
  }                                                                                                                  // | || [B.2] CPY_E1    ||
  s = omni_slice_trim(s);                                                                                            // | || [B.2] CPY_TRIM  ||
  if (s.len == 0U || s.len > cap || s.ptr == OMNI_NULL) {                                                            // | || [B.2] CPY_RNG   ||
    return 0U;                                                                                                       // | || [B.2] CPY_ZERO2 ||
  }                                                                                                                  // | || [B.2] CPY_E2    ||
  limit = s.len;                                                                                                     // | || [B.2] CPY_SETL  ||
  for (i = 0U; i < limit; ++i) {                                                                                     // | || [B.2] CPY_LOOP1 ||
    dst[i] = s.ptr[i];                                                                                               // | || [B.2] CPY_MOVE  ||
  }                                                                                                                  // | || [B.2] CPY_EL1   ||
  for (i = limit; i < cap; ++i) {                                                                                    // | || [B.2] CPY_LOOP2 ||
    dst[i] = '\0';                                                                                                   // | || [B.2] CPY_PAD   ||
  }                                                                                                                  // | || [B.2] CPY_EL2   ||
  return (uint8_t)limit;                                                                                             // | || [B.2] RET_CPYL  ||
}                                                                                                                    // | || [B.2] END_CPY   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||                                                                                                                     || [B.3] OPEN      ||
// || +---[ B.3: {Circle} TOML Helpers, 143/140/100 Vault Collider & Room Bounds | Z=0 COGS ]---------------------------+ || [B.3] Z=0 BOX   ||
// || | Strip TOML comments, validate 143/140/100 borders & walls, split pipes, and match BLOCK/ROOM indices.           | || [B.3] ROLE      ||
/** @brief Strip trailing unquoted `#` TOML comment while respecting escaped string literals. */                     // | || [B.3] DOC_TOMLC ||
OMNI_NODISCARD static inline omni_slice_t omni_strip_toml_comment(omni_slice_t s) OMNI_NOEXCEPT {                    // | || [B.3] FN_TOMLC  ||
  size_t i = 0U;                                                                                                     // | || [B.3] TC_IDX    ||
  bool in_q = false;                                                                                                 // | || [B.3] TC_INQ    ||
  bool esc = false;                                                                                                  // | || [B.3] TC_ESC    ||
  if (s.ptr == OMNI_NULL) {                                                                                          // | || [B.3] TC_NULL   ||
    s.len = 0U;                                                                                                      // | || [B.3] TC_ZERO   ||
    return s;                                                                                                        // | || [B.3] TC_RN     ||
  }                                                                                                                  // | || [B.3] TC_E1     ||
  for (i = 0U; i < s.len; ++i) {                                                                                     // | || [B.3] TC_LOOP   ||
    char ch = s.ptr[i];                                                                                              // | || [B.3] TC_CH     ||
    if (esc) {                                                                                                       // | || [B.3] TC_ESC1   ||
      esc = false;                                                                                                   // | || [B.3] TC_ESC0   ||
      continue;                                                                                                      // | || [B.3] TC_ECNT   ||
    }                                                                                                                // | || [B.3] TC_E2     ||
    if (ch == '\\' && in_q) {                                                                                        // | || [B.3] TC_BSL    ||
      esc = true;                                                                                                    // | || [B.3] TC_SETESC ||
      continue;                                                                                                      // | || [B.3] TC_BCNT   ||
    }                                                                                                                // | || [B.3] TC_E3     ||
    if (ch == '"') {                                                                                                 // | || [B.3] TC_Q      ||
      in_q = !in_q;                                                                                                  // | || [B.3] TC_TOG    ||
      continue;                                                                                                      // | || [B.3] TC_QCNT   ||
    }                                                                                                                // | || [B.3] TC_E4     ||
    if (ch == '#' && !in_q) {                                                                                        // | || [B.3] TC_HASH   ||
      s.len = i;                                                                                                     // | || [B.3] TC_CUT    ||
      return omni_slice_trim(s);                                                                                     // | || [B.3] TC_RET1   ||
    }                                                                                                                // | || [B.3] TC_E5     ||
  }                                                                                                                  // | || [B.3] TC_ELOOP  ||
  return omni_slice_trim(s);                                                                                         // | || [B.3] RET_TOMLC ||
}                                                                                                                    // | || [B.3] END_TOMLC ||
/** @brief Unquote surrounding `"..."` TOML string delimiters cleanly without unescaping bytes. */                   // | || [B.3] DOC_UNQ   ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.3] RET_UNQT  ||
omni_unquote_toml(omni_slice_t v, omni_slice_t *out) OMNI_NOEXCEPT {                                                 // | || [B.3] FN_UNQ    ||
  if (out == OMNI_NULL) {                                                                                            // | || [B.3] UNQ_NULL  ||
    return false;                                                                                                    // | || [B.3] UNQ_F1    ||
  }                                                                                                                  // | || [B.3] UNQ_E1    ||
  v = omni_slice_trim(v);                                                                                            // | || [B.3] UNQ_TRIM  ||
  if (v.len < 2U || v.ptr == OMNI_NULL || v.ptr[0] != '"' ||                                                         // | || [B.3] UNQ_CHK1  ||
      v.ptr[v.len - 1U] != '"') {                                                                                    // | || [B.3] UNQ_CHK2  ||
    return false;                                                                                                    // | || [B.3] UNQ_F2    ||
  }                                                                                                                  // | || [B.3] UNQ_E2    ||
  out->ptr = v.ptr + 1U;                                                                                             // | || [B.3] UNQ_PTR   ||
  out->len = v.len - 2U;                                                                                             // | || [B.3] UNQ_LEN   ||
  return true;                                                                                                       // | || [B.3] RET_UNQ   ||
}                                                                                                                    // | || [B.3] END_UNQ   ||
/** @brief Verify solid `+===...===+` or pillar-split `+===+===+` tablet border row invariants. */                   // | || [B.3] DOC_BDR   ||
OMNI_NODISCARD static inline enum omnicode_scan_status                                                               // | || [B.3] RET_BDR   ||
omni_validate_tablet_border(omni_slice_t line, size_t cols, size_t pillar) OMNI_NOEXCEPT {                           // | || [B.3] FN_BDR    ||
  size_t i = 0U;                                                                                                     // | || [B.3] BDR_IDX   ||
  bool cap = true;                                                                                                   // | || [B.3] BDR_CAP   ||
  bool div = (line.ptr[pillar] == '+');                                                                              // | || [B.3] BDR_DIV   ||
  for (i = 1U; i < cols - 1U; ++i) {                                                                                 // | || [B.3] BDR_LOOP  ||
    if (line.ptr[i] != '=') {                                                                                        // | || [B.3] BDR_NOT   ||
      cap = false;                                                                                                   // | || [B.3] BDR_CAPF  ||
      if (i != pillar) {                                                                                             // | || [B.3] BDR_NOTP  ||
        div = false;                                                                                                 // | || [B.3] BDR_DIVF  ||
      }                                                                                                              // | || [B.3] BDR_E1    ||
    }                                                                                                                // | || [B.3] BDR_E2    ||
  }                                                                                                                  // | || [B.3] BDR_ELOOP ||
  return (cap || div) ? OMNI_SCAN_OK : OMNI_SCAN_ERR_BOUNDS;                                                         // | || [B.3] RET_BDRST ||
}                                                                                                                    // | || [B.3] END_BDR   ||
/** @brief Shared collider helper for wide || double-walled vaults (Option A 143 & 140). */                          // | || [B.3] DOC_WCOL  ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_collide_wide_tablet_row(                                 // | || [B.3] FN_WCOLA  ||
    omni_slice_t line, size_t cols, size_t pillar, omni_slice_t *inner,                                              // | || [B.3] FN_WCOLB  ||
    omni_slice_t *gutter, bool *is_body) OMNI_NOEXCEPT {                                                             // | || [B.3] FN_WCOLC  ||
  if (line.ptr[0] == '+' && line.ptr[cols - 1U] == '+') {                                                            // | || [B.3] WCOL_BDR  ||
    return omni_validate_tablet_border(line, cols, pillar);                                                          // | || [B.3] WCOL_CRET ||
  }                                                                                                                  // | || [B.3] WCOL_EBDR ||
  if (line.ptr[0] != '|' || line.ptr[1] != '|' || line.ptr[cols - 2U] != '|' ||                                      // | || [B.3] WCOL_W1   ||
      line.ptr[cols - 1U] != '|' || line.ptr[pillar] != '|' || line.ptr[pillar + 1U] != '|') {                       // | || [B.3] WCOL_W2   ||
    return OMNI_SCAN_ERR_BOUNDS;                                                                                     // | || [B.3] WCOL_ERR  ||
  }                                                                                                                  // | || [B.3] WCOL_EW   ||
  inner->ptr = line.ptr + 2U;                                                                                        // | || [B.3] WCOL_IP   ||
  inner->len = pillar - 2U;                                                                                          // | || [B.3] WCOL_IL   ||
  gutter->ptr = line.ptr + pillar + 2U;                                                                              // | || [B.3] WCOL_GP   ||
  gutter->len = (cols - 2U) - (pillar + 2U);                                                                         // | || [B.3] WCOL_GL   ||
  *is_body = true;                                                                                                   // | || [B.3] WCOL_BDY  ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.3] WCOL_OK   ||
}                                                                                                                    // | || [B.3] END_WCOL  ||
/** @brief Validate Option A 143, transitional 140, or legacy 100-col tablet vault rows. */                          // | || [B.3] DOC_ROW   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_validate_tablet_row(                                     // | || [B.3] FN_ROWA   ||
    omni_slice_t line, size_t line_no, omni_slice_t *inner,                                                          // | || [B.3] FN_ROWB   ||
    omni_slice_t *gutter, bool *is_body) OMNI_NOEXCEPT {                                                             // | || [B.3] FN_ROWC   ||
  if (line.ptr == OMNI_NULL || inner == OMNI_NULL ||                                                                 // | || [B.3] ROW_NULL1 ||
      gutter == OMNI_NULL || is_body == OMNI_NULL) {                                                                 // | || [B.3] ROW_NULL2 ||
    return OMNI_SCAN_ERR_BOUNDS;                                                                                     // | || [B.3] ROW_EB1   ||
  }                                                                                                                  // | || [B.3] ROW_E1    ||
  *is_body = false;                                                                                                  // | || [B.3] ROW_INIT  ||
  if (line_no == 1U && omni_slice_starts_with(line, "#!")) {                                                         // | || [B.3] ROW_WX    ||
    return OMNI_SCAN_ERR_WX_HALT;                                                                                    // | || [B.3] ROW_HALT  ||
  }                                                                                                                  // | || [B.3] ROW_E2    ||
  if (line.len == OMNI_TABLET_VAULT_COLS) {                                                                          // | || [B.3] ROW_V143  ||
    return omni_collide_wide_tablet_row(line, OMNI_TABLET_VAULT_COLS, OMNI_TABLET_PILLAR_IDX,                        // | || [B.3] ROW_C143A ||
                                        inner, gutter, is_body);                                                     // | || [B.3] ROW_C143B ||
  }                                                                                                                  // | || [B.3] ROW_EV143 ||
  if (line.len == OMNI_TABLET_TRANSITIONAL_COLS) {                                                                   // | || [B.3] ROW_V140  ||
    return omni_collide_wide_tablet_row(line, OMNI_TABLET_TRANSITIONAL_COLS,                                         // | || [B.3] ROW_C140A ||
                                        OMNI_TABLET_TRANSITIONAL_PILLAR_IDX,                                         // | || [B.3] ROW_C140B ||
                                        inner, gutter, is_body);                                                     // | || [B.3] ROW_C140C ||
  }                                                                                                                  // | || [B.3] ROW_EV140 ||
  if (line.len == OMNI_TABLET_LEGACY_COLS) {                                                                         // | || [B.3] ROW_V100  ||
    if (line.ptr[0] == '+' && line.ptr[OMNI_TABLET_LEGACY_COLS - 1U] == '+') {                                       // | || [B.3] ROW_LBDR  ||
      return omni_validate_tablet_border(line, OMNI_TABLET_LEGACY_COLS,                                              // | || [B.3] ROW_LB1   ||
                                         OMNI_TABLET_LEGACY_PILLAR_IDX);                                             // | || [B.3] ROW_LB2   ||
    }                                                                                                                // | || [B.3] ROW_E5    ||
    if (line.ptr[0] != '|' || line.ptr[OMNI_TABLET_LEGACY_COLS - 1U] != '|' ||                                       // | || [B.3] ROW_LW1   ||
        line.ptr[OMNI_TABLET_LEGACY_PILLAR_IDX] != '|') {                                                            // | || [B.3] ROW_LP1   ||
      return OMNI_SCAN_ERR_BOUNDS;                                                                                   // | || [B.3] ROW_EB3   ||
    }                                                                                                                // | || [B.3] ROW_E6    ||
    inner->ptr = line.ptr + 1U;                                                                                      // | || [B.3] ROW_LIP   ||
    inner->len = OMNI_TABLET_LEGACY_PILLAR_IDX - 1U;                                                                 // | || [B.3] ROW_LIL   ||
    gutter->ptr = line.ptr + OMNI_TABLET_LEGACY_PILLAR_IDX + 1U;                                                     // | || [B.3] ROW_LGP   ||
    gutter->len =                                                                                                    // | || [B.3] ROW_LGL1  ||
        (OMNI_TABLET_LEGACY_COLS - 1U) - (OMNI_TABLET_LEGACY_PILLAR_IDX + 1U);                                       // | || [B.3] ROW_LGL2  ||
    *is_body = true;                                                                                                 // | || [B.3] ROW_LBODY ||
    return OMNI_SCAN_OK;                                                                                             // | || [B.3] ROW_LOK   ||
  }                                                                                                                  // | || [B.3] ROW_EV100 ||
  return OMNI_SCAN_ERR_BOUNDS;                                                                                       // | || [B.3] RET_ROWB  ||
}                                                                                                                    // | || [B.3] END_ROW   ||
/** @brief Verify inner-court 1-char breathing gutter and room walls (143/140/100-col). */                           // | || [B.3] DOC_RROW  ||
OMNI_NODISCARD static inline bool omni_validate_tablet_room_row(omni_slice_t inner) OMNI_NOEXCEPT {                  // | || [B.3] FN_RROW   ||
  size_t right_wall = 0U;                                                                                            // | || [B.3] RR_WALL   ||
  if (inner.ptr == OMNI_NULL || (inner.len != OMNI_TABLET_PILLAR_IDX - 2U &&                                         // | || [B.3] RR_CHK1   ||
                                 inner.len != OMNI_TABLET_TRANSITIONAL_PILLAR_IDX - 2U &&                            // | || [B.3] RR_CHK1B  ||
                                 inner.len != OMNI_TABLET_LEGACY_PILLAR_IDX - 1U)) {                                 // | || [B.3] RR_CHK2   ||
    return false;                                                                                                    // | || [B.3] RR_F1     ||
  }                                                                                                                  // | || [B.3] RR_E1     ||
  if (inner.ptr[0] != ' ' || inner.ptr[inner.len - 1U] != ' ') {                                                     // | || [B.3] RR_SPACE  ||
    return false;                                                                                                    // | || [B.3] RR_F2     ||
  }                                                                                                                  // | || [B.3] RR_E2     ||
  right_wall = inner.len - 2U;                                                                                       // | || [B.3] RR_POS    ||
  if (inner.ptr[1] == '+') {                                                                                         // | || [B.3] RR_PLUS   ||
    return inner.ptr[right_wall] == '+';                                                                             // | || [B.3] RR_MATCHP ||
  }                                                                                                                  // | || [B.3] RR_E3     ||
  if (inner.ptr[1] == '|') {                                                                                         // | || [B.3] RR_BAR    ||
    return inner.ptr[right_wall] == '|';                                                                             // | || [B.3] RR_MATCHB ||
  }                                                                                                                  // | || [B.3] RR_E4     ||
  return true;                                                                                                       // | || [B.3] RET_RROW  ||
}                                                                                                                    // | || [B.3] END_RROW  ||
/** @brief Split `| c0 | c1 | ... |` court row into exactly `expected_k` trimmed cell slices. */                     // | || [B.3] DOC_PIPE  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.3] RET_PIPE  ||
omni_split_pipes(omni_slice_t inner, omni_slice_t *cells, size_t expected_k) OMNI_NOEXCEPT {                         // | || [B.3] FN_PIPE   ||
  size_t count = 0U;                                                                                                 // | || [B.3] PIP_CNT   ||
  size_t start = 0U;                                                                                                 // | || [B.3] PIP_ST    ||
  size_t i = 0U;                                                                                                     // | || [B.3] PIP_IDX   ||
  if (cells == OMNI_NULL) {                                                                                          // | || [B.3] PIP_NULL  ||
    return false;                                                                                                    // | || [B.3] PIP_F1    ||
  }                                                                                                                  // | || [B.3] PIP_E1    ||
  inner = omni_slice_trim(inner);                                                                                    // | || [B.3] PIP_TRIM  ||
  if (inner.len < 2U || inner.ptr == OMNI_NULL || inner.ptr[0] != '|' ||                                             // | || [B.3] PIP_CHK1  ||
      inner.ptr[inner.len - 1U] != '|') {                                                                            // | || [B.3] PIP_CHK2  ||
    return false;                                                                                                    // | || [B.3] PIP_F2    ||
  }                                                                                                                  // | || [B.3] PIP_E2    ||
  inner.ptr += 1U;                                                                                                   // | || [B.3] PIP_SKIP  ||
  inner.len -= 2U;                                                                                                   // | || [B.3] PIP_SLEN  ||
  for (i = 0U; i <= inner.len; ++i) {                                                                                // | || [B.3] PIP_LOOP  ||
    if (i == inner.len || inner.ptr[i] == '|') {                                                                     // | || [B.3] PIP_SEP   ||
      if (count >= expected_k) {                                                                                     // | || [B.3] PIP_OVR   ||
        return false;                                                                                                // | || [B.3] PIP_F3    ||
      }                                                                                                              // | || [B.3] PIP_E3    ||
      cells[count].ptr = inner.ptr + start;                                                                          // | || [B.3] PIP_CPTR  ||
      cells[count].len = i - start;                                                                                  // | || [B.3] PIP_CLEN  ||
      cells[count] = omni_slice_trim(cells[count]);                                                                  // | || [B.3] PIP_CTRM  ||
      count += 1U;                                                                                                   // | || [B.3] PIP_INC   ||
      start = i + 1U;                                                                                                // | || [B.3] PIP_ADV   ||
    }                                                                                                                // | || [B.3] PIP_E4    ||
  }                                                                                                                  // | || [B.3] PIP_ELOOP ||
  return count == expected_k;                                                                                        // | || [B.3] RET_PIPEX ||
}                                                                                                                    // | || [B.3] END_PIPE  ||
/** @brief Extract trimmed bracketed tag `[TAG]` from the right-hand vault gutter slice `gutter`. */                 // | || [B.3] DOC_GUT   ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.3] RET_GUT   ||
omni_extract_gutter_bracket(omni_slice_t gutter, omni_slice_t *out) OMNI_NOEXCEPT {                                  // | || [B.3] FN_GUT    ||
  int l = -1;                                                                                                        // | || [B.3] GUT_L     ||
  int r = -1;                                                                                                        // | || [B.3] GUT_R     ||
  omni_slice_t rest;                                                                                                 // | || [B.3] GUT_REST  ||
  if (out == OMNI_NULL) {                                                                                            // | || [B.3] GUT_NULL  ||
    return false;                                                                                                    // | || [B.3] GUT_F1    ||
  }                                                                                                                  // | || [B.3] GUT_E1    ||
  l = omni_slice_find_char(gutter, '[');                                                                             // | || [B.3] GUT_FL    ||
  if (l < 0) {                                                                                                       // | || [B.3] GUT_NL    ||
    return false;                                                                                                    // | || [B.3] GUT_F2    ||
  }                                                                                                                  // | || [B.3] GUT_E2    ||
  rest.ptr = gutter.ptr + (size_t)l + 1U;                                                                            // | || [B.3] GUT_RPTR  ||
  rest.len = gutter.len - (size_t)l - 1U;                                                                            // | || [B.3] GUT_RLEN  ||
  r = omni_slice_find_char(rest, ']');                                                                               // | || [B.3] GUT_FR    ||
  if (r < 0) {                                                                                                       // | || [B.3] GUT_NR    ||
    return false;                                                                                                    // | || [B.3] GUT_F3    ||
  }                                                                                                                  // | || [B.3] GUT_E3    ||
  rest.len = (size_t)r;                                                                                              // | || [B.3] GUT_CUT   ||
  *out = omni_slice_trim(rest);                                                                                      // | || [B.3] GUT_OUT   ||
  return true;                                                                                                       // | || [B.3] RET_GUTOK ||
}                                                                                                                    // | || [B.3] END_GUT   ||
/** @brief Decode `BLOCK <1..5>:` marker inside court slice `inner` into `*out_block`. */                            // | || [B.3] DOC_BLK   ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.3] RET_BLK   ||
omni_parse_block_marker(omni_slice_t inner, uint8_t *out_block) OMNI_NOEXCEPT {                                      // | || [B.3] FN_BLK    ||
  omni_slice_t t;                                                                                                    // | || [B.3] BLK_T     ||
  if (out_block == OMNI_NULL) {                                                                                      // | || [B.3] BLK_NULL  ||
    return false;                                                                                                    // | || [B.3] BLK_F1    ||
  }                                                                                                                  // | || [B.3] BLK_E1    ||
  t = omni_slice_trim(inner);                                                                                        // | || [B.3] BLK_TRIM  ||
  if (!omni_slice_starts_with(t, "BLOCK ") || t.len < 8U) {                                                          // | || [B.3] BLK_HDR   ||
    return false;                                                                                                    // | || [B.3] BLK_F2    ||
  }                                                                                                                  // | || [B.3] BLK_E2    ||
  if (t.ptr[6] >= '1' && t.ptr[6] <= '5' && t.ptr[7] == ':') {                                                       // | || [B.3] BLK_DIG   ||
    *out_block = (uint8_t)(t.ptr[6] - '0');                                                                          // | || [B.3] BLK_SET   ||
    return true;                                                                                                     // | || [B.3] BLK_TOK   ||
  }                                                                                                                  // | || [B.3] BLK_E3    ||
  return false;                                                                                                      // | || [B.3] RET_BLKNO ||
}                                                                                                                    // | || [B.3] END_BLK   ||
/** @brief Decode ROOM <M>.<N>: box header from inner court into *out_maj and *out_min. */                           // | || [B.3] DOC_RM    ||
OMNI_NODISCARD static inline bool omni_parse_room_marker(                                                            // | || [B.3] FN_RMA    ||
    omni_slice_t inner, uint8_t *out_maj, uint8_t *out_min) OMNI_NOEXCEPT {                                          // | || [B.3] FN_RMB    ||
  omni_slice_t t;                                                                                                    // | || [B.3] RM_T      ||
  if (out_maj == OMNI_NULL || out_min == OMNI_NULL) {                                                                // | || [B.3] RM_NULL   ||
    return false;                                                                                                    // | || [B.3] RM_F1     ||
  }                                                                                                                  // | || [B.3] RM_E1     ||
  t = omni_slice_trim(inner);                                                                                        // | || [B.3] RM_TRIM1  ||
  if (t.len < 1U || t.ptr == OMNI_NULL) {                                                                            // | || [B.3] RM_EMP    ||
    return false;                                                                                                    // | || [B.3] RM_F2     ||
  }                                                                                                                  // | || [B.3] RM_E2     ||
  if (t.ptr[0] == '|') {                                                                                             // | || [B.3] RM_BAR    ||
    t.ptr += 1U;                                                                                                     // | || [B.3] RM_SKIP1  ||
    t.len -= 1U;                                                                                                     // | || [B.3] RM_DEC1   ||
  } else if (omni_slice_starts_with(t, "+---[") ||                                                                   // | || [B.3] RM_ROOF1  ||
             omni_slice_starts_with(t, "+ - [")) {                                                                   // | || [B.3] RM_ROOF2  ||
    t.ptr += 5U;                                                                                                     // | || [B.3] RM_SKIP5  ||
    t.len -= 5U;                                                                                                     // | || [B.3] RM_DEC5   ||
  } else {                                                                                                           // | || [B.3] RM_BAD    ||
    return false;                                                                                                    // | || [B.3] RM_F3     ||
  }                                                                                                                  // | || [B.3] RM_E3     ||
  t = omni_slice_trim(t);                                                                                            // | || [B.3] RM_TRIM2  ||
  if (!omni_slice_starts_with(t, "ROOM ") || t.len < 9U) {                                                           // | || [B.3] RM_HDR    ||
    return false;                                                                                                    // | || [B.3] RM_F4     ||
  }                                                                                                                  // | || [B.3] RM_E4     ||
  if (t.ptr[5] >= '0' && t.ptr[5] <= '9' && t.ptr[6] == '.' &&                                                       // | || [B.3] RM_MAJ    ||
      t.ptr[7] >= '0' && t.ptr[7] <= '9' && t.ptr[8] == ':') {                                                       // | || [B.3] RM_MIN    ||
    *out_maj = (uint8_t)(t.ptr[5] - '0');                                                                            // | || [B.3] RM_SETMJ  ||
    *out_min = (uint8_t)(t.ptr[7] - '0');                                                                            // | || [B.3] RM_SETMN  ||
    return true;                                                                                                     // | || [B.3] RM_TOK    ||
  }                                                                                                                  // | || [B.3] RM_E5     ||
  return false;                                                                                                      // | || [B.3] RET_RMNO  ||
}                                                                                                                    // | || [B.3] END_RM    ||
/** @brief Enforce architectural invariant that ROOM X.y sits inside BLOCK X (`1..5`). */                            // | || [B.3] DOC_RMM   ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.3] RET_RMM   ||
omni_room_matches_block(uint8_t block, uint8_t room_major) OMNI_NOEXCEPT {                                           // | || [B.3] FN_RMM    ||
  return block >= 1U && block <= 5U && room_major == block;                                                          // | || [B.3] RMM_CMP   ||
}                                                                                                                    // | || [B.3] END_RMM   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||                                                                                                                     || [B.4] OPEN      ||
// || +---[ B.4: [Square] Freestanding Data Identity Extractor & Dual Comparator | Z=0 COGS ]---------------------------+ || [B.4] Z=0 BOX   ||
// || | Zero-out identity records, compare TOML vs tablet schema pairs, and enforce exact dual parity.                  | || [B.4] ROLE      ||
/** @brief Clear omnicode_data_identity_t storage and reset rank sentinel to 255. */                                 // | || [B.4] DOC_ZERO  ||
static inline void omni_data_identity_zero(omnicode_data_identity_t *id) OMNI_NOEXCEPT {                             // | || [B.4] FN_ZERO   ||
  size_t i = 0U;                                                                                                     // | || [B.4] ZR_IDX    ||
  if (id == OMNI_NULL) {                                                                                             // | || [B.4] ZR_NULL   ||
    return;                                                                                                          // | || [B.4] ZR_RET    ||
  }                                                                                                                  // | || [B.4] ZR_E1     ||
  id->rank = 255U;                                                                                                   // | || [B.4] ZR_RANK   ||
  for (i = 0U; i < sizeof(id->id); ++i) {                                                                            // | || [B.4] ZR_L1     ||
    id->id[i] = '\0';                                                                                                // | || [B.4] ZR_ID     ||
  }                                                                                                                  // | || [B.4] ZR_EL1    ||
  for (i = 0U; i < sizeof(id->name); ++i) {                                                                          // | || [B.4] ZR_L2     ||
    id->name[i] = '\0';                                                                                              // | || [B.4] ZR_NM     ||
  }                                                                                                                  // | || [B.4] ZR_EL2    ||
  for (i = 0U; i < sizeof(id->layer); ++i) {                                                                         // | || [B.4] ZR_L3     ||
    id->layer[i] = '\0';                                                                                             // | || [B.4] ZR_LYR    ||
  }                                                                                                                  // | || [B.4] ZR_EL3    ||
  for (i = 0U; i < sizeof(id->version); ++i) {                                                                       // | || [B.4] ZR_L4     ||
    id->version[i] = '\0';                                                                                           // | || [B.4] ZR_VER    ||
  }                                                                                                                  // | || [B.4] ZR_EL4    ||
  id->origin = omni_origin_empty((uint8_t)OMNI_FMT_COMPILED);                                                        // | || [B.4] ZR_ORIG   ||
}                                                                                                                    // | || [B.4] END_ZERO  ||
/** @brief Return true when a and b match on rank, id, name, layer, and version. */                                  // | || [B.4] DOC_IEQ   ||
OMNI_NODISCARD static inline bool omni_data_identities_equal(                                                        // | || [B.4] FN_IEQA   ||
    const omnicode_data_identity_t *a, const omnicode_data_identity_t *b) OMNI_NOEXCEPT {                            // | || [B.4] FN_IEQB   ||
  if (a == OMNI_NULL || b == OMNI_NULL) {                                                                            // | || [B.4] IEQ_NULL  ||
    return false;                                                                                                    // | || [B.4] IEQ_F1    ||
  }                                                                                                                  // | || [B.4] IEQ_E1    ||
  return a->rank == b->rank &&                                                                                       // | || [B.4] IEQ_RNK   ||
         omni_fixed_bytes_equal(a->id, b->id, sizeof(a->id)) &&                                                      // | || [B.4] IEQ_ID    ||
         omni_fixed_bytes_equal(a->name, b->name, sizeof(a->name)) &&                                                // | || [B.4] IEQ_NM    ||
         omni_fixed_bytes_equal(a->layer, b->layer, sizeof(a->layer)) &&                                             // | || [B.4] IEQ_LYR   ||
         omni_fixed_bytes_equal(a->version, b->version, sizeof(a->version));                                         // | || [B.4] RET_IEQ   ||
}                                                                                                                    // | || [B.4] END_IEQ   ||
/** @brief Parse [schema] identity (id, name, layer, rank, version) from Track 0 .toml. */                           // | || [B.4] DOC_TOML  ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_schema_identity_toml(                              // | || [B.4] FN_TOMLA  ||
    const char *buf, size_t len, omnicode_data_identity_t *out) OMNI_NOEXCEPT {                                      // | || [B.4] FN_TOMLB  ||
  size_t cursor = 0U;                                                                                                // | || [B.4] TM_CUR    ||
  size_t line_no = 0U;                                                                                               // | || [B.4] TM_LN     ||
  omni_slice_t raw;                                                                                                  // | || [B.4] TM_RAW    ||
  bool in_schema = false;                                                                                            // | || [B.4] TM_INSC   ||
  if (buf == OMNI_NULL || out == OMNI_NULL || !omni_validate_ascii_span(buf, len)) {                                 // | || [B.4] TM_CHK    ||
    return OMNI_SCAN_ERR_BOUNDS;                                                                                     // | || [B.4] TM_EB1    ||
  }                                                                                                                  // | || [B.4] TM_E1     ||
  omni_data_identity_zero(out);                                                                                      // | || [B.4] TM_ZERO   ||
  out->origin = omni_origin_empty((uint8_t)OMNI_FMT_TOML);                                                           // | || [B.4] TM_ORIG1  ||
  out->origin.zone = (uint8_t)OMNI_ZONE_TOML_SECTION;                                                                // | || [B.4] TM_ORIG2  ||
  while (omni_next_line(buf, len, &cursor, &raw)) {                                                                  // | || [B.4] TM_LOOP   ||
    omni_slice_t line = omni_strip_toml_comment(raw);                                                                // | || [B.4] TM_LINE   ||
    omni_slice_t k;                                                                                                  // | || [B.4] TM_KEY    ||
    omni_slice_t v;                                                                                                  // | || [B.4] TM_VAL    ||
    omni_slice_t uq;                                                                                                 // | || [B.4] TM_UQ     ||
    uint8_t cpy = 0U;                                                                                                // | || [B.4] TM_CPY    ||
    line_no += 1U;                                                                                                   // | || [B.4] TM_LINC   ||
    if (line_no == 1U && omni_slice_starts_with(raw, "#!")) {                                                        // | || [B.4] TM_WX     ||
      return OMNI_SCAN_ERR_WX_HALT;                                                                                  // | || [B.4] TM_HALT   ||
    }                                                                                                                // | || [B.4] TM_E2     ||
    if (line.len == 0U) {                                                                                            // | || [B.4] TM_EMP    ||
      continue;                                                                                                      // | || [B.4] TM_CONT1  ||
    }                                                                                                                // | || [B.4] TM_E3     ||
    if (line.ptr[0] == '[') {                                                                                        // | || [B.4] TM_SEC    ||
      in_schema = omni_slice_eq(line, "[schema]");                                                                   // | || [B.4] TM_EQSC   ||
      if (in_schema) {                                                                                               // | || [B.4] TM_REC1   ||
        omni_origin_record_line(&out->origin, line_no);                                                              // | || [B.4] TM_OREC1  ||
      }                                                                                                              // | || [B.4] TM_E4     ||
      continue;                                                                                                      // | || [B.4] TM_CONT2  ||
    }                                                                                                                // | || [B.4] TM_E5     ||
    if (!in_schema || !omni_split_once_char(line, '=', &k, &v)) {                                                    // | || [B.4] TM_KVCHK  ||
      continue;                                                                                                      // | || [B.4] TM_CONT3  ||
    }                                                                                                                // | || [B.4] TM_E6     ||
    k = omni_slice_trim(k);                                                                                          // | || [B.4] TM_KTRM   ||
    v = omni_slice_trim(v);                                                                                          // | || [B.4] TM_VTRM   ||
    omni_origin_record_line(&out->origin, line_no);                                                                  // | || [B.4] TM_OREC2  ||
    if (omni_slice_eq(k, "id") && omni_unquote_toml(v, &uq)) {                                                       // | || [B.4] TM_IFID   ||
      cpy = omni_copy_slice_fixed(out->id, sizeof(out->id), uq);                                                     // | || [B.4] TM_CPID   ||
    } else if (omni_slice_eq(k, "name") && omni_unquote_toml(v, &uq)) {                                              // | || [B.4] TM_IFNM   ||
      cpy = omni_copy_slice_fixed(out->name, sizeof(out->name), uq);                                                 // | || [B.4] TM_CPNM   ||
    } else if (omni_slice_eq(k, "layer") && omni_unquote_toml(v, &uq)) {                                             // | || [B.4] TM_IFLYR  ||
      cpy = omni_copy_slice_fixed(out->layer, sizeof(out->layer), uq);                                               // | || [B.4] TM_CPLYR  ||
    } else if (omni_slice_eq(k, "version") && omni_unquote_toml(v, &uq)) {                                           // | || [B.4] TM_IFVER  ||
      cpy = omni_copy_slice_fixed(out->version, sizeof(out->version), uq);                                           // | || [B.4] TM_CPVER  ||
    } else if (omni_slice_eq(k, "rank")) {                                                                           // | || [B.4] TM_IFRNK  ||
      uint8_t r = 0U;                                                                                                // | || [B.4] TM_RNKVAR ||
      if (!omni_parse_u8_slice(v, &r)) {                                                                             // | || [B.4] TM_PRSRNK ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.4] TM_ERRRNK ||
      }                                                                                                              // | || [B.4] TM_E7     ||
      out->rank = r;                                                                                                 // | || [B.4] TM_SETRNK ||
    }                                                                                                                // | || [B.4] TM_E8     ||
    (void)cpy;                                                                                                       // | || [B.4] TM_VCPY   ||
  }                                                                                                                  // | || [B.4] TM_ELOOP  ||
  if (out->id[0] == '\0' || out->name[0] == '\0' || out->layer[0] == '\0' ||                                         // | || [B.4] TM_REQ1   ||
      out->version[0] == '\0' || out->rank == 255U) {                                                                // | || [B.4] TM_REQ2   ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.4] TM_EPAR   ||
  }                                                                                                                  // | || [B.4] TM_E9     ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.4] RET_TOML  ||
}                                                                                                                    // | || [B.4] END_TOML  ||
/** @brief Apply one key: value tablet cell to schema identity out with provenance trace. */                         // | || [B.4] DOC_TPAIR ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_apply_tablet_schema_pair(                                // | || [B.4] FN_TPAIR1 ||
    omni_slice_t seg, size_t line_no, omnicode_data_identity_t *out) OMNI_NOEXCEPT {                                 // | || [B.4] FN_TPAIR2 ||
  omni_slice_t k;                                                                                                    // | || [B.4] TP_KEY    ||
  omni_slice_t v;                                                                                                    // | || [B.4] TP_VAL    ||
  uint8_t cpy = 0U;                                                                                                  // | || [B.4] TP_CPY    ||
  if (!omni_split_once_char(seg, ':', &k, &v)) {                                                                     // | || [B.4] TP_SPL    ||
    return OMNI_SCAN_OK;                                                                                             // | || [B.4] TP_SKIP   ||
  }                                                                                                                  // | || [B.4] TP_E1     ||
  k = omni_slice_trim(k);                                                                                            // | || [B.4] TP_KTRM   ||
  v = omni_leading_token(v);                                                                                         // | || [B.4] TP_VTOK   ||
  omni_origin_record_line(&out->origin, line_no);                                                                    // | || [B.4] TP_OREC   ||
  if (omni_slice_eq(k, "id")) {                                                                                      // | || [B.4] TP_IFID   ||
    cpy = omni_copy_slice_fixed(out->id, sizeof(out->id), v);                                                        // | || [B.4] TP_CPID   ||
  } else if (omni_slice_eq(k, "name")) {                                                                             // | || [B.4] TP_IFNM   ||
    cpy = omni_copy_slice_fixed(out->name, sizeof(out->name), v);                                                    // | || [B.4] TP_CPNM   ||
  } else if (omni_slice_eq(k, "layer")) {                                                                            // | || [B.4] TP_IFLYR  ||
    cpy = omni_copy_slice_fixed(out->layer, sizeof(out->layer), v);                                                  // | || [B.4] TP_CPLYR  ||
  } else if (omni_slice_eq(k, "version")) {                                                                          // | || [B.4] TP_IFVER  ||
    cpy = omni_copy_slice_fixed(out->version, sizeof(out->version), v);                                              // | || [B.4] TP_CPVER  ||
  } else if (omni_slice_eq(k, "rank")) {                                                                             // | || [B.4] TP_IFRNK  ||
    uint8_t r = 0U;                                                                                                  // | || [B.4] TP_RNKVAR ||
    if (!omni_parse_u8_slice(v, &r)) {                                                                               // | || [B.4] TP_PRSRNK ||
      return OMNI_SCAN_ERR_PARITY;                                                                                   // | || [B.4] TP_ERRRNK ||
    }                                                                                                                // | || [B.4] TP_E2     ||
    out->rank = r;                                                                                                   // | || [B.4] TP_SETRNK ||
  }                                                                                                                  // | || [B.4] TP_E3     ||
  (void)cpy;                                                                                                         // | || [B.4] TP_VCPY   ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.4] RET_TPAIR ||
}                                                                                                                    // | || [B.4] END_TPAIR ||
/** @brief Validate 143/140/100 .tablet and extract [schema] identity (ROOM 2.1/1.1). */                             // | || [B.4] DOC_TAB   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_schema_identity_tablet(                            // | || [B.4] FN_TABA   ||
    const char *buf, size_t len, omnicode_data_identity_t *out) OMNI_NOEXCEPT {                                      // | || [B.4] FN_TABB   ||
  size_t cursor = 0U;                                                                                                // | || [B.4] TB_CUR    ||
  size_t line_no = 0U;                                                                                               // | || [B.4] TB_LN     ||
  omni_slice_t raw;                                                                                                  // | || [B.4] TB_RAW    ||
  uint8_t block = 0U;                                                                                                // | || [B.4] TB_BLK    ||
  uint8_t rmaj = 0U;                                                                                                 // | || [B.4] TB_MAJ    ||
  uint8_t rmin = 0U;                                                                                                 // | || [B.4] TB_MIN    ||
  bool seen_r21 = false;                                                                                             // | || [B.4] TB_R21    ||
  if (buf == OMNI_NULL || out == OMNI_NULL || !omni_validate_ascii_span(buf, len)) {                                 // | || [B.4] TB_CHK    ||
    return OMNI_SCAN_ERR_BOUNDS;                                                                                     // | || [B.4] TB_EB1    ||
  }                                                                                                                  // | || [B.4] TB_E1     ||
  omni_data_identity_zero(out);                                                                                      // | || [B.4] TB_ZERO   ||
  out->origin = omni_origin_tablet((uint8_t)OMNI_ZONE_TABLET_INNER, 1U, 1U, 1U, 0U);                                 // | || [B.4] TB_ORIG   ||
  while (omni_next_line(buf, len, &cursor, &raw)) {                                                                  // | || [B.4] TB_LOOP   ||
    omni_slice_t inner;                                                                                              // | || [B.4] TB_INN    ||
    omni_slice_t gutter;                                                                                             // | || [B.4] TB_GUT    ||
    bool is_body = false;                                                                                            // | || [B.4] TB_ISBD   ||
    enum omnicode_scan_status st;                                                                                    // | || [B.4] TB_ST     ||
    uint8_t nb = 0U;                                                                                                 // | || [B.4] TB_NB     ||
    uint8_t nmaj = 0U;                                                                                               // | || [B.4] TB_NMAJ   ||
    uint8_t nmin = 0U;                                                                                               // | || [B.4] TB_NMIN   ||
    line_no += 1U;                                                                                                   // | || [B.4] TB_LINC   ||
    if (raw.len == 0U && cursor > len) {                                                                             // | || [B.4] TB_EOF    ||
      break;                                                                                                         // | || [B.4] TB_BRK    ||
    }                                                                                                                // | || [B.4] TB_E2     ||
    st = omni_validate_tablet_row(raw, line_no, &inner, &gutter, &is_body);                                          // | || [B.4] TB_VROW   ||
    if (st != OMNI_SCAN_OK) {                                                                                        // | || [B.4] TB_CHK1   ||
      return st;                                                                                                     // | || [B.4] TB_EST1   ||
    }                                                                                                                // | || [B.4] TB_E3     ||
    if (!is_body) {                                                                                                  // | || [B.4] TB_NONBD  ||
      continue;                                                                                                      // | || [B.4] TB_CONT1  ||
    }                                                                                                                // | || [B.4] TB_E4     ||
    if (!omni_validate_tablet_room_row(inner)) {                                                                     // | || [B.4] TB_VRROW  ||
      return OMNI_SCAN_ERR_BOUNDS;                                                                                   // | || [B.4] TB_EB2    ||
    }                                                                                                                // | || [B.4] TB_E5     ||
    if (omni_parse_block_marker(inner, &nb)) {                                                                       // | || [B.4] TB_PBLK   ||
      block = nb;                                                                                                    // | || [B.4] TB_SETB   ||
      rmaj = 0U;                                                                                                     // | || [B.4] TB_RSTMAJ ||
      rmin = 0U;                                                                                                     // | || [B.4] TB_RSTMIN ||
      continue;                                                                                                      // | || [B.4] TB_CONT2  ||
    }                                                                                                                // | || [B.4] TB_E6     ||
    if (omni_parse_room_marker(inner, &nmaj, &nmin)) {                                                               // | || [B.4] TB_PRM    ||
      if (!omni_room_matches_block(block, nmaj)) {                                                                   // | || [B.4] TB_MRM    ||
        return OMNI_SCAN_ERR_BOUNDS;                                                                                 // | || [B.4] TB_EB3    ||
      }                                                                                                              // | || [B.4] TB_E7     ||
      rmaj = nmaj;                                                                                                   // | || [B.4] TB_SETMJ  ||
      rmin = nmin;                                                                                                   // | || [B.4] TB_SETMN  ||
      if (block == 2U && rmaj == 2U && rmin == 1U && !seen_r21) {                                                    // | || [B.4] TB_R21IF  ||
        seen_r21 = true;                                                                                             // | || [B.4] TB_SETR21 ||
        omni_data_identity_zero(out);                                                                                // | || [B.4] TB_RSTOUT ||
        out->origin = omni_origin_tablet(                                                                            // | || [B.4] TB_RORIG1 ||
            (uint8_t)OMNI_ZONE_TABLET_INNER, 2U, 2U, 1U, line_no);                                                   // | || [B.4] TB_RORIG2 ||
      }                                                                                                              // | || [B.4] TB_E8     ||
      continue;                                                                                                      // | || [B.4] TB_CONT3  ||
    }                                                                                                                // | || [B.4] TB_E9     ||
    if ((block == 2U && rmaj == 2U && rmin == 1U) ||                                                                 // | || [B.4] TB_DATA1  ||
        (!seen_r21 && block == 1U && rmaj == 1U && rmin == 1U)) {                                                    // | || [B.4] TB_DATA2  ||
      omni_slice_t trimmed = omni_slice_trim(inner);                                                                 // | || [B.4] TB_TRM    ||
      if (trimmed.len >= 2U && trimmed.ptr[0] == '|' &&                                                              // | || [B.4] TB_PIP1   ||
          trimmed.ptr[trimmed.len - 1U] == '|') {                                                                    // | || [B.4] TB_PIP2   ||
        omni_slice_t rest;                                                                                           // | || [B.4] TB_REST   ||
        omni_slice_t seg;                                                                                            // | || [B.4] TB_SEG    ||
        omni_slice_t next;                                                                                           // | || [B.4] TB_NEXT   ||
        rest.ptr = trimmed.ptr + 1U;                                                                                 // | || [B.4] TB_RPTR   ||
        rest.len = trimmed.len - 2U;                                                                                 // | || [B.4] TB_RLEN   ||
        while (omni_split_once_char(rest, '|', &seg, &next)) {                                                       // | || [B.4] TB_SPLLP  ||
          st = omni_apply_tablet_schema_pair(seg, line_no, out);                                                     // | || [B.4] TB_AP1    ||
          if (st != OMNI_SCAN_OK) {                                                                                  // | || [B.4] TB_AP1CHK ||
            return st;                                                                                               // | || [B.4] TB_AP1ERR ||
          }                                                                                                          // | || [B.4] TB_E10    ||
          rest = next;                                                                                               // | || [B.4] TB_ADV    ||
        }                                                                                                            // | || [B.4] TB_ESPL   ||
        st = omni_apply_tablet_schema_pair(rest, line_no, out);                                                      // | || [B.4] TB_AP2    ||
        if (st != OMNI_SCAN_OK) {                                                                                    // | || [B.4] TB_AP2CHK ||
          return st;                                                                                                 // | || [B.4] TB_AP2ERR ||
        }                                                                                                            // | || [B.4] TB_E11    ||
      }                                                                                                              // | || [B.4] TB_E12    ||
      if (!seen_r21) {                                                                                               // | || [B.4] TB_GUTIF  ||
        st = omni_apply_tablet_schema_pair(omni_slice_trim(gutter), line_no, out);                                   // | || [B.4] TB_GUTAP  ||
        if (st != OMNI_SCAN_OK) {                                                                                    // | || [B.4] TB_GUTCHK ||
          return st;                                                                                                 // | || [B.4] TB_GUTERR ||
        }                                                                                                            // | || [B.4] TB_E13    ||
      }                                                                                                              // | || [B.4] TB_E14    ||
    }                                                                                                                // | || [B.4] TB_E15    ||
  }                                                                                                                  // | || [B.4] TB_ELOOP  ||
  if (out->id[0] == '\0' || out->name[0] == '\0' || out->layer[0] == '\0' ||                                         // | || [B.4] TB_REQ1   ||
      out->version[0] == '\0' || out->rank == 255U) {                                                                // | || [B.4] TB_REQ2   ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.4] TB_EPAR   ||
  }                                                                                                                  // | || [B.4] TB_E16    ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.4] RET_TAB   ||
}                                                                                                                    // | || [B.4] END_TAB   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.4] END       ||
// ||                                                                                                                     || [Z:-1] OPEN     ||
// ||   + - [ WHY: Dual-Audience Scanner Rationale | Z=-1 SANCTUARY ] --------------------------------------------------+ || [Z:-1] WHY      ||
// ||   : For Everyday Builders: One tiny self-contained C/C++ scanner reads numbers and validates frames safely        : || [Z:-1] HUMAN    ||
// ||   :   without bringing in standard library allocators or file code.                                               : || [Z:-1] HUMAN2   ||
// ||   : For Systems Programmers & Architects: Zero-libc bounded slice primitives guarantee exact parsing parity       : || [Z:-1] ENGINE   ||
// ||   :   between C99..C23, C++20..23, no_std Rust mirrors, and freestanding kernel/boot stages.                      : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [Z:-1] GATE     ||
// ||   + - [ Contract & Block 4 Handoff | Z=-1 SANCTUARY ] ------------------------------------------------------------+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=4|no_leak=true|zero_heap=true                                 : || [Z:-1] PROMISE  ||
// ||   : BODY --> AUDIT hands 40 inline scanner cogs cleanly to Block 4 static asserts and self_audit.                 : || [Z:-1] READY    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | Scanner Pins, Self-Audit & Triad                              | [Z:+1] OUTER HULL || [Z:+1] QA BENCH ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX, SIGNAL TRIAD & AUDIT --> CLOSING GATE | SCANNER ]--------------------------------------------+ || [A.0] Z=0 INDEX ||
// || | WHY Everyday: Tests the scanner against fake numbers, null pointers, and narrow boxes before shipping.          | || [A.0] EVERYDAY  ||
// || | WHY Systems: Pins 143/140/100 geometry + traps (Verification), runs self_audit (Validation), & T4 Triad.        | || [A.0] SYSTEMS   ||
// || | [A.1] Static ABI & Trap Pins | [A.2] Inline Runtime Self-Audit | [A.3] Catch/Throw/Tripwire & T4 Interlock      | || [A.0] MAP       ||
// || | @audit_contract archetype=c_header_scanner|verify=static_asserts|validate=self_audit                            | || [A.0] CONTRACT  ||
// || | @audit_contract+ static_asserts=3|self_audit=true|signal_triad=true|t4_tripwires=true                           | || [A.0] CONTRACT+ ||
// || | @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true                                               | || [A.0] CONTRACT2 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: Verification - Value, Relationship & Trap ABI Pins | Z=0 VERIFY ]--------------------------------------+ || [A.1] Z=0 VER   ||
// || | Three compile-time layers pin 143/140/100 frame geometry, struct ordering, and Tryte5 fault traps.              | || [A.1] NOTE      ||
/* 1. VALUE PINNING */                                                                                               // | || [A.1] LAYER_1   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] ASSERT_1A ||
    OMNI_TABLET_VAULT_COLS == 143U && OMNI_TABLET_PILLAR_IDX == 122U &&                                              // | || [A.1] ASSERT_1B ||
        OMNI_TABLET_ROOM_MIN_COL == 3U && OMNI_TABLET_ROOM_MAX_COL == 120U &&                                        // | || [A.1] ASSERT_1C ||
        OMNI_TABLET_TRANSITIONAL_COLS == 140U &&                                                                     // | || [A.1] ASSERT_1T ||
        OMNI_TABLET_TRANSITIONAL_PILLAR_IDX == 119U &&                                                               // | || [A.1] ASSERT_1P ||
        OMNI_TABLET_LEGACY_COLS == 100U && OMNI_TABLET_LEGACY_PILLAR_IDX == 76U,                                     // | || [A.1] ASSERT_1D ||
    scan_header_geometry_match,                                                                                      // | || [A.1] ASSERT_1E ||
    "Scanner geometry must pin 143-col Option A, 140 transitional & 100 legacy");                                    // | || [A.1] ASSERT_1F ||
/* 2. RELATIONSHIP INVARIANTS */                                                                                     // | || [A.1] LAYER_2   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] ASSERT_2A ||
    OMNI_TABLET_ROOM_MAX_COL < OMNI_TABLET_PILLAR_IDX &&                                                             // | || [A.1] ASSERT_2B ||
        OMNI_SCHEMA_STR_CAP >= 64U &&                                                                                // | || [A.1] ASSERT_2C ||
        sizeof(omnicode_data_identity_t) > sizeof(omnicode_source_origin_t),                                         // | || [A.1] ASSERT_2D ||
    scan_header_relationships,                                                                                       // | || [A.1] ASSERT_2E ||
    "Room bounds and schema buffers must respect vault pillar & capacity floors");                                   // | || [A.1] ASSERT_2F ||
/* 3. EQUIVALENCE / TRAP PINNING */                                                                                  // | || [A.1] LAYER_3   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] ASSERT_3A ||
    OMNI_SCAN_ERR_WX_HALT == OMNI_SENTINEL_HALT &&                                                                   // | || [A.1] ASSERT_3B ||
        OMNI_SCAN_ERR_BOUNDS == OMNI_TRAP_BOUNDS &&                                                                  // | || [A.1] ASSERT_3C ||
        OMNI_SCAN_ERR_PARITY == OMNI_TRAP_PARITY_CRC &&                                                              // | || [A.1] ASSERT_3D ||
        OMNI_FMT_COMPILED == 0 && OMNI_FMT_TOML == 1 && OMNI_FMT_TABLET == 2,                                        // | || [A.1] ASSERT_3E ||
    scan_header_trap_codes,                                                                                          // | || [A.1] ASSERT_3F ||
    "Scanner fault codes & format enum must match Tryte5 trap ABI");                                                 // | || [A.1] ASSERT_3G ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: Validation - Inline Zero-Heap Runtime Self-Audit | Z=0 VALIDATE ]--------------------------------------+ || [A.2] Z=0 VAL   ||
// || | Exercises needle/NULL guard, u16 overflow throw, u32/u64/hex radix decoders, and room range matching.           | || [A.2] NOTE      ||
/** @brief Inline Block 4 runtime self-audit across profile decoders, bounds & OMNI_NULL. */                         // | || [A.2] DOC_SELF  ||
OMNI_NODISCARD static inline bool omni_scan_self_audit(void) OMNI_NOEXCEPT {                                         // | || [A.2] FN_SIGN   ||
  static const char hay_buf[] = "block_1_profiles_65536_192000";                                                     // | || [A.2] VAR_HAY   ||
  static const char dec_65536[] = "65536";                                                                           // | || [A.2] VAR_D16   ||
  static const char dec_192k[] = "192000";                                                                           // | || [A.2] VAR_D32   ||
  static const char hex_8000[] = "0x8000";                                                                           // | || [A.2] VAR_HEX   ||
  omni_slice_t hay;                                                                                                  // | || [A.2] SLICE_H   ||
  omni_slice_t s65;                                                                                                  // | || [A.2] SLICE_65  ||
  omni_slice_t s192;                                                                                                 // | || [A.2] SLICE_192 ||
  omni_slice_t sx80;                                                                                                 // | || [A.2] SLICE_HEX ||
  uint16_t u16v = 0U;                                                                                                // | || [A.2] OUT_U16   ||
  uint32_t u32v = 0U;                                                                                                // | || [A.2] OUT_U32   ||
  uint64_t u64v = 0ULL;                                                                                              // | || [A.2] OUT_U64   ||
  uint16_t hx16 = 0U;                                                                                                // | || [A.2] OUT_HX16  ||
  hay.ptr = hay_buf;                                                                                                 // | || [A.2] INIT_H1   ||
  hay.len = sizeof(hay_buf) - 1U;                                                                                    // | || [A.2] INIT_H2   ||
  s65.ptr = dec_65536;                                                                                               // | || [A.2] INIT_65A  ||
  s65.len = sizeof(dec_65536) - 1U;                                                                                  // | || [A.2] INIT_65B  ||
  s192.ptr = dec_192k;                                                                                               // | || [A.2] INIT_192A ||
  s192.len = sizeof(dec_192k) - 1U;                                                                                  // | || [A.2] INIT_192B ||
  sx80.ptr = hex_8000;                                                                                               // | || [A.2] INIT_HXA  ||
  sx80.len = sizeof(hex_8000) - 1U;                                                                                  // | || [A.2] INIT_HXB  ||
  if (!omni_slice_contains(hay, "profiles") ||                                                                       // | || [A.2] CHK_NEED1 ||
      omni_slice_contains(hay, OMNI_NULL)) {                                                                         // | || [A.2] CHK_NULL  ||
    return false;                                                                                                    // | || [A.2] RET_F1    ||
  }                                                                                                                  // | || [A.2] END_F1    ||
  if (omni_parse_u16_slice(s65, &u16v)) {                                                                            // | || [A.2] CHK_OVF16 ||
    return false;                                                                                                    // | || [A.2] RET_F2    ||
  }                                                                                                                  // | || [A.2] END_F2    ||
  if (!omni_parse_u32_slice(s65, &u32v) || u32v != 65536U) {                                                         // | || [A.2] CHK_U32A  ||
    return false;                                                                                                    // | || [A.2] RET_F3    ||
  }                                                                                                                  // | || [A.2] END_F3    ||
  if (!omni_parse_u32_slice(s192, &u32v) || u32v != 192000U) {                                                       // | || [A.2] CHK_U32B  ||
    return false;                                                                                                    // | || [A.2] RET_F4    ||
  }                                                                                                                  // | || [A.2] END_F4    ||
  if (!omni_parse_u64_slice(s192, &u64v) || u64v != 192000ULL) {                                                     // | || [A.2] CHK_U64   ||
    return false;                                                                                                    // | || [A.2] RET_F5    ||
  }                                                                                                                  // | || [A.2] END_F5    ||
  if (!omni_parse_hex_u16_slice(sx80, &hx16) || hx16 != 0x8000U) {                                                   // | || [A.2] CHK_HEX16 ||
    return false;                                                                                                    // | || [A.2] RET_F6    ||
  }                                                                                                                  // | || [A.2] END_F6    ||
  if (!omni_room_matches_block(3U, 3U) || omni_room_matches_block(2U, 3U)) {                                         // | || [A.2] CHK_ROOM  ||
    return false;                                                                                                    // | || [A.2] RET_F7    ||
  }                                                                                                                  // | || [A.2] END_F7    ||
  return true;                                                                                                       // | || [A.2] RET_OK    ||
}                                                                                                                    // | || [A.2] FN_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: Catch / Throw / Tripwire Triad & T4 Interlock | AUDIT --> CLOSING ]------------------------------------+ || [A.3] Z=0 BOX   ||
// ||   + - [ Signal Triad & T4 Gate Thresholds | Z=-1 SANCTUARY ] -----------------------------------------------------+ || [Z:-1] TRIAD    ||
// ||   : CATCH   (+1 adaptive MUX)   -> detect_tablet_line_mode classifies 143/140/100/raw frames safely for callers.  : || [Z:-1] CATCH    ||
// ||   : THROW   (0 / -1 inspect)    -> u16 overflow (65536), OMNI_NULL span, or room skew returns false/ERR code.     : || [Z:-1] THROW    ||
// ||   : TRIPWIRE (-1 -> 0 / NULL)   -> Static pin or self_audit failure / WX_HALT trips breaker before output bus.    : || [Z:-1] TRIPWIRE ||
// ||   : T4 GATE  (+1 / 0 / -1 / NULL) -> AUDIT --> CLOSING opens output seal strictly after 3 pins & self_audit.      : || [Z:-1] T4 GATE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Scanner Seal, 4 T4 Positions & Guard Closure                           | [Z:+1] OUTER HULL || [Z:+1] OUTPUT   ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & AUDIT --> CLOSING OUTPUT PORT | SCANNER BUS ]------------------------------------------+ || [C.0] Z=0 INDEX ||
// || | WHY Everyday: Seals the audited scanner toolbox cleanly so callers can trust every number & wall check.         | || [C.0] EVERYDAY  ||
// || | WHY Systems: Emits scanner ID macro, 4 T4 switch states, extern "C" + !__ASSEMBLER__ closures, and WEB echo.    | || [C.0] SYSTEMS   ||
// || | [C.1] Identity Seal | [C.2] 4 T4 Switch Positions | [C.3] Baton & Extern-C Closure | [C.4] WEB Echo & Guard     | || [C.0] MAP       ||
// || | @closing_contract archetype=c_header_scanner|seal_macro=true|guard_close=true|extern_c_close=true               | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                    | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Identity Output Seal & Stateless Scanner Bus | Z=0 OUTPUT PORT ]---------------------------------------+ || [C.1] Z=0 SEAL  ||
// || | Stateless zero-heap scanner header seal consumed by C/C++/Rust/Go FFI parity and preflight gates.               | || [C.1] STATELESS ||
/** @brief Canonical Track 0 zero-heap scanner header identifier string. */                                          // | || [C.1] DOC_ID    ||
#define OMNI_SCAN_HEADER_ID "omnicode.track0.bedrock.scan.h"                                                         // | || [C.1] SEAL_ID   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Output Switch Positions | Catch / Throw / Tripwire ]-------------------------------------+ || [C.2] Z=0 T4    ||
// ||   + - [ T4 Switchboard | Z=-1 SANCTUARY ] ------------------------------------------------------------------------+ || [Z:-1] SWITCH   ||
// ||   : +1:PROCEED  -> Geometry, relationship, trap pins & omni_scan_self_audit() pass; scanner primitives live.      : || [Z:-1] T4 +1    ||
// ||   :  0:AWAIT    -> Caller initialized OMNI_SCAN_ERR_* or probed frame mode (Catch); awaiting span input.          : || [Z:-1] T4 0     ||
// ||   : -1:ROLLBACK -> Scanner throws OMNI_SCAN_ERR_BOUNDS or PARITY on malformed input; snap back cleanly.           : || [Z:-1] T4 -1    ||
// ||   : NULL:HALT   -> OMNI_SCAN_ERR_WX_HALT (shebang) or failed static/self_audit tripwire locks execution stop.     : || [Z:-1] T4 NULL  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Downstream Baton Consumers & Extern-C Scope Closure | C/C++/ASM ]--------------------------------------+ || [C.3] Z=0 CLOSE ||
// || | Baton passes to bedrock.h, tablet_reader.h, readers, and parity suites; closes extern "C" & !__ASSEMBLER__.     | || [C.3] BATON     ||
#ifdef __cplusplus                                                                                                   // | || [C.3] CPP_IF    ||
}                                                                                                                    // | || [C.3] CPP_BRACE ||
#endif                                                                                                               // | || [C.3] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.3] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// ||   + - [ C.4: Scripture Anchor Echo (ALGO-02 WEB=+1 Light) | Z=-1 SANCTUARY ] -------------------------------------+ || [Z:-1] WEB ECHO ||
// ||   : @scripture_third_key 2 Kings 9:18 (open:WEB) [C40.55[-+--0]]                                                  : || [Z:-1] 3RD KEY  ||
// ||   :   "So there went one on horseback to meet him, and said, Thus says the king, Is it peace? Jehu said, What     : || [Z:-1] VERSE    ||
// ||   :    have you to do with peace? turn you behind me. The watchman told, saying, The messenger came to them, but  : || [Z:-1] VERSE+   ||
// ||   :    he isn't coming back."                                                                                     : || [Z:-1] VERSE+   ||
#endif /* OMNICODE_TRACK0_BEDROCK_SCAN_H */                                                                          // | || [C.4] HDR_END   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+
