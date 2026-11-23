/*
================================================================================
BLOCK 1: METADATA BLOCK
( Freestanding Polyglot C/C++ Dual .toml & .tablet Registers Reader )
================================================================================
@project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
@file          include/bedrock/registers/reader.h
@id            omnicode.track0.bedrock.registers.reader.h
@layer         Track 0 Layer 1 - Polyglot C/C++ Dual Registers Parser
@archetype     bedrock_header | zero_heap_dual_reader
@version       0.1.3-dev
@coordinate    13% of Cycle 0 toward 1.0.0
@interface_rev Rev 5
@created       2026-11-21
@updated       2026-11-21
@author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
@repository    https://github.com/Novaking34/OmniCode_Framework
@system        OmniCode Track 0 Silicon ABI (`omnicode_regbank_t` -13..0..+13)
@role          Parse Both registers.toml & registers.tablet Into C Structs
@maturity      Leg 0 Pass 1 Polyglot C/C++ Registers Reader (ALLOC_ZERO_HEAP)
@chassis       zero-deps | C99/C11/C17/C23 + C++20/C++23 Freestanding
@seams         mirrors: bedrock/registers/reader.rs | deps: include/bedrock/scan.h
@invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
               2. Zero <stdio.h>, <stdlib.h>, or <string.h>; ALLOC_ZERO_HEAP.
               3. Verifies 208B RegBank bounds and 13/13 tribble negation.
================================================================================
*/

#ifndef OMNICODE_TRACK0_BEDROCK_REGISTERS_READER_H
#define OMNICODE_TRACK0_BEDROCK_REGISTERS_READER_H

/*
================================================================================
BLOCK 2: OPENING BLOCK
( Scanner Primitives, Registers ABI & Read-Provenance Trace Struct )
================================================================================
*/

#include "bedrock/scan.h"
#include "bedrock/registers/registers.h"

