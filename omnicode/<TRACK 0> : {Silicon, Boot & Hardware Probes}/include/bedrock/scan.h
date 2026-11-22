/*
================================================================================
BLOCK 1: METADATA BLOCK
( Freestanding Polyglot C/C++ Vault Collider, Radix Parsers & Provenance )
================================================================================
@project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
@file          include/bedrock/scan.h
@id            omnicode.track0.bedrock.scan.h
@layer         Track 0 Layer 1 - Polyglot C/C++ Scanner & Provenance Primitives
@archetype     bedrock_header | zero_heap_scanner_primitives
@version       0.1.3-dev
@coordinate    13% of Cycle 0 toward 1.0.0
@interface_rev Rev 5
@created       2026-11-21
@updated       2026-11-21
@author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
@repository    https://github.com/Novaking34/OmniCode_Framework
@system        OmniCode Track 0 Silicon & Hardware Foundation
@role          Freestanding ASCII Slice, 100-Col Collider, Profiles & Identity
@maturity      Leg 0 Pass 1 Polyglot C/C++ Scanner Header (ALLOC_ZERO_HEAP)
@chassis       zero-deps | C99/C11/C17/C23 + C++20/C++23 Freestanding
@seams         mirrors: bedrock/scan.rs | consumed_by: bedrock.h, readers
@invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
               2. Zero <stdio.h>, <stdlib.h>, or <string.h>; ALLOC_ZERO_HEAP.
               3. Operates strictly over caller-supplied NULL-checked (buf, len).
               4. Maps faults onto Tryte5 trap sentinels (0xF3/0xF9/0xFB).
================================================================================
*/

#ifndef OMNICODE_TRACK0_BEDROCK_SCAN_H
#define OMNICODE_TRACK0_BEDROCK_SCAN_H

/*
================================================================================
BLOCK 2: OPENING BLOCK
( Freestanding Sentinels Anchor, Vault Bounds, Slice, Origin & Schema Identity )
================================================================================
*/

#include "bedrock/sentinels/sentinels.h"

