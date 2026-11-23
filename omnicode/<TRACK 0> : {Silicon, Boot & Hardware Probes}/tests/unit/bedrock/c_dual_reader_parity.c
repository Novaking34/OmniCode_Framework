/*
================================================================================
BLOCK 1: METADATA BLOCK
( Polyglot C99..C23 & C++20..C++23 Dual-Reader Triangle Parity Harness )
================================================================================
@project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
@file          tests/unit/bedrock/c_dual_reader_parity.c
@id            omnicode.track0.tests.unit.bedrock.c_parity
@layer         Track 0 Layer 5 - C/C++ Cross-Standard Bedrock Verification
@archetype     verification | polyglot_c_cpp_parity_runner
@version       0.1.3-dev
@coordinate    13% of Cycle 0 toward 1.0.0
@interface_rev Rev 5
@created       2026-11-21
@updated       2026-11-21
@author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
@repository    https://github.com/Novaking34/OmniCode_Framework
@system        OmniCode Track 0 Silicon ABI (`omnicode_regbank_t` & Sentinels)
@role          Verify from_toml == from_tablet == compiled_bedrock in C & C++
@maturity      Leg 0 Pass 1 Polyglot Parity Test Binary (Zero malloc)
@chassis       zero-deps | C99/C11/C17/C23 + C++20/C++23 Fixed Stack Arrays
@invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
               2. Zero malloc/free; only stack buffers inside harness.
               3. Bedrock headers remain 100% free of stdio/stdlib/string.h.
================================================================================
*/

/*
================================================================================
BLOCK 2: OPENING BLOCK
( Bedrock Headers, Hosted File Buffer Loader & Static Diagnostics )
================================================================================
*/

#include "bedrock/tablet_reader.h"

#include <stdio.h>

#define OMNI_TEST_BUF_CAP 131072U

static bool join_path_fixed(
    char *dst,
    size_t cap,
    const char *base,
    const char *rel
) {
    size_t pos = 0U;
    size_t i = 0U;
    for (i = 0U; base[i] != '\0'; ++i) {
        if (pos + 2U >= cap) {
            return false;
        }
        dst[pos++] = base[i];
    }
    if (pos > 0U && dst[pos - 1U] != '/') {
        if (pos + 2U >= cap) {
            return false;
        }
        dst[pos++] = '/';
    }
    for (i = 0U; rel[i] != '\0'; ++i) {
        if (pos + 1U >= cap) {
            return false;
        }
        dst[pos++] = rel[i];
    }
    dst[pos] = '\0';
    return true;
}

static size_t read_file_stack(
    const char *base,
    const char *rel,
    char *buf,
    size_t cap
) {
    char path[1024];
    FILE *fp = NULL;
    size_t nread = 0U;
    if (!join_path_fixed(path, sizeof(path), base, rel)) {
        fprintf(stderr, "[ERR ] Path too long for %s/%s\n", base, rel);
        return 0U;
    }
    fp = fopen(path, "rb");
    if (fp == NULL) {
        fprintf(stderr, "[ERR ] Failed to open fixture: %s\n", path);
        return 0U;
    }
    nread = fread(buf, 1U, cap, fp);
    fclose(fp);
    if (nread == 0U || nread >= cap) {
        fprintf(stderr, "[ERR ] Fixture empty or overflows 128 KiB buffer cap: %s\n", path);
        return 0U;
    }
    buf[nread] = '\0';
    return nread;
}

/*
================================================================================
BLOCK 3: BODY BLOCK
( Four-Section Runtime Verification Across Live TOML, Tablet & Canonical ABI )
================================================================================
*/

static bool str_eq_c(const char *a, const char *b) {
    size_t i = 0U;
    if (a == NULL || b == NULL) {
        return false;
    }
    while (a[i] != '\0' && b[i] != '\0') {
        if (a[i] != b[i]) {
            return false;
        }
        i += 1U;
    }
    return a[i] == b[i];
}