#ifdef __cplusplus
extern "C" {
#endif

struct omnicode_reg_trace {
    uint8_t format;
    uint16_t lines_scanned;
    omnicode_source_origin_t header_origin;
    omnicode_source_origin_t plane_origins[OMNI_REG_PLANE_COUNT];
    omnicode_source_origin_t entry_origins[OMNI_REG_SLOTS_TOTAL];
};
typedef struct omnicode_reg_trace omnicode_reg_trace_t;

static inline void omni_reg_trace_zero(omnicode_reg_trace_t *t, uint8_t fmt) {
    size_t i = 0U;
    t->format = fmt;
    t->lines_scanned = 0U;
    t->header_origin = omni_origin_empty(fmt);
    for (i = 0U; i < OMNI_REG_PLANE_COUNT; ++i) {
        t->plane_origins[i] = omni_origin_empty(fmt);
    }
    for (i = 0U; i < OMNI_REG_SLOTS_TOTAL; ++i) {
        t->entry_origins[i] = omni_origin_empty(fmt);
    }
}

/*
================================================================================
BLOCK 3: BODY BLOCK
( Register Plane/Tribble Decoders, Dual Readers & Bitwise Comparator )
================================================================================
*/

/* -----------------------------------------------------------------------------
 * Sub-Assembly 3.1: Register Plane Identifier & Signed Tribble Decoders
 * -------------------------------------------------------------------------- */

static inline bool omni_parse_plane_id(omni_slice_t s, uint8_t *out) {
    s = omni_slice_trim(s);
    if (omni_slice_eq(s, "center_equilibrium")) {
        *out = (uint8_t)OMNI_PLANE_CENTER_EQUILIBRIUM;
        return true;
    }
    if (omni_slice_eq(s, "exec_positive")) {
        *out = (uint8_t)OMNI_PLANE_EXEC_POSITIVE;
        return true;
    }
    if (omni_slice_eq(s, "csr_negative")) {
        *out = (uint8_t)OMNI_PLANE_CSR_NEGATIVE;
        return true;
    }
    if (omni_slice_eq(s, "ext_reserved")) {
        *out = (uint8_t)OMNI_PLANE_EXT_RESERVED;
        return true;
    }
    return false;
}

static inline bool omni_parse_tribble_slice(omni_slice_t s, char out[4]) {
    size_t i = 0U;
    s = omni_slice_trim(s);
    if (s.len != 3U) {
        return false;
    }
    for (i = 0U; i < 3U; ++i) {
        if (s.ptr[i] != '-' && s.ptr[i] != '0' && s.ptr[i] != '+') {
            return false;
        }
        out[i] = s.ptr[i];
    }
    out[3] = '\0';
    return true;
}

/* -----------------------------------------------------------------------------
 * Sub-Assembly 3.2: Register Table Invariant Checker & Dual Readers
 * -------------------------------------------------------------------------- */

static inline enum omnicode_scan_status omni_validate_reg_table_c(
    const omnicode_reg_table_t *t
) {
    size_t i = 0U;
    int8_t k = 0;
    if (t->address_min != OMNI_REG_ADDR_MIN || t->address_max != OMNI_REG_ADDR_MAX ||
        t->slots_total != OMNI_REG_SLOTS_TOTAL || t->stored_slots != OMNI_REG_STORED_SLOTS ||
        t->word_bytes != OMNI_REG_WORD_BYTES ||
        t->regbank_size_bytes != OMNI_REGBANK_SIZE_BYTES) {
        return OMNI_SCAN_ERR_PARITY;
    }
    for (i = 0U; i < OMNI_REG_PLANE_COUNT; ++i) {
        if (t->planes[i].plane != (uint8_t)i ||
            t->planes[i].index_min > t->planes[i].index_max) {
            return OMNI_SCAN_ERR_PARITY;
        }
    }
    if (t->entries[0].index != 0 || t->entries[0].storage_offset_bytes != -1) {
        return OMNI_SCAN_ERR_PARITY;
    }
    for (k = 1; k <= 13; ++k) {
        const omnicode_reg_spec_t *pos = &t->entries[(size_t)k];
        const omnicode_reg_spec_t *neg = &t->entries[(size_t)(13 + k)];
        char flip[4];
        if (pos->index != k || neg->index != -k ||
            pos->storage_offset_bytes != omni_reg_storage_offset(k) ||
            neg->storage_offset_bytes != omni_reg_storage_offset((int8_t)(-k))) {
            return OMNI_SCAN_ERR_PARITY;
        }
        omni_tribble_negate(pos->tribble, flip);
        if (flip[0] != neg->tribble[0] || flip[1] != neg->tribble[1] ||
            flip[2] != neg->tribble[2]) {
            return OMNI_SCAN_ERR_PARITY;
        }
    }
    for (i = 0U; i < OMNI_REG_SLOTS_TOTAL; ++i) {
        if (t->entries[i].code_len == 0U || t->entries[i].name_len == 0U ||
            t->entries[i].group_len == 0U) {
            return OMNI_SCAN_ERR_PARITY;
        }
    }
    return OMNI_SCAN_OK;
}

static inline enum omnicode_scan_status omni_parse_registers_toml_with_trace(
    const char *buf,
    size_t len,
    omnicode_reg_table_t *out,
    omnicode_reg_trace_t *trace_out
) {
    size_t cursor = 0U;
    size_t line_no = 0U;
    omni_slice_t line;
    int sec = 0; /* 0=other, 1=layout, 2=planes, 3=registers */
    bool plane_open = false;
    bool reg_open = false;
    bool planes_seen[OMNI_REG_PLANE_COUNT] = {false, false, false, false};
    bool regs_seen[OMNI_REG_SLOTS_TOTAL] = {false};
    omnicode_plane_spec_t pcur = {0U, 0, 0, 0};
    uint8_t pmask = 0U;
    omnicode_reg_spec_t rcur;
    uint16_t rmask = 0U;
    omnicode_reg_trace_t trace;
    omnicode_source_origin_t porig = omni_origin_empty((uint8_t)OMNI_FMT_TOML);
    omnicode_source_origin_t rorig = omni_origin_empty((uint8_t)OMNI_FMT_TOML);
    enum omnicode_scan_status vst;
    size_t i = 0U;

    if (!omni_validate_ascii_span(buf, len) || out == NULL) {
        return OMNI_SCAN_ERR_PARITY;
    }
    omni_reg_table_zero(out);
    omni_reg_trace_zero(&trace, (uint8_t)OMNI_FMT_TOML);
    trace.header_origin.zone = (uint8_t)OMNI_ZONE_TOML_SECTION;
    omni_set_reg_entry(&rcur, 0, "000", "", "", 0U, "", -1, "", "", "");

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
            if (plane_open) {
                if (pmask != 0x0FU || pcur.plane >= OMNI_REG_PLANE_COUNT ||
                    planes_seen[pcur.plane]) {
                    return OMNI_SCAN_ERR_PARITY;
                }
                planes_seen[pcur.plane] = true;
                out->planes[pcur.plane] = pcur;
                trace.plane_origins[pcur.plane] = porig;
                plane_open = false;
            }
            if (reg_open) {
                int slot = omni_reg_canonical_slot(rcur.index);
                if (rmask != 0x3FFU || slot < 0 || regs_seen[(size_t)slot]) {
                    return OMNI_SCAN_ERR_PARITY;
                }
                regs_seen[(size_t)slot] = true;
                out->entries[(size_t)slot] = rcur;
                trace.entry_origins[(size_t)slot] = rorig;
                reg_open = false;
            }
            if (omni_slice_eq(line, "[layout]")) {
                sec = 1;
                trace.header_origin = omni_origin_toml(line_no, line_no);
            } else if (omni_slice_eq(line, "[[planes]]")) {
                sec = 2;
                plane_open = true;
                pmask = 0U;
                porig = omni_origin_toml(line_no, line_no);
            } else if (omni_slice_eq(line, "[[registers]]")) {
                sec = 3;
                reg_open = true;
                rmask = 0U;
                rorig = omni_origin_toml(line_no, line_no);
                omni_set_reg_entry(&rcur, 0, "000", "", "", 0U, "", -1, "", "", "");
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
            if (omni_slice_eq(k, "register_address_min") &&
                !omni_parse_i8_slice(v, &out->address_min)) {
                return OMNI_SCAN_ERR_PARITY;
            } else if (omni_slice_eq(k, "register_address_max") &&
                       !omni_parse_i8_slice(v, &out->address_max)) {
                return OMNI_SCAN_ERR_PARITY;
            } else if (omni_slice_eq(k, "register_slots_total") &&
                       !omni_parse_u8_slice(v, &out->slots_total)) {
                return OMNI_SCAN_ERR_PARITY;
            } else if (omni_slice_eq(k, "stored_slots") &&
                       !omni_parse_u8_slice(v, &out->stored_slots)) {
                return OMNI_SCAN_ERR_PARITY;
            } else if (omni_slice_eq(k, "word_bytes") &&
                       !omni_parse_u8_slice(v, &out->word_bytes)) {
                return OMNI_SCAN_ERR_PARITY;
            } else if (omni_slice_eq(k, "regbank_size_bytes") &&
                       !omni_parse_u16_slice(v, &out->regbank_size_bytes)) {
                return OMNI_SCAN_ERR_PARITY;
            }
        } else if (sec == 2) {
            omni_origin_record_line(&porig, line_no);
            if (omni_slice_eq(k, "id")) {
                if (!omni_unquote_toml(v, &uq) || !omni_parse_plane_id(uq, &pcur.plane)) {
                    return OMNI_SCAN_ERR_BOUNDS;
                }
                pmask |= 0x01U;
            } else if (omni_slice_eq(k, "polarity")) {
                if (!omni_parse_i8_slice(v, &pcur.polarity)) {
                    return OMNI_SCAN_ERR_PARITY;
                }
                pmask |= 0x02U;
            } else if (omni_slice_eq(k, "index_min")) {
                if (!omni_parse_i8_slice(v, &pcur.index_min)) {
                    return OMNI_SCAN_ERR_PARITY;
                }
                pmask |= 0x04U;
            } else if (omni_slice_eq(k, "index_max")) {
                if (!omni_parse_i8_slice(v, &pcur.index_max)) {
                    return OMNI_SCAN_ERR_PARITY;
                }
                pmask |= 0x08U;
            }
        } else if (sec == 3) {
            omni_origin_record_line(&rorig, line_no);
            if (omni_slice_eq(k, "index")) {
                if (!omni_parse_i8_slice(v, &rcur.index)) {
                    return OMNI_SCAN_ERR_PARITY;
                }
                rmask |= 0x001U;
            } else if (omni_slice_eq(k, "tribble")) {
                if (!omni_unquote_toml(v, &uq) || !omni_parse_tribble_slice(uq, rcur.tribble)) {
                    return OMNI_SCAN_ERR_PARITY;
                }
                rmask |= 0x002U;
            } else if (omni_slice_eq(k, "code")) {
                if (!omni_unquote_toml(v, &uq)) {
                    return OMNI_SCAN_ERR_BOUNDS;
                }
                rcur.code_len = omni_copy_slice_fixed(rcur.code, 8U, uq);
                if (rcur.code_len == 0U) {
                    return OMNI_SCAN_ERR_BOUNDS;
                }
                rmask |= 0x004U;
            } else if (omni_slice_eq(k, "name")) {
                if (!omni_unquote_toml(v, &uq)) {
                    return OMNI_SCAN_ERR_BOUNDS;
                }
                rcur.name_len = omni_copy_slice_fixed(rcur.name, 16U, uq);
                if (rcur.name_len == 0U) {
                    return OMNI_SCAN_ERR_BOUNDS;
                }
                rmask |= 0x008U;
            } else if (omni_slice_eq(k, "plane")) {
                if (!omni_unquote_toml(v, &uq) || !omni_parse_plane_id(uq, &rcur.plane)) {
                    return OMNI_SCAN_ERR_BOUNDS;
                }
                rmask |= 0x010U;
            } else if (omni_slice_eq(k, "group")) {
                if (!omni_unquote_toml(v, &uq)) {
                    return OMNI_SCAN_ERR_BOUNDS;
                }
                rcur.group_len = omni_copy_slice_fixed(rcur.group, 16U, uq);
                if (rcur.group_len == 0U) {
                    return OMNI_SCAN_ERR_BOUNDS;
                }
                rmask |= 0x020U;
            } else if (omni_slice_eq(k, "storage_offset_bytes")) {
                if (!omni_parse_i16_slice(v, &rcur.storage_offset_bytes)) {
                    return OMNI_SCAN_ERR_PARITY;
                }
                rmask |= 0x040U;
            } else if (omni_slice_eq(k, "x86_64")) {
                if (!omni_unquote_toml(v, &uq)) {
                    return OMNI_SCAN_ERR_BOUNDS;
                }
                rcur.x86_64_len = omni_copy_slice_fixed(rcur.x86_64, 16U, uq);
                if (rcur.x86_64_len == 0U) {
                    return OMNI_SCAN_ERR_BOUNDS;
                }
                rmask |= 0x080U;
            } else if (omni_slice_eq(k, "arm64")) {
                if (!omni_unquote_toml(v, &uq)) {
                    return OMNI_SCAN_ERR_BOUNDS;
                }
                rcur.arm64_len = omni_copy_slice_fixed(rcur.arm64, 16U, uq);
                if (rcur.arm64_len == 0U) {
                    return OMNI_SCAN_ERR_BOUNDS;
                }
                rmask |= 0x100U;
            } else if (omni_slice_eq(k, "riscv64")) {
                if (!omni_unquote_toml(v, &uq)) {
                    return OMNI_SCAN_ERR_BOUNDS;
                }
                rcur.riscv64_len = omni_copy_slice_fixed(rcur.riscv64, 16U, uq);
                if (rcur.riscv64_len == 0U) {
                    return OMNI_SCAN_ERR_BOUNDS;
                }
                rmask |= 0x200U;
            }
        }
    }

    if (plane_open) {
        if (pmask != 0x0FU || pcur.plane >= OMNI_REG_PLANE_COUNT || planes_seen[pcur.plane]) {
            return OMNI_SCAN_ERR_PARITY;
        }
        planes_seen[pcur.plane] = true;
        out->planes[pcur.plane] = pcur;
        trace.plane_origins[pcur.plane] = porig;
    }
    if (reg_open) {
        int slot = omni_reg_canonical_slot(rcur.index);
        if (rmask != 0x3FFU || slot < 0 || regs_seen[(size_t)slot]) {
            return OMNI_SCAN_ERR_PARITY;
        }
        regs_seen[(size_t)slot] = true;
        out->entries[(size_t)slot] = rcur;
        trace.entry_origins[(size_t)slot] = rorig;
    }
    for (i = 0U; i < OMNI_REG_PLANE_COUNT; ++i) {
        if (!planes_seen[i]) {
            return OMNI_SCAN_ERR_PARITY;
        }
    }
    for (i = 0U; i < OMNI_REG_SLOTS_TOTAL; ++i) {
        if (!regs_seen[i]) {
            return OMNI_SCAN_ERR_PARITY;
        }
    }
    vst = omni_validate_reg_table_c(out);
    if (vst == OMNI_SCAN_OK && trace_out != NULL) {
        *trace_out = trace;
    }
    return vst;
}

