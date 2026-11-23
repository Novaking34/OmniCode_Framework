/*
================================================================================
BLOCK 1: METADATA BLOCK
( Freestanding Polyglot C/C++ Dual .toml & .tablet Sentinels Reader )
================================================================================
@project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
@file          include/bedrock/sentinels/reader.h
@id            omnicode.track0.bedrock.sentinels.reader.h
@layer         Track 0 Layer 1 - Polyglot C/C++ Dual Sentinels Parser
@archetype     bedrock_header | zero_heap_dual_reader
@version       0.1.3-dev
@coordinate    13% of Cycle 0 toward 1.0.0
@interface_rev Rev 5
@created       2026-11-21
@updated       2026-11-21
@author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
@repository    https://github.com/Novaking34/OmniCode_Framework
@system        OmniCode Tryte5 Control Plane (`243..255` / `0xF3..0xFF`)
@role          Parse Both sentinels.toml & sentinels.tablet Into C Structs
@maturity      Leg 0 Pass 1 Polyglot C/C++ Sentinels Reader (ALLOC_ZERO_HEAP)
@chassis       zero-deps | C99/C11/C17/C23 + C++20/C++23 Freestanding
@seams         mirrors: bedrock/sentinels/reader.rs | deps:
include/bedrock/scan.h
@invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
               2. Zero <stdio.h>, <stdlib.h>, or <string.h>; ALLOC_ZERO_HEAP.
               3. Produces identical structs across .toml and .tablet inputs.
================================================================================
*/

#ifndef OMNICODE_TRACK0_BEDROCK_SENTINELS_READER_H
#define OMNICODE_TRACK0_BEDROCK_SENTINELS_READER_H

/*
================================================================================
BLOCK 2: OPENING BLOCK
( Scanner Primitives, Sentinels ABI & Read-Provenance Trace Struct )
================================================================================
*/

#include "bedrock/scan.h"
#include "bedrock/sentinels/sentinels.h"