static int verify_sentinels_triangle(const char *base, bool verbose) {
    static char toml_buf[OMNI_TEST_BUF_CAP];
    static char tab_buf[OMNI_TEST_BUF_CAP];
    size_t toml_len = read_file_stack(base, "data/abi/sentinels.toml", toml_buf, sizeof(toml_buf));
    size_t tab_len = read_file_stack(base, "data/abi/sentinels.tablet", tab_buf, sizeof(tab_buf));
    omnicode_sentinel_table_t from_toml;
    omnicode_sentinel_table_t from_tab;
    omnicode_sentinel_table_t compiled;
    omnicode_sentinel_trace_t toml_tr;
    omnicode_sentinel_trace_t tab_tr;
    size_t i = 0U;

    if (toml_len == 0U || tab_len == 0U) {
        return 1;
    }
    if (omni_parse_sentinels_toml_with_trace(toml_buf, toml_len, &from_toml, &toml_tr) !=
        OMNI_SCAN_OK) {
        fprintf(stderr, "[ERR ] omni_parse_sentinels_toml_with_trace failed\n");
        return 1;
    }
    if (omni_parse_sentinels_tablet_with_trace(tab_buf, tab_len, &from_tab, &tab_tr) !=
        OMNI_SCAN_OK) {
        fprintf(stderr, "[ERR ] omni_parse_sentinels_tablet_with_trace failed\n");
        return 1;
    }
    omni_sentinel_table_canonical(&compiled);

    if (!omni_sentinel_tables_equal(&from_toml, &compiled) ||
        !omni_sentinel_tables_equal(&from_tab, &compiled) ||
        !omni_sentinel_tables_equal(&from_toml, &from_tab)) {
        fprintf(stderr, "[ERR ] Sentinel triangle mismatch (toml/tablet/compiled)\n");
        return 1;
    }
    if (tab_tr.entry_origins[0].block != 3U || tab_tr.entry_origins[0].room_major != 3U ||
        tab_tr.entry_origins[0].room_minor != 1U || tab_tr.entry_origins[12].room_minor != 4U ||
        tab_tr.entry_origins[0].line_start == 0U || toml_tr.entry_origins[0].line_start == 0U) {
        fprintf(stderr, "[ERR ] Sentinel trace provenance mismatch\n");
        return 1;
    }
    for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {
        if (toml_tr.entry_origins[i].line_end < toml_tr.entry_origins[i].line_start) {
            fprintf(stderr, "[ERR ] Sentinel TOML span inverted\n");
            return 1;
        }
        if (i > 0U &&
            (tab_tr.entry_origins[i].line_start <= tab_tr.entry_origins[i - 1U].line_start ||
             toml_tr.entry_origins[i].line_start <= toml_tr.entry_origins[i - 1U].line_start)) {
            fprintf(stderr, "[ERR ] Sentinel trace line order not strictly increasing\n");
            return 1;
        }
    }
    if (verbose) {
        printf("[C/C++ TRACE] Sentinels: %s/data/abi/sentinels.{tablet,toml}\n", base);
        for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {
            const omnicode_sentinel_spec_t *sp = &from_tab.entries[i];
            const omnicode_source_origin_t *to = &tab_tr.entry_origins[i];
            const omnicode_source_origin_t *mo = &toml_tr.entry_origins[i];
            printf(
                "  %3u 0x%02X %-18s | tablet B%u/R%u.%u:L%u | toml L%u..L%u [OK]\n",
                (unsigned)sp->byte_dec,
                (unsigned)sp->byte_dec,
                sp->symbol,
                (unsigned)to->block,
                (unsigned)to->room_major,
                (unsigned)to->room_minor,
                (unsigned)to->line_start,
                (unsigned)mo->line_start,
                (unsigned)mo->line_end
            );
        }
    }
    return 0;
}