static inline enum omnicode_scan_status omni_parse_registers_toml(
    const char *buf,
    size_t len,
    omnicode_reg_table_t *out
) {
    return omni_parse_registers_toml_with_trace(buf, len, out, NULL);
}

static inline enum omnicode_scan_status omni_parse_reg_r22(
    omni_slice_t pair,
    omni_slice_t gutter,
    omnicode_reg_table_t *out
) {
    omni_slice_t k;
    omni_slice_t v;
    int sz_pos = omni_slice_find_str(gutter, "size:");
    if (sz_pos >= 0) {
        omni_slice_t gs;
        gs.ptr = gutter.ptr + (size_t)sz_pos + 5U;
        gs.len = gutter.len - (size_t)sz_pos - 5U;
        if (!omni_parse_u16_slice(omni_leading_token(gs), &out->regbank_size_bytes)) {
            return OMNI_SCAN_ERR_PARITY;
        }
    }
    if (!omni_split_once_char(pair, ':', &k, &v)) {
        return OMNI_SCAN_OK;
    }
    k = omni_slice_trim(k);
    v = omni_slice_trim(v);
    if (omni_slice_eq(k, "register_address")) {
        omni_slice_t lo;
        omni_slice_t hi;
        if (!omni_split_once_dots(v, &lo, &hi) || !omni_parse_i8_slice(lo, &out->address_min) ||
            !omni_parse_i8_slice(hi, &out->address_max)) {
            return OMNI_SCAN_ERR_PARITY;
        }
    } else if (omni_slice_eq(k, "total_slots")) {
        if (!omni_parse_u8_slice(omni_leading_token(v), &out->slots_total)) {
            return OMNI_SCAN_ERR_PARITY;
        }
    } else if (omni_slice_eq(k, "stored_slots")) {
        if (!omni_parse_u8_slice(omni_leading_token(v), &out->stored_slots)) {
            return OMNI_SCAN_ERR_PARITY;
        }
    } else if (omni_slice_eq(k, "word_width")) {
        int lp = omni_slice_find_char(v, '(');
        if (lp >= 0) {
            omni_slice_t tail;
            int bp = -1;
            tail.ptr = v.ptr + (size_t)lp + 1U;
            tail.len = v.len - (size_t)lp - 1U;
            bp = omni_slice_find_char(tail, 'B');
            if (bp > 0) {
                tail.len = (size_t)bp;
                if (!omni_parse_u8_slice(tail, &out->word_bytes)) {
                    return OMNI_SCAN_ERR_PARITY;
                }
            }
        }
    }
    return OMNI_SCAN_OK;
}

