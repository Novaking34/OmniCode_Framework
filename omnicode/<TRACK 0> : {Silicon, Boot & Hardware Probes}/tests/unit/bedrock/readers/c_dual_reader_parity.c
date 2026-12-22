// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 C99..C23 & C++20..23 Dual-Reader Parity Harness               | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/tests/unit/bedrock/readers/c_dual_reader_parity.c  | || [M.1] FILE      ||
// || | @id            omnicode.track0.tests.unit.bedrock.c_parity                                                      | || [M.2] IDENTITY  ||
// || | @group         track0.tests.unit                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 5 - Polyglot C99..C23 / C++20..23 Live Parity Harness                              | || [M.2] LAYER     ||
// || | @archetype     verification | c_parity_test_harness                                                             | || [M.2] KIND      ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-19                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [Z:0] M.4..M.6  ||
// || | @system        OmniCode Track 0 Polyglot C/C++ Live Dual-Reader Verifier                                        | || [M.4] SYSTEM    ||
// || | @role          Verify 13 Sentinels, 27 Registers, 28 Schemas, 208B/256B Stride & OMNI_NULL Under C99..C++23     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Zero Heap Static Buffers; OMNI_NULL Strict)                   | || [M.4] MATURITY  ||
// || | @chassis       zero-heap | C99/C11/C17/C23/C++20/C++23 hosted stdio test runner                                 | || [M.5] CHASSIS   ||
// || | @scale         512 KiB stack/static file buffers | 28 schema pairs | 208B/256B RegBank proofs                   | || [M.5] SCALE     ||
// || | @seams         includes: include/bedrock/readers/readers.h | reads: data/abi/*.{toml,tablet}, data/profiles/*   | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | || [M.6] INVAR 1   ||
// || |                2. Zero malloc/calloc/realloc/free; fixed static 512 KiB file read buffers only.                 | || [M.6] INVAR 2   ||
// || |                3. Uses OMNI_NULL everywhere (never raw NULL); verifies 64B cache alignment & 256B stride.       | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Genesis 31:49                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And Mizpah; for he said, The LORD watch between me and thee, when we are absent one from another."         : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Genesis 24:27                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "He said, \"Blessed be Yahweh, the God of my master Abraham, who has not forsaken his loving kindness       : || [Z:-1] LIGHT    ||
// ||   :    and his truth toward my master. As for me, Yahweh has led me in the way to the house of my                 : || [Z:-1] LIGHT2   ||
// ||   :    master's relatives.\""                                                                                     : || [Z:-1] LIGHT3   ||
// ||   : @principle Polyglot C99..C23 and C++20..C++23 harness proves dual-reader parity, 64B alignment, and traps     : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:7a672d0eac7ad439a786bb63:4af1bae9dcd0615f514172e83cfd5e31c21d2eee303ce11f      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Compiles cleanly across 6 C/C++ dialects to test every Track 0 data file on disk.    : || [Z:-1] HUMAN    ||
// ||   :   For Systems Programmers & Architects: Stress-tests zero-heap C headers, OMNI_NULL & 64B cacheline RegBanks. : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Hosted I/O, Bedrock ABI & Caps                     || [Z:+1] OPENING  ||
// || Chambers: O.1 Hosted Std | O.2 Bedrock API | O.3 Buffer Caps | O.4 StrEq/Path | O.5 Dual Model | O.6 Posture        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Hosted Standard Test Harness Headers | Z=0 MACHINE SURFACE ]-------------------------------------------+ || [O.1] Z=0 BOX   ||
#include <stdint.h>                                                                                                  // | || [O.1] INC_INT   ||
#include <stdio.h>                                                                                                   // | || [O.1] INC_STDIO ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Unified Track 0 Freestanding Header Umbrella | Z=0 FIREWALL ]------------------------------------------+ || [O.2] Z=0 BOX   ||
#define OMNI_BEDROCK_NEED_ALL 1                                                                                      // | || [O.2] NEED_ALL  ||
#include "bedrock/bedrock.h"                                                                                         // | || [O.2] INC_BDRK  ||
#include "bedrock/integrity/integrity.h"                                                                             // | || [O.2] INC_INT   ||
#include "bedrock/time/time.h"                                                                                       // | || [O.2] INC_TIME  ||
#include "bedrock/std/std.h"                                                                                         // | || [O.2] INC_STD   ||
#include "bedrock/vault/vault.h"                                                                                     // | || [O.2] INC_VAULT ||
#include "bedrock/isa/isa.h"                                                                                         // | || [O.2] INC_ISA   ||
#include "bedrock/fs/fs.h"                                                                                           // | || [O.2] INC_FS    ||
#include "bedrock/embodiment/embodiment.h"                                                                           // | || [O.2] INC_EMB   ||
#include "bedrock/sabbath/sabbath.h"                                                                                 // | || [O.2] INC_SAB   ||
#include "bedrock/quarantine/quarantine.h"                                                                           // | || [O.2] INC_QRN   ||
#include "bedrock/readers/readers.h"                                                                                 // | || [O.2] INC_READ  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Zero-Heap Static Buffer & Path Limits | Z=0 BOUNDS ]---------------------------------------------------+ || [O.3] Z=0 BOX   ||
#define OMNI_TEST_BUF_CAP 524288U                                                                                    // | || [O.3] DEF_BUF   ||
#define OMNI_TEST_PATH_CAP 4096U                                                                                     // | || [O.3] DEF_PATH  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: Bounded Path Join, Stack File Reader & String Equality | Z=0 SURFACE ]---------------------------------+ || [O.4] Z=0 BOX   ||
static bool join_path_fixed(                                                                                         // | || [O.4] FN_JOIN1  ||
    char *dst, size_t cap, const char *base, const char *rel                                                         // | || [O.4] FN_JOIN2  ||
) {                                                                                                                  // | || [O.4] FN_JOIN3  ||
    size_t pos = 0U;                                                                                                 // | || [O.4] JN_POS    ||
    size_t i = 0U;                                                                                                   // | || [O.4] JN_I      ||
    if (dst == OMNI_NULL || base == OMNI_NULL || rel == OMNI_NULL || cap == 0U) {                                    // | || [O.4] JN_NULL   ||
        return false;                                                                                                // | || [O.4] JN_NF     ||
    }                                                                                                                // | || [O.4] JN_NE     ||
    for (i = 0U; base[i] != '\0'; ++i) {                                                                             // | || [O.4] JN_LP1    ||
        if (pos + 2U >= cap) { return false; }                                                                       // | || [O.4] JN_B1     ||
        dst[pos++] = base[i];                                                                                        // | || [O.4] JN_C1     ||
    }                                                                                                                // | || [O.4] JN_LP1E   ||
    if (pos > 0U && dst[pos - 1U] != '/') {                                                                          // | || [O.4] JN_SL     ||
        if (pos + 2U >= cap) { return false; }                                                                       // | || [O.4] JN_SLB    ||
        dst[pos++] = '/';                                                                                            // | || [O.4] JN_SLC    ||
    }                                                                                                                // | || [O.4] JN_SLE    ||
    for (i = 0U; rel[i] != '\0'; ++i) {                                                                              // | || [O.4] JN_LP2    ||
        if (pos + 1U >= cap) { return false; }                                                                       // | || [O.4] JN_B2     ||
        dst[pos++] = rel[i];                                                                                         // | || [O.4] JN_C2     ||
    }                                                                                                                // | || [O.4] JN_LP2E   ||
    dst[pos] = '\0';                                                                                                 // | || [O.4] JN_TERM   ||
    return true;                                                                                                     // | || [O.4] JN_OK     ||
}                                                                                                                    // | || [O.4] FN_JOINE  ||
static size_t read_file_stack(                                                                                       // | || [O.4] FN_RD1    ||
    const char *base, const char *rel, char *buf, size_t cap                                                         // | || [O.4] FN_RD2    ||
) {                                                                                                                  // | || [O.4] FN_RD3    ||
    char path[OMNI_TEST_PATH_CAP];                                                                                   // | || [O.4] RD_PATH   ||
    FILE *fp = OMNI_NULL;                                                                                            // | || [O.4] RD_FP     ||
    size_t nread = 0U;                                                                                               // | || [O.4] RD_N      ||
    if (!join_path_fixed(path, sizeof(path), base, rel)) {                                                           // | || [O.4] RD_JN     ||
        fprintf(stderr, "[ERR ] Path too long for %s/%s\n", base, rel);                                              // | || [O.4] RD_JNE    ||
        return 0U;                                                                                                   // | || [O.4] RD_JNR    ||
    }                                                                                                                // | || [O.4] RD_JNC    ||
    fp = fopen(path, "rb");                                                                                          // | || [O.4] RD_FOP    ||
    if (fp == OMNI_NULL) {                                                                                           // | || [O.4] RD_NL     ||
        fprintf(stderr, "[ERR ] Failed to open fixture: %s\n", path);                                                // | || [O.4] RD_NLE    ||
        return 0U;                                                                                                   // | || [O.4] RD_NLR    ||
    }                                                                                                                // | || [O.4] RD_NLC    ||
    nread = fread(buf, 1U, cap, fp);                                                                                 // | || [O.4] RD_FRD    ||
    fclose(fp);                                                                                                      // | || [O.4] RD_FCL    ||
    if (nread == 0U || nread >= cap) {                                                                               // | || [O.4] RD_CAP    ||
        fprintf(stderr, "[ERR ] Fixture empty or overflows 512 KiB buffer cap: %s\n", path);                         // | || [O.4] RD_CAPE   ||
        return 0U;                                                                                                   // | || [O.4] RD_CAPR   ||
    }                                                                                                                // | || [O.4] RD_CAPC   ||
    buf[nread] = '\0';                                                                                               // | || [O.4] RD_TERM   ||
    return nread;                                                                                                    // | || [O.4] RD_OK     ||
}                                                                                                                    // | || [O.4] FN_RDE    ||
static bool str_eq_c(const char *a, const char *b) {                                                                 // | || [O.4] FN_SEQ1   ||
    size_t i = 0U;                                                                                                   // | || [O.4] SQ_I      ||
    if (a == OMNI_NULL || b == OMNI_NULL) { return false; }                                                          // | || [O.4] SQ_NULL   ||
    while (a[i] != '\0' && b[i] != '\0') {                                                                           // | || [O.4] SQ_LP     ||
        if (a[i] != b[i]) { return false; }                                                                          // | || [O.4] SQ_NEQ    ||
        i += 1U;                                                                                                     // | || [O.4] SQ_INC    ||
    }                                                                                                                // | || [O.4] SQ_LPE    ||
    return a[i] == b[i];                                                                                             // | || [O.4] SQ_RET    ||
}                                                                                                                    // | || [O.4] FN_SEQE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Safely reads real files from disk into fixed buffers without malloc or heap growth.    : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Hosted test harness exercising freestanding headers under OMNI_NULL.    : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture hosted_io=true|zero_heap=true                                                                 : || [O.6] PROMISE   ||
// ||   : Hosted stdio readers and 512 KiB stack/static caps bounded with OMNI_NULL; entering Block 3 parity core.      : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [EXEC] SYNTYNE | BODY --> AUDIT | Live Triangles, Schemas & Bank Probes                       || [Z:+1] BODY     ||
// || Org Map: [B.0] Index | [B.1] Sentinels & Registers Triangles | [B.2] Schemas, Faults & Aligned RegBank              || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart & Operational Verifiers | Z=0 NAVIGATION MAP ]--------------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   Live 13-Sentinel & 27-Register Disk Triangle Verifiers                                       | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> 4 Schema Identity Pairs, 64B Cache-Aligned Bank, Plane Routing & Fault Traps                 | || [B.0] COG_2     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] Sentinels & Registers Disk Triangle Verifiers | Z=0 COGS ]------------------------------------+ || [B.1] Z=0 BOX   ||
static int verify_sentinels_triangle(const char *base, bool verbose) {                                               // | || [B.1] FN_VST    ||
    static char toml_buf[OMNI_TEST_BUF_CAP];                                                                         // | || [B.1] ST_TB     ||
    static char tab_buf[OMNI_TEST_BUF_CAP];                                                                          // | || [B.1] ST_BB     ||
    size_t toml_len = read_file_stack(                                                                               // | || [B.1] ST_TL     ||
        base, "data/abi/sentinels/sentinels.toml", toml_buf, sizeof(toml_buf));                                      // | || [B.1] ST_TL2    ||
    size_t tab_len = read_file_stack(                                                                                // | || [B.1] ST_BL     ||
        base, "data/abi/sentinels/sentinels.tablet", tab_buf, sizeof(tab_buf));                                      // | || [B.1] ST_BL2    ||
    omnicode_sentinel_table_t from_toml;                                                                             // | || [B.1] ST_FTM    ||
    omnicode_sentinel_table_t from_tab;                                                                              // | || [B.1] ST_FTB    ||
    omnicode_sentinel_table_t compiled;                                                                              // | || [B.1] ST_CMP    ||
    omnicode_sentinel_trace_t toml_tr;                                                                               // | || [B.1] ST_MT     ||
    omnicode_sentinel_trace_t tab_tr;                                                                                // | || [B.1] ST_BT     ||
    size_t i = 0U;                                                                                                   // | || [B.1] ST_I      ||
    if (toml_len == 0U || tab_len == 0U) { return 1; }                                                               // | || [B.1] ST_LEN    ||
    enum omnicode_scan_status rc_tm =                                                                                // | || [B.1] ST_PTM0   ||
        omni_parse_sentinels_toml_with_trace(toml_buf, toml_len, &from_toml, &toml_tr);                              // | || [B.1] ST_PTM0B  ||
    if (rc_tm != OMNI_SCAN_OK) {                                                                                     // | || [B.1] ST_PTM    ||
        fprintf(stderr, "[ERR ] omni_parse_sentinels_toml_with_trace failed\n");                                     // | || [B.1] ST_PTME   ||
        return 1;                                                                                                    // | || [B.1] ST_PTMR   ||
    }                                                                                                                // | || [B.1] ST_PTMC   ||
    enum omnicode_scan_status rc_tb =                                                                                // | || [B.1] ST_PTB0   ||
        omni_parse_sentinels_tablet_with_trace(tab_buf, tab_len, &from_tab, &tab_tr);                                // | || [B.1] ST_PTB0B  ||
    if (rc_tb != OMNI_SCAN_OK) {                                                                                     // | || [B.1] ST_PTB    ||
        fprintf(stderr, "[ERR ] omni_parse_sentinels_tablet_with_trace failed\n");                                   // | || [B.1] ST_PTBE   ||
        return 1;                                                                                                    // | || [B.1] ST_PTBR   ||
    }                                                                                                                // | || [B.1] ST_PTBC   ||
    omni_sentinel_table_canonical(&compiled);                                                                        // | || [B.1] ST_CAN    ||
    if (!omni_sentinel_tables_equal(&from_toml, &compiled) ||                                                        // | || [B.1] ST_EQ1    ||
        !omni_sentinel_tables_equal(&from_tab, &compiled) ||                                                         // | || [B.1] ST_EQ2    ||
        !omni_sentinel_tables_equal(&from_toml, &from_tab)) {                                                        // | || [B.1] ST_EQ3    ||
        fprintf(stderr, "[ERR ] Sentinel triangle mismatch (toml/tablet/compiled)\n");                               // | || [B.1] ST_EQE    ||
        return 1;                                                                                                    // | || [B.1] ST_EQR    ||
    }                                                                                                                // | || [B.1] ST_EQC    ||
    if (tab_tr.entry_origins[0].block != 3U || tab_tr.entry_origins[0].room_major != 3U ||                           // | || [B.1] ST_PV1    ||
        tab_tr.entry_origins[0].room_minor != 1U || tab_tr.entry_origins[12].room_minor != 4U ||                     // | || [B.1] ST_PV2    ||
        tab_tr.entry_origins[0].line_start == 0U || toml_tr.entry_origins[0].line_start == 0U) {                     // | || [B.1] ST_PV3    ||
        fprintf(stderr, "[ERR ] Sentinel trace provenance mismatch\n");                                              // | || [B.1] ST_PVE    ||
        return 1;                                                                                                    // | || [B.1] ST_PVR    ||
    }                                                                                                                // | || [B.1] ST_PVC    ||
    for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                              // | || [B.1] ST_LP     ||
        if (toml_tr.entry_origins[i].line_end < toml_tr.entry_origins[i].line_start) {                               // | || [B.1] ST_INV    ||
            fprintf(stderr, "[ERR ] Sentinel TOML span inverted\n");                                                 // | || [B.1] ST_INVE   ||
            return 1;                                                                                                // | || [B.1] ST_INVR   ||
        }                                                                                                            // | || [B.1] ST_INVC   ||
        if (i > 0U &&                                                                                                // | || [B.1] ST_ORD1   ||
            (tab_tr.entry_origins[i].line_start <= tab_tr.entry_origins[i - 1U].line_start ||                        // | || [B.1] ST_ORD2   ||
             toml_tr.entry_origins[i].line_start <= toml_tr.entry_origins[i - 1U].line_start)) {                     // | || [B.1] ST_ORD3   ||
            fprintf(stderr, "[ERR ] Sentinel trace line order not strictly increasing\n");                           // | || [B.1] ST_ORDE   ||
            return 1;                                                                                                // | || [B.1] ST_ORDR   ||
        }                                                                                                            // | || [B.1] ST_ORDC   ||
    }                                                                                                                // | || [B.1] ST_LPE    ||
    if (verbose) {                                                                                                   // | || [B.1] ST_VB     ||
        printf("[C/C++ TRACE] Sentinels: %s/data/abi/sentinels/sentinels.{tablet,toml}\n", base);                    // | || [B.1] ST_VBH    ||
        for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                          // | || [B.1] ST_VLP    ||
            const omnicode_sentinel_spec_t *sp = &from_tab.entries[i];                                               // | || [B.1] ST_VSP    ||
            const omnicode_source_origin_t *to = &tab_tr.entry_origins[i];                                           // | || [B.1] ST_VTO    ||
            const omnicode_source_origin_t *mo = &toml_tr.entry_origins[i];                                          // | || [B.1] ST_VMO    ||
            printf(                                                                                                  // | || [B.1] ST_VP1    ||
                "  %3u 0x%02X %-18s | tablet B%u/R%u.%u:L%u | toml L%u..L%u [OK]\n",                                 // | || [B.1] ST_VP2    ||
                (unsigned)sp->byte_dec, (unsigned)sp->byte_dec, sp->symbol,                                          // | || [B.1] ST_VP3    ||
                (unsigned)to->block, (unsigned)to->room_major, (unsigned)to->room_minor,                             // | || [B.1] ST_VP4    ||
                (unsigned)to->line_start, (unsigned)mo->line_start, (unsigned)mo->line_end                           // | || [B.1] ST_VP5    ||
            );                                                                                                       // | || [B.1] ST_VP6    ||
        }                                                                                                            // | || [B.1] ST_VLPE   ||
    }                                                                                                                // | || [B.1] ST_VBE    ||
    return 0;                                                                                                        // | || [B.1] ST_OK     ||
}                                                                                                                    // | || [B.1] FN_VSTE   ||
static int verify_registers_triangle(const char *base, bool verbose) {                                               // | || [B.1] FN_VRT    ||
    static char toml_buf[OMNI_TEST_BUF_CAP];                                                                         // | || [B.1] RT_TB     ||
    static char tab_buf[OMNI_TEST_BUF_CAP];                                                                          // | || [B.1] RT_BB     ||
    size_t toml_len = read_file_stack(                                                                               // | || [B.1] RT_TL     ||
        base, "data/abi/registers/registers.toml", toml_buf, sizeof(toml_buf));                                      // | || [B.1] RT_TL2    ||
    size_t tab_len = read_file_stack(                                                                                // | || [B.1] RT_BL     ||
        base, "data/abi/registers/registers.tablet", tab_buf, sizeof(tab_buf));                                      // | || [B.1] RT_BL2    ||
    omnicode_reg_table_t from_toml;                                                                                  // | || [B.1] RT_FTM    ||
    omnicode_reg_table_t from_tab;                                                                                   // | || [B.1] RT_FTB    ||
    omnicode_reg_table_t compiled;                                                                                   // | || [B.1] RT_CMP    ||
    omnicode_reg_trace_t toml_tr;                                                                                    // | || [B.1] RT_MT     ||
    omnicode_reg_trace_t tab_tr;                                                                                     // | || [B.1] RT_BT     ||
    size_t i = 0U;                                                                                                   // | || [B.1] RT_I      ||
    if (toml_len == 0U || tab_len == 0U) { return 1; }                                                               // | || [B.1] RT_LEN    ||
    enum omnicode_scan_status rc_tm =                                                                                // | || [B.1] RT_PTM0   ||
        omni_parse_registers_toml_with_trace(toml_buf, toml_len, &from_toml, &toml_tr);                              // | || [B.1] RT_PTM0B  ||
    if (rc_tm != OMNI_SCAN_OK) {                                                                                     // | || [B.1] RT_PTM    ||
        fprintf(stderr, "[ERR ] omni_parse_registers_toml_with_trace failed\n");                                     // | || [B.1] RT_PTME   ||
        return 1;                                                                                                    // | || [B.1] RT_PTMR   ||
    }                                                                                                                // | || [B.1] RT_PTMC   ||
    enum omnicode_scan_status rc_tb =                                                                                // | || [B.1] RT_PTB0   ||
        omni_parse_registers_tablet_with_trace(tab_buf, tab_len, &from_tab, &tab_tr);                                // | || [B.1] RT_PTB0B  ||
    if (rc_tb != OMNI_SCAN_OK) {                                                                                     // | || [B.1] RT_PTB    ||
        fprintf(stderr, "[ERR ] omni_parse_registers_tablet_with_trace failed\n");                                   // | || [B.1] RT_PTBE   ||
        return 1;                                                                                                    // | || [B.1] RT_PTBR   ||
    }                                                                                                                // | || [B.1] RT_PTBC   ||
    omni_reg_table_canonical(&compiled);                                                                             // | || [B.1] RT_CAN    ||
    if (!omni_reg_tables_equal(&from_toml, &compiled) ||                                                             // | || [B.1] RT_EQ1    ||
        !omni_reg_tables_equal(&from_tab, &compiled) ||                                                              // | || [B.1] RT_EQ2    ||
        !omni_reg_tables_equal(&from_toml, &from_tab)) {                                                             // | || [B.1] RT_EQ3    ||
        fprintf(stderr, "[ERR ] Register triangle mismatch (toml/tablet/compiled)\n");                               // | || [B.1] RT_EQE    ||
        return 1;                                                                                                    // | || [B.1] RT_EQR    ||
    }                                                                                                                // | || [B.1] RT_EQC    ||
    {                                                                                                                // | || [B.1] RT_LKP0   ||
        const omnicode_reg_spec_t *w_pr = omni_reg_lookup_by_token(&from_tab, "whose", 5U);                          // | || [B.1] RT_LKP1   ||
        const omnicode_reg_spec_t *w_al = omni_reg_lookup_by_token(&from_tab, "rights", 6U);                         // | || [B.1] RT_LKP2   ||
        const omnicode_reg_spec_t *b_pr = omni_reg_lookup_by_token(&from_tab, "them", 4U);                           // | || [B.1] RT_LKP3   ||
        const omnicode_reg_spec_t *b_al = omni_reg_lookup_by_token(&from_tab, "bus", 3U);                            // | || [B.1] RT_LKP4   ||
        if (w_pr == OMNI_NULL || w_pr != w_al || w_pr->index != -8 ||                                                // | || [B.1] RT_LKP5   ||
            b_pr == OMNI_NULL || b_pr != b_al || b_pr->index != -7) {                                                // | || [B.1] RT_LKP6   ||
            fprintf(stderr, "[ERR ] Option 4 token lookup (-8 rights, -7 bus) drifted\n");                           // | || [B.1] RT_LKPE   ||
            return 1;                                                                                                // | || [B.1] RT_LKPR   ||
        }                                                                                                            // | || [B.1] RT_LKPC   ||
    }                                                                                                                // | || [B.1] RT_LKPE2  ||
    if (tab_tr.entry_origins[0].block != 3U || tab_tr.entry_origins[0].room_major != 3U ||                           // | || [B.1] RT_PV1    ||
        tab_tr.entry_origins[0].room_minor != 1U || tab_tr.entry_origins[4].room_minor != 2U ||                      // | || [B.1] RT_PV2    ||
        tab_tr.entry_origins[26].room_minor != 4U ||                                                                 // | || [B.1] RT_PV3    ||
        tab_tr.entry_origins[0].line_start == 0U || toml_tr.entry_origins[0].line_start == 0U) {                     // | || [B.1] RT_PV4    ||
        fprintf(stderr, "[ERR ] Register trace provenance mismatch\n");                                              // | || [B.1] RT_PVE    ||
        return 1;                                                                                                    // | || [B.1] RT_PVR    ||
    }                                                                                                                // | || [B.1] RT_PVC    ||
    for (i = 0U; i < OMNI_REG_SLOTS_TOTAL; ++i) {                                                                    // | || [B.1] RT_LP     ||
        if (toml_tr.entry_origins[i].line_end < toml_tr.entry_origins[i].line_start) {                               // | || [B.1] RT_INV    ||
            fprintf(stderr, "[ERR ] Register TOML span inverted\n");                                                 // | || [B.1] RT_INVE   ||
            return 1;                                                                                                // | || [B.1] RT_INVR   ||
        }                                                                                                            // | || [B.1] RT_INVC   ||
        if (i > 0U &&                                                                                                // | || [B.1] RT_ORD1   ||
            (tab_tr.entry_origins[i].line_start <= tab_tr.entry_origins[i - 1U].line_start ||                        // | || [B.1] RT_ORD2   ||
             toml_tr.entry_origins[i].line_start <= toml_tr.entry_origins[i - 1U].line_start)) {                     // | || [B.1] RT_ORD3   ||
            fprintf(stderr, "[ERR ] Register trace line order not strictly increasing\n");                           // | || [B.1] RT_ORDE   ||
            return 1;                                                                                                // | || [B.1] RT_ORDR   ||
        }                                                                                                            // | || [B.1] RT_ORDC   ||
    }                                                                                                                // | || [B.1] RT_LPE    ||
    if (verbose) {                                                                                                   // | || [B.1] RT_VB     ||
        printf("[C/C++ TRACE] Registers: %s/data/abi/registers/registers.{tablet,toml}\n", base);                    // | || [B.1] RT_VBH    ||
        for (i = 0U; i < OMNI_REG_SLOTS_TOTAL; ++i) {                                                                // | || [B.1] RT_VLP    ||
            const omnicode_reg_spec_t *sp = &from_tab.entries[i];                                                    // | || [B.1] RT_VSP    ||
            const omnicode_source_origin_t *to = &tab_tr.entry_origins[i];                                           // | || [B.1] RT_VTO    ||
            const omnicode_source_origin_t *mo = &toml_tr.entry_origins[i];                                          // | || [B.1] RT_VMO    ||
            printf(                                                                                                  // | || [B.1] RT_VP1    ||
                "  %+3d %s %-8s [%-7s] off=%3d %-10s | "                                                             // | || [B.1] RT_VP2    ||
                "tablet B%u/R%u.%u:L%u | toml L%u..L%u [OK]\n",                                                      // | || [B.1] RT_VP2B   ||
                (int)sp->index, sp->tribble, sp->name, sp->alias, (int)sp->storage_offset_bytes,                     // | || [B.1] RT_VP3    ||
                sp->x86_64, (unsigned)to->block, (unsigned)to->room_major,                                           // | || [B.1] RT_VP4    ||
                (unsigned)to->room_minor, (unsigned)to->line_start,                                                  // | || [B.1] RT_VP5    ||
                (unsigned)mo->line_start, (unsigned)mo->line_end                                                     // | || [B.1] RT_VP6    ||
            );                                                                                                       // | || [B.1] RT_VP7    ||
        }                                                                                                            // | || [B.1] RT_VLPE   ||
    }                                                                                                                // | || [B.1] RT_VBE    ||
    return 0;                                                                                                        // | || [B.1] RT_OK     ||
}                                                                                                                    // | || [B.1] FN_VRTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: <Triangle> 24 Schema Identity Pairs, 64B Cache-Aligned Bank & Fault Traps | Z=0 COGS ]-----------------+ || [B.2] Z=0 BOX   ||
static int verify_one_schema_pair(                                                                                   // | || [B.2] FN_SP1    ||
    const char *base, const char *toml_rel, const char *tab_rel, bool verbose                                        // | || [B.2] FN_SP2    ||
) {                                                                                                                  // | || [B.2] FN_SP3    ||
    static char toml_buf[OMNI_TEST_BUF_CAP];                                                                         // | || [B.2] SP_TB     ||
    static char tab_buf[OMNI_TEST_BUF_CAP];                                                                          // | || [B.2] SP_BB     ||
    size_t toml_len = read_file_stack(base, toml_rel, toml_buf, sizeof(toml_buf));                                   // | || [B.2] SP_TL     ||
    size_t tab_len = read_file_stack(base, tab_rel, tab_buf, sizeof(tab_buf));                                       // | || [B.2] SP_BL     ||
    omnicode_data_identity_t id_toml;                                                                                // | || [B.2] SP_ITM    ||
    omnicode_data_identity_t id_tab;                                                                                 // | || [B.2] SP_ITB    ||
    omni_slice_t sl_tm;                                                                                              // | || [B.2] SP_STM    ||
    omni_slice_t sl_tb;                                                                                              // | || [B.2] SP_STB    ||
    omnicode_seal_v2_pod_t pod_tm;                                                                                   // | || [B.2] SP_PDM    ||
    omnicode_seal_v2_pod_t pod_tb;                                                                                   // | || [B.2] SP_PDB    ||
    if (toml_len == 0U || tab_len == 0U) { return 1; }                                                               // | || [B.2] SP_LEN    ||
    if (omni_parse_schema_identity_toml(toml_buf, toml_len, &id_toml) != OMNI_SCAN_OK) {                             // | || [B.2] SP_PTM    ||
        fprintf(stderr, "[ERR ] TOML schema identity parse failed: %s\n", toml_rel);                                 // | || [B.2] SP_PTME   ||
        return 1;                                                                                                    // | || [B.2] SP_PTMR   ||
    }                                                                                                                // | || [B.2] SP_PTMC   ||
    if (omni_parse_schema_identity_tablet(tab_buf, tab_len, &id_tab) != OMNI_SCAN_OK) {                              // | || [B.2] SP_PTB    ||
        fprintf(stderr, "[ERR ] Tablet schema identity parse failed: %s\n", tab_rel);                                // | || [B.2] SP_PTBE   ||
        return 1;                                                                                                    // | || [B.2] SP_PTBR   ||
    }                                                                                                                // | || [B.2] SP_PTBC   ||
    if (!omni_data_identities_equal(&id_toml, &id_tab)) {                                                            // | || [B.2] SP_EQ     ||
        fprintf(stderr, "[ERR ] Schema identity mismatch: %s vs %s\n", toml_rel, tab_rel);                           // | || [B.2] SP_EQE    ||
        return 1;                                                                                                    // | || [B.2] SP_EQR    ||
    }                                                                                                                // | || [B.2] SP_EQC    ||
    if (!omni_identity_scan_v2_seal(toml_buf, toml_len, &sl_tm)                                                      // | || [B.2] SP_SL1    ||
        || !omni_identity_scan_v2_seal(tab_buf, tab_len, &sl_tb)                                                     // | || [B.2] SP_SL2    ||
        || (omni_seal_v2_parse(sl_tm.ptr, sl_tm.len, &pod_tm) != OMNI_SEAL_PROCEED)                                  // | || [B.2] SP_SL3    ||
        || (omni_seal_v2_parse(sl_tb.ptr, sl_tb.len, &pod_tb) != OMNI_SEAL_PROCEED)                                  // | || [B.2] SP_SL4    ||
        || (omni_seal_v2_verify_pod(&pod_tm, true) != OMNI_SEAL_PROCEED)                                             // | || [B.2] SP_SL5    ||
        || (omni_seal_v2_verify_pod(&pod_tb, true) != OMNI_SEAL_PROCEED)) {                                          // | || [B.2] SP_SL6    ||
        fprintf(stderr, "[ERR ] V2 seal bridge verify failed: %s / %s\n", toml_rel, tab_rel);                        // | || [B.2] SP_SLE    ||
        return 1;                                                                                                    // | || [B.2] SP_SLR    ||
    }                                                                                                                // | || [B.2] SP_SLC    ||
    if (verbose) {                                                                                                   // | || [B.2] SP_VB     ||
        const char *ver = id_toml.version;                                                                           // | || [B.2] SP_VR     ||
        printf("[C/C++ SCHEMA] %-42s layer=%-13s ver=%s [OK]\n", id_toml.id, id_toml.layer, ver);                    // | || [B.2] SP_VP     ||
    }                                                                                                                // | || [B.2] SP_VBE    ||
    return 0;                                                                                                        // | || [B.2] SP_OK     ||
}                                                                                                                    // | || [B.2] FN_SPE    ||
typedef struct c_parity_pair {                                                                                       // | || [B.2] ST_PP     ||
    const char *tm;                                                                                                  // | || [B.2] PP_TM     ||
    const char *tb;                                                                                                  // | || [B.2] PP_TB     ||
} c_parity_pair_t;                                                                                                   // | || [B.2] ST_PPE    ||
static int verify_schema_identity_pairs(const char *base, bool verbose) {                                            // | || [B.2] FN_SIP    ||
    static const c_parity_pair_t k_pairs[38] = {                                                                     // | || [B.2] SI_TBL    ||
        { "data/abi/sentinels/sentinels.toml", "data/abi/sentinels/sentinels.tablet" },                              // | || [B.2] SI_1      ||
        { "data/abi/registers/registers.toml", "data/abi/registers/registers.tablet" },                              // | || [B.2] SI_2      ||
        { "data/abi/trit/trit.toml", "data/abi/trit/trit.tablet" },                                                  // | || [B.2] SI_3      ||
        { "data/abi/chassis/chassis.toml", "data/abi/chassis/chassis.tablet" },                                      // | || [B.2] SI_4      ||
        { "data/abi/asm_codes/asm_codes.toml", "data/abi/asm_codes/asm_codes.tablet" },                              // | || [B.2] SI_5      ||
        { "data/abi/prelude/prelude.toml", "data/abi/prelude/prelude.tablet" },                                      // | || [B.2] SI_6      ||
        { "data/abi/scan/scan.toml", "data/abi/scan/scan.tablet" },                                                  // | || [B.2] SI_7      ||
        { "data/abi/integrity/integrity.toml", "data/abi/integrity/integrity.tablet" },                              // | || [B.2] SI_7B     ||
        { "data/abi/time/time.toml", "data/abi/time/time.tablet" },                                                  // | || [B.2] SI_7C     ||
        { "data/abi/std/std.toml", "data/abi/std/std.tablet" },                                                      // | || [B.2] SI_7D     ||
        { "data/abi/vault/vault.toml", "data/abi/vault/vault.tablet" },                                              // | || [B.2] SI_7E     ||
        { "data/abi/isa/isa.toml", "data/abi/isa/isa.tablet" },                                                      // | || [B.2] SI_7F     ||
        { "data/abi/capabilities/capabilities.toml",                                                                 // | || [B.2] SI_8A     ||
          "data/abi/capabilities/capabilities.tablet" },                                                             // | || [B.2] SI_8B     ||
        { "data/abi/fs/fs.toml", "data/abi/fs/fs.tablet" },                                                          // | || [B.2] SI_8C     ||
        { "data/abi/embodiment/embodiment.toml",                                                                     // | || [B.2] SI_8D1    ||
          "data/abi/embodiment/embodiment.tablet" },                                                                 // | || [B.2] SI_8D2    ||
        { "data/abi/sabbath/sabbath.toml", "data/abi/sabbath/sabbath.tablet" },                                      // | || [B.2] SI_8E     ||
        { "data/abi/quarantine/quarantine.toml",                                                                     // | || [B.2] SI_8F1    ||
          "data/abi/quarantine/quarantine.tablet" },                                                                 // | || [B.2] SI_8F2    ||
        { "data/abi/landmarks/landmarks.toml", "data/abi/landmarks/landmarks.tablet" },                              // | || [B.2] SI_9      ||
        { "data/profiles/elasticity_tiers/elasticity_tiers.toml",                                                    // | || [B.2] SI_10A    ||
          "data/profiles/elasticity_tiers/elasticity_tiers.tablet" },                                                // | || [B.2] SI_10B    ||
        { "data/profiles/host_inspiron_16_5640/host_inspiron_16_5640.toml",                                          // | || [B.2] SI_11A    ||
          "data/profiles/host_inspiron_16_5640/host_inspiron_16_5640.tablet" },                                      // | || [B.2] SI_11B    ||
        { "config/bedrock_config/bedrock_config.toml",                                                               // | || [B.2] SI_12A    ||
          "config/bedrock_config/bedrock_config.tablet" },                                                           // | || [B.2] SI_12B    ||
        { "data/abi/error_codes/prelude.toml", "data/abi/error_codes/prelude.tablet" },                              // | || [B.2] SI_13     ||
        { "data/abi/error_codes/chassis.toml", "data/abi/error_codes/chassis.tablet" },                              // | || [B.2] SI_14     ||
        { "data/abi/error_codes/sentinels.toml",                                                                     // | || [B.2] SI_15A    ||
          "data/abi/error_codes/sentinels.tablet" },                                                                 // | || [B.2] SI_15B    ||
        { "data/abi/error_codes/scan.toml", "data/abi/error_codes/scan.tablet" },                                    // | || [B.2] SI_16     ||
        { "data/abi/error_codes/trit.toml", "data/abi/error_codes/trit.tablet" },                                    // | || [B.2] SI_17     ||
        { "data/abi/error_codes/integrity.toml", "data/abi/error_codes/integrity.tablet" },                          // | || [B.2] SI_17B    ||
        { "data/abi/error_codes/time.toml", "data/abi/error_codes/time.tablet" },                                    // | || [B.2] SI_17C    ||
        { "data/abi/error_codes/std.toml", "data/abi/error_codes/std.tablet" },                                      // | || [B.2] SI_17D    ||
        { "data/abi/error_codes/vault.toml", "data/abi/error_codes/vault.tablet" },                                  // | || [B.2] SI_17E    ||
        { "data/abi/error_codes/registers.toml",                                                                     // | || [B.2] SI_18A    ||
          "data/abi/error_codes/registers.tablet" },                                                                 // | || [B.2] SI_18B    ||
        { "data/abi/error_codes/isa.toml", "data/abi/error_codes/isa.tablet" },                                      // | || [B.2] SI_18C    ||
        { "data/abi/error_codes/capabilities.toml",                                                                  // | || [B.2] SI_19A    ||
          "data/abi/error_codes/capabilities.tablet" },                                                              // | || [B.2] SI_19B    ||
        { "data/abi/error_codes/fs.toml", "data/abi/error_codes/fs.tablet" },                                        // | || [B.2] SI_19C    ||
        { "data/abi/error_codes/embodiment.toml",                                                                    // | || [B.2] SI_19D1   ||
          "data/abi/error_codes/embodiment.tablet" },                                                                // | || [B.2] SI_19D2   ||
        { "data/abi/error_codes/sabbath.toml", "data/abi/error_codes/sabbath.tablet" },                              // | || [B.2] SI_19E    ||
        { "data/abi/error_codes/quarantine.toml",                                                                    // | || [B.2] SI_19F1   ||
          "data/abi/error_codes/quarantine.tablet" },                                                                // | || [B.2] SI_19F2   ||
        { "data/abi/error_codes/readers.toml", "data/abi/error_codes/readers.tablet" }                               // | || [B.2] SI_20     ||
    };                                                                                                               // | || [B.2] SI_TBLE   ||
    size_t i = 0U;                                                                                                   // | || [B.2] SI_IDX    ||
    for (i = 0U; i < 38U; ++i) {                                                                                     // | || [B.2] SI_LP     ||
        if (verify_one_schema_pair(base, k_pairs[i].tm, k_pairs[i].tb, verbose) != 0) {                              // | || [B.2] SI_CHK    ||
            return 1;                                                                                                // | || [B.2] SI_ERR    ||
        }                                                                                                            // | || [B.2] SI_END    ||
    }                                                                                                                // | || [B.2] SI_LPE    ||
    return 0;                                                                                                        // | || [B.2] SI_OK     ||
}                                                                                                                    // | || [B.2] FN_SIPE   ||
static int verify_fault_inversion_and_regbank(void) {                                                                // | || [B.2] FN_FI     ||
    omnicode_sentinel_table_t st;                                                                                    // | || [B.2] FI_ST     ||
    omnicode_reg_table_t rt;                                                                                         // | || [B.2] FI_RT     ||
    omnicode_regbank_t bank;                                                                                         // | || [B.2] FI_BK     ||
    OMNI_CACHELINE_ALIGNED omnicode_regbank_t aligned_bank;                                                          // | || [B.2] FI_ABK    ||
    uint64_t val = 999U;                                                                                             // | || [B.2] FI_VAL    ||
    const char *shebang = "#!/bin/sh\n";                                                                             // | || [B.2] FI_SH     ||
    const char *short_wall = "+=============================================+\n";                                    // | || [B.2] FI_SW     ||
    uintptr_t aligned_addr = (uintptr_t)(const void *)&aligned_bank;                                                 // | || [B.2] FI_ADDR   ||
    if (omni_parse_sentinels_tablet(shebang, 10U, &st) != OMNI_SCAN_ERR_WX_HALT) {                                   // | || [B.2] FI_T1     ||
        fprintf(stderr, "[ERR ] Fault inversion failed: W^X shebang not halted\n");                                  // | || [B.2] FI_T1E    ||
        return 1;                                                                                                    // | || [B.2] FI_T1R    ||
    }                                                                                                                // | || [B.2] FI_T1C    ||
    if (omni_parse_sentinels_tablet(short_wall, 47U, &st) != OMNI_SCAN_ERR_BOUNDS) {                                 // | || [B.2] FI_T2     ||
        fprintf(stderr, "[ERR ] Fault inversion failed: short vault wall not bounded\n");                            // | || [B.2] FI_T2E    ||
        return 1;                                                                                                    // | || [B.2] FI_T2R    ||
    }                                                                                                                // | || [B.2] FI_T2C    ||
    if (omni_parse_registers_tablet(short_wall, 47U, &rt) != OMNI_SCAN_ERR_BOUNDS) {                                 // | || [B.2] FI_T3     ||
        fprintf(stderr, "[ERR ] Fault inversion failed: short reg wall not bounded\n");                              // | || [B.2] FI_T3E    ||
        return 1;                                                                                                    // | || [B.2] FI_T3R    ||
    }                                                                                                                // | || [B.2] FI_T3C    ||
    omni_regbank_init(&bank);                                                                                        // | || [B.2] FI_BINI   ||
    omni_regbank_init(&aligned_bank);                                                                                // | || [B.2] FI_AINI   ||
    if ((aligned_addr % (uintptr_t)OMNI_CACHELINE_BYTES) != 0U) {                                                    // | || [B.2] FI_ALN    ||
        fprintf(stderr, "[ERR ] OMNI_CACHELINE_ALIGNED RegBank not 64B aligned\n");                                  // | || [B.2] FI_ALNE   ||
        return 1;                                                                                                    // | || [B.2] FI_ALNR   ||
    }                                                                                                                // | || [B.2] FI_ALNC   ||
    if (!omni_regbank_write(&bank, OMNI_REG_NONE, 0x1234U) ||                                                        // | || [B.2] FI_Z01    ||
        !omni_regbank_read(&bank, OMNI_REG_NONE, &val) || val != 0U) {                                               // | || [B.2] FI_Z02    ||
        fprintf(stderr, "[ERR ] Z0 zero-sink failed\n");                                                             // | || [B.2] FI_Z0E    ||
        return 1;                                                                                                    // | || [B.2] FI_Z0R    ||
    }                                                                                                                // | || [B.2] FI_Z0C    ||
    if (!omni_regbank_write(&aligned_bank, OMNI_REG_IT, 0xCAFEBABEU) ||                                              // | || [B.2] FI_IT1    ||
        !omni_regbank_read(&aligned_bank, OMNI_REG_IT, &val) || val != 0xCAFEBABEU) {                                // | || [B.2] FI_IT2    ||
        fprintf(stderr, "[ERR ] Aligned RegBank IT (+4) read/write failed\n");                                       // | || [B.2] FI_ITE    ||
        return 1;                                                                                                    // | || [B.2] FI_ITR    ||
    }                                                                                                                // | || [B.2] FI_ITC    ||
    if (omni_regbank_read(&bank, (int8_t)-14, &val) || omni_regbank_write(&bank, (int8_t)14, 1U)) {                  // | || [B.2] FI_OOB    ||
        fprintf(stderr, "[ERR ] RegBank bounds rejection failed\n");                                                 // | || [B.2] FI_OOBE   ||
        return 1;                                                                                                    // | || [B.2] FI_OOBR   ||
    }                                                                                                                // | || [B.2] FI_OOBC   ||
    if (omni_silicon_regbank_stride(64U) != (uint16_t)OMNI_REGBANK_STRIDE_BYTES ||                                   // | || [B.2] FI_PL1    ||
        omni_reg_plane_for_index(0) != OMNI_PLANE_CENTER_EQUILIBRIUM ||                                              // | || [B.2] FI_PL2    ||
        omni_reg_plane_for_index(4) != OMNI_PLANE_EXEC_POSITIVE ||                                                   // | || [B.2] FI_PL3    ||
        omni_reg_plane_for_index(-1) != OMNI_PLANE_CSR_NEGATIVE ||                                                   // | || [B.2] FI_PL4    ||
        omni_reg_plane_for_index(-13) != OMNI_PLANE_EXT_RESERVED ||                                                  // | || [B.2] FI_PL5    ||
        omni_reg_plane_for_index(14) != OMNI_REG_PLANE_COUNT) {                                                      // | || [B.2] FI_PL6    ||
        fprintf(stderr, "[ERR ] Silicon stride or plane classifier parity failed\n");                                // | || [B.2] FI_PLE    ||
        return 1;                                                                                                    // | || [B.2] FI_PLR    ||
    }                                                                                                                // | || [B.2] FI_PLC    ||
    if (!omni_is_tryte5_data(242U) || omni_is_tryte5_data(243U) ||                                                   // | || [B.2] FI_T5     ||
        !omni_is_sentinel_byte(OMNI_SENTINEL_NULL)) {                                                                // | || [B.2] FI_T5B    ||
        fprintf(stderr, "[ERR ] Tryte5 partition predicate failed\n");                                               // | || [B.2] FI_T5E    ||
        return 1;                                                                                                    // | || [B.2] FI_T5R    ||
    }                                                                                                                // | || [B.2] FI_T5C    ||
    if (omni_sentinel_is_recoverable(OMNI_SENTINEL_HALT) ||                                                          // | || [B.2] FI_S1     ||
        !omni_sentinel_is_recoverable(OMNI_TRAP_BUS) ||                                                              // | || [B.2] FI_S2     ||
        omni_sentinel_is_recoverable(OMNI_TRAP_WATCHDOG) ||                                                          // | || [B.2] FI_S3     ||
        omni_sentinel_is_recoverable(OMNI_SENTINEL_NULL) ||                                                          // | || [B.2] FI_S4     ||
        omni_sentinel_t4_state(OMNI_SENTINEL_PROCEED) != (uint8_t)OMNI_T4_PROCEED ||                                 // | || [B.2] FI_S5     ||
        omni_sentinel_t4_state(OMNI_SENTINEL_NULL) != (uint8_t)OMNI_T4_HALT ||                                       // | || [B.2] FI_S6     ||
        omni_sentinel_band_for_byte(OMNI_SENTINEL_ESCAPE_DOMAIN) !=                                                  // | || [B.2] FI_S7A    ||
            (uint8_t)OMNI_BAND_DOMAIN_ESCAPE ||                                                                      // | || [B.2] FI_S7B    ||
        omni_sentinel_band_for_byte(0U) != (uint8_t)OMNI_BAND_NULL_ANCHOR) {                                         // | || [B.2] FI_S8     ||
        fprintf(stderr, "[ERR ] Sentinel O(1) dispatch parity failed\n");                                            // | || [B.2] FI_SE     ||
        return 1;                                                                                                    // | || [B.2] FI_SR     ||
    }                                                                                                                // | || [B.2] FI_SC     ||
    return 0;                                                                                                        // | || [B.2] FI_OK     ||
}                                                                                                                    // | || [B.2] FN_FIE    ||
#ifdef __cplusplus                                                                                                   // | || [B.2] CPP_O     ||
extern "C" {                                                                                                         // | || [B.2] CPP_EX    ||
#endif                                                                                                               // | || [B.2] CPP_OE    ||
typedef struct c_parity_key_probe {                                                                                  // | || [B.2] ST_KP     ||
    const char *section;                                                                                             // | || [B.2] KP_SEC    ||
    const char *key;                                                                                                 // | || [B.2] KP_KEY    ||
    const char *expected_val;                                                                                        // | || [B.2] KP_VAL    ||
    bool found;                                                                                                      // | || [B.2] KP_FND    ||
    bool matched;                                                                                                    // | || [B.2] KP_MAT    ||
} c_parity_key_probe_t;                                                                                              // | || [B.2] ST_KPE    ||
static bool c_parity_find_key_cb(                                                                                    // | || [B.2] FN_CB1    ||
    const omnicode_generic_record_t *rec, void *raw_ctx                                                              // | || [B.2] FN_CB2    ||
) {                                                                                                                  // | || [B.2] FN_CB3    ||
    c_parity_key_probe_t *probe = (c_parity_key_probe_t *)raw_ctx;                                                   // | || [B.2] CB_PRB    ||
    if (rec == OMNI_NULL || probe == OMNI_NULL) { return false; }                                                    // | || [B.2] CB_NL     ||
    if (str_eq_c(rec->section, probe->section) && str_eq_c(rec->key, probe->key)) {                                  // | || [B.2] CB_HIT    ||
        probe->found = true;                                                                                         // | || [B.2] CB_FND    ||
        probe->matched = str_eq_c(rec->value, probe->expected_val);                                                  // | || [B.2] CB_MAT    ||
        return false;                                                                                                // | || [B.2] CB_STP    ||
    }                                                                                                                // | || [B.2] CB_EHIT   ||
    return true;                                                                                                     // | || [B.2] CB_CONT   ||
}                                                                                                                    // | || [B.2] FN_CBE    ||
#ifdef __cplusplus                                                                                                   // | || [B.2] CPP_C     ||
}                                                                                                                    // | || [B.2] CPP_CL    ||
#endif                                                                                                               // | || [B.2] CPP_CE    ||
static bool doc_matches_section_key(                                                                                 // | || [B.2] FN_DMK1   ||
    const omnicode_generic_doc_t *doc,                                                                               // | || [B.2] DMK_P1    ||
    const char *buf,                                                                                                 // | || [B.2] DMK_P2    ||
    size_t len,                                                                                                      // | || [B.2] DMK_P3    ||
    const char *section,                                                                                             // | || [B.2] DMK_P4    ||
    const char *key,                                                                                                 // | || [B.2] DMK_P5    ||
    const char *expected_val                                                                                         // | || [B.2] DMK_P6    ||
) {                                                                                                                  // | || [B.2] DMK_OP    ||
    const omnicode_generic_record_t *rec = OMNI_NULL;                                                                // | || [B.2] DMK_REC   ||
    c_parity_key_probe_t probe;                                                                                      // | || [B.2] DMK_PRB   ||
    enum omnicode_scan_status st;                                                                                    // | || [B.2] DMK_ST    ||
    if (doc == OMNI_NULL || buf == OMNI_NULL || section == OMNI_NULL ||                                              // | || [B.2] DMK_NL1   ||
        key == OMNI_NULL || expected_val == OMNI_NULL) {                                                             // | || [B.2] DMK_NL2   ||
        return false;                                                                                                // | || [B.2] DMK_NLR   ||
    }                                                                                                                // | || [B.2] DMK_NLE   ||
    rec = omni_generic_doc_find_key(doc, section, key);                                                              // | || [B.2] DMK_FND   ||
    if (rec != OMNI_NULL) {                                                                                          // | || [B.2] DMK_IF    ||
        return str_eq_c(rec->value, expected_val);                                                                   // | || [B.2] DMK_EQ    ||
    }                                                                                                                // | || [B.2] DMK_EIF   ||
    if (doc->truncated == 0U) {                                                                                      // | || [B.2] DMK_TR    ||
        return false;                                                                                                // | || [B.2] DMK_TRR   ||
    }                                                                                                                // | || [B.2] DMK_TRE   ||
    probe.section = section;                                                                                         // | || [B.2] DMK_PS    ||
    probe.key = key;                                                                                                 // | || [B.2] DMK_PK    ||
    probe.expected_val = expected_val;                                                                               // | || [B.2] DMK_PV    ||
    probe.found = false;                                                                                             // | || [B.2] DMK_PF    ||
    probe.matched = false;                                                                                           // | || [B.2] DMK_PM    ||
    st = omni_parse_any_document_stream(buf, len, OMNI_NULL, c_parity_find_key_cb, &probe);                          // | || [B.2] DMK_STR   ||
    return (st == OMNI_SCAN_OK && probe.found && probe.matched);                                                     // | || [B.2] DMK_RET   ||
}                                                                                                                    // | || [B.2] FN_DMKE   ||
static int check_fallback_pair(                                                                                      // | || [B.2] FN_CFP    ||
    const char *base,                                                                                                // | || [B.2] CFP_P1    ||
    const char *toml_rel,                                                                                            // | || [B.2] CFP_P2    ||
    const char *tab_rel,                                                                                             // | || [B.2] CFP_P3    ||
    const char *expected_id,                                                                                         // | || [B.2] CFP_P4    ||
    bool check_no_prelude,                                                                                           // | || [B.2] CFP_P5    ||
    bool verbose                                                                                                     // | || [B.2] CFP_P6    ||
) {                                                                                                                  // | || [B.2] CFP_OP    ||
    static char toml_buf[OMNI_TEST_BUF_CAP];                                                                         // | || [B.2] CFP_TB    ||
    static char tab_buf[OMNI_TEST_BUF_CAP];                                                                          // | || [B.2] CFP_BB    ||
    size_t toml_len = read_file_stack(base, toml_rel, toml_buf, sizeof(toml_buf));                                   // | || [B.2] CFP_TL    ||
    size_t tab_len = read_file_stack(base, tab_rel, tab_buf, sizeof(tab_buf));                                       // | || [B.2] CFP_BL    ||
    omnicode_sentinel_table_t st;                                                                                    // | || [B.2] CFP_ST    ||
    omnicode_reg_table_t rt;                                                                                         // | || [B.2] CFP_RT    ||
    omnicode_generic_doc_t tm_doc;                                                                                   // | || [B.2] CFP_TMD   ||
    omnicode_generic_doc_t tb_doc;                                                                                   // | || [B.2] CFP_TBD   ||
    if (toml_len == 0U || tab_len == 0U) { return 1; }                                                               // | || [B.2] CFP_LEN   ||
    if (omni_parse_sentinels_toml(toml_buf, toml_len, &st) == OMNI_SCAN_OK ||                                        // | || [B.2] CFP_SP1   ||
        omni_parse_registers_toml(toml_buf, toml_len, &rt) == OMNI_SCAN_OK ||                                        // | || [B.2] CFP_SP2   ||
        omni_parse_sentinels_tablet(tab_buf, tab_len, &st) == OMNI_SCAN_OK ||                                        // | || [B.2] CFP_SP3   ||
        omni_parse_registers_tablet(tab_buf, tab_len, &rt) == OMNI_SCAN_OK) {                                        // | || [B.2] CFP_SP4   ||
        fprintf(stderr, "[ERR ] Specialized reader accepted non-domain file: %s\n", toml_rel);                       // | || [B.2] CFP_SPE   ||
        return 1;                                                                                                    // | || [B.2] CFP_SPR   ||
    }                                                                                                                // | || [B.2] CFP_SPC   ||
    if (omni_detect_document_format(toml_buf, toml_len) != (uint8_t)OMNI_FMT_TOML ||                                 // | || [B.2] CFP_DF1   ||
        omni_detect_document_format(tab_buf, tab_len) != (uint8_t)OMNI_FMT_TABLET) {                                 // | || [B.2] CFP_DF2   ||
        fprintf(stderr, "[ERR ] Generic format auto-detect drifted: %s\n", toml_rel);                                // | || [B.2] CFP_DFE   ||
        return 1;                                                                                                    // | || [B.2] CFP_DFR   ||
    }                                                                                                                // | || [B.2] CFP_DFC   ||
    if (omni_parse_any_document(toml_buf, toml_len, &tm_doc) != OMNI_SCAN_OK ||                                      // | || [B.2] CFP_PA1   ||
        omni_parse_any_document(tab_buf, tab_len, &tb_doc) != OMNI_SCAN_OK) {                                        // | || [B.2] CFP_PA2   ||
        fprintf(stderr, "[ERR ] Generic fallback reader failed on %s pair\n", toml_rel);                             // | || [B.2] CFP_PAE   ||
        return 1;                                                                                                    // | || [B.2] CFP_PAR   ||
    }                                                                                                                // | || [B.2] CFP_PAC   ||
    if (tm_doc.has_identity != 1U || tb_doc.has_identity != 1U ||                                                    // | || [B.2] CFP_ID1   ||
        !omni_data_identities_equal(&tm_doc.identity, &tb_doc.identity)) {                                           // | || [B.2] CFP_ID2   ||
        fprintf(stderr, "[ERR ] Generic fallback identity pair mismatch: %s\n", toml_rel);                           // | || [B.2] CFP_IDE   ||
        return 1;                                                                                                    // | || [B.2] CFP_IDR   ||
    }                                                                                                                // | || [B.2] CFP_IDC   ||
    if (!doc_matches_section_key(&tm_doc, toml_buf, toml_len, "schema", "id", expected_id) ||                        // | || [B.2] CFP_FK1   ||
        !doc_matches_section_key(&tb_doc, tab_buf, tab_len, "ROOM 2.1", "id", expected_id)) {                        // | || [B.2] CFP_FK2   ||
        fprintf(stderr, "[ERR ] Generic fallback find_key id mismatch: %s\n", toml_rel);                             // | || [B.2] CFP_FKE   ||
        return 1;                                                                                                    // | || [B.2] CFP_FKR   ||
    }                                                                                                                // | || [B.2] CFP_FKC   ||
    if (check_no_prelude) {                                                                                          // | || [B.2] CFP_NPIF  ||
        if (!doc_matches_section_key(                                                                                // | || [B.2] CFP_NPK   ||
                &tm_doc, toml_buf, toml_len, "opening.policy", "consumed_by_prelude", "false")) {                    // | || [B.2] CFP_NPV   ||
            fprintf(stderr, "[ERR ] asm_codes consumed_by_prelude drifted\n");                                       // | || [B.2] CFP_NPE   ||
            return 1;                                                                                                // | || [B.2] CFP_NPR   ||
        }                                                                                                            // | || [B.2] CFP_NPC   ||
    }                                                                                                                // | || [B.2] CFP_NPEND ||
    if (verbose) {                                                                                                   // | || [B.2] CFP_VB    ||
        printf("[C/C++ FALLBACK] %-26s seen=(%u,%u) rec=(%u,%u) [OK]\n",                                             // | || [B.2] CFP_V1    ||
               toml_rel, (unsigned)tm_doc.total_records_seen,                                                        // | || [B.2] CFP_V2    ||
               (unsigned)tb_doc.total_records_seen, (unsigned)tm_doc.record_count,                                   // | || [B.2] CFP_V3    ||
               (unsigned)tb_doc.record_count);                                                                       // | || [B.2] CFP_V4    ||
    }                                                                                                                // | || [B.2] CFP_VBE   ||
    return 0;                                                                                                        // | || [B.2] CFP_OK    ||
}                                                                                                                    // | || [B.2] FN_CFPE   ||
typedef struct c_fallback_pair {                                                                                     // | || [B.2] ST_FP     ||
    const char *tm;                                                                                                  // | || [B.2] FP_TM     ||
    const char *tb;                                                                                                  // | || [B.2] FP_TB     ||
    const char *id;                                                                                                  // | || [B.2] FP_ID     ||
} c_fallback_pair_t;                                                                                                 // | || [B.2] ST_FPE    ||
static int verify_generic_fallback_reader(const char *base, bool verbose) {                                          // | || [B.2] FN_GFR    ||
    static const c_fallback_pair_t k_err[17] = {                                                                     // | || [B.2] GFR_ET    ||
        { "data/abi/error_codes/prelude.toml", "data/abi/error_codes/prelude.tablet",                                // | || [B.2] GFR_E0A   ||
          "omnicode.track0.data.abi.error_codes.prelude" },                                                          // | || [B.2] GFR_E0B   ||
        { "data/abi/error_codes/chassis.toml", "data/abi/error_codes/chassis.tablet",                                // | || [B.2] GFR_E1A   ||
          "omnicode.track0.data.abi.error_codes.chassis" },                                                          // | || [B.2] GFR_E1B   ||
        { "data/abi/error_codes/sentinels.toml",                                                                     // | || [B.2] GFR_E2A   ||
          "data/abi/error_codes/sentinels.tablet",                                                                   // | || [B.2] GFR_E2B   ||
          "omnicode.track0.data.abi.error_codes.sentinels" },                                                        // | || [B.2] GFR_E2C   ||
        { "data/abi/error_codes/scan.toml", "data/abi/error_codes/scan.tablet",                                      // | || [B.2] GFR_E3A   ||
          "omnicode.track0.data.abi.error_codes.scan" },                                                             // | || [B.2] GFR_E3B   ||
        { "data/abi/error_codes/trit.toml", "data/abi/error_codes/trit.tablet",                                      // | || [B.2] GFR_E4A   ||
          "omnicode.track0.data.abi.error_codes.trit" },                                                             // | || [B.2] GFR_E4B   ||
        { "data/abi/error_codes/integrity.toml",                                                                     // | || [B.2] GFR_E4C   ||
          "data/abi/error_codes/integrity.tablet",                                                                   // | || [B.2] GFR_E4D   ||
          "omnicode.track0.data.abi.error_codes.integrity" },                                                        // | || [B.2] GFR_E4E   ||
        { "data/abi/error_codes/time.toml", "data/abi/error_codes/time.tablet",                                      // | || [B.2] GFR_E4F   ||
          "omnicode.track0.data.abi.error_codes.time" },                                                             // | || [B.2] GFR_E4G   ||
        { "data/abi/error_codes/std.toml", "data/abi/error_codes/std.tablet",                                        // | || [B.2] GFR_E4H   ||
          "omnicode.track0.data.abi.error_codes.std" },                                                              // | || [B.2] GFR_E4I   ||
        { "data/abi/error_codes/vault.toml", "data/abi/error_codes/vault.tablet",                                    // | || [B.2] GFR_E4J   ||
          "omnicode.track0.data.abi.error_codes.vault" },                                                            // | || [B.2] GFR_E4K   ||
        { "data/abi/error_codes/registers.toml",                                                                     // | || [B.2] GFR_E5A   ||
          "data/abi/error_codes/registers.tablet",                                                                   // | || [B.2] GFR_E5B   ||
          "omnicode.track0.data.abi.error_codes.registers" },                                                        // | || [B.2] GFR_E5C   ||
        { "data/abi/error_codes/isa.toml", "data/abi/error_codes/isa.tablet",                                        // | || [B.2] GFR_E5D   ||
          "omnicode.track0.data.abi.error_codes.isa" },                                                              // | || [B.2] GFR_E5E   ||
        { "data/abi/error_codes/capabilities.toml",                                                                  // | || [B.2] GFR_E6A   ||
          "data/abi/error_codes/capabilities.tablet",                                                                // | || [B.2] GFR_E6B   ||
          "omnicode.track0.data.abi.error_codes.capabilities" },                                                     // | || [B.2] GFR_E6C   ||
        { "data/abi/error_codes/fs.toml", "data/abi/error_codes/fs.tablet",                                          // | || [B.2] GFR_E6D   ||
          "omnicode.track0.data.abi.error_codes.fs" },                                                               // | || [B.2] GFR_E6E   ||
        { "data/abi/error_codes/embodiment.toml",                                                                    // | || [B.2] GFR_E6F   ||
          "data/abi/error_codes/embodiment.tablet",                                                                  // | || [B.2] GFR_E6G   ||
          "omnicode.track0.data.abi.error_codes.embodiment" },                                                       // | || [B.2] GFR_E6H   ||
        { "data/abi/error_codes/sabbath.toml", "data/abi/error_codes/sabbath.tablet",                                // | || [B.2] GFR_E6I   ||
          "omnicode.track0.data.abi.error_codes.sabbath" },                                                          // | || [B.2] GFR_E6J   ||
        { "data/abi/error_codes/quarantine.toml",                                                                    // | || [B.2] GFR_E6K   ||
          "data/abi/error_codes/quarantine.tablet",                                                                  // | || [B.2] GFR_E6L   ||
          "omnicode.track0.data.abi.error_codes.quarantine" },                                                       // | || [B.2] GFR_E6M   ||
        { "data/abi/error_codes/readers.toml", "data/abi/error_codes/readers.tablet",                                // | || [B.2] GFR_E7A   ||
          "omnicode.track0.data.abi.error_codes.readers" }                                                           // | || [B.2] GFR_E7B   ||
    };                                                                                                               // | || [B.2] GFR_ETE   ||
    static const c_fallback_pair_t k_extra[14] = {                                                                   // | || [B.2] GFR_XT    ||
        { "data/abi/prelude/prelude.toml", "data/abi/prelude/prelude.tablet",                                        // | || [B.2] GFR_X0A   ||
          "omnicode.track0.data.abi.prelude" },                                                                      // | || [B.2] GFR_X0B   ||
        { "data/abi/chassis/chassis.toml", "data/abi/chassis/chassis.tablet",                                        // | || [B.2] GFR_X1A   ||
          "omnicode.track0.data.abi.chassis" },                                                                      // | || [B.2] GFR_X1B   ||
        { "data/abi/scan/scan.toml", "data/abi/scan/scan.tablet",                                                    // | || [B.2] GFR_X2A   ||
          "omnicode.track0.data.abi.scan" },                                                                         // | || [B.2] GFR_X2B   ||
        { "data/abi/integrity/integrity.toml", "data/abi/integrity/integrity.tablet",                                // | || [B.2] GFR_X2C   ||
          "omnicode.track0.data.abi.integrity" },                                                                    // | || [B.2] GFR_X2D   ||
        { "data/abi/time/time.toml", "data/abi/time/time.tablet",                                                    // | || [B.2] GFR_X2E   ||
          "omnicode.track0.data.abi.time" },                                                                         // | || [B.2] GFR_X2F   ||
        { "data/abi/std/std.toml", "data/abi/std/std.tablet",                                                        // | || [B.2] GFR_X2G   ||
          "omnicode.track0.data.abi.std" },                                                                          // | || [B.2] GFR_X2H   ||
        { "data/abi/vault/vault.toml", "data/abi/vault/vault.tablet",                                                // | || [B.2] GFR_X2I   ||
          "omnicode.track0.data.abi.vault" },                                                                        // | || [B.2] GFR_X2J   ||
        { "data/abi/isa/isa.toml", "data/abi/isa/isa.tablet",                                                        // | || [B.2] GFR_X2K   ||
          "omnicode.track0.data.abi.isa" },                                                                          // | || [B.2] GFR_X2L   ||
        { "data/abi/fs/fs.toml", "data/abi/fs/fs.tablet",                                                            // | || [B.2] GFR_X2M   ||
          "omnicode.track0.data.abi.fs" },                                                                           // | || [B.2] GFR_X2N   ||
        { "data/abi/embodiment/embodiment.toml",                                                                     // | || [B.2] GFR_X2O1  ||
          "data/abi/embodiment/embodiment.tablet",                                                                   // | || [B.2] GFR_X2O2  ||
          "omnicode.track0.data.abi.embodiment" },                                                                   // | || [B.2] GFR_X2O3  ||
        { "data/abi/sabbath/sabbath.toml", "data/abi/sabbath/sabbath.tablet",                                        // | || [B.2] GFR_X2P1  ||
          "omnicode.track0.data.abi.sabbath" },                                                                      // | || [B.2] GFR_X2P2  ||
        { "data/abi/quarantine/quarantine.toml",                                                                     // | || [B.2] GFR_X2Q1  ||
          "data/abi/quarantine/quarantine.tablet",                                                                   // | || [B.2] GFR_X2Q2  ||
          "omnicode.track0.data.abi.quarantine" },                                                                   // | || [B.2] GFR_X2Q3  ||
        { "data/profiles/elasticity_tiers/elasticity_tiers.toml",                                                    // | || [B.2] GFR_X3A   ||
          "data/profiles/elasticity_tiers/elasticity_tiers.tablet",                                                  // | || [B.2] GFR_X3B   ||
          "omnicode.track0.data.profiles.elasticity_tiers" },                                                        // | || [B.2] GFR_X3C   ||
        { "data/profiles/host_inspiron_16_5640/host_inspiron_16_5640.toml",                                          // | || [B.2] GFR_X4A   ||
          "data/profiles/host_inspiron_16_5640/host_inspiron_16_5640.tablet",                                        // | || [B.2] GFR_X4B   ||
          "omnicode.track0.data.profiles.host_inspiron_16_5640" }                                                    // | || [B.2] GFR_X4C   ||
    };                                                                                                               // | || [B.2] GFR_XTE   ||
    omnicode_generic_doc_t trap_doc;                                                                                 // | || [B.2] GFR_TD    ||
    size_t ei = 0U;                                                                                                  // | || [B.2] GFR_EI    ||
    static const char k_shb[] = "#!/bin/sh\n";                                                                       // | || [B.2] GFR_SHB   ||
    static const char k_wall[] = "| bad_width |\n";                                                                  // | || [B.2] GFR_WAL   ||
    if (check_fallback_pair(                                                                                         // | || [B.2] GFR_P1    ||
            base, "data/abi/trit/trit.toml", "data/abi/trit/trit.tablet",                                            // | || [B.2] GFR_P1B   ||
            "omnicode.track0.data.abi.trit", false, verbose) != 0) {                                                 // | || [B.2] GFR_P1C   ||
        return 1;                                                                                                    // | || [B.2] GFR_P1R   ||
    }                                                                                                                // | || [B.2] GFR_P1E   ||
    if (check_fallback_pair(                                                                                         // | || [B.2] GFR_P2    ||
            base, "data/abi/asm_codes/asm_codes.toml", "data/abi/asm_codes/asm_codes.tablet",                        // | || [B.2] GFR_P2B   ||
            "omnicode.track0.data.abi.asm_codes", true, verbose) != 0) {                                             // | || [B.2] GFR_P2C   ||
        return 1;                                                                                                    // | || [B.2] GFR_P2R   ||
    }                                                                                                                // | || [B.2] GFR_P2E   ||
    if (check_fallback_pair(                                                                                         // | || [B.2] GFR_P3    ||
            base, "data/abi/capabilities/capabilities.toml",                                                         // | || [B.2] GFR_P3A   ||
            "data/abi/capabilities/capabilities.tablet",                                                             // | || [B.2] GFR_P3B   ||
            "omnicode.track0.data.abi.capabilities", false, verbose) != 0) {                                         // | || [B.2] GFR_P3C   ||
        return 1;                                                                                                    // | || [B.2] GFR_P3R   ||
    }                                                                                                                // | || [B.2] GFR_P3E   ||
    if (check_fallback_pair(                                                                                         // | || [B.2] GFR_P4    ||
            base, "data/abi/landmarks/landmarks.toml", "data/abi/landmarks/landmarks.tablet",                        // | || [B.2] GFR_P4B   ||
            "omnicode.track0.data.abi.landmarks", false, verbose) != 0) {                                            // | || [B.2] GFR_P4C   ||
        return 1;                                                                                                    // | || [B.2] GFR_P4R   ||
    }                                                                                                                // | || [B.2] GFR_P4E   ||
    if (check_fallback_pair(                                                                                         // | || [B.2] GFR_P5    ||
            base, "config/bedrock_config/bedrock_config.toml",                                                       // | || [B.2] GFR_P5A   ||
            "config/bedrock_config/bedrock_config.tablet",                                                           // | || [B.2] GFR_P5B   ||
            "omnicode.track0.config.bedrock_config", false, verbose) != 0) {                                         // | || [B.2] GFR_P5C   ||
        return 1;                                                                                                    // | || [B.2] GFR_P5R   ||
    }                                                                                                                // | || [B.2] GFR_P5E   ||
    for (ei = 0U; ei < 17U; ++ei) {                                                                                  // | || [B.2] GFR_ELP   ||
        if (check_fallback_pair(                                                                                     // | || [B.2] GFR_EC1   ||
                base, k_err[ei].tm, k_err[ei].tb, k_err[ei].id, false, verbose) != 0) {                              // | || [B.2] GFR_EC2   ||
            return 1;                                                                                                // | || [B.2] GFR_ECR   ||
        }                                                                                                            // | || [B.2] GFR_ECE   ||
    }                                                                                                                // | || [B.2] GFR_ELPE  ||
    for (ei = 0U; ei < 14U; ++ei) {                                                                                  // | || [B.2] GFR_XLP   ||
        if (check_fallback_pair(                                                                                     // | || [B.2] GFR_XC1   ||
                base, k_extra[ei].tm, k_extra[ei].tb, k_extra[ei].id, false, verbose) != 0) {                        // | || [B.2] GFR_XC2   ||
            return 1;                                                                                                // | || [B.2] GFR_XCR   ||
        }                                                                                                            // | || [B.2] GFR_XCE   ||
    }                                                                                                                // | || [B.2] GFR_XLPE  ||
    if (omni_parse_any_document(k_shb, sizeof(k_shb) - 1U, &trap_doc) !=                                             // | || [B.2] GFR_SH1   ||
            OMNI_SCAN_ERR_WX_HALT ||                                                                                 // | || [B.2] GFR_SH2   ||
        omni_parse_any_document(k_wall, sizeof(k_wall) - 1U, &trap_doc) !=                                           // | || [B.2] GFR_WL1   ||
            OMNI_SCAN_ERR_BOUNDS) {                                                                                  // | || [B.2] GFR_WL2   ||
        fprintf(stderr, "[ERR ] Generic fallback reader W^X/wall trap bypassed\n");                                  // | || [B.2] GFR_TE    ||
        return 1;                                                                                                    // | || [B.2] GFR_TR    ||
    }                                                                                                                // | || [B.2] GFR_TC    ||
    return 0;                                                                                                        // | || [B.2] GFR_OK    ||
}                                                                                                                    // | || [B.2] FN_GFRE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ WHY: Dual-Audience Operational Rationale | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Tests every real disk table, cache-aligned bank, and fault trap from pure C/C++.       : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero heap allocations anywhere; OMNI_NULL guards replace raw NULL.      : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ BODY CONTRACT | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=2|zero_heap=true|omni_null=true|no_leak=true                  : || [Z:-1] PROMISE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | 4 Compile-Time Pins, C Self-Audit & Tripwire Bench                                || [Z:+1] AUDIT    ||
// || Chambers: [A.0] QA Index | [A.1] 4 Static Pins | [A.2] C Parity Self-Audit | [A.3] Signal Triad & T4                || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: QA INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]------------------------------------+ || [A.0] Z=0 BOX   ||
// || | WHY Everyday: Locks Register bank byte size and stride in C before main() reads any file on disk.               | || [A.0] HUMAN     ||
// || | WHY Systems: Verification uses 4 OMNI_STATIC_ASSERT pins; Validation runs c_parity_self_audit().                | || [A.0] ENGINE    ||
// || | Signal Triad: Catch=Z0 drop | Throw=return 1 on skew | Tripwire=OMNI_STATIC_ASSERT/self_audit (+1/0/-1/NULL T4) | || [A.0] TRIAD     ||
// || | @audit_contract archetype=c_qa_bench|verify=static_pins|validate=self_audit                                     | || [A.0] CONTRACT  ||
// || | @audit_contract+ static_asserts=4|self_audit=true|signal_triad=true|t4_tripwires=true                           | || [A.0] CONTRACT+ ||
// || | @audit_contract+ zero_heap=true|omni_null=true|no_leak=true                                                     | || [A.0] CONTRACT2 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: Compile-Time Polyglot C99..C++23 Layout Pins | Z=0 PINS ]----------------------------------------------+ || [A.1] Z=0 BOX   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_208A  ||
    sizeof(omnicode_regbank_t) == 208U, cpar_regbank_sz, "RegBank must be 208 bytes");                               // | || [A.1] PIN_208B  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_256A  ||
    OMNI_REGBANK_STRIDE_BYTES == 256U, cpar_regbank_stride, "RegBank stride must be 256 bytes");                     // | || [A.1] PIN_256B  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_64A   ||
    OMNI_CACHELINE_BYTES == 64U, cpar_cacheline_sz, "Cacheline baseline must be 64 bytes");                          // | || [A.1] PIN_64B   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_S13A  ||
    OMNI_TRYTE5_SENTINEL_COUNT == 13U && (OMNI_BAND_T4_COUNT + OMNI_BAND_ESCAPE_COUNT +                              // | || [A.1] PIN_S13B  ||
        OMNI_BAND_TRAPS_COUNT + OMNI_BAND_NULL_COUNT) == 13U,                                                        // | || [A.1] PIN_S13C  ||
    cpar_sentinel_band_sum, "Tryte5 sentinel sub-bands must sum to 13 slots");                                       // | || [A.1] PIN_S13D  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: Pure In-Memory C/C++ Parity Self-Audit Probe | Z=0 AUDIT ]---------------------------------------------+ || [A.2] Z=0 BOX   ||