static int verify_registers_triangle(const char *base, bool verbose) {
    static char toml_buf[OMNI_TEST_BUF_CAP];
    static char tab_buf[OMNI_TEST_BUF_CAP];
    size_t toml_len = read_file_stack(base, "data/abi/registers.toml", toml_buf, sizeof(toml_buf));
    size_t tab_len = read_file_stack(base, "data/abi/registers.tablet", tab_buf, sizeof(tab_buf));
    omnicode_reg_table_t from_toml;
    omnicode_reg_table_t from_tab;
    omnicode_reg_table_t compiled;
    omnicode_reg_trace_t toml_tr;
    omnicode_reg_trace_t tab_tr;
    size_t i = 0U;

    if (toml_len == 0U || tab_len == 0U) {
        return 1;
    }
    if (omni_parse_registers_toml_with_trace(toml_buf, toml_len, &from_toml, &toml_tr) !=
        OMNI_SCAN_OK) {
        fprintf(stderr, "[ERR ] omni_parse_registers_toml_with_trace failed\n");
        return 1;
    }
    if (omni_parse_registers_tablet_with_trace(tab_buf, tab_len, &from_tab, &tab_tr) !=
        OMNI_SCAN_OK) {
        fprintf(stderr, "[ERR ] omni_parse_registers_tablet_with_trace failed\n");
        return 1;
    }
    omni_reg_table_canonical(&compiled);

    if (!omni_reg_tables_equal(&from_toml, &compiled) ||
        !omni_reg_tables_equal(&from_tab, &compiled) ||
        !omni_reg_tables_equal(&from_toml, &from_tab)) {
        fprintf(stderr, "[ERR ] Register triangle mismatch (toml/tablet/compiled)\n");
        return 1;
    }
    if (tab_tr.entry_origins[0].block != 3U || tab_tr.entry_origins[0].room_major != 3U ||
        tab_tr.entry_origins[0].room_minor != 1U || tab_tr.entry_origins[4].room_minor != 2U ||
        tab_tr.entry_origins[26].room_minor != 4U ||
        tab_tr.entry_origins[0].line_start == 0U || toml_tr.entry_origins[0].line_start == 0U) {
        fprintf(stderr, "[ERR ] Register trace provenance mismatch\n");
        return 1;
    }
    for (i = 0U; i < OMNI_REG_SLOTS_TOTAL; ++i) {
        if (toml_tr.entry_origins[i].line_end < toml_tr.entry_origins[i].line_start) {
            fprintf(stderr, "[ERR ] Register TOML span inverted\n");
            return 1;
        }
        if (i > 0U &&
            (tab_tr.entry_origins[i].line_start <= tab_tr.entry_origins[i - 1U].line_start ||
             toml_tr.entry_origins[i].line_start <= toml_tr.entry_origins[i - 1U].line_start)) {
            fprintf(stderr, "[ERR ] Register trace line order not strictly increasing\n");
            return 1;
        }
    }
    if (verbose) {
        printf("[C/C++ TRACE] Registers: %s/data/abi/registers.{tablet,toml}\n", base);
        for (i = 0U; i < OMNI_REG_SLOTS_TOTAL; ++i) {
            const omnicode_reg_spec_t *sp = &from_tab.entries[i];
            const omnicode_source_origin_t *to = &tab_tr.entry_origins[i];
            const omnicode_source_origin_t *mo = &toml_tr.entry_origins[i];
            printf(
                "  %+3d %s %-7s off=%3d %-10s | tablet B%u/R%u.%u:L%u | toml L%u..L%u [OK]\n",
                (int)sp->index,
                sp->tribble,
                sp->name,
                (int)sp->storage_offset_bytes,
                sp->x86_64,
                (unsigned)to->block,
                (unsigned)to->room_major,
                (unsigned)to->room_minor,
                (unsigned)to->line_start,
                (unsigned)mo->line_start,
                (unsigned)mo->line_end
            );
        }
    }
    return 0;
}

/*
================================================================================
BLOCK 4: AUDIT PROCEDURES BLOCK
( Runtime Fault-Inversion, Zero-Sink Z0 & RegBank Invariant Proofs )
================================================================================
*/

static int verify_fault_inversion_and_regbank(void) {
    omnicode_sentinel_table_t st;
    omnicode_regbank_t bank;
    uint64_t val = 999U;
    const char *shebang = "#!/bin/sh\n";
    const char *short_wall = "+=============================================+\n";

    if (omni_parse_sentinels_tablet(shebang, 10U, &st) != OMNI_SCAN_ERR_WX_HALT) {
        fprintf(stderr, "[ERR ] Fault inversion failed: W^X shebang not halted\n");
        return 1;
    }
    if (omni_parse_sentinels_tablet(short_wall, 47U, &st) != OMNI_SCAN_ERR_BOUNDS) {
        fprintf(stderr, "[ERR ] Fault inversion failed: short vault wall not bounded\n");
        return 1;
    }

    omni_regbank_init(&bank);
    if (!omni_regbank_write(&bank, OMNI_REG_DISCARD, 0x1234U) ||
        !omni_regbank_read(&bank, OMNI_REG_DISCARD, &val) || val != 0U) {
        fprintf(stderr, "[ERR ] Z0 zero-sink failed\n");
        return 1;
    }
    if (!omni_regbank_write(&bank, OMNI_REG_IT, 0xCAFEBABEU) ||
        !omni_regbank_read(&bank, OMNI_REG_IT, &val) || val != 0xCAFEBABEU) {
        fprintf(stderr, "[ERR ] RegBank IT (+4) read/write failed\n");
        return 1;
    }
    if (omni_regbank_read(&bank, (int8_t)-14, &val) ||
        omni_regbank_write(&bank, (int8_t)14, 1U)) {
        fprintf(stderr, "[ERR ] RegBank bounds rejection failed\n");
        return 1;
    }
    if (!omni_is_tryte5_data(242U) || omni_is_tryte5_data(243U) ||
        !omni_is_sentinel_byte(OMNI_SENTINEL_NULL)) {
        fprintf(stderr, "[ERR ] Tryte5 partition predicate failed\n");
        return 1;
    }
    if (!omni_scan_self_audit()) {
        fprintf(stderr, "[ERR ] omni_scan_self_audit failed\n");
        return 1;
    }
    return 0;
}

