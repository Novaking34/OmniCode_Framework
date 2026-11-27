// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Polyglot Dual .toml & .tablet Registers Reader                | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/registers/reader.h                 | || [M.1] FILE      ||
// || | @id            omnicode.track0.bedrock.registers.reader.h                                                       | || [M.2] IDENTITY  ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Polyglot C/C++ Dual Registers Parser                                           | || [M.2] LAYER     ||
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
// || | @system        OmniCode Track 0 Silicon ABI (`omnicode_regbank_t` -13..0..+13)                                  | || [M.4] SYSTEM    ||
// || | @role          Parse Both registers.toml & registers.tablet Into Verified C Structs                             | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF=144B; ALLOC_ZERO_HEAP Dual Registers Reader)                           | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | C99..C23 + C++20..23 + Rust #[repr(C)] + Go CGO + __ASSEMBLER__ Guard                | || [M.5] CHASSIS   ||
// || | @scale         O(N) single-pass stack-only scan over caller-owned buffers; O(1) trace structs                   | || [M.5] SCALE     ||
// || | @seams         mirrors: bedrock/registers/reader.rs | deps: bedrock/scan.h, bedrock/registers/registers.h       | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | || [M.6] INVAR 1   ||
// || |                2. Zero <stdio.h>, <stdlib.h>, or <string.h>; ALLOC_ZERO_HEAP; 7-bit printable ASCII.            | || [M.6] INVAR 2   ||
// || |                3. Verifies 208B RegBank bounds, 13/13 tribble negation, W^X passivity, and exact 1:1 parity.    | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Exodus 32:15                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "And Moses turned, and went down from the mount, and the two tables of the testimony were in his hand..."   : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Exodus 24:12                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "Yahweh said to Moses, \"Come up to me on the mountain, and stay here, and I will give you the..."          : || [Z:-1] LIGHT    ||
// ||   : @principle     Two-sided TOML and tablet tables decode identically into one verified register contract        : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:62824e06916a3da6dcfc3700:891d4f3bd992fc4d53ece4c1317d7ec18f46de066c01e8bc      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Reads both the plain key-value list (registers.toml) and the architectural vault     : || [Z:-1] HUMAN    ||
// ||   :     (registers.tablet) into one checked map so neither document can ever drift out of agreement.              : || [Z:-1] HUMAN    ||
// ||   :   For Systems Programmers & Architects: Zero-heap finite-state dual parser emitting omnicode_reg_trace_t      : || [Z:-1] ENGINE   ||
// ||   :     line provenance and delegating table invariants directly to registers.h omni_reg_table_is_valid().        : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Fallbacks, Bounds & Trace POD                      || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Guard | O.2 Firewall | O.3 Parser Masks | O.4 Trace POD | O.5 Model | O.6 Gate                || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Threshold Declarations, Header Guard & Polyglot Macro Fallbacks | Z=0 MACHINE SURFACE ]----------------+ || [O.1] Z=0 BOX   ||
// || | Safe whether included standalone or via bedrock.h / tablet_reader.h; .S ASM skips C structs cleanly.            | || [O.1] INTENT    ||
#ifndef OMNICODE_TRACK0_BEDROCK_REGISTERS_READER_H                                                                   // | || [O.1] GUARD     ||
#define OMNICODE_TRACK0_BEDROCK_REGISTERS_READER_H                                                                   // | || [O.1] DEFINE    ||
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
// || +---[ O.2: Intake Dependencies, Zero-Libc Firewall & Core Leaf Anchors | Z=0 FIREWALL ]---------------------------+ || [O.2] Z=0 BOX   ||
// || | Tier 1/2 External: NONE (0 stdio/stdlib/string/malloc); Tier 3: scan.h + registers.h (C/C++ mode only).         | || [O.2] FIREWALL  ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.2] C_GUARD   ||
#include "bedrock/scan.h"                                                                                            // | || [O.2] TIER3_SCN ||
#include "bedrock/registers/registers.h"                                                                             // | || [O.2] TIER3_REG ||
#ifdef __cplusplus                                                                                                   // | || [O.2] CPP_OPEN  ||
extern "C" {                                                                                                         // | || [O.2] EXTERN_C  ||
#endif                                                                                                               // | || [O.2] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] END_C     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Parser Completeness Masks & TOML Section State Constants | Z=0 BOUNDS ]--------------------------------+ || [O.3] Z=0 BOX   ||
// || | Bitmask pins verify all 4 plane fields and all 10 register entry fields arrived cleanly before flush.           | || [O.3] BOUNDS    ||
/** @brief Bitmask proving all 4 [[planes]] fields (id, polarity, min, max) arrived. */                              // | || [O.3] DOC_PMSK  ||
#define OMNI_REG_PLANE_FIELD_MASK OMNI_U_CONST(0x0F)                                                                 // | || [O.3] PMSK      ||
/** @brief Bitmask proving all 10 [[registers]] fields arrived cleanly before flush. */                              // | || [O.3] DOC_EMSK  ||
#define OMNI_REG_ENTRY_FIELD_MASK OMNI_U_CONST(0x3FF)                                                                // | || [O.3] EMSK      ||
/** @brief TOML section state when scanning outside [layout], [[planes]], and [[registers]]. */                      // | || [O.3] DOC_SO    ||
#define OMNI_REG_TOML_SEC_OTHER 0                                                                                    // | || [O.3] SEC_OTHER ||
/** @brief TOML section state while scanning [layout] ABI footprint fields. */                                       // | || [O.3] DOC_SL    ||
#define OMNI_REG_TOML_SEC_LAYOUT 1                                                                                   // | || [O.3] SEC_LAY   ||
/** @brief TOML section state while accumulating one [[planes]] record. */                                           // | || [O.3] DOC_SP    ||
#define OMNI_REG_TOML_SEC_PLANES 2                                                                                   // | || [O.3] SEC_PLN   ||
/** @brief TOML section state while accumulating one [[registers]] record. */                                        // | || [O.3] DOC_SR    ||
#define OMNI_REG_TOML_SEC_REGISTERS 3                                                                                // | || [O.3] SEC_REG   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: Read-Provenance Trace POD & Zero-Init Helper | Z=0 SURFACE ]-------------------------------------------+ || [O.4] Z=0 BOX   ||
// || | C/C++ trace structs guarded cleanly by !__ASSEMBLER__ through C.3 closure.                                      | || [O.4] SURFACE   ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4] C_GUARD   ||
/** @brief Zero-heap provenance trace recording source spans for layout, 4 planes & 27 registers. */                 // | || [O.4] DOC_TRC   ||
struct omnicode_reg_trace {                                                                                          // | || [O.4] ST_TRC    ||
    uint8_t format;                                                                                                  // | || [O.4] TRC_FMT   ||
    uint16_t lines_scanned;                                                                                          // | || [O.4] TRC_LINES ||
    omnicode_source_origin_t header_origin;                                                                          // | || [O.4] TRC_HDR   ||
    omnicode_source_origin_t plane_origins[OMNI_REG_PLANE_COUNT];                                                    // | || [O.4] TRC_PLNS  ||
    omnicode_source_origin_t entry_origins[OMNI_REG_SLOTS_TOTAL];                                                    // | || [O.4] TRC_ENTS  ||
};                                                                                                                   // | || [O.4] TRC_END   ||
typedef struct omnicode_reg_trace omnicode_reg_trace_t;                                                              // | || [O.4] TD_TRC    ||
/** @brief Zero-initializes a register provenance trace stamped with source format fmt. */                           // | || [O.4] DOC_TZERO ||
static inline void omni_reg_trace_zero(omnicode_reg_trace_t *t, uint8_t fmt) OMNI_NOEXCEPT {                         // | || [O.4] FN_TZERO  ||
    size_t i = 0U;                                                                                                   // | || [O.4] TZ_I      ||
    if (t == OMNI_NULL) {                                                                                            // | || [O.4] TZ_NULL   ||
        return;                                                                                                      // | || [O.4] TZ_RET    ||
    }                                                                                                                // | || [O.4] TZ_ENDN   ||
    t->format = fmt;                                                                                                 // | || [O.4] TZ_FMT    ||
    t->lines_scanned = 0U;                                                                                           // | || [O.4] TZ_LINES  ||
    t->header_origin = omni_origin_empty(fmt);                                                                       // | || [O.4] TZ_HDR    ||
    for (i = 0U; i < OMNI_REG_PLANE_COUNT; ++i) {                                                                    // | || [O.4] TZ_PLP    ||
        t->plane_origins[i] = omni_origin_empty(fmt);                                                                // | || [O.4] TZ_PLN    ||
    }                                                                                                                // | || [O.4] TZ_PEND   ||
    for (i = 0U; i < OMNI_REG_SLOTS_TOTAL; ++i) {                                                                    // | || [O.4] TZ_ELP    ||
        t->entry_origins[i] = omni_origin_empty(fmt);                                                                // | || [O.4] TZ_ENT    ||
    }                                                                                                                // | || [O.4] TZ_EEND   ||
}                                                                                                                    // | || [O.4] END_TZERO ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Treats both the .toml list and .tablet stone diagram as two witnesses for the same     : || [O.5] HUMAN     ||
// ||   :   27 registers -- if either file skips a field or drifts by 1 byte, the parser halts cleanly.                 : || [O.5] HUMAN     ||
// ||   : For Systems Programmers & Architects: Fixed bitmasks (0x0F / 0x3FF), W^X passive vault scan, and line         : || [O.5] ENGINE    ||
// ||   :   trace provenance verify TOML == Tablet == compiled canonical ABI with zero dynamic heap memory.             : || [O.5] ENGINE    ||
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
// || +---[ B.0: Internal Org Chart | Z=0 HEAD ]------------------------------------------------------------------------+ || [B.0] Z=0 BOX   ||
// || | Cogs: [B.1] Decoders/Flush -> [B.2] TOML Reader -> [B.3] Tablet Reader -> [B.4] Table Comparators               | || [B.0] MAP       ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] Plane/Tribble Decoders, Validation & Flush Helpers | Z=0 COGS ]-------------------------------+ || [B.1] Z=0 BOX   ||
// || | Parses plane IDs, balanced tribbles, strict 2-token gutter tags, and extracted TOML flush helpers.              | || [B.1] ROLE      ||
/** @brief Parses schema plane identifier string into enum byte value cleanly. */                                    // | || [B.1] DOC_PID   ||
OMNI_NODISCARD static inline bool omni_parse_plane_id(omni_slice_t s, uint8_t *out) OMNI_NOEXCEPT {                  // | || [B.1] FN_PID    ||
  if (out == OMNI_NULL) {                                                                                            // | || [B.1] PID_NULL  ||
    return false;                                                                                                    // | || [B.1] PID_RET0  ||
  }                                                                                                                  // | || [B.1] PID_ENDN  ||
  s = omni_slice_trim(s);                                                                                            // | || [B.1] PID_TRIM  ||
  if (omni_slice_eq(s, "center_equilibrium")) {                                                                      // | || [B.1] PID_C     ||
    *out = (uint8_t)OMNI_PLANE_CENTER_EQUILIBRIUM;                                                                   // | || [B.1] PID_SETC  ||
    return true;                                                                                                     // | || [B.1] PID_RETC  ||
  }                                                                                                                  // | || [B.1] PID_ENDC  ||
  if (omni_slice_eq(s, "exec_positive")) {                                                                           // | || [B.1] PID_E     ||
    *out = (uint8_t)OMNI_PLANE_EXEC_POSITIVE;                                                                        // | || [B.1] PID_SETE  ||
    return true;                                                                                                     // | || [B.1] PID_RETE  ||
  }                                                                                                                  // | || [B.1] PID_ENDE  ||
  if (omni_slice_eq(s, "csr_negative")) {                                                                            // | || [B.1] PID_S     ||
    *out = (uint8_t)OMNI_PLANE_CSR_NEGATIVE;                                                                         // | || [B.1] PID_SETS  ||
    return true;                                                                                                     // | || [B.1] PID_RETS  ||
  }                                                                                                                  // | || [B.1] PID_ENDS  ||
  if (omni_slice_eq(s, "ext_reserved")) {                                                                            // | || [B.1] PID_X     ||
    *out = (uint8_t)OMNI_PLANE_EXT_RESERVED;                                                                         // | || [B.1] PID_SETX  ||
    return true;                                                                                                     // | || [B.1] PID_RETX  ||
  }                                                                                                                  // | || [B.1] PID_ENDX  ||
  return false;                                                                                                      // | || [B.1] PID_BAD   ||
}                                                                                                                    // | || [B.1] END_PID   ||
/** @brief Parses 3-trit balanced tribble composed solely of '-', '0', '+' into out[4]. */                           // | || [B.1] DOC_TRI   ||
OMNI_NODISCARD static inline bool omni_parse_tribble_slice(                                                          // | || [B.1] FN_TRI    ||
    omni_slice_t s,                                                                                                  // | || [B.1] TRI_P1    ||
    char out[4]) OMNI_NOEXCEPT {                                                                                     // | || [B.1] TRI_P2    ||
  size_t i = 0U;                                                                                                     // | || [B.1] TRI_I     ||
  if (out == OMNI_NULL) {                                                                                            // | || [B.1] TRI_NULL  ||
    return false;                                                                                                    // | || [B.1] TRI_RET0  ||
  }                                                                                                                  // | || [B.1] TRI_ENDN  ||
  s = omni_slice_trim(s);                                                                                            // | || [B.1] TRI_TRIM  ||
  if (s.len != 3U) {                                                                                                 // | || [B.1] TRI_LEN   ||
    return false;                                                                                                    // | || [B.1] TRI_RETL  ||
  }                                                                                                                  // | || [B.1] TRI_ENDL  ||
  for (i = 0U; i < 3U; ++i) {                                                                                        // | || [B.1] TRI_LOOP  ||
    if (s.ptr[i] != '-' && s.ptr[i] != '0' && s.ptr[i] != '+') {                                                     // | || [B.1] TRI_CHK   ||
      return false;                                                                                                  // | || [B.1] TRI_RETB  ||
    }                                                                                                                // | || [B.1] TRI_ENDC  ||
    out[i] = s.ptr[i];                                                                                               // | || [B.1] TRI_COPY  ||
  }                                                                                                                  // | || [B.1] TRI_ENDLP ||
  out[3] = '\0';                                                                                                     // | || [B.1] TRI_NUL   ||
  return true;                                                                                                       // | || [B.1] TRI_OK    ||
}                                                                                                                    // | || [B.1] END_TRI   ||
/** @brief Splits gutter tag into exactly 2 tokens (code + group), rejecting extra tokens. */                        // | || [B.1] DOC_SCG   ||
OMNI_NODISCARD static inline bool omni_split_code_group(                                                             // | || [B.1] FN_SCG    ||
    omni_slice_t tag,                                                                                                // | || [B.1] SCG_P1    ||
    omni_slice_t *code,                                                                                              // | || [B.1] SCG_P2    ||
    omni_slice_t *grp) OMNI_NOEXCEPT {                                                                               // | || [B.1] SCG_P3    ||
  size_t i = 0U;                                                                                                     // | || [B.1] SCG_I     ||
  size_t j = 0U;                                                                                                     // | || [B.1] SCG_J     ||
  if (code == OMNI_NULL || grp == OMNI_NULL) {                                                                       // | || [B.1] SCG_NULL  ||
    return false;                                                                                                    // | || [B.1] SCG_RET0  ||
  }                                                                                                                  // | || [B.1] SCG_ENDN  ||
  tag = omni_slice_trim(tag);                                                                                        // | || [B.1] SCG_TRIM  ||
  while (i < tag.len && !omni_is_space(tag.ptr[i])) {                                                                // | || [B.1] SCG_LP1   ||
    i += 1U;                                                                                                         // | || [B.1] SCG_INC1  ||
  }                                                                                                                  // | || [B.1] SCG_ELP1  ||
  if (i == 0U || i >= tag.len) {                                                                                     // | || [B.1] SCG_CHK1  ||
    return false;                                                                                                    // | || [B.1] SCG_RET1  ||
  }                                                                                                                  // | || [B.1] SCG_END1  ||
  code->ptr = tag.ptr;                                                                                               // | || [B.1] SCG_CPTR  ||
  code->len = i;                                                                                                     // | || [B.1] SCG_CLEN  ||
  grp->ptr = tag.ptr + i;                                                                                            // | || [B.1] SCG_GPTR  ||
  grp->len = tag.len - i;                                                                                            // | || [B.1] SCG_GLEN  ||
  *grp = omni_slice_trim(*grp);                                                                                      // | || [B.1] SCG_GTRM  ||
  if (grp->len == 0U) {                                                                                              // | || [B.1] SCG_CHK2  ||
    return false;                                                                                                    // | || [B.1] SCG_RET2  ||
  }                                                                                                                  // | || [B.1] SCG_END2  ||
  for (j = 0U; j < grp->len; ++j) {                                                                                  // | || [B.1] SCG_LP2   ||
    if (omni_is_space(grp->ptr[j])) {                                                                                // | || [B.1] SCG_3RD   ||
      return false;                                                                                                  // | || [B.1] SCG_RET3  ||
    }                                                                                                                // | || [B.1] SCG_END3  ||
  }                                                                                                                  // | || [B.1] SCG_ELP2  ||
  return true;                                                                                                       // | || [B.1] SCG_OK    ||
}                                                                                                                    // | || [B.1] END_SCG   ||
/** @brief Delegates full register table invariant validation cleanly to registers.h. */                             // | || [B.1] DOC_VALC  ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_validate_reg_table_c(                                    // | || [B.1] FN_VALC   ||
    const omnicode_reg_table_t *t) OMNI_NOEXCEPT {                                                                   // | || [B.1] VLC_P1    ||
  return omni_reg_table_is_valid(t) ? OMNI_SCAN_OK : OMNI_SCAN_ERR_PARITY;                                           // | || [B.1] VLC_RET   ||
}                                                                                                                    // | || [B.1] END_VALC  ||
/** @brief Flushes one completed [[planes]] accumulator into table and trace cleanly. */                             // | || [B.1] DOC_FLP   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_reg_flush_plane(                                         // | || [B.1] FN_FLP    ||
    const omnicode_plane_spec_t *pcur,                                                                               // | || [B.1] FLP_P1    ||
    uint8_t pmask,                                                                                                   // | || [B.1] FLP_P2    ||
    omnicode_source_origin_t porig,                                                                                  // | || [B.1] FLP_P3    ||
    bool planes_seen[OMNI_REG_PLANE_COUNT],                                                                          // | || [B.1] FLP_P4    ||
    omnicode_reg_table_t *out,                                                                                       // | || [B.1] FLP_P5    ||
    omnicode_reg_trace_t *trace) OMNI_NOEXCEPT {                                                                     // | || [B.1] FLP_P6    ||
  if (pcur == OMNI_NULL || planes_seen == OMNI_NULL || out == OMNI_NULL || trace == OMNI_NULL) {                     // | || [B.1] FLP_NULL  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.1] FLP_RETN  ||
  }                                                                                                                  // | || [B.1] FLP_ENDN  ||
  if (pmask != OMNI_REG_PLANE_FIELD_MASK || pcur->plane >= OMNI_REG_PLANE_COUNT ||                                   // | || [B.1] FLP_CHK1  ||
      planes_seen[pcur->plane]) {                                                                                    // | || [B.1] FLP_CHK2  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.1] FLP_RETE  ||
  }                                                                                                                  // | || [B.1] FLP_ENDE  ||
  planes_seen[pcur->plane] = true;                                                                                   // | || [B.1] FLP_SEEN  ||
  out->planes[pcur->plane] = *pcur;                                                                                  // | || [B.1] FLP_SET   ||
  trace->plane_origins[pcur->plane] = porig;                                                                         // | || [B.1] FLP_ORIG  ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.1] FLP_OK    ||
}                                                                                                                    // | || [B.1] END_FLP   ||
/** @brief Flushes one completed [[registers]] accumulator into table and trace cleanly. */                          // | || [B.1] DOC_FLE   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_reg_flush_entry(                                         // | || [B.1] FN_FLE    ||
    const omnicode_reg_spec_t *rcur,                                                                                 // | || [B.1] FLE_P1    ||
    uint16_t rmask,                                                                                                  // | || [B.1] FLE_P2    ||
    omnicode_source_origin_t rorig,                                                                                  // | || [B.1] FLE_P3    ||
    bool regs_seen[OMNI_REG_SLOTS_TOTAL],                                                                            // | || [B.1] FLE_P4    ||
    omnicode_reg_table_t *out,                                                                                       // | || [B.1] FLE_P5    ||
    omnicode_reg_trace_t *trace) OMNI_NOEXCEPT {                                                                     // | || [B.1] FLE_P6    ||
  int slot = -1;                                                                                                     // | || [B.1] FLE_SLOT  ||
  if (rcur == OMNI_NULL || regs_seen == OMNI_NULL || out == OMNI_NULL || trace == OMNI_NULL) {                       // | || [B.1] FLE_NULL  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.1] FLE_RETN  ||
  }                                                                                                                  // | || [B.1] FLE_ENDN  ||
  slot = omni_reg_canonical_slot(rcur->index);                                                                       // | || [B.1] FLE_CSLOT ||
  if (rmask != OMNI_REG_ENTRY_FIELD_MASK || slot < 0 || regs_seen[(size_t)slot]) {                                   // | || [B.1] FLE_CHK   ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.1] FLE_RETE  ||
  }                                                                                                                  // | || [B.1] FLE_ENDE  ||
  regs_seen[(size_t)slot] = true;                                                                                    // | || [B.1] FLE_SEEN  ||
  out->entries[(size_t)slot] = *rcur;                                                                                // | || [B.1] FLE_SET   ||
  trace->entry_origins[(size_t)slot] = rorig;                                                                        // | || [B.1] FLE_ORIG  ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.1] FLE_OK    ||
}                                                                                                                    // | || [B.1] END_FLE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: <Triangle> Traditional .toml Registers Reader | Z=0 COGS ]---------------------------------------------+ || [B.2] Z=0 BOX   ||
// || | Single-pass stack-only parser for registers.toml extracting layout, 4 planes, 27 slots & line spans.            | || [B.2] ROLE      ||
/** @brief Parses registers.toml into omnicode_reg_table_t and optional provenance trace. */                         // | || [B.2] DOC_TOMLT ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_registers_toml_with_trace(                         // | || [B.2] FN_TOMLT  ||
    const char *buf,                                                                                                 // | || [B.2] TM_P1     ||
    size_t len,                                                                                                      // | || [B.2] TM_P2     ||
    omnicode_reg_table_t *out,                                                                                       // | || [B.2] TM_P3     ||
    omnicode_reg_trace_t *trace_out) OMNI_NOEXCEPT {                                                                 // | || [B.2] TM_P4     ||
  size_t cursor = 0U;                                                                                                // | || [B.2] TM_CUR    ||
  size_t line_no = 0U;                                                                                               // | || [B.2] TM_LNO    ||
  omni_slice_t line;                                                                                                 // | || [B.2] TM_LINE   ||
  int sec = OMNI_REG_TOML_SEC_OTHER;                                                                                 // | || [B.2] TM_SEC    ||
  bool plane_open = false;                                                                                           // | || [B.2] TM_POPEN  ||
  bool reg_open = false;                                                                                             // | || [B.2] TM_ROPEN  ||
  bool planes_seen[OMNI_REG_PLANE_COUNT] = {false, false, false, false};                                             // | || [B.2] TM_PSEEN  ||
  bool regs_seen[OMNI_REG_SLOTS_TOTAL] = {false};                                                                    // | || [B.2] TM_RSEEN  ||
  omnicode_plane_spec_t pcur = {0U, 0, 0, 0};                                                                        // | || [B.2] TM_PCUR   ||
  uint8_t pmask = 0U;                                                                                                // | || [B.2] TM_PMASK  ||
  omnicode_reg_spec_t rcur;                                                                                          // | || [B.2] TM_RCUR   ||
  uint16_t rmask = 0U;                                                                                               // | || [B.2] TM_RMASK  ||
  omnicode_reg_trace_t trace;                                                                                        // | || [B.2] TM_TRC    ||
  omnicode_source_origin_t porig = omni_origin_empty((uint8_t)OMNI_FMT_TOML);                                        // | || [B.2] TM_PORIG  ||
  omnicode_source_origin_t rorig = omni_origin_empty((uint8_t)OMNI_FMT_TOML);                                        // | || [B.2] TM_RORIG  ||
  enum omnicode_scan_status vst;                                                                                     // | || [B.2] TM_VST    ||
  size_t i = 0U;                                                                                                     // | || [B.2] TM_I      ||
  if (!omni_validate_ascii_span(buf, len) || out == OMNI_NULL) {                                                     // | || [B.2] TM_NULL   ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.2] TM_RETN   ||
  }                                                                                                                  // | || [B.2] TM_ENDN   ||
  omni_reg_table_zero(out);                                                                                          // | || [B.2] TM_ZOUT   ||
  omni_reg_trace_zero(&trace, (uint8_t)OMNI_FMT_TOML);                                                               // | || [B.2] TM_ZTRC   ||
  trace.header_origin.zone = (uint8_t)OMNI_ZONE_TOML_SECTION;                                                        // | || [B.2] TM_ZONE   ||
  omni_set_reg_entry(&rcur, 0, "000", "", "", 0U, "", -1, "", "", "");                                               // | || [B.2] TM_ZRCUR  ||
  while (omni_next_line(buf, len, &cursor, &line)) {                                                                 // | || [B.2] TM_LOOP   ||
    omni_slice_t k;                                                                                                  // | || [B.2] TM_K      ||
    omni_slice_t v;                                                                                                  // | || [B.2] TM_V      ||
    omni_slice_t uq;                                                                                                 // | || [B.2] TM_UQ     ||
    line_no += 1U;                                                                                                   // | || [B.2] TM_INC    ||
    trace.lines_scanned = (line_no > 65535U) ? 65535U : (uint16_t)line_no;                                           // | || [B.2] TM_SCNT   ||
    line = omni_strip_toml_comment(line);                                                                            // | || [B.2] TM_STRIP  ||
    if (line.len == 0U) {                                                                                            // | || [B.2] TM_EMPTY  ||
      continue;                                                                                                      // | || [B.2] TM_CONT1  ||
    }                                                                                                                // | || [B.2] TM_ENDEM  ||
    if (line.ptr[0] == '[' && line.ptr[line.len - 1U] == ']') {                                                      // | || [B.2] TM_SECHDR ||
      if (plane_open) {                                                                                              // | || [B.2] TM_FLPIF  ||
        if (omni_reg_flush_plane(&pcur, pmask, porig, planes_seen, out, &trace) != OMNI_SCAN_OK) {                   // | || [B.2] TM_FLP    ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.2] TM_FLPR   ||
        }                                                                                                            // | || [B.2] TM_FLPE   ||
        plane_open = false;                                                                                          // | || [B.2] TM_FLPO   ||
      }                                                                                                              // | || [B.2] TM_FLPEN  ||
      if (reg_open) {                                                                                                // | || [B.2] TM_FLRIF  ||
        if (omni_reg_flush_entry(&rcur, rmask, rorig, regs_seen, out, &trace) != OMNI_SCAN_OK) {                     // | || [B.2] TM_FLR    ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.2] TM_FLRR   ||
        }                                                                                                            // | || [B.2] TM_FLRE   ||
        reg_open = false;                                                                                            // | || [B.2] TM_FLRO   ||
      }                                                                                                              // | || [B.2] TM_FLREN  ||
      if (omni_slice_eq(line, "[layout]")) {                                                                         // | || [B.2] TM_SLAY   ||
        sec = OMNI_REG_TOML_SEC_LAYOUT;                                                                              // | || [B.2] TM_SETL   ||
        trace.header_origin = omni_origin_toml(line_no, line_no);                                                    // | || [B.2] TM_HDROR  ||
      } else if (omni_slice_eq(line, "[[planes]]")) {                                                                // | || [B.2] TM_SPLN   ||
        sec = OMNI_REG_TOML_SEC_PLANES;                                                                              // | || [B.2] TM_SETP   ||
        plane_open = true;                                                                                           // | || [B.2] TM_PO1    ||
        pmask = 0U;                                                                                                  // | || [B.2] TM_PM0    ||
        porig = omni_origin_toml(line_no, line_no);                                                                  // | || [B.2] TM_POR    ||
      } else if (omni_slice_eq(line, "[[registers]]")) {                                                             // | || [B.2] TM_SREG   ||
        sec = OMNI_REG_TOML_SEC_REGISTERS;                                                                           // | || [B.2] TM_SETR   ||
        reg_open = true;                                                                                             // | || [B.2] TM_RO1    ||
        rmask = 0U;                                                                                                  // | || [B.2] TM_RM0    ||
        rorig = omni_origin_toml(line_no, line_no);                                                                  // | || [B.2] TM_ROR    ||
        omni_set_reg_entry(&rcur, 0, "000", "", "", 0U, "", -1, "", "", "");                                         // | || [B.2] TM_RZERO  ||
      } else {                                                                                                       // | || [B.2] TM_SOTH   ||
        sec = OMNI_REG_TOML_SEC_OTHER;                                                                               // | || [B.2] TM_SETO   ||
      }                                                                                                              // | || [B.2] TM_ENDSC  ||
      continue;                                                                                                      // | || [B.2] TM_CONT2  ||
    }                                                                                                                // | || [B.2] TM_ENDHDR ||
    if (!omni_split_once_char(line, '=', &k, &v)) {                                                                  // | || [B.2] TM_KV     ||
      continue;                                                                                                      // | || [B.2] TM_CONT3  ||
    }                                                                                                                // | || [B.2] TM_ENDKV  ||
    k = omni_slice_trim(k);                                                                                          // | || [B.2] TM_KTRM   ||
    v = omni_slice_trim(v);                                                                                          // | || [B.2] TM_VTRM   ||
    if (sec == OMNI_REG_TOML_SEC_LAYOUT) {                                                                           // | || [B.2] TM_INL    ||
      omni_origin_record_line(&trace.header_origin, line_no);                                                        // | || [B.2] TM_LREC   ||
      if (omni_slice_eq(k, "register_address_min") && !omni_parse_i8_slice(v, &out->address_min)) {                  // | || [B.2] TM_L1     ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_L1R    ||
      } else if (omni_slice_eq(k, "register_address_max") &&                                                         // | || [B.2] TM_L2A    ||
                 !omni_parse_i8_slice(v, &out->address_max)) {                                                       // | || [B.2] TM_L2B    ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_L2R    ||
      } else if (omni_slice_eq(k, "register_slots_total") &&                                                         // | || [B.2] TM_L3A    ||
                 !omni_parse_u8_slice(v, &out->slots_total)) {                                                       // | || [B.2] TM_L3B    ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_L3R    ||
      } else if (omni_slice_eq(k, "stored_slots") && !omni_parse_u8_slice(v, &out->stored_slots)) {                  // | || [B.2] TM_L4     ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_L4R    ||
      } else if (omni_slice_eq(k, "word_bytes") && !omni_parse_u8_slice(v, &out->word_bytes)) {                      // | || [B.2] TM_L5     ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_L5R    ||
      } else if (omni_slice_eq(k, "regbank_size_bytes") &&                                                           // | || [B.2] TM_L6A    ||
                 !omni_parse_u16_slice(v, &out->regbank_size_bytes)) {                                               // | || [B.2] TM_L6B    ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.2] TM_L6R    ||
      }                                                                                                              // | || [B.2] TM_LEND   ||
    } else if (sec == OMNI_REG_TOML_SEC_PLANES) {                                                                    // | || [B.2] TM_INP    ||
      omni_origin_record_line(&porig, line_no);                                                                      // | || [B.2] TM_PREC   ||
      if (omni_slice_eq(k, "id")) {                                                                                  // | || [B.2] TM_PID    ||
        if (!omni_unquote_toml(v, &uq) || !omni_parse_plane_id(uq, &pcur.plane)) {                                   // | || [B.2] TM_PIDC   ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.2] TM_PIDR   ||
        }                                                                                                            // | || [B.2] TM_PIDE   ||
        pmask |= 0x01U;                                                                                              // | || [B.2] TM_PM1    ||
      } else if (omni_slice_eq(k, "polarity")) {                                                                     // | || [B.2] TM_PPOL   ||
        if (!omni_parse_i8_slice(v, &pcur.polarity)) {                                                               // | || [B.2] TM_PPOLC  ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.2] TM_PPOLR  ||
        }                                                                                                            // | || [B.2] TM_PPOLE  ||
        pmask |= 0x02U;                                                                                              // | || [B.2] TM_PM2    ||
      } else if (omni_slice_eq(k, "index_min")) {                                                                    // | || [B.2] TM_PMIN   ||
        if (!omni_parse_i8_slice(v, &pcur.index_min)) {                                                              // | || [B.2] TM_PMINC  ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.2] TM_PMINR  ||
        }                                                                                                            // | || [B.2] TM_PMINE  ||
        pmask |= 0x04U;                                                                                              // | || [B.2] TM_PM4    ||
      } else if (omni_slice_eq(k, "index_max")) {                                                                    // | || [B.2] TM_PMAX   ||
        if (!omni_parse_i8_slice(v, &pcur.index_max)) {                                                              // | || [B.2] TM_PMAXC  ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.2] TM_PMAXR  ||
        }                                                                                                            // | || [B.2] TM_PMAXE  ||
        pmask |= 0x08U;                                                                                              // | || [B.2] TM_PM8    ||
      }                                                                                                              // | || [B.2] TM_PEND   ||
    } else if (sec == OMNI_REG_TOML_SEC_REGISTERS) {                                                                 // | || [B.2] TM_INR    ||
      omni_origin_record_line(&rorig, line_no);                                                                      // | || [B.2] TM_RREC   ||
      if (omni_slice_eq(k, "index")) {                                                                               // | || [B.2] TM_RIDX   ||
        if (!omni_parse_i8_slice(v, &rcur.index)) {                                                                  // | || [B.2] TM_RIDXC  ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.2] TM_RIDXR  ||
        }                                                                                                            // | || [B.2] TM_RIDXE  ||
        rmask |= 0x001U;                                                                                             // | || [B.2] TM_RM1    ||
      } else if (omni_slice_eq(k, "tribble")) {                                                                      // | || [B.2] TM_RTRI   ||
        if (!omni_unquote_toml(v, &uq) || !omni_parse_tribble_slice(uq, rcur.tribble)) {                             // | || [B.2] TM_RTRIC  ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.2] TM_RTRIR  ||
        }                                                                                                            // | || [B.2] TM_RTRIE  ||
        rmask |= 0x002U;                                                                                             // | || [B.2] TM_RM2    ||
      } else if (omni_slice_eq(k, "code")) {                                                                         // | || [B.2] TM_RCOD   ||
        if (!omni_unquote_toml(v, &uq)) {                                                                            // | || [B.2] TM_RCODU  ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.2] TM_RCODR1 ||
        }                                                                                                            // | || [B.2] TM_RCODE1 ||
        rcur.code_len = omni_copy_slice_fixed(rcur.code, 8U, uq);                                                    // | || [B.2] TM_RCODC  ||
        if (rcur.code_len == 0U) {                                                                                   // | || [B.2] TM_RCODZ  ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.2] TM_RCODR2 ||
        }                                                                                                            // | || [B.2] TM_RCODE2 ||
        rmask |= 0x004U;                                                                                             // | || [B.2] TM_RM4    ||
      } else if (omni_slice_eq(k, "name")) {                                                                         // | || [B.2] TM_RNAM   ||
        if (!omni_unquote_toml(v, &uq)) {                                                                            // | || [B.2] TM_RNAMU  ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.2] TM_RNAMR1 ||
        }                                                                                                            // | || [B.2] TM_RNAME1 ||
        rcur.name_len = omni_copy_slice_fixed(rcur.name, 16U, uq);                                                   // | || [B.2] TM_RNAMC  ||
        if (rcur.name_len == 0U) {                                                                                   // | || [B.2] TM_RNAMZ  ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.2] TM_RNAMR2 ||
        }                                                                                                            // | || [B.2] TM_RNAME2 ||
        rmask |= 0x008U;                                                                                             // | || [B.2] TM_RM8    ||
      } else if (omni_slice_eq(k, "plane")) {                                                                        // | || [B.2] TM_RPLN   ||
        if (!omni_unquote_toml(v, &uq) || !omni_parse_plane_id(uq, &rcur.plane)) {                                   // | || [B.2] TM_RPLNC  ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.2] TM_RPLNR  ||
        }                                                                                                            // | || [B.2] TM_RPLNE  ||
        rmask |= 0x010U;                                                                                             // | || [B.2] TM_RM10   ||
      } else if (omni_slice_eq(k, "group")) {                                                                        // | || [B.2] TM_RGRP   ||
        if (!omni_unquote_toml(v, &uq)) {                                                                            // | || [B.2] TM_RGRPU  ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.2] TM_RGRPR1 ||
        }                                                                                                            // | || [B.2] TM_RGRPE1 ||
        rcur.group_len = omni_copy_slice_fixed(rcur.group, 16U, uq);                                                 // | || [B.2] TM_RGRPC  ||
        if (rcur.group_len == 0U) {                                                                                  // | || [B.2] TM_RGRPZ  ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.2] TM_RGRPR2 ||
        }                                                                                                            // | || [B.2] TM_RGRPE2 ||
        rmask |= 0x020U;                                                                                             // | || [B.2] TM_RM20   ||
      } else if (omni_slice_eq(k, "storage_offset_bytes")) {                                                         // | || [B.2] TM_ROFF   ||
        if (!omni_parse_i16_slice(v, &rcur.storage_offset_bytes)) {                                                  // | || [B.2] TM_ROFFC  ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.2] TM_ROFFR  ||
        }                                                                                                            // | || [B.2] TM_ROFFE  ||
        rmask |= 0x040U;                                                                                             // | || [B.2] TM_RM40   ||
      } else if (omni_slice_eq(k, "x86_64")) {                                                                       // | || [B.2] TM_RX86   ||
        if (!omni_unquote_toml(v, &uq)) {                                                                            // | || [B.2] TM_RX86U  ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.2] TM_RX86R1 ||
        }                                                                                                            // | || [B.2] TM_RX86E1 ||
        rcur.x86_64_len = omni_copy_slice_fixed(rcur.x86_64, 16U, uq);                                               // | || [B.2] TM_RX86C  ||
        if (rcur.x86_64_len == 0U) {                                                                                 // | || [B.2] TM_RX86Z  ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.2] TM_RX86R2 ||
        }                                                                                                            // | || [B.2] TM_RX86E2 ||
        rmask |= 0x080U;                                                                                             // | || [B.2] TM_RM80   ||
      } else if (omni_slice_eq(k, "arm64")) {                                                                        // | || [B.2] TM_RARM   ||
        if (!omni_unquote_toml(v, &uq)) {                                                                            // | || [B.2] TM_RARMU  ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.2] TM_RARMR1 ||
        }                                                                                                            // | || [B.2] TM_RARME1 ||
        rcur.arm64_len = omni_copy_slice_fixed(rcur.arm64, 16U, uq);                                                 // | || [B.2] TM_RARMC  ||
        if (rcur.arm64_len == 0U) {                                                                                  // | || [B.2] TM_RARMZ  ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.2] TM_RARMR2 ||
        }                                                                                                            // | || [B.2] TM_RARME2 ||
        rmask |= 0x100U;                                                                                             // | || [B.2] TM_RM100  ||
      } else if (omni_slice_eq(k, "riscv64")) {                                                                      // | || [B.2] TM_RRV    ||
        if (!omni_unquote_toml(v, &uq)) {                                                                            // | || [B.2] TM_RRVU   ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.2] TM_RRVR1  ||
        }                                                                                                            // | || [B.2] TM_RRVE1  ||
        rcur.riscv64_len = omni_copy_slice_fixed(rcur.riscv64, 16U, uq);                                             // | || [B.2] TM_RRVC   ||
        if (rcur.riscv64_len == 0U) {                                                                                // | || [B.2] TM_RRVZ   ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.2] TM_RRVR2  ||
        }                                                                                                            // | || [B.2] TM_RRVE2  ||
        rmask |= 0x200U;                                                                                             // | || [B.2] TM_RM200  ||
      }                                                                                                              // | || [B.2] TM_REND   ||
    }                                                                                                                // | || [B.2] TM_ENDSEC ||
  }                                                                                                                  // | || [B.2] TM_ENDLP  ||
  if (plane_open &&                                                                                                  // | || [B.2] TM_EOFP   ||
      omni_reg_flush_plane(&pcur, pmask, porig, planes_seen, out, &trace) != OMNI_SCAN_OK) {                         // | || [B.2] TM_EOFP1  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.2] TM_EOFPR  ||
  }                                                                                                                  // | || [B.2] TM_EOFPE  ||
  if (reg_open &&                                                                                                    // | || [B.2] TM_EOFR   ||
      omni_reg_flush_entry(&rcur, rmask, rorig, regs_seen, out, &trace) != OMNI_SCAN_OK) {                           // | || [B.2] TM_EOFR1  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.2] TM_EOFRR  ||
  }                                                                                                                  // | || [B.2] TM_EOFRE  ||
  for (i = 0U; i < OMNI_REG_PLANE_COUNT; ++i) {                                                                      // | || [B.2] TM_CHKPLP ||
    if (!planes_seen[i]) {                                                                                           // | || [B.2] TM_CHKP   ||
      return OMNI_SCAN_ERR_PARITY;                                                                                   // | || [B.2] TM_CHKPR  ||
    }                                                                                                                // | || [B.2] TM_CHKPE  ||
  }                                                                                                                  // | || [B.2] TM_ENDPLP ||
  for (i = 0U; i < OMNI_REG_SLOTS_TOTAL; ++i) {                                                                      // | || [B.2] TM_CHKRLP ||
    if (!regs_seen[i]) {                                                                                             // | || [B.2] TM_CHKR   ||
      return OMNI_SCAN_ERR_PARITY;                                                                                   // | || [B.2] TM_CHKRR  ||
    }                                                                                                                // | || [B.2] TM_CHKRE  ||
  }                                                                                                                  // | || [B.2] TM_ENDRLP ||
  vst = omni_validate_reg_table_c(out);                                                                              // | || [B.2] TM_VAL    ||
  if (vst == OMNI_SCAN_OK && trace_out != OMNI_NULL) {                                                               // | || [B.2] TM_OUTIF  ||
    *trace_out = trace;                                                                                              // | || [B.2] TM_OUT    ||
  }                                                                                                                  // | || [B.2] TM_OUTEND ||
  return vst;                                                                                                        // | || [B.2] TM_RET    ||
}                                                                                                                    // | || [B.2] END_TOMLT ||
/** @brief Parses registers.toml into omnicode_reg_table_t without trace output. */                                  // | || [B.2] DOC_TOML  ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_registers_toml(                                    // | || [B.2] FN_TOML   ||
    const char *buf,                                                                                                 // | || [B.2] T_P1      ||
    size_t len,                                                                                                      // | || [B.2] T_P2      ||
    omnicode_reg_table_t *out) OMNI_NOEXCEPT {                                                                       // | || [B.2] T_P3      ||
  return omni_parse_registers_toml_with_trace(buf, len, out, OMNI_NULL);                                             // | || [B.2] T_CALL    ||
}                                                                                                                    // | || [B.2] END_TOML  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||                                                                                                                     || [B.3] OPEN      ||
// || +---[ B.3: {Circle} Geometric .tablet Registers Vault Reader | Z=0 COGS ]-----------------------------------------+ || [B.3] Z=0 BOX   ||
// || | Enforces 143/140/100 vault colliders, W^X passivity, 5-Block order, and ROOM 2.2/2.3/3.1..3.4 cells.            | || [B.3] ROLE      ||
/** @brief Parses one ROOM 2.2 layout cell pair and optional gutter RegBank byte size. */                            // | || [B.3] DOC_R22   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_reg_r22(                                           // | || [B.3] FN_R22    ||
    omni_slice_t pair,                                                                                               // | || [B.3] R22_P1    ||
    omni_slice_t gutter,                                                                                             // | || [B.3] R22_P2    ||
    omnicode_reg_table_t *out) OMNI_NOEXCEPT {                                                                       // | || [B.3] R22_P3    ||
  omni_slice_t k;                                                                                                    // | || [B.3] R22_K     ||
  omni_slice_t v;                                                                                                    // | || [B.3] R22_V     ||
  int sz_pos = -1;                                                                                                   // | || [B.3] R22_SZ    ||
  if (out == OMNI_NULL) {                                                                                            // | || [B.3] R22_NULL  ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.3] R22_RETN  ||
  }                                                                                                                  // | || [B.3] R22_ENDN  ||
  sz_pos = omni_slice_find_str(gutter, "size:");                                                                     // | || [B.3] R22_FSZ   ||
  if (sz_pos >= 0) {                                                                                                 // | || [B.3] R22_GSZ   ||
    omni_slice_t gs;                                                                                                 // | || [B.3] R22_GS    ||
    gs.ptr = gutter.ptr + (size_t)sz_pos + 5U;                                                                       // | || [B.3] R22_GSP   ||
    gs.len = gutter.len - (size_t)sz_pos - 5U;                                                                       // | || [B.3] R22_GSL   ||
    if (!omni_parse_u16_slice(omni_leading_token(gs), &out->regbank_size_bytes)) {                                   // | || [B.3] R22_GSCHK ||
      return OMNI_SCAN_ERR_PARITY;                                                                                   // | || [B.3] R22_GSRET ||
    }                                                                                                                // | || [B.3] R22_GSEND ||
  }                                                                                                                  // | || [B.3] R22_ENDG  ||
  if (!omni_split_once_char(pair, ':', &k, &v)) {                                                                    // | || [B.3] R22_SPLIT ||
    return OMNI_SCAN_OK;                                                                                             // | || [B.3] R22_NOPR  ||
  }                                                                                                                  // | || [B.3] R22_ENDS  ||
  k = omni_slice_trim(k);                                                                                            // | || [B.3] R22_KTRM  ||
  v = omni_slice_trim(v);                                                                                            // | || [B.3] R22_VTRM  ||
  if (omni_slice_eq(k, "register_address")) {                                                                        // | || [B.3] R22_ADDR  ||
    omni_slice_t lo;                                                                                                 // | || [B.3] R22_LO    ||
    omni_slice_t hi;                                                                                                 // | || [B.3] R22_HI    ||
    if (!omni_split_once_dots(v, &lo, &hi) || !omni_parse_i8_slice(lo, &out->address_min) ||                         // | || [B.3] R22_RNG1  ||
        !omni_parse_i8_slice(hi, &out->address_max)) {                                                               // | || [B.3] R22_RNG2  ||
      return OMNI_SCAN_ERR_PARITY;                                                                                   // | || [B.3] R22_RNGR  ||
    }                                                                                                                // | || [B.3] R22_RNGE  ||
  } else if (omni_slice_eq(k, "total_slots")) {                                                                      // | || [B.3] R22_TOT   ||
    if (!omni_parse_u8_slice(omni_leading_token(v), &out->slots_total)) {                                            // | || [B.3] R22_TOTC  ||
      return OMNI_SCAN_ERR_PARITY;                                                                                   // | || [B.3] R22_TOTR  ||
    }                                                                                                                // | || [B.3] R22_TOTE  ||
  } else if (omni_slice_eq(k, "stored_slots")) {                                                                     // | || [B.3] R22_STOR  ||
    if (!omni_parse_u8_slice(omni_leading_token(v), &out->stored_slots)) {                                           // | || [B.3] R22_STORC ||
      return OMNI_SCAN_ERR_PARITY;                                                                                   // | || [B.3] R22_STORR ||
    }                                                                                                                // | || [B.3] R22_STORE ||
  } else if (omni_slice_eq(k, "word_width")) {                                                                       // | || [B.3] R22_WW    ||
    int lp = omni_slice_find_char(v, '(');                                                                           // | || [B.3] R22_LP    ||
    if (lp >= 0) {                                                                                                   // | || [B.3] R22_LPIF  ||
      omni_slice_t tail;                                                                                             // | || [B.3] R22_TAIL  ||
      int bp = -1;                                                                                                   // | || [B.3] R22_BP    ||
      tail.ptr = v.ptr + (size_t)lp + 1U;                                                                            // | || [B.3] R22_TP    ||
      tail.len = v.len - (size_t)lp - 1U;                                                                            // | || [B.3] R22_TL    ||
      bp = omni_slice_find_char(tail, 'B');                                                                          // | || [B.3] R22_FBP   ||
      if (bp > 0) {                                                                                                  // | || [B.3] R22_BPIF  ||
        tail.len = (size_t)bp;                                                                                       // | || [B.3] R22_SETL  ||
        if (!omni_parse_u8_slice(tail, &out->word_bytes)) {                                                          // | || [B.3] R22_WBCK  ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.3] R22_WBRE  ||
        }                                                                                                            // | || [B.3] R22_WBEN  ||
      }                                                                                                              // | || [B.3] R22_BEND  ||
    }                                                                                                                // | || [B.3] R22_LPEND ||
  }                                                                                                                  // | || [B.3] R22_ENDK  ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.3] R22_OK    ||
}                                                                                                                    // | || [B.3] END_R22   ||
/** @brief Parses geometric registers.tablet into omnicode_reg_table_t and optional trace. */                        // | || [B.3] DOC_TABT  ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_registers_tablet_with_trace(                       // | || [B.3] FN_TABT   ||
    const char *buf,                                                                                                 // | || [B.3] TB_P1     ||
    size_t len,                                                                                                      // | || [B.3] TB_P2     ||
    omnicode_reg_table_t *out,                                                                                       // | || [B.3] TB_P3     ||
    omnicode_reg_trace_t *trace_out) OMNI_NOEXCEPT {                                                                 // | || [B.3] TB_P4     ||
  size_t cursor = 0U;                                                                                                // | || [B.3] TB_CUR    ||
  size_t line_no = 0U;                                                                                               // | || [B.3] TB_LNO    ||
  omni_slice_t line;                                                                                                 // | || [B.3] TB_LINE   ||
  uint8_t next_block = 1U;                                                                                           // | || [B.3] TB_NBLK   ||
  uint8_t cur_block = 0U;                                                                                            // | || [B.3] TB_CBLK   ||
  uint8_t rmaj = 0U;                                                                                                 // | || [B.3] TB_RMAJ   ||
  uint8_t rmin = 0U;                                                                                                 // | || [B.3] TB_RMIN   ||
  bool wx_safe = false;                                                                                              // | || [B.3] TB_WX     ||
  bool planes_seen[OMNI_REG_PLANE_COUNT] = {false, false, false, false};                                             // | || [B.3] TB_PSEEN  ||
  bool regs_seen[OMNI_REG_SLOTS_TOTAL] = {false};                                                                    // | || [B.3] TB_RSEEN  ||
  omnicode_reg_trace_t trace;                                                                                        // | || [B.3] TB_TRC    ||
  enum omnicode_scan_status vst;                                                                                     // | || [B.3] TB_VST    ||
  size_t i = 0U;                                                                                                     // | || [B.3] TB_I      ||
  if (!omni_validate_ascii_span(buf, len) || out == OMNI_NULL) {                                                     // | || [B.3] TB_NULL   ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.3] TB_RETN   ||
  }                                                                                                                  // | || [B.3] TB_ENDN   ||
  omni_reg_table_zero(out);                                                                                          // | || [B.3] TB_ZOUT   ||
  omni_reg_trace_zero(&trace, (uint8_t)OMNI_FMT_TABLET);                                                             // | || [B.3] TB_ZTRC   ||
  while (omni_next_line(buf, len, &cursor, &line)) {                                                                 // | || [B.3] TB_LOOP   ||
    omni_slice_t inner;                                                                                              // | || [B.3] TB_INN    ||
    omni_slice_t gutter;                                                                                             // | || [B.3] TB_GUT    ||
    bool is_body = false;                                                                                            // | || [B.3] TB_BODY   ||
    enum omnicode_scan_status st;                                                                                    // | || [B.3] TB_ST     ||
    uint8_t bno = 0U;                                                                                                // | || [B.3] TB_BNO    ||
    uint8_t tmaj = 0U;                                                                                               // | || [B.3] TB_TMAJ   ||
    uint8_t tmin = 0U;                                                                                               // | || [B.3] TB_TMIN   ||
    line_no += 1U;                                                                                                   // | || [B.3] TB_INC    ||
    trace.lines_scanned = (line_no > 65535U) ? 65535U : (uint16_t)line_no;                                           // | || [B.3] TB_SCNT   ||
    if (line.len == 0U && cursor > len) {                                                                            // | || [B.3] TB_EOF    ||
      continue;                                                                                                      // | || [B.3] TB_CONT1  ||
    }                                                                                                                // | || [B.3] TB_EEOF   ||
    st = omni_validate_tablet_row(line, line_no, &inner, &gutter, &is_body);                                         // | || [B.3] TB_VROW   ||
    if (st != OMNI_SCAN_OK) {                                                                                        // | || [B.3] TB_STERR  ||
      return st;                                                                                                     // | || [B.3] TB_STRE   ||
    }                                                                                                                // | || [B.3] TB_STEND  ||
    if (!is_body) {                                                                                                  // | || [B.3] TB_NBODY  ||
      continue;                                                                                                      // | || [B.3] TB_CONT2  ||
    }                                                                                                                // | || [B.3] TB_EBODY  ||
    if (omni_parse_block_marker(inner, &bno)) {                                                                      // | || [B.3] TB_BLK    ||
      if (bno != next_block) {                                                                                       // | || [B.3] TB_BLKORD ||
        return OMNI_SCAN_ERR_WX_HALT;                                                                                // | || [B.3] TB_BLKR   ||
      }                                                                                                              // | || [B.3] TB_BLKE   ||
      cur_block = bno;                                                                                               // | || [B.3] TB_SETCB  ||
      next_block += 1U;                                                                                              // | || [B.3] TB_INCNB  ||
      rmaj = 0U;                                                                                                     // | || [B.3] TB_ZMAJ   ||
      rmin = 0U;                                                                                                     // | || [B.3] TB_ZMIN   ||
      continue;                                                                                                      // | || [B.3] TB_CONT3  ||
    }                                                                                                                // | || [B.3] TB_ENDBLK ||
    if (cur_block == 1U &&                                                                                           // | || [B.3] TB_WX1    ||
        (omni_slice_contains(gutter, "wx_safe") || omni_slice_contains(gutter, "pure_data") ||                       // | || [B.3] TB_WX2    ||
         omni_slice_contains(inner, "wx_safe"))) {                                                                   // | || [B.3] TB_WX3    ||
      wx_safe = true;                                                                                                // | || [B.3] TB_WXSET  ||
    }                                                                                                                // | || [B.3] TB_WXEND  ||
    if (omni_parse_room_marker(inner, &tmaj, &tmin)) {                                                               // | || [B.3] TB_ROOM   ||
      rmaj = tmaj;                                                                                                   // | || [B.3] TB_SETRJ  ||
      rmin = tmin;                                                                                                   // | || [B.3] TB_SETRN  ||
      continue;                                                                                                      // | || [B.3] TB_CONT4  ||
    }                                                                                                                // | || [B.3] TB_EROOOM ||
    if (cur_block == 2U && rmaj == 2U && rmin == 2U) {                                                               // | || [B.3] TB_R22IF  ||
      omni_slice_t c[2];                                                                                             // | || [B.3] TB_R22C   ||
      if (omni_split_pipes(inner, c, 2U)) {                                                                          // | || [B.3] TB_R22SP  ||
        if (omni_parse_reg_r22(c[0], gutter, out) != OMNI_SCAN_OK ||                                                 // | || [B.3] TB_R22P0  ||
            omni_parse_reg_r22(c[1], gutter, out) != OMNI_SCAN_OK) {                                                 // | || [B.3] TB_R22P1  ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.3] TB_R22RE  ||
        }                                                                                                            // | || [B.3] TB_R22EN  ||
        if (trace.header_origin.line_start == 0U) {                                                                  // | || [B.3] TB_R22OR1 ||
          trace.header_origin = omni_origin_tablet(                                                                  // | || [B.3] TB_R22OR2 ||
              (uint8_t)OMNI_ZONE_TABLET_INNER_GUTTER, cur_block, rmaj, rmin, line_no);                               // | || [B.3] TB_R22OR3 ||
        } else {                                                                                                     // | || [B.3] TB_R22OR4 ||
          omni_origin_record_line(&trace.header_origin, line_no);                                                    // | || [B.3] TB_R22OR5 ||
        }                                                                                                            // | || [B.3] TB_R22OR6 ||
      }                                                                                                              // | || [B.3] TB_R22END ||
    } else if (cur_block == 2U && rmaj == 2U && rmin == 3U) {                                                        // | || [B.3] TB_R23IF  ||
      omni_slice_t c[5];                                                                                             // | || [B.3] TB_R23C   ||
      if (omni_split_pipes(inner, c, 5U)) {                                                                          // | || [B.3] TB_R23SP  ||
        uint8_t pid = 0U;                                                                                            // | || [B.3] TB_PID    ||
        int8_t pol = 0;                                                                                              // | || [B.3] TB_POL    ||
        int8_t imin = 0;                                                                                             // | || [B.3] TB_IMIN   ||
        int8_t imax = 0;                                                                                             // | || [B.3] TB_IMAX   ||
        omni_slice_t lo;                                                                                             // | || [B.3] TB_LO     ||
        omni_slice_t hi;                                                                                             // | || [B.3] TB_HI     ||
        if (omni_slice_eq(c[0], "PLANE")) {                                                                          // | || [B.3] TB_R23HD  ||
          continue;                                                                                                  // | || [B.3] TB_R23CT  ||
        }                                                                                                            // | || [B.3] TB_R23HE  ||
        if (!omni_parse_plane_id(c[0], &pid) || !omni_parse_i8_slice(c[1], &pol) ||                                  // | || [B.3] TB_R23P1  ||
            !omni_split_once_dots(c[2], &lo, &hi) || !omni_parse_i8_slice(lo, &imin) ||                              // | || [B.3] TB_R23P2  ||
            !omni_parse_i8_slice(hi, &imax) || planes_seen[pid]) {                                                   // | || [B.3] TB_R23P3  ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.3] TB_R23RE  ||
        }                                                                                                            // | || [B.3] TB_R23EN  ||
        planes_seen[pid] = true;                                                                                     // | || [B.3] TB_PSET0  ||
        out->planes[pid].plane = pid;                                                                                // | || [B.3] TB_PSET1  ||
        out->planes[pid].polarity = pol;                                                                             // | || [B.3] TB_PSET2  ||
        out->planes[pid].index_min = imin;                                                                           // | || [B.3] TB_PSET3  ||
        out->planes[pid].index_max = imax;                                                                           // | || [B.3] TB_PSET4  ||
        trace.plane_origins[pid] = omni_origin_tablet(                                                               // | || [B.3] TB_POR1   ||
            (uint8_t)OMNI_ZONE_TABLET_INNER, cur_block, rmaj, rmin, line_no);                                        // | || [B.3] TB_POR2   ||
      }                                                                                                              // | || [B.3] TB_R23END ||
    } else if (cur_block == 3U && rmaj == 3U && rmin >= 1U && rmin <= 4U) {                                          // | || [B.3] TB_R3IF   ||
      omni_slice_t c8[8];                                                                                            // | || [B.3] TB_C8     ||
      omni_slice_t c[7];                                                                                             // | || [B.3] TB_C7     ||
      bool has_row = omni_split_pipes(inner, c8, 8U);                                                                // | || [B.3] TB_HROW   ||
      if (has_row) {                                                                                                 // | || [B.3] TB_C8IF   ||
        size_t ci = 0U;                                                                                              // | || [B.3] TB_CI     ||
        for (ci = 0U; ci < 7U; ++ci) {                                                                               // | || [B.3] TB_C8LP   ||
          c[ci] = c8[ci];                                                                                            // | || [B.3] TB_C8CP   ||
        }                                                                                                            // | || [B.3] TB_C8ELP  ||
      } else {                                                                                                       // | || [B.3] TB_C8EL   ||
        has_row = omni_split_pipes(inner, c, 7U);                                                                    // | || [B.3] TB_C7SP   ||
      }                                                                                                              // | || [B.3] TB_C7EN   ||
      if (has_row) {                                                                                                 // | || [B.3] TB_ROWIF  ||
        int8_t ridx = 0;                                                                                             // | || [B.3] TB_RIDX   ||
        int16_t off = 0;                                                                                             // | || [B.3] TB_ROFF   ||
        int slot = -1;                                                                                               // | || [B.3] TB_RSLT   ||
        omni_slice_t gtag;                                                                                           // | || [B.3] TB_GTAG   ||
        omni_slice_t code_sl;                                                                                        // | || [B.3] TB_CSL    ||
        omni_slice_t grp_sl;                                                                                         // | || [B.3] TB_GSL    ||
        omnicode_reg_spec_t rs;                                                                                      // | || [B.3] TB_RS     ||
        if (omni_slice_eq(c[0], "IDX")) {                                                                            // | || [B.3] TB_RHD    ||
          continue;                                                                                                  // | || [B.3] TB_RCT    ||
        }                                                                                                            // | || [B.3] TB_RHDE   ||
        if (!omni_parse_i8_slice(c[0], &ridx) || !omni_parse_tribble_slice(c[1], rs.tribble) ||                      // | || [B.3] TB_RP1    ||
            !omni_parse_i16_slice(c[3], &off) || !omni_extract_gutter_bracket(gutter, &gtag) ||                      // | || [B.3] TB_RP2    ||
            !omni_split_code_group(gtag, &code_sl, &grp_sl)) {                                                       // | || [B.3] TB_RP3    ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.3] TB_RPRE   ||
        }                                                                                                            // | || [B.3] TB_RPEN   ||
        slot = omni_reg_canonical_slot(ridx);                                                                        // | || [B.3] TB_RSLOT  ||
        if (slot < 0 || regs_seen[(size_t)slot]) {                                                                   // | || [B.3] TB_RSCHK  ||
          return OMNI_SCAN_ERR_PARITY;                                                                               // | || [B.3] TB_RSRET  ||
        }                                                                                                            // | || [B.3] TB_RSEND  ||
        regs_seen[(size_t)slot] = true;                                                                              // | || [B.3] TB_RSEEN1 ||
        rs.index = ridx;                                                                                             // | || [B.3] TB_S_IDX  ||
        rs.plane = (uint8_t)(rmin - 1U);                                                                             // | || [B.3] TB_S_PLN  ||
        rs.storage_offset_bytes = off;                                                                               // | || [B.3] TB_S_OFF  ||
        rs.code_len = omni_copy_slice_fixed(rs.code, 8U, code_sl);                                                   // | || [B.3] TB_S_COD  ||
        rs.name_len = omni_copy_slice_fixed(rs.name, 16U, c[2]);                                                     // | || [B.3] TB_S_NAM  ||
        rs.group_len = omni_copy_slice_fixed(rs.group, 16U, grp_sl);                                                 // | || [B.3] TB_S_GRP  ||
        rs.x86_64_len = omni_copy_slice_fixed(rs.x86_64, 16U, c[4]);                                                 // | || [B.3] TB_S_X86  ||
        rs.arm64_len = omni_copy_slice_fixed(rs.arm64, 16U, c[5]);                                                   // | || [B.3] TB_S_ARM  ||
        rs.riscv64_len = omni_copy_slice_fixed(rs.riscv64, 16U, c[6]);                                               // | || [B.3] TB_S_RV   ||
        if (rs.code_len == 0U || rs.name_len == 0U || rs.group_len == 0U || rs.x86_64_len == 0U ||                   // | || [B.3] TB_LCHK1  ||
            rs.arm64_len == 0U || rs.riscv64_len == 0U) {                                                            // | || [B.3] TB_LCHK2  ||
          return OMNI_SCAN_ERR_BOUNDS;                                                                               // | || [B.3] TB_LRET   ||
        }                                                                                                            // | || [B.3] TB_LEND   ||
        out->entries[(size_t)slot] = rs;                                                                             // | || [B.3] TB_RSET   ||
        trace.entry_origins[(size_t)slot] = omni_origin_tablet(                                                      // | || [B.3] TB_ROR1   ||
            (uint8_t)OMNI_ZONE_TABLET_INNER_GUTTER, cur_block, rmaj, rmin, line_no);                                 // | || [B.3] TB_ROR2   ||
      }                                                                                                              // | || [B.3] TB_ROWEND ||
    }                                                                                                                // | || [B.3] TB_R3END  ||
  }                                                                                                                  // | || [B.3] TB_ENDLP  ||
  if (next_block <= 5U || !wx_safe) {                                                                                // | || [B.3] TB_WXCHK  ||
    return OMNI_SCAN_ERR_WX_HALT;                                                                                    // | || [B.3] TB_WXRET  ||
  }                                                                                                                  // | || [B.3] TB_WXE    ||
  for (i = 0U; i < OMNI_REG_PLANE_COUNT; ++i) {                                                                      // | || [B.3] TB_PCHKLP ||
    if (!planes_seen[i]) {                                                                                           // | || [B.3] TB_PCHK   ||
      return OMNI_SCAN_ERR_PARITY;                                                                                   // | || [B.3] TB_PCHKR  ||
    }                                                                                                                // | || [B.3] TB_PCHKE  ||
  }                                                                                                                  // | || [B.3] TB_PENDLP ||
  for (i = 0U; i < OMNI_REG_SLOTS_TOTAL; ++i) {                                                                      // | || [B.3] TB_RCHKLP ||
    if (!regs_seen[i]) {                                                                                             // | || [B.3] TB_RCHK   ||
      return OMNI_SCAN_ERR_PARITY;                                                                                   // | || [B.3] TB_RCHKR  ||
    }                                                                                                                // | || [B.3] TB_RCHKE  ||
  }                                                                                                                  // | || [B.3] TB_RENDLP ||
  vst = omni_validate_reg_table_c(out);                                                                              // | || [B.3] TB_VAL    ||
  if (vst == OMNI_SCAN_OK && trace_out != OMNI_NULL) {                                                               // | || [B.3] TB_OUTIF  ||
    *trace_out = trace;                                                                                              // | || [B.3] TB_OUT    ||
  }                                                                                                                  // | || [B.3] TB_OUTEND ||
  return vst;                                                                                                        // | || [B.3] TB_RET    ||
}                                                                                                                    // | || [B.3] END_TABT  ||
/** @brief Parses geometric registers.tablet into omnicode_reg_table_t without trace output. */                      // | || [B.3] DOC_TAB   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_registers_tablet(                                  // | || [B.3] FN_TAB    ||
    const char *buf,                                                                                                 // | || [B.3] TB2_P1    ||
    size_t len,                                                                                                      // | || [B.3] TB2_P2    ||
    omnicode_reg_table_t *out) OMNI_NOEXCEPT {                                                                       // | || [B.3] TB2_P3    ||
  return omni_parse_registers_tablet_with_trace(buf, len, out, OMNI_NULL);                                           // | || [B.3] TB2_CALL  ||
}                                                                                                                    // | || [B.3] END_TAB   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||                                                                                                                     || [B.4] OPEN      ||
// || +---[ B.4: [Square] Register Entry & Table Bitwise Equality Comparators | Z=0 COGS ]------------------------------+ || [B.4] Z=0 BOX   ||
// || | Checks active lengths before byte spans and guards all pointers against OMNI_NULL cleanly.                      | || [B.4] ROLE      ||
/** @brief Compares two omnicode_reg_spec_t slots over their active fields and lengths. */                           // | || [B.4] DOC_SEQ   ||
OMNI_NODISCARD static inline bool omni_reg_spec_equal(                                                               // | || [B.4] FN_SEQ    ||
    const omnicode_reg_spec_t *x,                                                                                    // | || [B.4] SEQ_P1    ||
    const omnicode_reg_spec_t *y) OMNI_NOEXCEPT {                                                                    // | || [B.4] SEQ_P2    ||
  if (x == OMNI_NULL || y == OMNI_NULL) {                                                                            // | || [B.4] SEQ_NULL  ||
    return false;                                                                                                    // | || [B.4] SEQ_RET0  ||
  }                                                                                                                  // | || [B.4] SEQ_ENDN  ||
  if (x->index != y->index || x->plane != y->plane ||                                                                // | || [B.4] SEQ_HDR1  ||
      x->storage_offset_bytes != y->storage_offset_bytes ||                                                          // | || [B.4] SEQ_HDR2  ||
      !omni_fixed_bytes_equal(x->tribble, y->tribble, 3U)) {                                                         // | || [B.4] SEQ_HDR3  ||
    return false;                                                                                                    // | || [B.4] SEQ_RETH  ||
  }                                                                                                                  // | || [B.4] SEQ_ENDH  ||
  if (x->code_len != y->code_len || x->name_len != y->name_len || x->group_len != y->group_len ||                    // | || [B.4] SEQ_LEN1  ||
      x->x86_64_len != y->x86_64_len || x->arm64_len != y->arm64_len ||                                              // | || [B.4] SEQ_LEN2A ||
      x->riscv64_len != y->riscv64_len) {                                                                            // | || [B.4] SEQ_LEN2B ||
    return false;                                                                                                    // | || [B.4] SEQ_RETL  ||
  }                                                                                                                  // | || [B.4] SEQ_ENDL  ||
  return omni_fixed_bytes_equal(x->code, y->code, x->code_len) &&                                                    // | || [B.4] SEQ_CMP1  ||
         omni_fixed_bytes_equal(x->name, y->name, x->name_len) &&                                                    // | || [B.4] SEQ_CMP2  ||
         omni_fixed_bytes_equal(x->group, y->group, x->group_len) &&                                                 // | || [B.4] SEQ_CMP3  ||
         omni_fixed_bytes_equal(x->x86_64, y->x86_64, x->x86_64_len) &&                                              // | || [B.4] SEQ_CMP4  ||
         omni_fixed_bytes_equal(x->arm64, y->arm64, x->arm64_len) &&                                                 // | || [B.4] SEQ_CMP5  ||
         omni_fixed_bytes_equal(x->riscv64, y->riscv64, x->riscv64_len);                                             // | || [B.4] SEQ_CMP6  ||
}                                                                                                                    // | || [B.4] END_SEQ   ||
/** @brief Compares two full 27-slot RegisterTables byte-for-byte with OMNI_NULL protection. */                      // | || [B.4] DOC_TEQ   ||
OMNI_NODISCARD static inline bool omni_reg_tables_equal(                                                             // | || [B.4] FN_TEQ    ||
    const omnicode_reg_table_t *a,                                                                                   // | || [B.4] TEQ_P1    ||
    const omnicode_reg_table_t *b) OMNI_NOEXCEPT {                                                                   // | || [B.4] TEQ_P2    ||
  size_t i = 0U;                                                                                                     // | || [B.4] TEQ_I     ||
  if (a == OMNI_NULL || b == OMNI_NULL) {                                                                            // | || [B.4] TEQ_NULL  ||
    return false;                                                                                                    // | || [B.4] TEQ_RET0  ||
  }                                                                                                                  // | || [B.4] TEQ_ENDN  ||
  if (a->address_min != b->address_min || a->address_max != b->address_max ||                                        // | || [B.4] TEQ_HDR1  ||
      a->slots_total != b->slots_total || a->stored_slots != b->stored_slots ||                                      // | || [B.4] TEQ_HDR2  ||
      a->word_bytes != b->word_bytes || a->regbank_size_bytes != b->regbank_size_bytes) {                            // | || [B.4] TEQ_HDR3  ||
    return false;                                                                                                    // | || [B.4] TEQ_RETH  ||
  }                                                                                                                  // | || [B.4] TEQ_ENDH  ||
  for (i = 0U; i < OMNI_REG_PLANE_COUNT; ++i) {                                                                      // | || [B.4] TEQ_PLP   ||
    if (a->planes[i].plane != b->planes[i].plane ||                                                                  // | || [B.4] TEQ_P1    ||
        a->planes[i].polarity != b->planes[i].polarity ||                                                            // | || [B.4] TEQ_P2    ||
        a->planes[i].index_min != b->planes[i].index_min ||                                                          // | || [B.4] TEQ_P3    ||
        a->planes[i].index_max != b->planes[i].index_max) {                                                          // | || [B.4] TEQ_P4    ||
      return false;                                                                                                  // | || [B.4] TEQ_RETP  ||
    }                                                                                                                // | || [B.4] TEQ_ENDP  ||
  }                                                                                                                  // | || [B.4] TEQ_EPLP  ||
  for (i = 0U; i < OMNI_REG_SLOTS_TOTAL; ++i) {                                                                      // | || [B.4] TEQ_RLP   ||
    if (!omni_reg_spec_equal(&a->entries[i], &b->entries[i])) {                                                      // | || [B.4] TEQ_RCMP  ||
      return false;                                                                                                  // | || [B.4] TEQ_RETR  ||
    }                                                                                                                // | || [B.4] TEQ_ENDR  ||
  }                                                                                                                  // | || [B.4] TEQ_ERLP  ||
  return true;                                                                                                       // | || [B.4] TEQ_OK    ||
}                                                                                                                    // | || [B.4] END_TEQ   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.4] END       ||
// ||                                                                                                                     || [Z:-1] OPEN     ||
// ||   + - [ WHY: Dual-Audience Registers Reader Rationale | Z=-1 SANCTUARY ] -----------------------------------------+ || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Parses both .toml and .tablet schemas into one checked map so neither source can       : || [Z:-1] HUMAN    ||
// ||   :   drift silently behind the scenes.                                                                           : || [Z:-1] HUMAN2   ||
// ||   : For Systems Programmers & Architects: Shared flush helpers, strict 2-token gutter checks, and length-first    : || [Z:-1] ENGINE   ||
// ||   :   equality keep TOML, geometric .tablet, and Rust RegisterTable byte-identical with zero heap allocations.    : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [Z:-1] GATE     ||
// ||   + - [ Contract & Block 4 Handoff | Z=-1 SANCTUARY ] ------------------------------------------------------------+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=4|no_leak=true|zero_heap=true|omni_null=true                  : || [Z:-1] PROMISE  ||
// ||   : BODY --> AUDIT hands dual-format register readers and comparators cleanly to Block 4 QA checks.               : || [Z:-1] READY    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [EXEC] SYNTYNE | AUDIT --> CLOSING | Static, Dual-Reader & Guard Audits           || [Z:+1] AUDIT    ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: {Circle} Audit Contract | Z=-1 SHELL ]-----------------------------------------------------------------+ || [A.0] Z=-1 BOX  ||
// || | @audit_contract archetype=c_header_reader|verify=static_asserts|validate=self_audit                             | || [A.0] CONTRACT  ||
// || | @audit_layers   static_asserts=3|self_audit=true|signal_triad=true|t4_tripwires=true                            | || [A.0] LAYERS    ||
// || | @audit_guarantees zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                               | || [A.0] GUARANT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: {Square} Compile-Time Register Schema & Mask Asserts | Z=0 RIGS ]--------------------------------------+ || [A.1] Z=0 BOX   ||
// || | Three layered static asserts lock 27 slots, 208B RegBank, field masks, and table POD geometry.                  | || [A.1] STATIC    ||
/** @brief Verifies 27 canonical register slots and 208-byte dual-bank footprint at compile time. */                 // | || [A.1] DOC_SA1   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA1_OPEN  ||
    OMNI_REG_SLOTS_TOTAL == 27U && OMNI_REGBANK_SIZE_BYTES == 208U,                                                  // | || [A.1] SA1_COND  ||
    registers_reader_layout_match,                                                                                   // | || [A.1] SA1_NAME  ||
    "Registers reader expects 27 register slots and 208-byte RegBank"                                                // | || [A.1] SA1_MSG   ||
);                                                                                                                   // | || [A.1] SA1_END   ||
/** @brief Verifies TOML field bitmasks and section discriminators fit dual-reader invariants. */                    // | || [A.1] DOC_SA2   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA2_OPEN  ||
    OMNI_REG_PLANE_FIELD_MASK == 0x0FU && OMNI_REG_ENTRY_FIELD_MASK == 0x3FFU &&                                     // | || [A.1] SA2_C1    ||
        OMNI_REG_TOML_SEC_REGISTERS == 3,                                                                            // | || [A.1] SA2_C2    ||
    registers_reader_masks_match,                                                                                    // | || [A.1] SA2_NAME  ||
    "Registers reader bitmasks and TOML section discriminators must match"                                           // | || [A.1] SA2_MSG   ||
);                                                                                                                   // | || [A.1] SA2_END   ||
/** @brief Verifies RegisterTable storage holds 4 plane specs and 27 register specs. */                              // | || [A.1] DOC_SA3   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA3_OPEN  ||
    sizeof(omnicode_reg_table_t) >= (sizeof(omnicode_reg_spec_t) * 27U),                                             // | || [A.1] SA3_COND  ||
    registers_reader_pod_size,                                                                                       // | || [A.1] SA3_NAME  ||
    "Registers table struct must hold at least 27 register specs"                                                    // | || [A.1] SA3_MSG   ||
);                                                                                                                   // | || [A.1] SA3_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: {Square} Runtime Dual-Reader Self-Audit | Z=0 BENCH ]--------------------------------------------------+ || [A.2] Z=0 BOX   ||
// || | Exercises canonical parity, OMNI_NULL guards, W^X halt, plane/tribble decoders & 2-token gutter split.          | || [A.2] SELF_HDR  ||
/** @brief Runs non-destructive self-audit of register readers, decoders & NULL guards. */                           // | || [A.2] DOC_AUDIT ||
OMNI_NODISCARD static inline bool omni_registers_reader_self_audit(void) OMNI_NOEXCEPT {                             // | || [A.2] FN_AUDIT  ||
  omnicode_reg_table_t tbl;                                                                                          // | || [A.2] AUD_TBL   ||
  omnicode_reg_trace_t tr;                                                                                           // | || [A.2] AUD_TR    ||
  uint8_t pid = 0U;                                                                                                  // | || [A.2] AUD_PID   ||
  char tri[4];                                                                                                       // | || [A.2] AUD_TRI   ||
  omni_slice_t s_pid;                                                                                                // | || [A.2] AUD_SPID  ||
  omni_slice_t s_tri;                                                                                                // | || [A.2] AUD_STRI  ||
  omni_slice_t s_ok;                                                                                                 // | || [A.2] AUD_SOK   ||
  omni_slice_t s_bad;                                                                                                // | || [A.2] AUD_SBAD  ||
  omni_slice_t c_sl;                                                                                                 // | || [A.2] AUD_CSL   ||
  omni_slice_t g_sl;                                                                                                 // | || [A.2] AUD_GSL   ||
  const char wx_buf[] = "#!/bin/sh\n";                                                                               // | || [A.2] AUD_WX    ||
  const char empty_buf[] = " \n";                                                                                    // | || [A.2] AUD_EMP   ||
  omni_reg_table_canonical(&tbl);                                                                                    // | || [A.2] AUD_CAN   ||
  if (omni_validate_reg_table_c(&tbl) != OMNI_SCAN_OK) {                                                             // | || [A.2] AUD_VAL   ||
    return false;                                                                                                    // | || [A.2] AUD_VR0   ||
  }                                                                                                                  // | || [A.2] AUD_VEN   ||
  if (!omni_reg_tables_equal(&tbl, &tbl) || omni_reg_tables_equal(&tbl, OMNI_NULL)) {                                // | || [A.2] AUD_EQ    ||
    return false;                                                                                                    // | || [A.2] AUD_ER0   ||
  }                                                                                                                  // | || [A.2] AUD_EEN   ||
  if (omni_validate_reg_table_c(OMNI_NULL) == OMNI_SCAN_OK) {                                                        // | || [A.2] AUD_VNUL  ||
    return false;                                                                                                    // | || [A.2] AUD_VNR0  ||
  }                                                                                                                  // | || [A.2] AUD_VNEN  ||
  omni_reg_trace_zero(OMNI_NULL, 0U);                                                                                // | || [A.2] AUD_TZ0   ||
  omni_reg_trace_zero(&tr, 1U);                                                                                      // | || [A.2] AUD_TZ1   ||
  if (tr.format != 1U || tr.lines_scanned != 0U) {                                                                   // | || [A.2] AUD_TZC   ||
    return false;                                                                                                    // | || [A.2] AUD_TZR   ||
  }                                                                                                                  // | || [A.2] AUD_TZE   ||
  if (omni_parse_registers_toml(empty_buf, sizeof(empty_buf) - 1U, &tbl) == OMNI_SCAN_OK) {                          // | || [A.2] AUD_TEMP  ||
    return false;                                                                                                    // | || [A.2] AUD_TEMPR ||
  }                                                                                                                  // | || [A.2] AUD_TEMPE ||
  if (omni_parse_registers_tablet(wx_buf, sizeof(wx_buf) - 1U, &tbl) == OMNI_SCAN_OK) {                              // | || [A.2] AUD_TBWX  ||
    return false;                                                                                                    // | || [A.2] AUD_TBWXR ||
  }                                                                                                                  // | || [A.2] AUD_TBWXE ||
  if (omni_parse_registers_toml(OMNI_NULL, 0U, &tbl) == OMNI_SCAN_OK) {                                              // | || [A.2] AUD_TNUL  ||
    return false;                                                                                                    // | || [A.2] AUD_TNULR ||
  }                                                                                                                  // | || [A.2] AUD_TNULE ||
  s_pid.ptr = "exec_positive";                                                                                       // | || [A.2] AUD_SP1   ||
  s_pid.len = 13U;                                                                                                   // | || [A.2] AUD_SP2   ||
  if (!omni_parse_plane_id(s_pid, &pid) || pid != (uint8_t)OMNI_PLANE_EXEC_POSITIVE) {                               // | || [A.2] AUD_PIDC  ||
    return false;                                                                                                    // | || [A.2] AUD_PIDR  ||
  }                                                                                                                  // | || [A.2] AUD_PIDE  ||
  if (omni_parse_plane_id(s_pid, OMNI_NULL)) {                                                                       // | || [A.2] AUD_PIDN  ||
    return false;                                                                                                    // | || [A.2] AUD_PIDNR ||
  }                                                                                                                  // | || [A.2] AUD_PIDNE ||
  s_tri.ptr = "0-+";                                                                                                 // | || [A.2] AUD_ST1   ||
  s_tri.len = 3U;                                                                                                    // | || [A.2] AUD_ST2   ||
  if (!omni_parse_tribble_slice(s_tri, tri) || tri[0] != '0' || tri[2] != '+') {                                     // | || [A.2] AUD_TRIC  ||
    return false;                                                                                                    // | || [A.2] AUD_TRIR  ||
  }                                                                                                                  // | || [A.2] AUD_TRIE  ||
  s_ok.ptr = "X+4 exec_gp";                                                                                          // | || [A.2] AUD_SO1   ||
  s_ok.len = 11U;                                                                                                    // | || [A.2] AUD_SO2   ||
  s_bad.ptr = "X+4 exec_gp extra";                                                                                   // | || [A.2] AUD_SB1   ||
  s_bad.len = 17U;                                                                                                   // | || [A.2] AUD_SB2   ||
  if (!omni_split_code_group(s_ok, &c_sl, &g_sl) || c_sl.len != 3U || g_sl.len != 7U) {                              // | || [A.2] AUD_SC1   ||
    return false;                                                                                                    // | || [A.2] AUD_SCR   ||
  }                                                                                                                  // | || [A.2] AUD_SCE   ||
  if (omni_split_code_group(s_bad, &c_sl, &g_sl) || omni_split_code_group(s_ok, OMNI_NULL, &g_sl)) {                 // | || [A.2] AUD_SC2   ||
    return false;                                                                                                    // | || [A.2] AUD_SC2R  ||
  }                                                                                                                  // | || [A.2] AUD_SC2E  ||
  return true;                                                                                                       // | || [A.2] AUD_OK    ||
}                                                                                                                    // | || [A.2] END_AUDIT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// ||   + - [ A.3: Signal Handling, Tripwire Circuitry & Dual-Audience WHY | Z=-1 SANCTUARY ] --------------------------+ || [A.3] Z=-1 BOX  ||
// ||   : Catch: NULL pointers, incomplete TOML masks (0x0F / 0x3FF), W^X shebangs, and 3-token gutter rows halt.       : || [A.3] CATCH     ||
// ||   : Throw: Returns structured OMNI_SCAN_ERR_* codes (WX_HALT / PARITY / BOUNDS / NULL) with zero heap churn.      : || [A.3] THROW     ||
// ||   : Tripwire: omni_registers_reader_self_audit() checks TOML/tablet rejection, decoders, & OMNI_NULL safety.      : || [A.3] TRIPWIRE  ||
// ||   : For Everyday Builders: Confirms at compile and load time that broken register files fail before harm.         : || [A.3] HUMAN     ||
// ||   : For Systems Programmers & Architects: Three static asserts and runtime self-audit lock mask & zero heap.      : || [A.3] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.3] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [EXEC] HANDOFF | CLOSING --> LINKER | Header Seal, T4 Routing & Polyglot Guard Closure     || [Z:+1] CLOSING  ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: {Circle} Closing Contract | Z=-1 SHELL ]---------------------------------------------------------------+ || [C.0] Z=-1 BOX  ||
// || | @closing_contract header_id=omnicode.track0.bedrock.registers.reader.h|guard=dual|t4_positions=4                | || [C.0] CONTRACT  ||
// || | @closing_routing  next=bedrock.h|t4_modes=asm+c99+c11+c17+c23+cpp20+cpp23|baton=extern_c_pop                    | || [C.0] ROUTING   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: {Square} Sovereign Header Identity Seal | Z=0 ANCHOR ]-------------------------------------------------+ || [C.1] Z=0 BOX   ||
// || | Canonical reverse-DNS header identifier anchoring registers/reader.h inside the Track 0 substrate ledger.       | || [C.1] ID_INFO   ||
/** @brief Canonical sovereign header identifier for bedrock/registers/reader.h. */                                  // | || [C.1] DOC_ID    ||
#define OMNI_REGISTERS_READER_HEADER_ID "omnicode.track0.bedrock.registers.reader.h"                                 // | || [C.1] HDR_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// ||   + - [ C.2: T4 Switch Positions & Dual-Audience WHY | Z=-1 SANCTUARY ] ------------------------------------------+ || [C.2] Z=-1 BOX  ||
// ||   : T4 +1:PROCEED  : Dual-readers, masks & self-audit hold clean under standalone and bedrock builds.             : || [C.2] T4_POS1   ||
// ||   : T4 0:AWAIT     : Holds compilation baton cleanly while downstream consumers bind reader.h cleanly.            : || [C.2] T4_AWAIT  ||
// ||   : T4 -1:ROLLBACK : Rejects W^X shebangs, incomplete TOML masks (0x0F/0x3FF), & 3-token gutter tags cleanly.     : || [C.2] T4_ROLL   ||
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
// ||   : @scripture_third_key 1 Timothy 3:2 (open:WEB) [C122.97[0-0+0]]                                                : || [C.4] 3RD_KEY   ||
// ||   :   "The overseer therefore must be without reproach, the husband of one wife, temperate, sensible, modest,     : || [C.4] 3RD_TXT   ||
// ||   :    hospitable, good at teaching;"                                                                             : || [C.4] 3RD_TXT+  ||
#endif /* OMNICODE_TRACK0_BEDROCK_REGISTERS_READER_H */                                                              // | || [C.4] SENTINEL  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// +======================================================================================================================+===================+