static inline bool omni_split_code_group(
    omni_slice_t tag,
    omni_slice_t *code,
    omni_slice_t *grp
) {
    size_t i = 0U;
    tag = omni_slice_trim(tag);
    while (i < tag.len && !omni_is_space(tag.ptr[i])) {
        i += 1U;
    }
    if (i == 0U || i >= tag.len) {
        return false;
    }
    code->ptr = tag.ptr;
    code->len = i;
    grp->ptr = tag.ptr + i;
    grp->len = tag.len - i;
    *grp = omni_slice_trim(*grp);
    return grp->len > 0U;
}

static inline enum omnicode_scan_status omni_parse_registers_tablet_with_trace(
    const char *buf,
    size_t len,
    omnicode_reg_table_t *out,
    omnicode_reg_trace_t *trace_out
) {
    size_t cursor = 0U;
    size_t line_no = 0U;
    omni_slice_t line;
    uint8_t next_block = 1U;
    uint8_t cur_block = 0U;
    uint8_t rmaj = 0U;
    uint8_t rmin = 0U;
    bool wx_safe = false;
    bool planes_seen[OMNI_REG_PLANE_COUNT] = {false, false, false, false};
    bool regs_seen[OMNI_REG_SLOTS_TOTAL] = {false};
    omnicode_reg_trace_t trace;
    enum omnicode_scan_status vst;
    size_t i = 0U;

    if (!omni_validate_ascii_span(buf, len) || out == NULL) {
        return OMNI_SCAN_ERR_PARITY;
    }
    omni_reg_table_zero(out);
    omni_reg_trace_zero(&trace, (uint8_t)OMNI_FMT_TABLET);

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
                if (omni_parse_reg_r22(c[0], gutter, out) != OMNI_SCAN_OK ||
                    omni_parse_reg_r22(c[1], gutter, out) != OMNI_SCAN_OK) {
                    return OMNI_SCAN_ERR_PARITY;
                }
                if (trace.header_origin.line_start == 0U) {
                    trace.header_origin = omni_origin_tablet(
                        (uint8_t)OMNI_ZONE_TABLET_INNER_GUTTER, cur_block, rmaj, rmin, line_no
                    );
                } else {
                    omni_origin_record_line(&trace.header_origin, line_no);
                }
            }
        } else if (cur_block == 2U && rmaj == 2U && rmin == 3U) {
            omni_slice_t c[5];
            if (omni_split_pipes(inner, c, 5U)) {
                uint8_t pid = 0U;
                int8_t pol = 0;
                int8_t imin = 0;
                int8_t imax = 0;
                omni_slice_t lo;
                omni_slice_t hi;
                if (omni_slice_eq(c[0], "PLANE")) {
                    continue;
                }
                if (!omni_parse_plane_id(c[0], &pid) || !omni_parse_i8_slice(c[1], &pol) ||
                    !omni_split_once_dots(c[2], &lo, &hi) || !omni_parse_i8_slice(lo, &imin) ||
                    !omni_parse_i8_slice(hi, &imax) || planes_seen[pid]) {
                    return OMNI_SCAN_ERR_PARITY;
                }
                planes_seen[pid] = true;
                out->planes[pid].plane = pid;
                out->planes[pid].polarity = pol;
                out->planes[pid].index_min = imin;
                out->planes[pid].index_max = imax;
                trace.plane_origins[pid] = omni_origin_tablet(
                    (uint8_t)OMNI_ZONE_TABLET_INNER, cur_block, rmaj, rmin, line_no
                );
            }
        } else if (cur_block == 3U && rmaj == 3U && rmin >= 1U && rmin <= 4U) {
            omni_slice_t c8[8];
            omni_slice_t c[7];
            bool has_row = omni_split_pipes(inner, c8, 8U);
            if (has_row) {
                size_t ci = 0U;
                for (ci = 0U; ci < 7U; ++ci) {
                    c[ci] = c8[ci];
                }
            } else {
                has_row = omni_split_pipes(inner, c, 7U);
            }
            if (has_row) {
                int8_t ridx = 0;
                int16_t off = 0;
                int slot = -1;
                omni_slice_t gtag;
                omni_slice_t code_sl;
                omni_slice_t grp_sl;
                omnicode_reg_spec_t rs;
                if (omni_slice_eq(c[0], "IDX")) {
                    continue;
                }
                if (!omni_parse_i8_slice(c[0], &ridx) ||
                    !omni_parse_tribble_slice(c[1], rs.tribble) ||
                    !omni_parse_i16_slice(c[3], &off) ||
                    !omni_extract_gutter_bracket(gutter, &gtag) ||
                    !omni_split_code_group(gtag, &code_sl, &grp_sl)) {
                    return OMNI_SCAN_ERR_PARITY;
                }
                slot = omni_reg_canonical_slot(ridx);
                if (slot < 0 || regs_seen[(size_t)slot]) {
                    return OMNI_SCAN_ERR_PARITY;
                }
                regs_seen[(size_t)slot] = true;
                rs.index = ridx;
                rs.plane = (uint8_t)(rmin - 1U);
                rs.storage_offset_bytes = off;
                rs.code_len = omni_copy_slice_fixed(rs.code, 8U, code_sl);
                rs.name_len = omni_copy_slice_fixed(rs.name, 16U, c[2]);
                rs.group_len = omni_copy_slice_fixed(rs.group, 16U, grp_sl);
                rs.x86_64_len = omni_copy_slice_fixed(rs.x86_64, 16U, c[4]);
                rs.arm64_len = omni_copy_slice_fixed(rs.arm64, 16U, c[5]);
                rs.riscv64_len = omni_copy_slice_fixed(rs.riscv64, 16U, c[6]);
                if (rs.code_len == 0U || rs.name_len == 0U || rs.group_len == 0U ||
                    rs.x86_64_len == 0U || rs.arm64_len == 0U || rs.riscv64_len == 0U) {
                    return OMNI_SCAN_ERR_BOUNDS;
                }
                out->entries[(size_t)slot] = rs;
                trace.entry_origins[(size_t)slot] = omni_origin_tablet(
                    (uint8_t)OMNI_ZONE_TABLET_INNER_GUTTER, cur_block, rmaj, rmin, line_no
                );
            }
        }
    }

    if (next_block <= 5U || !wx_safe) {
        return OMNI_SCAN_ERR_WX_HALT;
    }
    for (i = 0U; i < OMNI_REG_PLANE_COUNT; ++i) {
        if (!planes_seen[i]) {
            return OMNI_SCAN_ERR_PARITY;
        }
    }
    for (i = 0U; i < OMNI_REG_SLOTS_TOTAL; ++i) {
        if (!regs_seen[i]) {
            return OMNI_SCAN_ERR_PARITY;
        }
    }
    vst = omni_validate_reg_table_c(out);
    if (vst == OMNI_SCAN_OK && trace_out != NULL) {
        *trace_out = trace;
    }
    return vst;
}