#ifdef __cplusplus
extern "C" {
#endif

struct omnicode_sentinel_trace {
  uint8_t format;
  uint16_t lines_scanned;
  omnicode_source_origin_t header_origin;
  omnicode_source_origin_t band_origins[OMNI_TRYTE5_BAND_COUNT];
  omnicode_source_origin_t entry_origins[OMNI_TRYTE5_SENTINEL_COUNT];
};
typedef struct omnicode_sentinel_trace omnicode_sentinel_trace_t;

static inline void omni_sentinel_trace_zero(omnicode_sentinel_trace_t *t,
                                            uint8_t fmt) {
  size_t i = 0U;
  t->format = fmt;
  t->lines_scanned = 0U;
  t->header_origin = omni_origin_empty(fmt);
  for (i = 0U; i < OMNI_TRYTE5_BAND_COUNT; ++i) {
    t->band_origins[i] = omni_origin_empty(fmt);
  }
  for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {
    t->entry_origins[i] = omni_origin_empty(fmt);
  }
}

/*
================================================================================
BLOCK 3: BODY BLOCK
( Sentinel Band/Verdict Decoders, Dual Readers & Bitwise Comparator )
================================================================================
*/

/* -----------------------------------------------------------------------------
 * Sub-Assembly 3.1: T4 Verdict Token & Band Identifier Decoders
 * -------------------------------------------------------------------------- */

static inline bool omni_parse_t4_token(omni_slice_t s, uint8_t *out) {
  s = omni_slice_trim(s);
  if (omni_slice_eq(s, "NULL:HALT")) {
    *out = (uint8_t)OMNI_T4_HALT;
    return true;
  }
  if (omni_slice_eq(s, "-1:ROLLBACK")) {
    *out = (uint8_t)OMNI_T4_ROLLBACK;
    return true;
  }
  if (omni_slice_eq(s, "0:AWAIT")) {
    *out = (uint8_t)OMNI_T4_AWAIT;
    return true;
  }
  if (omni_slice_eq(s, "+1:PROCEED")) {
    *out = (uint8_t)OMNI_T4_PROCEED;
    return true;
  }
  return false;
}

static inline bool omni_parse_band_id(omni_slice_t s, uint8_t *out) {
  s = omni_slice_trim(s);
  if (omni_slice_eq(s, "t4_verdicts")) {
    *out = (uint8_t)OMNI_BAND_T4_VERDICTS;
    return true;
  }
  if (omni_slice_eq(s, "domain_escape")) {
    *out = (uint8_t)OMNI_BAND_DOMAIN_ESCAPE;
    return true;
  }
  if (omni_slice_eq(s, "hardware_traps")) {
    *out = (uint8_t)OMNI_BAND_HARDWARE_TRAPS;
    return true;
  }
  if (omni_slice_eq(s, "null_anchor")) {
    *out = (uint8_t)OMNI_BAND_NULL_ANCHOR;
    return true;
  }
  return false;
}

/* -----------------------------------------------------------------------------
 * Sub-Assembly 3.2: Sentinel Table Invariant Checker & Dual Readers
 * -------------------------------------------------------------------------- */

static inline enum omnicode_scan_status
omni_validate_sentinel_table_c(const omnicode_sentinel_table_t *t) {
  size_t i = 0U;
  uint8_t cursor = (uint8_t)OMNI_TRYTE5_SENTINEL_MIN;
  if (t->trits_per_tryte != OMNI_TRYTE5_TRITS ||
      t->radix_states != OMNI_TRYTE5_RADIX ||
      t->data_byte_min != OMNI_TRYTE5_DATA_MIN ||
      t->data_byte_max != OMNI_TRYTE5_DATA_MAX ||
      t->sentinel_byte_min != OMNI_TRYTE5_SENTINEL_MIN ||
      t->sentinel_byte_max != OMNI_TRYTE5_SENTINEL_MAX ||
      t->binary_bridge_trits != OMNI_TRYTE5_BRIDGE_TRITS ||
      t->binary_bridge_states != OMNI_TRYTE5_BRIDGE_STATES) {
    return OMNI_SCAN_ERR_PARITY;
  }
  for (i = 0U; i < OMNI_TRYTE5_BAND_COUNT; ++i) {
    if (t->bands[i].band != (uint8_t)i || t->bands[i].byte_min != cursor ||
        t->bands[i].byte_max < t->bands[i].byte_min) {
      return OMNI_SCAN_ERR_PARITY;
    }
    if ((uint8_t)(t->bands[i].byte_max - t->bands[i].byte_min + 1U) !=
        t->bands[i].slot_count) {
      return OMNI_SCAN_ERR_PARITY;
    }
    cursor = (uint8_t)(t->bands[i].byte_max + 1U);
  }
  for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {
    if (t->entries[i].byte_dec != (uint8_t)(OMNI_TRYTE5_SENTINEL_MIN + i) ||
        t->entries[i].symbol_len == 0U || t->entries[i].c_macro_len == 0U) {
      return OMNI_SCAN_ERR_PARITY;
    }
  }
  return OMNI_SCAN_OK;
}

static inline enum omnicode_scan_status
omni_parse_sentinels_toml_with_trace(const char *buf, size_t len,
                                     omnicode_sentinel_table_t *out,
                                     omnicode_sentinel_trace_t *trace_out) {
  size_t cursor = 0U;
  size_t line_no = 0U;
  omni_slice_t line;
  int sec = 0; /* 0=other, 1=tryte5, 2=bands, 3=sentinels */
  bool band_open = false;
  bool sent_open = false;
  bool bands_seen[OMNI_TRYTE5_BAND_COUNT] = {false, false, false, false};
  bool sents_seen[OMNI_TRYTE5_SENTINEL_COUNT] = {false};
  omnicode_sentinel_band_spec_t bcur = {0U, 0U, 0U, 0U};
  uint8_t bmask = 0U;
  omnicode_sentinel_spec_t scur;
  uint8_t smask = 0U;
  uint8_t shex = 0U;
  omnicode_sentinel_trace_t trace;
  omnicode_source_origin_t borig = omni_origin_empty((uint8_t)OMNI_FMT_TOML);
  omnicode_source_origin_t sorig = omni_origin_empty((uint8_t)OMNI_FMT_TOML);
  enum omnicode_scan_status vst;
  size_t i = 0U;

  if (!omni_validate_ascii_span(buf, len) || out == NULL) {
    return OMNI_SCAN_ERR_PARITY;
  }
  omni_sentinel_table_zero(out);
  omni_sentinel_trace_zero(&trace, (uint8_t)OMNI_FMT_TOML);
  trace.header_origin.zone = (uint8_t)OMNI_ZONE_TOML_SECTION;
  omni_set_sentinel_entry(&scur, 0U, 0U, "", "", 0U, false);

  while (omni_next_line(buf, len, &cursor, &line)) {
    omni_slice_t k;
    omni_slice_t v;
    omni_slice_t uq;
    line_no += 1U;
    trace.lines_scanned = (line_no > 65535U) ? 65535U : (uint16_t)line_no;
    line = omni_strip_toml_comment(line);
    if (line.len == 0U) {
      continue;
    }
    if (line.ptr[0] == '[' && line.ptr[line.len - 1U] == ']') {
      if (band_open) {
        if (bmask != 0x0FU || bcur.band >= OMNI_TRYTE5_BAND_COUNT ||
            bands_seen[bcur.band]) {
          return OMNI_SCAN_ERR_PARITY;
        }
        bands_seen[bcur.band] = true;
        out->bands[bcur.band] = bcur;
        trace.band_origins[bcur.band] = borig;
        band_open = false;
      }
      if (sent_open) {
        size_t slot = 0U;
        if (smask != 0x7FU || scur.byte_dec != shex ||
            scur.byte_dec < OMNI_TRYTE5_SENTINEL_MIN) {
          return OMNI_SCAN_ERR_PARITY;
        }
        slot = (size_t)(scur.byte_dec - OMNI_TRYTE5_SENTINEL_MIN);
        if (sents_seen[slot]) {
          return OMNI_SCAN_ERR_PARITY;
        }
        sents_seen[slot] = true;
        out->entries[slot] = scur;
        trace.entry_origins[slot] = sorig;
        sent_open = false;
      }
      if (omni_slice_eq(line, "[tryte5]")) {
        sec = 1;
        trace.header_origin = omni_origin_toml(line_no, line_no);
      } else if (omni_slice_eq(line, "[[bands]]")) {
        sec = 2;
        band_open = true;
        bmask = 0U;
        borig = omni_origin_toml(line_no, line_no);
      } else if (omni_slice_eq(line, "[[sentinels]]")) {
        sec = 3;
        sent_open = true;
        smask = 0U;
        shex = 0U;
        sorig = omni_origin_toml(line_no, line_no);
        omni_set_sentinel_entry(&scur, 0U, 0U, "", "", 0U, false);
      } else {
        sec = 0;
      }
      continue;
    }
    if (!omni_split_once_char(line, '=', &k, &v)) {
      continue;
    }
    k = omni_slice_trim(k);
    v = omni_slice_trim(v);
    if (sec == 1) {
      omni_origin_record_line(&trace.header_origin, line_no);
      if (omni_slice_eq(k, "trits_per_tryte") &&
          !omni_parse_u8_slice(v, &out->trits_per_tryte)) {
        return OMNI_SCAN_ERR_PARITY;
      } else if (omni_slice_eq(k, "radix_states") &&
                 !omni_parse_u16_slice(v, &out->radix_states)) {
        return OMNI_SCAN_ERR_PARITY;
      } else if (omni_slice_eq(k, "data_byte_min") &&
                 !omni_parse_u8_slice(v, &out->data_byte_min)) {
        return OMNI_SCAN_ERR_PARITY;
      } else if (omni_slice_eq(k, "data_byte_max") &&
                 !omni_parse_u8_slice(v, &out->data_byte_max)) {
        return OMNI_SCAN_ERR_PARITY;
      } else if (omni_slice_eq(k, "sentinel_byte_min") &&
                 !omni_parse_u8_slice(v, &out->sentinel_byte_min)) {
        return OMNI_SCAN_ERR_PARITY;
      } else if (omni_slice_eq(k, "sentinel_byte_max") &&
                 !omni_parse_u8_slice(v, &out->sentinel_byte_max)) {
        return OMNI_SCAN_ERR_PARITY;
      } else if (omni_slice_eq(k, "binary_bridge_trits_per_byte") &&
                 !omni_parse_u8_slice(v, &out->binary_bridge_trits)) {
        return OMNI_SCAN_ERR_PARITY;
      } else if (omni_slice_eq(k, "binary_bridge_states") &&
                 !omni_parse_u16_slice(v, &out->binary_bridge_states)) {
        return OMNI_SCAN_ERR_PARITY;
      }
    } else if (sec == 2) {
      omni_origin_record_line(&borig, line_no);
      if (omni_slice_eq(k, "id")) {
        if (!omni_unquote_toml(v, &uq) || !omni_parse_band_id(uq, &bcur.band)) {
          return OMNI_SCAN_ERR_BOUNDS;
        }
        bmask |= 0x01U;
      } else if (omni_slice_eq(k, "byte_min")) {
        if (!omni_parse_u8_slice(v, &bcur.byte_min)) {
          return OMNI_SCAN_ERR_PARITY;
        }
        bmask |= 0x02U;
      } else if (omni_slice_eq(k, "byte_max")) {
        if (!omni_parse_u8_slice(v, &bcur.byte_max)) {
          return OMNI_SCAN_ERR_PARITY;
        }
        bmask |= 0x04U;
      } else if (omni_slice_eq(k, "slot_count")) {
        if (!omni_parse_u8_slice(v, &bcur.slot_count)) {
          return OMNI_SCAN_ERR_PARITY;
        }
        bmask |= 0x08U;
      }
    } else if (sec == 3) {
      omni_origin_record_line(&sorig, line_no);
      if (omni_slice_eq(k, "byte_dec")) {
        if (!omni_parse_u8_slice(v, &scur.byte_dec)) {
          return OMNI_SCAN_ERR_PARITY;
        }
        smask |= 0x01U;
      } else if (omni_slice_eq(k, "byte_hex")) {
        if (!omni_unquote_toml(v, &uq) || !omni_parse_hex_u8_slice(uq, &shex)) {
          return OMNI_SCAN_ERR_PARITY;
        }
        smask |= 0x02U;
      } else if (omni_slice_eq(k, "band")) {
        if (!omni_unquote_toml(v, &uq) || !omni_parse_band_id(uq, &scur.band)) {
          return OMNI_SCAN_ERR_BOUNDS;
        }
        smask |= 0x04U;
      } else if (omni_slice_eq(k, "symbol")) {
        if (!omni_unquote_toml(v, &uq)) {
          return OMNI_SCAN_ERR_BOUNDS;
        }
        scur.symbol_len = omni_copy_slice_fixed(scur.symbol, 24U, uq);
        if (scur.symbol_len == 0U) {
          return OMNI_SCAN_ERR_BOUNDS;
        }
        smask |= 0x08U;
      } else if (omni_slice_eq(k, "c_macro")) {
        if (!omni_unquote_toml(v, &uq)) {
          return OMNI_SCAN_ERR_BOUNDS;
        }
        scur.c_macro_len = omni_copy_slice_fixed(scur.c_macro, 32U, uq);
        if (scur.c_macro_len == 0U) {
          return OMNI_SCAN_ERR_BOUNDS;
        }
        smask |= 0x10U;
      } else if (omni_slice_eq(k, "t4_state")) {
        if (!omni_unquote_toml(v, &uq) ||
            !omni_parse_t4_token(uq, &scur.t4_state)) {
          return OMNI_SCAN_ERR_BOUNDS;
        }
        smask |= 0x20U;
      } else if (omni_slice_eq(k, "recoverable")) {
        if (!omni_parse_bool_slice(v, &scur.recoverable)) {
          return OMNI_SCAN_ERR_PARITY;
        }
        smask |= 0x40U;
      }
    }
  }

  if (band_open) {
    if (bmask != 0x0FU || bcur.band >= OMNI_TRYTE5_BAND_COUNT ||
        bands_seen[bcur.band]) {
      return OMNI_SCAN_ERR_PARITY;
    }
    bands_seen[bcur.band] = true;
    out->bands[bcur.band] = bcur;
    trace.band_origins[bcur.band] = borig;
  }
  if (sent_open) {
    size_t slot = 0U;
    if (smask != 0x7FU || scur.byte_dec != shex ||
        scur.byte_dec < OMNI_TRYTE5_SENTINEL_MIN) {
      return OMNI_SCAN_ERR_PARITY;
    }
    slot = (size_t)(scur.byte_dec - OMNI_TRYTE5_SENTINEL_MIN);
    if (sents_seen[slot]) {
      return OMNI_SCAN_ERR_PARITY;
    }
    sents_seen[slot] = true;
    out->entries[slot] = scur;
    trace.entry_origins[slot] = sorig;
  }
  for (i = 0U; i < OMNI_TRYTE5_BAND_COUNT; ++i) {
    if (!bands_seen[i]) {
      return OMNI_SCAN_ERR_PARITY;
    }
  }
  for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {
    if (!sents_seen[i]) {
      return OMNI_SCAN_ERR_PARITY;
    }
  }
  vst = omni_validate_sentinel_table_c(out);
  if (vst == OMNI_SCAN_OK && trace_out != NULL) {
    *trace_out = trace;
  }
  return vst;
}

static inline enum omnicode_scan_status
omni_parse_sentinels_toml(const char *buf, size_t len,
                          omnicode_sentinel_table_t *out) {
  return omni_parse_sentinels_toml_with_trace(buf, len, out, NULL);
}

static inline enum omnicode_scan_status
omni_parse_sent_r22(omni_slice_t pair, omnicode_sentinel_table_t *out) {
  omni_slice_t k;
  omni_slice_t v;
  omni_slice_t lo;
  omni_slice_t hi;
  if (!omni_split_once_char(pair, ':', &k, &v)) {
    return OMNI_SCAN_OK;
  }
  k = omni_slice_trim(k);
  v = omni_slice_trim(v);
  if (omni_slice_eq(k, "trits_per_tryte") &&
      !omni_parse_u8_slice(v, &out->trits_per_tryte)) {
    return OMNI_SCAN_ERR_PARITY;
  } else if (omni_slice_eq(k, "radix_states") &&
             !omni_parse_u16_slice(v, &out->radix_states)) {
    return OMNI_SCAN_ERR_PARITY;
  } else if (omni_slice_eq(k, "binary_bridge_trits") &&
             !omni_parse_u8_slice(v, &out->binary_bridge_trits)) {
    return OMNI_SCAN_ERR_PARITY;
  } else if (omni_slice_eq(k, "binary_bridge_states") &&
             !omni_parse_u16_slice(v, &out->binary_bridge_states)) {
    return OMNI_SCAN_ERR_PARITY;
  } else if (omni_slice_eq(k, "data_byte_range")) {
    if (!omni_split_once_dots(v, &lo, &hi) ||
        !omni_parse_u8_slice(lo, &out->data_byte_min) ||
        !omni_parse_u8_slice(hi, &out->data_byte_max)) {
      return OMNI_SCAN_ERR_PARITY;
    }
  } else if (omni_slice_eq(k, "sentinel_byte_range")) {
    if (!omni_split_once_dots(v, &lo, &hi) ||
        !omni_parse_u8_slice(lo, &out->sentinel_byte_min) ||
        !omni_parse_u8_slice(hi, &out->sentinel_byte_max)) {
      return OMNI_SCAN_ERR_PARITY;
    }
  }
  return OMNI_SCAN_OK;
}

static inline enum omnicode_scan_status
omni_parse_sentinels_tablet_with_trace(const char *buf, size_t len,
                                       omnicode_sentinel_table_t *out,
                                       omnicode_sentinel_trace_t *trace_out) {
  size_t cursor = 0U;
  size_t line_no = 0U;
  omni_slice_t line;
  uint8_t next_block = 1U;
  uint8_t cur_block = 0U;
  uint8_t rmaj = 0U;
  uint8_t rmin = 0U;
  bool wx_safe = false;
  bool bands_seen[OMNI_TRYTE5_BAND_COUNT] = {false, false, false, false};
  bool sents_seen[OMNI_TRYTE5_SENTINEL_COUNT] = {false};
  omnicode_sentinel_trace_t trace;
  enum omnicode_scan_status vst;
  size_t i = 0U;

  if (!omni_validate_ascii_span(buf, len) || out == NULL) {
    return OMNI_SCAN_ERR_PARITY;
  }
  omni_sentinel_table_zero(out);
  omni_sentinel_trace_zero(&trace, (uint8_t)OMNI_FMT_TABLET);

  while (omni_next_line(buf, len, &cursor, &line)) {
    omni_slice_t inner;
    omni_slice_t gutter;
    bool is_body = false;
    enum omnicode_scan_status st;
    uint8_t bno = 0U;
    uint8_t tmaj = 0U;
    uint8_t tmin = 0U;

    line_no += 1U;
    trace.lines_scanned = (line_no > 65535U) ? 65535U : (uint16_t)line_no;
    if (line.len == 0U && cursor > len) {
      continue;
    }
    st = omni_validate_tablet_row(line, line_no, &inner, &gutter, &is_body);
    if (st != OMNI_SCAN_OK) {
      return st;
    }
    if (!is_body) {
      continue;
    }
    if (omni_parse_block_marker(inner, &bno)) {
      if (bno != next_block) {
        return OMNI_SCAN_ERR_WX_HALT;
      }
      cur_block = bno;
      next_block += 1U;
      rmaj = 0U;
      rmin = 0U;
      continue;
    }
    if (cur_block == 1U &&
        (omni_slice_contains(gutter, "wx_safe") ||
         omni_slice_contains(gutter, "pure_data") ||
         omni_slice_contains(inner, "wx_safe"))) {
      wx_safe = true;
    }
    if (omni_parse_room_marker(inner, &tmaj, &tmin)) {
      rmaj = tmaj;
      rmin = tmin;
      continue;
    }
    if (cur_block == 2U && rmaj == 2U && rmin == 2U) {
      omni_slice_t c[2];
      if (omni_split_pipes(inner, c, 2U)) {
        if (omni_parse_sent_r22(c[0], out) != OMNI_SCAN_OK ||
            omni_parse_sent_r22(c[1], out) != OMNI_SCAN_OK) {
          return OMNI_SCAN_ERR_PARITY;
        }
        if (trace.header_origin.line_start == 0U) {
          trace.header_origin = omni_origin_tablet(
              (uint8_t)OMNI_ZONE_TABLET_INNER, cur_block, rmaj, rmin, line_no);
        } else {
          omni_origin_record_line(&trace.header_origin, line_no);
        }
      }
    } else if (cur_block == 2U && rmaj == 2U && rmin == 3U) {
      omni_slice_t c[4];
      if (omni_split_pipes(inner, c, 4U)) {
        uint8_t b_id = 0U;
        omni_slice_t lo;
        omni_slice_t hi;
        uint8_t bmin = 0U;
        uint8_t bmax = 0U;
        uint8_t scnt = 0U;
        if (omni_slice_eq(c[0], "BAND")) {
          continue;
        }
        if (!omni_parse_band_id(c[0], &b_id) ||
            !omni_split_once_dots(c[1], &lo, &hi) ||
            !omni_parse_u8_slice(lo, &bmin) ||
            !omni_parse_u8_slice(hi, &bmax) ||
            !omni_parse_u8_slice(c[2], &scnt) || bands_seen[b_id]) {
          return OMNI_SCAN_ERR_PARITY;
        }
        bands_seen[b_id] = true;
        out->bands[b_id].band = b_id;
        out->bands[b_id].byte_min = bmin;
        out->bands[b_id].byte_max = bmax;
        out->bands[b_id].slot_count = scnt;
        trace.band_origins[b_id] = omni_origin_tablet(
            (uint8_t)OMNI_ZONE_TABLET_INNER, cur_block, rmaj, rmin, line_no);
      }
    } else if (cur_block == 3U && rmaj == 3U && rmin >= 1U && rmin <= 4U) {
      omni_slice_t c6[6];
      omni_slice_t c[5];
      bool has_row = omni_split_pipes(inner, c6, 6U);
      if (has_row) {
        size_t ci = 0U;
        for (ci = 0U; ci < 5U; ++ci) {
          c[ci] = c6[ci];
        }
      } else {
        has_row = omni_split_pipes(inner, c, 5U);
      }
      if (has_row) {
        uint8_t dec = 0U;
        uint8_t hex = 0U;
        uint8_t t4 = 0U;
        bool rec = false;
        omni_slice_t gtok;
        omnicode_sentinel_spec_t sp;
        size_t slot = 0U;
        if (omni_slice_eq(c[0], "DEC")) {
          continue;
        }
        if (!omni_parse_u8_slice(c[0], &dec) ||
            !omni_parse_hex_u8_slice(c[1], &hex) || dec != hex ||
            dec < OMNI_TRYTE5_SENTINEL_MIN ||
            !omni_extract_gutter_bracket(gutter, &gtok) ||
            !omni_parse_t4_token(gtok, &t4) ||
            !omni_parse_bool_slice(c[4], &rec)) {
          return OMNI_SCAN_ERR_PARITY;
        }
        slot = (size_t)(dec - OMNI_TRYTE5_SENTINEL_MIN);
        if (sents_seen[slot]) {
          return OMNI_SCAN_ERR_PARITY;
        }
        sents_seen[slot] = true;
        omni_set_sentinel_entry(&sp, dec, (uint8_t)(rmin - 1U), "", "", t4,
                                rec);
        sp.symbol_len = omni_copy_slice_fixed(sp.symbol, 24U, c[2]);
        sp.c_macro_len = omni_copy_slice_fixed(sp.c_macro, 32U, c[3]);
        if (sp.symbol_len == 0U || sp.c_macro_len == 0U) {
          return OMNI_SCAN_ERR_BOUNDS;
        }
        out->entries[slot] = sp;
        trace.entry_origins[slot] =
            omni_origin_tablet((uint8_t)OMNI_ZONE_TABLET_INNER_GUTTER,
                               cur_block, rmaj, rmin, line_no);
      }
    }
  }

  if (next_block <= 5U || !wx_safe) {
    return OMNI_SCAN_ERR_WX_HALT;
  }
  for (i = 0U; i < OMNI_TRYTE5_BAND_COUNT; ++i) {
    if (!bands_seen[i]) {
      return OMNI_SCAN_ERR_PARITY;
    }
  }
  for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {
    if (!sents_seen[i]) {
      return OMNI_SCAN_ERR_PARITY;
    }
  }
  vst = omni_validate_sentinel_table_c(out);
  if (vst == OMNI_SCAN_OK && trace_out != NULL) {
    *trace_out = trace;
  }
  return vst;
}

static inline enum omnicode_scan_status
omni_parse_sentinels_tablet(const char *buf, size_t len,
                            omnicode_sentinel_table_t *out) {
  return omni_parse_sentinels_tablet_with_trace(buf, len, out, NULL);
}

static inline bool
omni_sentinel_tables_equal(const omnicode_sentinel_table_t *a,
                           const omnicode_sentinel_table_t *b) {
  size_t i = 0U;
  if (a->trits_per_tryte != b->trits_per_tryte ||
      a->radix_states != b->radix_states ||
      a->data_byte_min != b->data_byte_min ||
      a->data_byte_max != b->data_byte_max ||
      a->sentinel_byte_min != b->sentinel_byte_min ||
      a->sentinel_byte_max != b->sentinel_byte_max ||
      a->binary_bridge_trits != b->binary_bridge_trits ||
      a->binary_bridge_states != b->binary_bridge_states) {
    return false;
  }
  for (i = 0U; i < OMNI_TRYTE5_BAND_COUNT; ++i) {
    if (a->bands[i].band != b->bands[i].band ||
        a->bands[i].byte_min != b->bands[i].byte_min ||
        a->bands[i].byte_max != b->bands[i].byte_max ||
        a->bands[i].slot_count != b->bands[i].slot_count) {
      return false;
    }
  }
  for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {
    const omnicode_sentinel_spec_t *x = &a->entries[i];
    const omnicode_sentinel_spec_t *y = &b->entries[i];
    if (x->byte_dec != y->byte_dec || x->band != y->band ||
        x->t4_state != y->t4_state || x->recoverable != y->recoverable ||
        x->symbol_len != y->symbol_len || x->c_macro_len != y->c_macro_len ||
        !omni_fixed_bytes_equal(x->symbol, y->symbol, 24U) ||
        !omni_fixed_bytes_equal(x->c_macro, y->c_macro, 32U)) {
      return false;
    }
  }
  return true;
}

/*
================================================================================
BLOCK 4: AUDIT PROCEDURES BLOCK
( Compile-Time Tryte5 Sentinels Reader Bounds Assertion )
================================================================================
*/

OMNI_STATIC_ASSERT(
    OMNI_TRYTE5_SENTINEL_COUNT == 13U && OMNI_TRYTE5_BAND_COUNT == 4U,
    sentinels_reader_slot_bounds,
    "Sentinels reader expects 13 Tryte5 sentinels across 4 bands");

/*
================================================================================
BLOCK 5: CLOSING BLOCK
( Polyglot Guard Closure & Sentinels Reader Identity Seal )
================================================================================
*/

#define OMNI_SENTINELS_READER_HEADER_ID                                        \
  "omnicode.track0.bedrock.sentinels.reader.h"

#ifdef __cplusplus
}
#endif

#endif /* OMNICODE_TRACK0_BEDROCK_SENTINELS_READER_H */