#ifdef __cplusplus
extern "C" {
#endif

/** @brief Fixed column width of every Track 0 `.tablet` Vault row. */
#define OMNI_TABLET_VAULT_COLS 100U
/** @brief 0-based index of the solid vertical pillar separating Court/Gutter. */
#define OMNI_TABLET_PILLAR_IDX 76U
/** @brief Outer wall column bounds for boxed inner-court `.tablet` rooms. */
#define OMNI_TABLET_ROOM_MIN_COL 2U
#define OMNI_TABLET_ROOM_MAX_COL 74U

#define OMNI_SCHEMA_STR_CAP 64U
#define OMNI_SCHEMA_LAYER_CAP 32U
#define OMNI_SCHEMA_VER_CAP 24U

enum omnicode_scan_status {
  OMNI_SCAN_OK = 0,
  OMNI_SCAN_ERR_WX_HALT = OMNI_SENTINEL_HALT,
  OMNI_SCAN_ERR_BOUNDS = OMNI_TRAP_BOUNDS,
  OMNI_SCAN_ERR_PARITY = OMNI_TRAP_PARITY_CRC
};

/** @brief Non-owning view over a caller-supplied immutable ASCII span. */
struct omni_slice {
  const char *ptr;
  size_t len;
};
typedef struct omni_slice omni_slice_t;

enum omnicode_source_format {
  OMNI_FMT_COMPILED = 0,
  OMNI_FMT_TOML = 1,
  OMNI_FMT_TABLET = 2
};

enum omnicode_source_zone {
  OMNI_ZONE_WHOLE_FILE = 0,
  OMNI_ZONE_TOML_SECTION = 1,
  OMNI_ZONE_TABLET_INNER = 2,
  OMNI_ZONE_TABLET_INNER_GUTTER = 3
};

/** @brief Provenance coordinate pinpointing format, block, room & line span. */
struct omnicode_source_origin {
  uint8_t format;
  uint8_t zone;
  uint8_t block;
  uint8_t room_major;
  uint8_t room_minor;
  uint16_t line_start;
  uint16_t line_end;
};
typedef struct omnicode_source_origin omnicode_source_origin_t;

/** @brief Unified schema contract extracted identically from TOML or Tablet. */
struct omnicode_data_identity {
  uint8_t rank;
  char id[OMNI_SCHEMA_STR_CAP];
  char name[OMNI_SCHEMA_STR_CAP];
  char layer[OMNI_SCHEMA_LAYER_CAP];
  char version[OMNI_SCHEMA_VER_CAP];
  omnicode_source_origin_t origin;
};
typedef struct omnicode_data_identity omnicode_data_identity_t;

static inline omnicode_source_origin_t omni_origin_empty(uint8_t fmt) {
  omnicode_source_origin_t o;
  o.format = fmt;
  o.zone = (uint8_t)OMNI_ZONE_WHOLE_FILE;
  o.block = 0U;
  o.room_major = 0U;
  o.room_minor = 0U;
  o.line_start = 0U;
  o.line_end = 0U;
  return o;
}

static inline omnicode_source_origin_t omni_origin_toml(size_t start_line,
                                                        size_t end_line) {
  omnicode_source_origin_t o = omni_origin_empty((uint8_t)OMNI_FMT_TOML);
  o.zone = (uint8_t)OMNI_ZONE_TOML_SECTION;
  o.line_start = (start_line > 65535U) ? 65535U : (uint16_t)start_line;
  o.line_end = (end_line > 65535U) ? 65535U : (uint16_t)end_line;
  return o;
}

static inline omnicode_source_origin_t
omni_origin_tablet(uint8_t zone, uint8_t block, uint8_t rmaj, uint8_t rmin,
                   size_t line_no) {
  omnicode_source_origin_t o = omni_origin_empty((uint8_t)OMNI_FMT_TABLET);
  o.zone = zone;
  o.block = block;
  o.room_major = rmaj;
  o.room_minor = rmin;
  o.line_start = (line_no > 65535U) ? 65535U : (uint16_t)line_no;
  o.line_end = o.line_start;
  return o;
}

static inline void omni_origin_record_line(omnicode_source_origin_t *o,
                                           size_t line_no) {
  uint16_t l = (line_no > 65535U) ? 65535U : (uint16_t)line_no;
  if (o == NULL) {
    return;
  }
  if (o->line_start == 0U || l < o->line_start) {
    o->line_start = l;
  }
  if (l > o->line_end) {
    o->line_end = l;
  }
}

/*
================================================================================
BLOCK 3: BODY BLOCK
( Zero-Libc ASCII Slice, 64-Bit Radix Decoders, Collider & Schema Identity )
================================================================================
*/

/* -----------------------------------------------------------------------------
 * Sub-Assembly 3.1: ASCII Whitespace, Slice Matching & Bounded Span Splitting
 * -------------------------------------------------------------------------- */

static inline bool omni_is_space(char ch) {
  return ch == ' ' || ch == '\t' || ch == '\r';
}

static inline omni_slice_t omni_slice_trim(omni_slice_t s) {
  if (s.ptr == NULL) {
    s.len = 0U;
    return s;
  }
  while (s.len > 0U && omni_is_space(s.ptr[0])) {
    s.ptr += 1U;
    s.len -= 1U;
  }
  while (s.len > 0U && omni_is_space(s.ptr[s.len - 1U])) {
    s.len -= 1U;
  }
  return s;
}

static inline bool omni_slice_eq(omni_slice_t s, const char *lit) {
  size_t i = 0U;
  if (lit == NULL || (s.len > 0U && s.ptr == NULL)) {
    return false;
  }
  while (lit[i] != '\0') {
    if (i >= s.len || s.ptr[i] != lit[i]) {
      return false;
    }
    ++i;
  }
  return i == s.len;
}

static inline bool omni_slice_starts_with(omni_slice_t s, const char *pfx) {
  size_t i = 0U;
  if (pfx == NULL || (s.len > 0U && s.ptr == NULL)) {
    return false;
  }
  while (pfx[i] != '\0') {
    if (i >= s.len || s.ptr[i] != pfx[i]) {
      return false;
    }
    ++i;
  }
  return true;
}

static inline int omni_slice_find_char(omni_slice_t s, char target) {
  size_t i = 0U;
  if (s.ptr == NULL) {
    return -1;
  }
  for (i = 0U; i < s.len; ++i) {
    if (s.ptr[i] == target) {
      return (int)i;
    }
  }
  return -1;
}

static inline int omni_slice_find_str(omni_slice_t s, const char *needle) {
  size_t nlen = 0U;
  size_t i = 0U;
  if (s.ptr == NULL || needle == NULL) {
    return -1;
  }
  while (needle[nlen] != '\0') {
    nlen += 1U;
  }
  if (nlen == 0U || s.len < nlen) {
    return -1;
  }
  for (i = 0U; i <= s.len - nlen; ++i) {
    size_t j = 0U;
    bool matched = true;
    for (j = 0U; j < nlen; ++j) {
      if (s.ptr[i + j] != needle[j]) {
        matched = false;
        break;
      }
    }
    if (matched) {
      return (int)i;
    }
  }
  return -1;
}

/**
 * @brief Return true if non-NULL `needle` occurs anywhere inside `hay`.
 * @note Systems: Delegates directly to `omni_slice_find_str` (zero duplication).
 */
static inline bool omni_slice_contains(omni_slice_t hay, const char *needle) {
  if (needle == NULL || (hay.len > 0U && hay.ptr == NULL)) {
    return false;
  }
  if (needle[0] == '\0') {
    return true;
  }
  return omni_slice_find_str(hay, needle) >= 0;
}

static inline bool omni_split_once_char(omni_slice_t s, char delim,
                                        omni_slice_t *left,
                                        omni_slice_t *right) {
  int pos = -1;
  if (left == NULL || right == NULL) {
    return false;
  }
  pos = omni_slice_find_char(s, delim);
  if (pos < 0) {
    return false;
  }
  left->ptr = s.ptr;
  left->len = (size_t)pos;
  right->ptr = s.ptr + (size_t)pos + 1U;
  right->len = s.len - (size_t)pos - 1U;
  return true;
}

static inline bool omni_split_once_dots(omni_slice_t s, omni_slice_t *left,
                                        omni_slice_t *right) {
  int pos = -1;
  if (left == NULL || right == NULL) {
    return false;
  }
  pos = omni_slice_find_str(s, "..");
  if (pos < 0) {
    return false;
  }
  left->ptr = s.ptr;
  left->len = (size_t)pos;
  right->ptr = s.ptr + (size_t)pos + 2U;
  right->len = s.len - (size_t)pos - 2U;
  return true;
}

static inline omni_slice_t omni_leading_token(omni_slice_t s) {
  size_t i = 0U;
  s = omni_slice_trim(s);
  for (i = 0U; i < s.len; ++i) {
    if (s.ptr[i] == ' ' || s.ptr[i] == '(' || s.ptr[i] == '\t') {
      s.len = i;
      return omni_slice_trim(s);
    }
  }
  return s;
}

static inline bool omni_fixed_bytes_equal(const char *a, const char *b,
                                          size_t n) {
  size_t i = 0U;
  if (a == NULL || b == NULL) {
    return false;
  }
  for (i = 0U; i < n; ++i) {
    if (a[i] != b[i]) {
      return false;
    }
  }
  return true;
}

/* -----------------------------------------------------------------------------
 * Sub-Assembly 3.2: ASCII Validation, Line Iteration & Numeric Decoders
 * -------------------------------------------------------------------------- */

static inline bool omni_validate_ascii_span(const char *buf, size_t len) {
  size_t i = 0U;
  if (buf == NULL) {
    return false;
  }
  for (i = 0U; i < len; ++i) {
    unsigned char b = (unsigned char)buf[i];
    if (b == (unsigned char)'\n' || b == (unsigned char)'\r' ||
        b == (unsigned char)'\t') {
      continue;
    }
    if (b < 0x20U || b > 0x7EU) {
      return false;
    }
  }
  return true;
}

static inline bool omni_next_line(const char *buf, size_t len, size_t *cursor,
                                  omni_slice_t *out_line) {
  size_t start = 0U;
  size_t i = 0U;
  if (buf == NULL || cursor == NULL || out_line == NULL) {
    return false;
  }
  start = *cursor;
  i = start;
  if (start > len) {
    return false;
  }
  if (start == len) {
    *cursor = len + 1U;
    return false;
  }
  while (i < len && buf[i] != '\n') {
    i += 1U;
  }
  out_line->ptr = buf + start;
  out_line->len = i - start;
  if (out_line->len > 0U && out_line->ptr[out_line->len - 1U] == '\r') {
    out_line->len -= 1U;
  }
  *cursor = (i < len) ? (i + 1U) : (len + 1U);
  return true;
}

static inline bool omni_hex_nibble(char ch, uint8_t *out_nib) {
  if (out_nib == NULL) {
    return false;
  }
  if (ch >= '0' && ch <= '9') {
    *out_nib = (uint8_t)(ch - '0');
    return true;
  }
  if (ch >= 'a' && ch <= 'f') {
    *out_nib = (uint8_t)(ch - 'a' + 10);
    return true;
  }
  if (ch >= 'A' && ch <= 'F') {
    *out_nib = (uint8_t)(ch - 'A' + 10);
    return true;
  }
  return false;
}

/**
 * @brief Parse unsigned decimal 64-bit integer from ASCII slice (overflow-safe).
 * @note Builders: Decodes profile counters such as ring sizes (65536), audio
 *       sample rates (192000), and multi-GiB RAM budgets cleanly without libc.
 */
static inline bool omni_parse_u64_slice(omni_slice_t s, uint64_t *out_val) {
  size_t i = 0U;
  uint64_t acc = 0ULL;
  if (out_val == NULL) {
    return false;
  }
  s = omni_slice_trim(s);
  if (s.len == 0U || s.ptr == NULL) {
    return false;
  }
  for (i = 0U; i < s.len; ++i) {
    char ch = s.ptr[i];
    uint64_t digit = 0ULL;
    if (ch < '0' || ch > '9') {
      return false;
    }
    digit = (uint64_t)(ch - '0');
    if (acc > ((~0ULL - digit) / 10ULL)) {
      return false;
    }
    acc = (acc * 10ULL) + digit;
  }
  *out_val = acc;
  return true;
}

static inline bool omni_parse_u32_slice(omni_slice_t s, uint32_t *out_val) {
  uint64_t v = 0ULL;
  if (out_val == NULL || !omni_parse_u64_slice(s, &v) || v > 4294967295ULL) {
    return false;
  }
  *out_val = (uint32_t)v;
  return true;
}

static inline bool omni_parse_u16_slice(omni_slice_t s, uint16_t *out_val) {
  uint32_t v = 0U;
  if (out_val == NULL || !omni_parse_u32_slice(s, &v) || v > 65535U) {
    return false;
  }
  *out_val = (uint16_t)v;
  return true;
}

static inline bool omni_parse_u8_slice(omni_slice_t s, uint8_t *out_val) {
  uint16_t v = 0U;
  if (out_val == NULL || !omni_parse_u16_slice(s, &v) || v > 255U) {
    return false;
  }
  *out_val = (uint8_t)v;
  return true;
}

static inline bool omni_parse_i16_slice(omni_slice_t s, int16_t *out_val) {
  size_t i = 0U;
  bool neg = false;
  int32_t acc = 0;
  if (out_val == NULL) {
    return false;
  }
  s = omni_slice_trim(s);
  if (s.len == 0U || s.ptr == NULL) {
    return false;
  }
  if (s.ptr[0] == '-') {
    neg = true;
    i = 1U;
  } else if (s.ptr[0] == '+') {
    i = 1U;
  }
  if (i >= s.len) {
    return false;
  }
  for (; i < s.len; ++i) {
    char ch = s.ptr[i];
    if (ch < '0' || ch > '9') {
      return false;
    }
    acc = (acc * 10) + (int32_t)(ch - '0');
    if (acc > 32768) {
      return false;
    }
  }
  if (neg) {
    acc = -acc;
  }
  if (acc < -32768 || acc > 32767) {
    return false;
  }
  *out_val = (int16_t)acc;
  return true;
}

static inline bool omni_parse_i8_slice(omni_slice_t s, int8_t *out_val) {
  int16_t v = 0;
  if (out_val == NULL || !omni_parse_i16_slice(s, &v) || v < -128 || v > 127) {
    return false;
  }
  *out_val = (int8_t)v;
  return true;
}

/**
 * @brief Parse `0x` / `0X`-prefixed 64-bit hexadecimal integer cleanly.
 * @note Systems: Rejects >16 hex nibbles without wraparound (`0x8000`..`64b`).
 */
static inline bool omni_parse_hex_u64_slice(omni_slice_t s, uint64_t *out_val) {
  size_t i = 0U;
  uint64_t acc = 0ULL;
  if (out_val == NULL) {
    return false;
  }
  s = omni_slice_trim(s);
  if (s.len < 3U || s.len > 18U || s.ptr == NULL || s.ptr[0] != '0') {
    return false;
  }
  if (s.ptr[1] != 'x' && s.ptr[1] != 'X') {
    return false;
  }
  for (i = 2U; i < s.len; ++i) {
    uint8_t nib = 0U;
    if (!omni_hex_nibble(s.ptr[i], &nib)) {
      return false;
    }
    acc = (acc << 4U) | (uint64_t)nib;
  }
  *out_val = acc;
  return true;
}

static inline bool omni_parse_hex_u16_slice(omni_slice_t s, uint16_t *out_val) {
  uint64_t v = 0ULL;
  s = omni_slice_trim(s);
  if (out_val == NULL || s.len > 6U || !omni_parse_hex_u64_slice(s, &v) ||
      v > 65535ULL) {
    return false;
  }
  *out_val = (uint16_t)v;
  return true;
}

static inline bool omni_parse_hex_u8_slice(omni_slice_t s, uint8_t *out_val) {
  uint16_t v = 0U;
  s = omni_slice_trim(s);
  if (out_val == NULL || s.len > 4U || !omni_parse_hex_u16_slice(s, &v) ||
      v > 255U) {
    return false;
  }
  *out_val = (uint8_t)v;
  return true;
}

static inline bool omni_parse_bool_slice(omni_slice_t s, bool *out_val) {
  if (out_val == NULL) {
    return false;
  }
  s = omni_slice_trim(s);
  if (omni_slice_eq(s, "true")) {
    *out_val = true;
    return true;
  }
  if (omni_slice_eq(s, "false")) {
    *out_val = false;
    return true;
  }
  return false;
}

static inline uint8_t omni_copy_slice_fixed(char *dst, size_t cap,
                                            omni_slice_t s) {
  size_t i = 0U;
  size_t limit = 0U;
  if (dst == NULL || cap == 0U) {
    return 0U;
  }
  s = omni_slice_trim(s);
  if (s.len == 0U || s.len > cap || s.ptr == NULL) {
    return 0U;
  }
  limit = s.len;
  for (i = 0U; i < limit; ++i) {
    dst[i] = s.ptr[i];
  }
  for (i = limit; i < cap; ++i) {
    dst[i] = '\0';
  }
  return (uint8_t)limit;
}

/* -----------------------------------------------------------------------------
 * Sub-Assembly 3.3: TOML Helpers, 100-Col Vault Collider & Room Bounds
 * -------------------------------------------------------------------------- */

static inline omni_slice_t omni_strip_toml_comment(omni_slice_t s) {
  size_t i = 0U;
  bool in_q = false;
  bool esc = false;
  if (s.ptr == NULL) {
    s.len = 0U;
    return s;
  }
  for (i = 0U; i < s.len; ++i) {
    char ch = s.ptr[i];
    if (esc) {
      esc = false;
      continue;
    }
    if (ch == '\\' && in_q) {
      esc = true;
      continue;
    }
    if (ch == '"') {
      in_q = !in_q;
      continue;
    }
    if (ch == '#' && !in_q) {
      s.len = i;
      return omni_slice_trim(s);
    }
  }
  return omni_slice_trim(s);
}

static inline bool omni_unquote_toml(omni_slice_t v, omni_slice_t *out) {
  if (out == NULL) {
    return false;
  }
  v = omni_slice_trim(v);
  if (v.len < 2U || v.ptr == NULL || v.ptr[0] != '"' ||
      v.ptr[v.len - 1U] != '"') {
    return false;
  }
  out->ptr = v.ptr + 1U;
  out->len = v.len - 2U;
  return true;
}

static inline enum omnicode_scan_status
omni_validate_tablet_row(omni_slice_t line, size_t line_no, omni_slice_t *inner,
                         omni_slice_t *gutter, bool *is_body) {
  size_t i = 0U;
  if (line.ptr == NULL || inner == NULL || gutter == NULL || is_body == NULL) {
    return OMNI_SCAN_ERR_BOUNDS;
  }
  *is_body = false;
  if (line_no == 1U && omni_slice_starts_with(line, "#!")) {
    return OMNI_SCAN_ERR_WX_HALT;
  }
  if (line.len != OMNI_TABLET_VAULT_COLS) {
    return OMNI_SCAN_ERR_BOUNDS;
  }
  if (line.ptr[0] == '+' && line.ptr[OMNI_TABLET_VAULT_COLS - 1U] == '+') {
    bool cap = true;
    bool div = (line.ptr[OMNI_TABLET_PILLAR_IDX] == '+');
    for (i = 1U; i < OMNI_TABLET_VAULT_COLS - 1U; ++i) {
      if (line.ptr[i] != '=') {
        cap = false;
        if (i != OMNI_TABLET_PILLAR_IDX) {
          div = false;
        }
      }
    }
    if (!cap && !div) {
      return OMNI_SCAN_ERR_BOUNDS;
    }
    return OMNI_SCAN_OK;
  }
  if (line.ptr[0] != '|' || line.ptr[OMNI_TABLET_VAULT_COLS - 1U] != '|' ||
      line.ptr[OMNI_TABLET_PILLAR_IDX] != '|') {
    return OMNI_SCAN_ERR_BOUNDS;
  }
  inner->ptr = line.ptr + 1U;
  inner->len = OMNI_TABLET_PILLAR_IDX - 1U;
  gutter->ptr = line.ptr + OMNI_TABLET_PILLAR_IDX + 1U;
  gutter->len = (OMNI_TABLET_VAULT_COLS - 1U) - (OMNI_TABLET_PILLAR_IDX + 1U);
  *is_body = true;
  return OMNI_SCAN_OK;
}

/**
 * @brief Verify inner-court 1-char breathing gutter and room wall alignment.
 * @note Systems: Checks `[2, 74]` outer room columns inside the 75-col `inner`
 *       span (`inner[0]` and `inner[74]` whitespace; boxed frames symmetric).
 */
static inline bool omni_validate_tablet_room_row(omni_slice_t inner) {
  size_t right_wall = 0U;
  if (inner.ptr == NULL || inner.len != OMNI_TABLET_PILLAR_IDX - 1U) {
    return false;
  }
  if (inner.ptr[0] != ' ' || inner.ptr[inner.len - 1U] != ' ') {
    return false;
  }
  right_wall = (size_t)OMNI_TABLET_ROOM_MAX_COL - 1U;
  if (inner.ptr[OMNI_TABLET_ROOM_MIN_COL - 1U] == '+') {
    return inner.ptr[right_wall] == '+';
  }
  if (inner.ptr[OMNI_TABLET_ROOM_MIN_COL - 1U] == '|') {
    return inner.ptr[right_wall] == '|';
  }
  return true;
}

static inline bool omni_split_pipes(omni_slice_t inner, omni_slice_t *cells,
                                    size_t expected_k) {
  size_t count = 0U;
  size_t start = 0U;
  size_t i = 0U;
  if (cells == NULL) {
    return false;
  }
  inner = omni_slice_trim(inner);
  if (inner.len < 2U || inner.ptr == NULL || inner.ptr[0] != '|' ||
      inner.ptr[inner.len - 1U] != '|') {
    return false;
  }
  inner.ptr += 1U;
  inner.len -= 2U;
  for (i = 0U; i <= inner.len; ++i) {
    if (i == inner.len || inner.ptr[i] == '|') {
      if (count >= expected_k) {
        return false;
      }
      cells[count].ptr = inner.ptr + start;
      cells[count].len = i - start;
      cells[count] = omni_slice_trim(cells[count]);
      count += 1U;
      start = i + 1U;
    }
  }
  return count == expected_k;
}

static inline bool omni_extract_gutter_bracket(omni_slice_t gutter,
                                               omni_slice_t *out) {
  int l = -1;
  int r = -1;
  omni_slice_t rest;
  if (out == NULL) {
    return false;
  }
  l = omni_slice_find_char(gutter, '[');
  if (l < 0) {
    return false;
  }
  rest.ptr = gutter.ptr + (size_t)l + 1U;
  rest.len = gutter.len - (size_t)l - 1U;
  r = omni_slice_find_char(rest, ']');
  if (r < 0) {
    return false;
  }
  rest.len = (size_t)r;
  *out = omni_slice_trim(rest);
  return true;
}

static inline bool omni_parse_block_marker(omni_slice_t inner,
                                           uint8_t *out_block) {
  omni_slice_t t;
  if (out_block == NULL) {
    return false;
  }
  t = omni_slice_trim(inner);
  if (!omni_slice_starts_with(t, "BLOCK ") || t.len < 8U) {
    return false;
  }
  if (t.ptr[6] >= '1' && t.ptr[6] <= '5' && t.ptr[7] == ':') {
    *out_block = (uint8_t)(t.ptr[6] - '0');
    return true;
  }
  return false;
}

static inline bool omni_parse_room_marker(omni_slice_t inner, uint8_t *out_maj,
                                          uint8_t *out_min) {
  omni_slice_t t;
  if (out_maj == NULL || out_min == NULL) {
    return false;
  }
  t = omni_slice_trim(inner);
  if (t.len < 1U || t.ptr == NULL || t.ptr[0] != '|') {
    return false;
  }
  t.ptr += 1U;
  t.len -= 1U;
  t = omni_slice_trim(t);
  if (!omni_slice_starts_with(t, "ROOM ") || t.len < 9U) {
    return false;
  }
  if (t.ptr[5] >= '0' && t.ptr[5] <= '9' && t.ptr[6] == '.' &&
      t.ptr[7] >= '0' && t.ptr[7] <= '9' && t.ptr[8] == ':') {
    *out_maj = (uint8_t)(t.ptr[5] - '0');
    *out_min = (uint8_t)(t.ptr[7] - '0');
    return true;
  }
  return false;
}

/** @brief Enforce architectural invariant that ROOM X.y sits inside BLOCK X. */
static inline bool omni_room_matches_block(uint8_t block, uint8_t room_major) {
  return block >= 1U && block <= 5U && room_major == block;
}

/* -----------------------------------------------------------------------------
 * Sub-Assembly 3.4: Freestanding Data Identity Extractor & Dual Comparator
 * -------------------------------------------------------------------------- */

static inline void omni_data_identity_zero(omnicode_data_identity_t *id) {
  size_t i = 0U;
  if (id == NULL) {
    return;
  }
  id->rank = 255U;
  for (i = 0U; i < sizeof(id->id); ++i) {
    id->id[i] = '\0';
  }
  for (i = 0U; i < sizeof(id->name); ++i) {
    id->name[i] = '\0';
  }
  for (i = 0U; i < sizeof(id->layer); ++i) {
    id->layer[i] = '\0';
  }
  for (i = 0U; i < sizeof(id->version); ++i) {
    id->version[i] = '\0';
  }
  id->origin = omni_origin_empty((uint8_t)OMNI_FMT_COMPILED);
}

static inline bool omni_data_identities_equal(
    const omnicode_data_identity_t *a, const omnicode_data_identity_t *b) {
  if (a == NULL || b == NULL) {
    return false;
  }
  return a->rank == b->rank &&
         omni_fixed_bytes_equal(a->id, b->id, sizeof(a->id)) &&
         omni_fixed_bytes_equal(a->name, b->name, sizeof(a->name)) &&
         omni_fixed_bytes_equal(a->layer, b->layer, sizeof(a->layer)) &&
         omni_fixed_bytes_equal(a->version, b->version, sizeof(a->version));
}

/**
 * @brief Parse `[schema]` identity fields (`id`, `name`, `layer`, `rank`, `version`)
 *        from a Track 0 declarative `.toml` buffer.
 */
static inline enum omnicode_scan_status omni_parse_schema_identity_toml(
    const char *buf, size_t len, omnicode_data_identity_t *out) {
  size_t cursor = 0U;
  size_t line_no = 0U;
  omni_slice_t raw;
  bool in_schema = false;
  if (buf == NULL || out == NULL || !omni_validate_ascii_span(buf, len)) {
    return OMNI_SCAN_ERR_BOUNDS;
  }
  omni_data_identity_zero(out);
  out->origin = omni_origin_empty((uint8_t)OMNI_FMT_TOML);
  out->origin.zone = (uint8_t)OMNI_ZONE_TOML_SECTION;
  while (omni_next_line(buf, len, &cursor, &raw)) {
    omni_slice_t line = omni_strip_toml_comment(raw);
    omni_slice_t k;
    omni_slice_t v;
    omni_slice_t uq;
    line_no += 1U;
    if (line_no == 1U && omni_slice_starts_with(raw, "#!")) {
      return OMNI_SCAN_ERR_WX_HALT;
    }
    if (line.len == 0U) {
      continue;
    }
    if (line.ptr[0] == '[') {
      in_schema = omni_slice_eq(line, "[schema]");
      if (in_schema) {
        omni_origin_record_line(&out->origin, line_no);
      }
      continue;
    }
    if (!in_schema || !omni_split_once_char(line, '=', &k, &v)) {
      continue;
    }
    k = omni_slice_trim(k);
    v = omni_slice_trim(v);
    omni_origin_record_line(&out->origin, line_no);
    if (omni_slice_eq(k, "id") && omni_unquote_toml(v, &uq)) {
      omni_copy_slice_fixed(out->id, sizeof(out->id), uq);
    } else if (omni_slice_eq(k, "name") && omni_unquote_toml(v, &uq)) {
      omni_copy_slice_fixed(out->name, sizeof(out->name), uq);
    } else if (omni_slice_eq(k, "layer") && omni_unquote_toml(v, &uq)) {
      omni_copy_slice_fixed(out->layer, sizeof(out->layer), uq);
    } else if (omni_slice_eq(k, "version") && omni_unquote_toml(v, &uq)) {
      omni_copy_slice_fixed(out->version, sizeof(out->version), uq);
    } else if (omni_slice_eq(k, "rank")) {
      uint8_t r = 0U;
      if (!omni_parse_u8_slice(v, &r)) {
        return OMNI_SCAN_ERR_PARITY;
      }
      out->rank = r;
    }
  }
  if (out->id[0] == '\0' || out->name[0] == '\0' || out->layer[0] == '\0' ||
      out->version[0] == '\0' || out->rank == 255U) {
    return OMNI_SCAN_ERR_PARITY;
  }
  return OMNI_SCAN_OK;
}

/**
 * @brief Validate a full 100-col Vault `.tablet` and extract ROOM 1.1 identity.
 */
static inline enum omnicode_scan_status omni_parse_schema_identity_tablet(
    const char *buf, size_t len, omnicode_data_identity_t *out) {
  size_t cursor = 0U;
  size_t line_no = 0U;
  omni_slice_t raw;
  uint8_t block = 0U;
  uint8_t rmaj = 0U;
  uint8_t rmin = 0U;
  if (buf == NULL || out == NULL || !omni_validate_ascii_span(buf, len)) {
    return OMNI_SCAN_ERR_BOUNDS;
  }
  omni_data_identity_zero(out);
  out->origin = omni_origin_tablet((uint8_t)OMNI_ZONE_TABLET_INNER, 1U, 1U, 1U, 0U);
  while (omni_next_line(buf, len, &cursor, &raw)) {
    omni_slice_t inner;
    omni_slice_t gutter;
    bool is_body = false;
    enum omnicode_scan_status st;
    uint8_t nb = 0U;
    uint8_t nmaj = 0U;
    uint8_t nmin = 0U;
    line_no += 1U;
    if (raw.len == 0U && cursor > len) {
      break;
    }
    st = omni_validate_tablet_row(raw, line_no, &inner, &gutter, &is_body);
    if (st != OMNI_SCAN_OK) {
      return st;
    }
    if (!is_body) {
      continue;
    }
    if (!omni_validate_tablet_room_row(inner)) {
      return OMNI_SCAN_ERR_BOUNDS;
    }
    if (omni_parse_block_marker(inner, &nb)) {
      block = nb;
      rmaj = 0U;
      rmin = 0U;
      continue;
    }
    if (omni_parse_room_marker(inner, &nmaj, &nmin)) {
      if (!omni_room_matches_block(block, nmaj)) {
        return OMNI_SCAN_ERR_BOUNDS;
      }
      rmaj = nmaj;
      rmin = nmin;
      continue;
    }
    if (block == 1U && rmaj == 1U && rmin == 1U) {
      omni_slice_t trimmed = omni_slice_trim(inner);
      omni_slice_t k;
      omni_slice_t v;
      omni_slice_t gk;
      omni_slice_t gv;
      if (trimmed.len >= 2U && trimmed.ptr[0] == '|' &&
          trimmed.ptr[trimmed.len - 1U] == '|') {
        trimmed.ptr += 1U;
        trimmed.len -= 2U;
        if (omni_split_once_char(trimmed, ':', &k, &v)) {
          k = omni_slice_trim(k);
          v = omni_leading_token(v);
          omni_origin_record_line(&out->origin, line_no);
          if (omni_slice_eq(k, "id")) {
            omni_copy_slice_fixed(out->id, sizeof(out->id), v);
          } else if (omni_slice_eq(k, "name")) {
            omni_copy_slice_fixed(out->name, sizeof(out->name), v);
          } else if (omni_slice_eq(k, "version")) {
            omni_copy_slice_fixed(out->version, sizeof(out->version), v);
          }
        }
      }
      if (omni_split_once_char(omni_slice_trim(gutter), ':', &gk, &gv)) {
        gk = omni_slice_trim(gk);
        gv = omni_leading_token(gv);
        if (omni_slice_eq(gk, "layer")) {
          omni_copy_slice_fixed(out->layer, sizeof(out->layer), gv);
        } else if (omni_slice_eq(gk, "rank")) {
          uint8_t r = 0U;
          if (!omni_parse_u8_slice(gv, &r)) {
            return OMNI_SCAN_ERR_PARITY;
          }
          out->rank = r;
        }
      }
    }
  }
  if (out->id[0] == '\0' || out->name[0] == '\0' || out->layer[0] == '\0' ||
      out->version[0] == '\0' || out->rank == 255U) {
    return OMNI_SCAN_ERR_PARITY;
  }
  return OMNI_SCAN_OK;
}

/*
================================================================================
BLOCK 4: AUDIT PROCEDURES BLOCK
( Compile-Time Vault Geometry, Trap Equivalence & Runtime Self-Audit )
================================================================================
*/

/* 1. VALUE PINNING */
OMNI_STATIC_ASSERT(
    OMNI_TABLET_VAULT_COLS == 100U && OMNI_TABLET_PILLAR_IDX == 76U &&
        OMNI_TABLET_ROOM_MIN_COL == 2U && OMNI_TABLET_ROOM_MAX_COL == 74U,
    scan_header_geometry_match,
    "Scanner geometry must stay locked to 100-col Vault & [2, 74] room box");

/* 2. RELATIONSHIP INVARIANTS */
OMNI_STATIC_ASSERT(
    OMNI_TABLET_ROOM_MAX_COL < OMNI_TABLET_PILLAR_IDX &&
        OMNI_SCHEMA_STR_CAP >= 64U &&
        sizeof(omnicode_data_identity_t) > sizeof(omnicode_source_origin_t),
    scan_header_relationships,
    "Room bounds and schema buffers must respect vault pillar & capacity floors");

/* 3. EQUIVALENCE / TRAP PINNING */
OMNI_STATIC_ASSERT(
    OMNI_SCAN_ERR_WX_HALT == OMNI_SENTINEL_HALT &&
        OMNI_SCAN_ERR_BOUNDS == OMNI_TRAP_BOUNDS &&
        OMNI_SCAN_ERR_PARITY == OMNI_TRAP_PARITY_CRC &&
        OMNI_FMT_COMPILED == 0 && OMNI_FMT_TOML == 1 && OMNI_FMT_TABLET == 2,
    scan_header_trap_codes,
    "Scanner fault codes & format enum must match Tryte5 trap ABI");

/**
 * @brief Inline Block 4 runtime check across profile decoders, bounds & NULLs.
 */
static inline bool omni_scan_self_audit(void) {
  static const char hay_buf[] = "block_1_profiles_65536_192000";
  static const char dec_65536[] = "65536";
  static const char dec_192k[] = "192000";
  static const char hex_8000[] = "0x8000";
  omni_slice_t hay;
  omni_slice_t s65;
  omni_slice_t s192;
  omni_slice_t sx80;
  uint16_t u16v = 0U;
  uint32_t u32v = 0U;
  uint64_t u64v = 0ULL;
  uint16_t hx16 = 0U;

  hay.ptr = hay_buf;
  hay.len = sizeof(hay_buf) - 1U;
  s65.ptr = dec_65536;
  s65.len = sizeof(dec_65536) - 1U;
  s192.ptr = dec_192k;
  s192.len = sizeof(dec_192k) - 1U;
  sx80.ptr = hex_8000;
  sx80.len = sizeof(hex_8000) - 1U;

  if (!omni_slice_contains(hay, "profiles") ||
      omni_slice_contains(hay, NULL)) {
    return false;
  }
  if (omni_parse_u16_slice(s65, &u16v)) {
    return false;
  }
  if (!omni_parse_u32_slice(s65, &u32v) || u32v != 65536U) {
    return false;
  }
  if (!omni_parse_u32_slice(s192, &u32v) || u32v != 192000U) {
    return false;
  }
  if (!omni_parse_u64_slice(s192, &u64v) || u64v != 192000ULL) {
    return false;
  }
  if (!omni_parse_hex_u16_slice(sx80, &hx16) || hx16 != 0x8000U) {
    return false;
  }
  if (!omni_room_matches_block(3U, 3U) || omni_room_matches_block(2U, 3U)) {
    return false;
  }
  return true;
}

/*
================================================================================
BLOCK 5: CLOSING BLOCK
( Polyglot Guard Closure & Scanner Identity Seal )
================================================================================
*/

#define OMNI_SCAN_HEADER_ID "omnicode.track0.bedrock.scan.h"

#ifdef __cplusplus
}
#endif

#endif /* OMNICODE_TRACK0_BEDROCK_SCAN_H */