static inline enum omnicode_scan_status omni_parse_registers_tablet(
    const char *buf,
    size_t len,
    omnicode_reg_table_t *out
) {
    return omni_parse_registers_tablet_with_trace(buf, len, out, NULL);
}

static inline bool omni_reg_tables_equal(
    const omnicode_reg_table_t *a,
    const omnicode_reg_table_t *b
) {
    size_t i = 0U;
    if (a->address_min != b->address_min || a->address_max != b->address_max ||
        a->slots_total != b->slots_total || a->stored_slots != b->stored_slots ||
        a->word_bytes != b->word_bytes || a->regbank_size_bytes != b->regbank_size_bytes) {
        return false;
    }
    for (i = 0U; i < OMNI_REG_PLANE_COUNT; ++i) {
        if (a->planes[i].plane != b->planes[i].plane ||
            a->planes[i].polarity != b->planes[i].polarity ||
            a->planes[i].index_min != b->planes[i].index_min ||
            a->planes[i].index_max != b->planes[i].index_max) {
            return false;
        }
    }
    for (i = 0U; i < OMNI_REG_SLOTS_TOTAL; ++i) {
        const omnicode_reg_spec_t *x = &a->entries[i];
        const omnicode_reg_spec_t *y = &b->entries[i];
        if (x->index != y->index || x->plane != y->plane ||
            x->storage_offset_bytes != y->storage_offset_bytes ||
            !omni_fixed_bytes_equal(x->tribble, y->tribble, 3U) ||
            x->code_len != y->code_len || x->name_len != y->name_len ||
            x->group_len != y->group_len || x->x86_64_len != y->x86_64_len ||
            x->arm64_len != y->arm64_len || x->riscv64_len != y->riscv64_len ||
            !omni_fixed_bytes_equal(x->code, y->code, 8U) ||
            !omni_fixed_bytes_equal(x->name, y->name, 16U) ||
            !omni_fixed_bytes_equal(x->group, y->group, 16U) ||
            !omni_fixed_bytes_equal(x->x86_64, y->x86_64, 16U) ||
            !omni_fixed_bytes_equal(x->arm64, y->arm64, 16U) ||
            !omni_fixed_bytes_equal(x->riscv64, y->riscv64, 16U)) {
            return false;
        }
    }
    return true;
}

/*
================================================================================
BLOCK 4: AUDIT PROCEDURES BLOCK
( Compile-Time Register Table Slots & RegBank Bounds Assertion )
================================================================================
*/

OMNI_STATIC_ASSERT(
    OMNI_REG_SLOTS_TOTAL == 27U && OMNI_REGBANK_SIZE_BYTES == 208U,
    registers_reader_layout_match,
    "Registers reader expects 27 register slots and 208-byte RegBank"
);

/*
================================================================================
BLOCK 5: CLOSING BLOCK
( Polyglot Guard Closure & Registers Reader Identity Seal )
================================================================================
*/

#define OMNI_REGISTERS_READER_HEADER_ID "omnicode.track0.bedrock.registers.reader.h"

#ifdef __cplusplus
}
#endif

#endif /* OMNICODE_TRACK0_BEDROCK_REGISTERS_READER_H */