static int c_parity_self_audit(void) {                                                                               // | || [A.2] FN_SA     ||
    if (!omni_prelude_self_audit() || !omni_chassis_self_audit() ||                                                  // | || [A.2] SA_SUB0   ||
        !omni_scan_self_audit() || !omni_sentinels_self_audit() ||                                                   // | || [A.2] SA_SUB1   ||
        !omni_trit_self_audit() || !omni_integrity_is_ready() ||                                                     // | || [A.2] SA_SUB2   ||
        !omni_integrity_self_audit() || !omni_time_is_ready() ||                                                     // | || [A.2] SA_SUB2A  ||
        !omni_time_self_audit() || !omni_std_is_ready() ||                                                           // | || [A.2] SA_SUB2B  ||
        !omni_std_self_audit() || !omni_vault_is_ready() ||                                                          // | || [A.2] SA_SUB2C  ||
        !omni_vault_self_audit() || !omni_registers_self_audit() ||                                                  // | || [A.2] SA_SUB2D  ||
        !omni_isa_is_ready() || !omni_isa_self_audit() ||                                                            // | || [A.2] SA_SUB2E  ||
        !omni_capabilities_self_audit() || !omni_fs_is_ready() ||                                                    // | || [A.2] SA_SUB2F  ||
        !omni_fs_self_audit() || !omni_embodiment_is_ready() ||                                                      // | || [A.2] SA_SUB2G  ||
        !omni_embodiment_self_audit() || !omni_sabbath_is_ready() ||                                                 // | || [A.2] SA_SUB2H  ||
        !omni_sabbath_self_audit() || !omni_quarantine_is_ready() ||                                                 // | || [A.2] SA_SUB2I  ||
        !omni_quarantine_self_audit() || !omni_readers_self_audit() ||                                               // | || [A.2] SA_SUB3   ||
        !OMNI_BEDROCK_PREFLIGHT_OK()) {                                                                              // | || [A.2] SA_SUB4   ||
        return 1;                                                                                                    // | || [A.2] SA_SUBR   ||
    }                                                                                                                // | || [A.2] SA_SUBE   ||
    if (omni_silicon_regbank_stride(32U) != 224U ||                                                                  // | || [A.2] SA_S1     ||
        omni_silicon_regbank_stride(64U) != 256U ||                                                                  // | || [A.2] SA_S2     ||
        omni_silicon_regbank_stride(96U) != 0U) {                                                                    // | || [A.2] SA_S3     ||
        return 1;                                                                                                    // | || [A.2] SA_SR     ||
    }                                                                                                                // | || [A.2] SA_SE     ||
    if (omni_reg_plane_for_index(14) != OMNI_REG_PLANE_COUNT) {                                                      // | || [A.2] SA_PL     ||
        return 1;                                                                                                    // | || [A.2] SA_PLR    ||
    }                                                                                                                // | || [A.2] SA_PLE    ||
    return 0;                                                                                                        // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: Signal Triad & Tripwire Summary | Z=0 SUITE ]----------------------------------------------------------+ || [A.3] Z=0 BOX   ||
// ||   : Catch   : Z0 zero-sink drop & OMNI_NULL early returns keep bad buffers out of state.                          : || [A.3] CATCH     ||
// ||   : Throw   : Unmatched triangles, malformed walls, or alignment skew return non-zero cleanly.                    : || [A.3] THROW     ||
// ||   : Tripwire: 4 OMNI_STATIC_ASSERT pins + c_parity_self_audit() gate +1/0/-1/NULL before main() proceeds.         : || [A.3] TRIPWIRE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Hosted C/C++ Parity Runner, 4 T4 Positions & Genesis 24:27 Seal                            || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Entrypoint | C.2 T4 Switch | C.3 Seal | C.4 Echo                      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Prints TRACK0_C_DUAL_READER_PARITY_OK (+1:PROCEED) only when every check passes across the board. | || [C.0] HUMAN     ||
// || | WHY Systems: Defines OMNI_C_PARITY_HARNESS_ID, invokes c_parity_self_audit() & emits 208B/256B C verdict.       | || [C.0] ENGINE    ||
// || | GATE: AUDIT --> CLOSING verified via 4 OMNI_STATIC_ASSERT pins & c_parity_self_audit() in Block 4.              | || [C.0] GATE      ||
// || | @closing_contract archetype=c_test_closing|seal_macro=true|t4_positions=4                                       | || [C.0] CONTRACT  ||
// || | @closing_contract+ third_key=true|zero_heap=true|no_leak=true                                                   | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Hosted Parity Harness Macro & Epilogue Entrypoint | Z=0 PLAY ]-----------------------------------------+ || [C.1] Z=0 BOX   ||
#define OMNI_C_PARITY_HARNESS_ID "omnicode.track0.tests.unit.bedrock.c_parity"                                       // | || [C.1] SEAL_ID   ||
int main(int argc, char **argv) {                                                                                    // | || [C.1] FN_MAIN   ||
    const char *base = ".";                                                                                          // | || [C.1] MN_BASE   ||
    bool verbose = false;                                                                                            // | || [C.1] MN_VB     ||
    int i = 0;                                                                                                       // | || [C.1] MN_I      ||
    if (c_parity_self_audit() != 0) { return 1; }                                                                    // | || [C.1] MN_SA     ||
    for (i = 1; i < argc; ++i) {                                                                                     // | || [C.1] MN_LP     ||
        if (str_eq_c(argv[i], "-v") || str_eq_c(argv[i], "--verbose")) {                                             // | || [C.1] MN_ARG1   ||
            verbose = true;                                                                                          // | || [C.1] MN_ARG2   ||
        } else if (argv[i] != OMNI_NULL) {                                                                           // | || [C.1] MN_ARG3   ||
            base = argv[i];                                                                                          // | || [C.1] MN_ARG4   ||
        }                                                                                                            // | || [C.1] MN_ARGE   ||
    }                                                                                                                // | || [C.1] MN_LPE    ||
    if (verify_sentinels_triangle(base, verbose) != 0 ||                                                             // | || [C.1] MN_CHK1   ||
        verify_registers_triangle(base, verbose) != 0 ||                                                             // | || [C.1] MN_CHK2   ||
        verify_schema_identity_pairs(base, verbose) != 0 ||                                                          // | || [C.1] MN_CHK3   ||
        verify_fault_inversion_and_regbank() != 0 ||                                                                 // | || [C.1] MN_CHK4   ||
        verify_generic_fallback_reader(base, verbose) != 0) {                                                        // | || [C.1] MN_CHK5   ||
        return 1;                                                                                                    // | || [C.1] MN_FAIL   ||
    }                                                                                                                // | || [C.1] MN_CHKE   ||
    printf("TRACK0_C_DUAL_READER_PARITY_OK (+1:PROCEED | 13 sentinels | "                                            // | || [C.1] MN_PR1    ||
           "27 regs | 208B RegBank | 256B stride | 38s)\n");                                                         // | || [C.1] MN_PR2    ||
    return 0;                                                                                                        // | || [C.1] MN_OK     ||
}                                                                                                                    // | || [C.1] FN_MAINE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) | Z=0 T4 ]-----------------------------------------+ || [C.2] Z=0 BOX   ||
// || | +1:PROCEED  -> 4 static pins, self-audit, 30 schemas & 208B/256B RegBank verified under C99..C23 & C++20..23.   | || [C.2] +1 OK     ||
// || |  0:AWAIT    -> C parity runner compiled cleanly and awaiting track root CLI argument or verbose trace flag.     | || [C.2]  0 AWAIT  ||
// || | -1:ROLLBACK -> Triangle skew, short wall acceptance, or alignment drift exits non-zero to halt Rust & CTest.    | || [C.2] -1 BRAKE  ||
// || | NULL:HALT   -> OMNI_NULL pointer, unreadable fixture, or OMNI_STATIC_ASSERT failure halts execution cleanly.    | || [C.2] NULL HALT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: WEB Decrypting Echo (Unsealed by Genesis 24:27) | Z=-1 SANCTUARY ]-------------------------------------+ || [C.4] Z=0 BOX   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | YAHWEH HAS LED ME IN THE WAY ] -----------------------------------------------------+ || [Z:-1] 3RD KEY  ||
// ||   : @scripture_third_key Proverbs 22:28 (open:WEB) [C70.37[-00-0]]                                                : || [Z:-1] 3RD KEY  ||
// ||   :   "Don't move the ancient boundary stone, which your fathers have set up."                                    : || [Z:-1] VERSE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