static int verify_one_schema_pair(
    const char *base,
    const char *toml_rel,
    const char *tab_rel,
    bool verbose
) {
    static char toml_buf[OMNI_TEST_BUF_CAP];
    static char tab_buf[OMNI_TEST_BUF_CAP];
    size_t toml_len = read_file_stack(base, toml_rel, toml_buf, sizeof(toml_buf));
    size_t tab_len = read_file_stack(base, tab_rel, tab_buf, sizeof(tab_buf));
    omnicode_data_identity_t id_toml;
    omnicode_data_identity_t id_tab;

    if (toml_len == 0U || tab_len == 0U) {
        return 1;
    }
    if (omni_parse_schema_identity_toml(toml_buf, toml_len, &id_toml) != OMNI_SCAN_OK) {
        fprintf(stderr, "[ERR ] TOML schema identity parse failed: %s\n", toml_rel);
        return 1;
    }
    if (omni_parse_schema_identity_tablet(tab_buf, tab_len, &id_tab) != OMNI_SCAN_OK) {
        fprintf(stderr, "[ERR ] Tablet schema identity parse failed: %s\n", tab_rel);
        return 1;
    }
    if (!omni_data_identities_equal(&id_toml, &id_tab)) {
        fprintf(stderr, "[ERR ] Schema identity mismatch: %s vs %s\n", toml_rel, tab_rel);
        return 1;
    }
    if (verbose) {
        printf(
            "[C/C++ SCHEMA] %-42s layer=%-13s ver=%s [OK]\n",
            id_toml.id,
            id_toml.layer,
            id_toml.version
        );
    }
    return 0;
}

static int verify_schema_identity_pairs(const char *base, bool verbose) {
    if (verify_one_schema_pair(base, "data/abi/sentinels.toml",
                               "data/abi/sentinels.tablet", verbose) != 0 ||
        verify_one_schema_pair(base, "data/abi/registers.toml",
                               "data/abi/registers.tablet", verbose) != 0 ||
        verify_one_schema_pair(base, "data/profiles/elasticity_tiers.toml",
                               "data/profiles/elasticity_tiers.tablet", verbose) != 0 ||
        verify_one_schema_pair(base, "data/profiles/host_inspiron_16_5640.toml",
                               "data/profiles/host_inspiron_16_5640.tablet", verbose) != 0) {
        return 1;
    }
    return 0;
}

/*
================================================================================
BLOCK 5: CLOSING BLOCK
( Hosted Test Entrypoint & Verdict Printout )
================================================================================
*/

int main(int argc, char **argv) {
    const char *base = ".";
    bool verbose = false;
    int i = 0;
    for (i = 1; i < argc; ++i) {
        if (str_eq_c(argv[i], "-v") || str_eq_c(argv[i], "--verbose")) {
            verbose = true;
        } else if (argv[i] != NULL) {
            base = argv[i];
        }
    }
    if (verify_sentinels_triangle(base, verbose) != 0 ||
        verify_registers_triangle(base, verbose) != 0 ||
        verify_schema_identity_pairs(base, verbose) != 0 ||
        verify_fault_inversion_and_regbank() != 0) {
        return 1;
    }
    printf(
        "TRACK0_C_DUAL_READER_PARITY_OK (+1:PROCEED | 13 sentinels | 27 regs | 208B RegBank | 4s)\n"
    );
    return 0;
}
