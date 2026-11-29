// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 2B Leaf 1 ASCII Slices, Line Cursor & Radix Decoders (C/C++) | OUTER HULL   || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | Track 0 Floor 2B Leaf 1 Zero-Libc Slice, ASCII, Line Cursor & Radix Primitives (parse.h) ]==+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/scan/parse.h                       | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.track0.bedrock.scan.parse.h                                                             | ||                 ||
// || | @group         track0.bedrock.headers                                                                           | ||                 ||
// || | @layer         Track 0 Layer 1 - Floor 2B Leaf 1 (Non-Owning Slices, ASCII Validator, Line & Radix Decoders)    | ||                 ||
// || | @archetype     bedrock_header | operational                                                                     | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.3 VER   ||
// || | @version       0.1.3-dev                                                                                        | ||                 ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | ||                 ||
// || | @interface_rev Rev 5                                                                                            | ||                 ||
// || | @created       2026-11-27                                                                                       | ||                 ||
// || | @updated       2026-11-29                                                                                       | ||                 ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | ||                 ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation                                                   | ||                 ||
// || | @role          Isolate 11 Slice Helpers + 14 ASCII/Line/Decimal/Hex/Bool/Copy Decoders Without Heap or Libc     | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 2B Leaf 1)                              | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | C99..C23 + C++20..23 + __ASSEMBLER__ Freestanding (asm_safe=true)                    | ||                 ||
// || | @scale         O(N) non-owning ASCII scans & overflow-checked decimal/hex/bool decoders                         | ||                 ||
// || | @format        c_header_leaf | freestanding_decoders | zero_libc                                                | || [EXT] FORMAT    ||
// || | @width_ladder  8-bit / 16-bit / 32-bit / 64-bit unsigned & i8 / i16 signed + 1..16 hex nibble bounds            | || [EXT] LADDER    ||
// || | @envelope      u8<=255 | u16<=65535 | u32<=4294967295 | i8 in [-128..127] | i16 in [-32768..32767] | 7-bit ASCII| || [EXT] ENVELOPE  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.6 SEAMS ||
// || | @seams         in: bedrock/prelude.h, bedrock/scan/types.h | out: bedrock/scan/vault.h, bedrock/scan/scan.h     | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | ||                 ||
// || |                2. Zero <string.h>, <stdlib.h>, or <stdio.h>; null pointers fail closed via OMNI_NULL checks.    | ||                 ||
// || |                3. Signed i16 accumulator avoids signed UB; hex nibble cap rejects oversized 0x00FF for uint8_t. | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Proverbs 1:2                                                                                   : || [KJV 0] ANCHOR  ||
// ||   :   "To know wisdom and instruction; to perceive the words of understanding;"                                   : ||                 ||
// ||   : @scripture_web Matthew 23:32                                                                                  : || [WEB +1] LIGHT  ||
// ||   :   "Fill up, then, the measure of your fathers."                                                               : ||                 ||
// ||   :   Coordinates: [C67.121[00000]] (Proverbs 1:2) | [C98.136[0+--0]] (Matthew 23:32) dual-witness anchor         : ||                 ||
// ||   : @principle     Validate 7-bit ASCII spans and overflow limits strictly before decoding any token value        : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:db6fd9bd2c5f9cb6b7eba0f0:e1a87ab086b95332986355e1e01d9a95f8c5178aa69988f6      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Splits lines, trims spaces, and turns plain ASCII text into checked numbers without  : || [M.8] HUMAN     ||
// ||   :     needing OS string libraries or dynamic memory allocation.                                                 : ||                 ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2B Leaf 1 owning 11 omni_slice_* primitives and 14       : || [M.8] ENGINE    ||
// ||   :     ASCII/line/radix/bool/copy decoders shared cleanly by scan/vault.h & readers/{sentinels,registers}.h.     : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | C/C++ Decoder Firewall          | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Guard | O.2 Firewall | O.3 Pins | O.4 OMIT | O.5 OMIT | O.6 OMIT | O.7 Model | O.8 Gate       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Header Once-Guard | Z=0 THRESHOLD ]--------------------------------------------------------------------+ || [O.1] GUARD     ||
#ifndef OMNICODE_TRACK0_BEDROCK_SCAN_PARSE_H                                                                         // | || [O.1] ONCE      ||
#define OMNICODE_TRACK0_BEDROCK_SCAN_PARSE_H                                                                       // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Prelude, Scan Types & Extern C Firewall (asm_safe=true) | Z=0 FIREWALL ]-------------------------------+ || [O.2] FIREWALL  ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/scan/types.h"                                                                                      // | || [O.2] SCAN_TYPS ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
extern "C" {                                                                                                       // ==| || [C++] LINKAGE   ||
#endif                                                                                                               // | || [C++] END_IF    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] END_GUARD   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: Immutable Scan Parse ABI Revision & Printable ASCII Envelope Pins | Z=0 PINS ]-------------------------+ || [REQ] O.3 PINS  ||
/** @brief Track 0 Floor 2B Leaf 1 scanner parse ABI revision pinned to Rev 5. */                                    // | || [O.3] DOC_REV   ||
#define OMNI_SCAN_PARSE_INTERFACE_REV OMNI_U_CONST(5)                                                              // ==| || [PIN] REV=5     ||
/** @brief Lowest printable 7-bit ASCII byte accepted outside CR/LF/TAB whitespace (`0x20`). */                      // | || [O.3] DOC_AMIN  ||
#define OMNI_SCAN_ASCII_MIN OMNI_U_CONST(0x20)                                                                       // | || [O.3] ASCII_MIN ||
/** @brief Highest printable 7-bit ASCII byte accepted (`0x7E`, excluding DEL `0x7F`). */                            // | || [O.3] DOC_AMAX  ||
#define OMNI_SCAN_ASCII_MAX OMNI_U_CONST(0x7E)                                                                       // | || [O.3] ASCII_MAX ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4..O.6: [OMITTED] Owned by Leaf 0 scan/types.h & Floor 0 prelude.h | Z=0 OMITTED ]------------------------+ || [O.4] OMITTED   ||
// || | NOTE: Bounds, host ladder & POD types live in scan/types.h and prelude.h; zero redundant redeclarations here.   | || [O.4] NOTE      ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.7: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.7 MODEL||
// ||   : For Everyday Builders: Confirms C/C++ string, line, and number helpers never pull in libc or heap allocators. : || [O.7] HUMAN     ||
// ||   : For Systems Programmers & Architects: Guards C99..23/C++20..23 Leaf 1 cleanly from __ASSEMBLER__ includes.    : || [O.7] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.8: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.8 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.8] POSTURE1  ||
// ||   : @intake_posture+ polyglot=true|extern_c=true|asm_safe=true|chambers=O.1..O.8|omit=O.4..O.6                    : || [O.8] POSTURE2  ||
// ||   : ASCII ceiling & Rev 5 pin settled cleanly over scan/types.h; yielding across OPENING --> BODY to slice cogs.  : || [O.8] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | 11 Slice & 14 ASCII/Radix Cogs            | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Span/Slice (11) | [B.2] ASCII/Line/Radix (14) | [B.3] WHY & Contract         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.3) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Slice Primitives (11)  : space, trim, eq, starts_with, find_*, contains, split_*, token.     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> ASCII & Radix (14)     : validate_ascii, next_line, hex_nibble, u64..i8, hex_*, bool, copy.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Dual WHY & Contract    : Pure Y-space freestanding decoders yielding cleanly to Block 4 QA.  | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] ASCII Whitespace, Slice Matching & Bounded Span Splitting (11 Helpers) | Z=0 COGS ]-----------+ || [B.1] SLICES    ||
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
/** @brief Split `s` into two whitespace-separated tokens; reject 1 or 3+ tokens. */                                 // | || [B.1] DOC_SP2   ||
OMNI_NODISCARD static inline bool omni_split_two_tokens(                                                             // | || [B.1] FN_SP2A   ||
    omni_slice_t s, omni_slice_t *first, omni_slice_t *second) OMNI_NOEXCEPT {                                       // | || [B.1] FN_SP2B   ||
  size_t i = 0U;                                                                                                     // | || [B.1] SP2_I     ||
  size_t j = 0U;                                                                                                     // | || [B.1] SP2_J     ||
  if (first == OMNI_NULL || second == OMNI_NULL) {                                                                   // | || [B.1] SP2_NULL  ||
    return false;                                                                                                    // | || [B.1] SP2_F1    ||
  }                                                                                                                  // | || [B.1] SP2_E1    ||
  s = omni_slice_trim(s);                                                                                            // | || [B.1] SP2_TRIM  ||
  if (s.len == 0U || s.ptr == OMNI_NULL) {                                                                           // | || [B.1] SP2_EMP   ||
    return false;                                                                                                    // | || [B.1] SP2_F2    ||
  }                                                                                                                  // | || [B.1] SP2_E2    ||
  while (i < s.len && !omni_is_space(s.ptr[i])) {                                                                    // | || [B.1] SP2_LP1   ||
    i += 1U;                                                                                                         // | || [B.1] SP2_INC1  ||
  }                                                                                                                  // | || [B.1] SP2_ELP1  ||
  if (i == 0U || i >= s.len) {                                                                                       // | || [B.1] SP2_CHK1  ||
    return false;                                                                                                    // | || [B.1] SP2_F3    ||
  }                                                                                                                  // | || [B.1] SP2_E3    ||
  first->ptr = s.ptr;                                                                                                // | || [B.1] SP2_FPTR  ||
  first->len = i;                                                                                                    // | || [B.1] SP2_FLEN  ||
  second->ptr = s.ptr + i;                                                                                           // | || [B.1] SP2_SPTR  ||
  second->len = s.len - i;                                                                                           // | || [B.1] SP2_SLEN  ||
  *second = omni_slice_trim(*second);                                                                                // | || [B.1] SP2_STRM  ||
  if (second->len == 0U) {                                                                                           // | || [B.1] SP2_CHK2  ||
    return false;                                                                                                    // | || [B.1] SP2_F4    ||
  }                                                                                                                  // | || [B.1] SP2_E4    ||
  for (j = 0U; j < second->len; ++j) {                                                                               // | || [B.1] SP2_LP2   ||
    if (omni_is_space(second->ptr[j])) {                                                                             // | || [B.1] SP2_3RD   ||
      return false;                                                                                                  // | || [B.1] SP2_F5    ||
    }                                                                                                                // | || [B.1] SP2_E5    ||
  }                                                                                                                  // | || [B.1] SP2_ELP2  ||
  return true;                                                                                                       // | || [B.1] RET_SP2   ||
}                                                                                                                    // | || [B.1] END_SP2   ||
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
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: <Triangle> ASCII Validation, Line Cursor & Numeric Decoders (14 Helpers) | Z=0 FALLBACK / DECODERS ]---+ || [B.2] DECODERS  ||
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
    if (b < (unsigned char)OMNI_SCAN_ASCII_MIN || b > (unsigned char)OMNI_SCAN_ASCII_MAX) {                          // | || [B.2] ASC_RNG   ||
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
/** @brief Parse signed `i8` range `"lo..hi"` (`-128..127`) cleanly using `omni_split_once_dots`. */                 // | || [B.2] DOC_I8R   ||
OMNI_NODISCARD static inline bool omni_parse_i8_range(                                                               // | || [B.2] FN_I8R    ||
    omni_slice_t s, int8_t *out_min, int8_t *out_max) OMNI_NOEXCEPT {                                                // | || [B.2] I8R_P     ||
  omni_slice_t lo;                                                                                                   // | || [B.2] I8R_LO    ||
  omni_slice_t hi;                                                                                                   // | || [B.2] I8R_HI    ||
  if (out_min == OMNI_NULL || out_max == OMNI_NULL ||                                                                // | || [B.2] I8R_CHK1  ||
      !omni_split_once_dots(omni_slice_trim(s), &lo, &hi)) {                                                         // | || [B.2] I8R_CHK2  ||
    return false;                                                                                                    // | || [B.2] I8R_F     ||
  }                                                                                                                  // | || [B.2] I8R_E     ||
  return omni_parse_i8_slice(lo, out_min) && omni_parse_i8_slice(hi, out_max);                                       // | || [B.2] RET_I8R   ||
}                                                                                                                    // | || [B.2] END_I8R   ||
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
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ B.3: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.3 WHY  ||
// ||   : For Everyday Builders: Keeps string trimming, line splitting & number parsing tiny without heap or libc.      : || [B.3] HUMAN     ||
// ||   : For Systems Programmers & Architects: Pure Y-space freestanding decoders consuming scan/types.h PODs cleanly. : || [B.3] ENGINE    ||
// ||   : @body_contract archetype=operational|subsystems=3|zero_heap=true|omni_null=true|no_leak=true                  : || [B.3] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Scan Parse DAR Bench   | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] QA Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] Signal Triad | [A.4] Emergence & Edge  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & Cell-Level DAR Map (A.0 -> A.1..A.4) | Z=0 BENCH ]------------------------------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Static ABI Calipers   : 3 OMNI_STATIC_ASSERT pins locking Rev5, ASCII bounds & nibble floor. | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Non-Destructive Audit : omni_scan_parse_self_audit verifies ASCII, radix OVF & OMNI_NULL.    | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Catch/Throw/Tripwire  : Live OMNI_TRIPWIRE & omni_scan_parse_triad_gate (+1/0/-1/NULL).      | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Dual WHY & Contract   : Boundary closure & @audit_contract cleanly before Block 5 epilogue.  | || [A.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.1: [VERIFY] Three Compile-Time ASCII & Parse Calipers | Z=0 CALIBERS ]------------------------------------+ || [A.1] PINS      ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_R5_A  ||
    OMNI_SCAN_PARSE_INTERFACE_REV == OMNI_U_CONST(5),                                                                // | || [A.1] PIN_R5_B  ||
    scan_parse_rev5_pin, "Floor 2B scan parse ABI must stay pinned to Rev 5"                                         // | || [A.1] PIN_REV5  ||
);                                                                                                                 // ==| || [A.1] PIN_R5_E  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_AS_1  ||
    (OMNI_SCAN_ASCII_MIN == 0x20U) && (OMNI_SCAN_ASCII_MAX == 0x7EU),                                                // | || [A.1] PIN_AS_2  ||
    scan_parse_ascii_pin, "Printable 7-bit ASCII envelope 0x20..0x7E must hold"                                      // | || [A.1] PIN_AS_3  ||
);                                                                                                                 // ==| || [A.1] PIN_AS_E  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_SZ_1  ||
    sizeof(omni_slice_t) >= sizeof(size_t),                                                                          // | || [A.1] PIN_SZ_2  ||
    scan_parse_slice_pin, "omni_slice_t must hold ptr + len cleanly"                                                 // | || [A.1] PIN_SZ_3  ||
);                                                                                                                 // ==| || [A.1] PIN_SZ_E  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Non-Destructive Parse Self-Audit | Z=0 RUNTIME PROBE ]--------------------------------------+ || [A.2] AUDIT     ||
/// @brief Verify Leaf 1 slice, ASCII, u16/u32/u64/i8/hex overflow guards & OMNI_NULL checks.                        // | || [A.2] DOC_SA1   ||
/// @note Everyday: Confirms good numbers convert and oversized or bad bytes stop cleanly.                           // | || [A.2] DOC_SA2   ||
/// @note Systems: Tests contains, 65536 u16 reject, u32/u64/hex_u16, DEL reject & OMNI_NULL.                        // | || [A.2] DOC_SA3   ||
/// @return True when all parse checks and fault rejections hold cleanly.                                            // | || [A.2] DOC_SA4   ||
OMNI_NODISCARD static inline bool omni_scan_parse_self_audit(void) OMNI_NOEXCEPT {                                   // | || [A.2] FN_SA     ||
  static const char hay_buf[] = "block_1_profiles_65536_192000";                                                     // | || [A.2] VAR_HAY   ||
  static const char dec_65536[] = "65536";                                                                           // | || [A.2] VAR_D16   ||
  static const char dec_192k[] = "192000";                                                                           // | || [A.2] VAR_D32   ||
  static const char hex_8000[] = "0x8000";                                                                           // | || [A.2] VAR_HEX   ||
  static const char bad_hi[] = { 'o', 'k', (char)0x7F };                                                             // | || [A.2] VAR_DEL   ||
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
  if (!omni_slice_contains(hay, "profiles") || omni_slice_contains(hay, OMNI_NULL)) {                                // | || [A.2] CHK_NEED1 ||
    return false;                                                                                                    // | || [A.2] RET_F1    ||
  }                                                                                                                  // | || [A.2] END_F1    ||
  if (omni_parse_u16_slice(s65, &u16v) || !omni_parse_u32_slice(s65, &u32v) || u32v != 65536U) {                     // | || [A.2] CHK_U32A  ||
    return false;                                                                                                    // | || [A.2] RET_F2    ||
  }                                                                                                                  // | || [A.2] END_F2    ||
  if (!omni_parse_u32_slice(s192, &u32v) || u32v != 192000U ||                                                       // | || [A.2] CHK_U32B  ||
      !omni_parse_u64_slice(s192, &u64v) || u64v != 192000ULL) {                                                     // | || [A.2] CHK_U64   ||
    return false;                                                                                                    // | || [A.2] RET_F3    ||
  }                                                                                                                  // | || [A.2] END_F3    ||
  if (!omni_parse_hex_u16_slice(sx80, &hx16) || hx16 != 0x8000U ||                                                   // | || [A.2] CHK_HEX16 ||
      omni_validate_ascii_span(bad_hi, sizeof(bad_hi)) ||                                                            // | || [A.2] CHK_DEL   ||
      omni_validate_ascii_span(OMNI_NULL, 0U)) {                                                                     // | || [A.2] CHK_ANUL  ||
    return false;                                                                                                    // | || [A.2] RET_F4    ||
  }                                                                                                                  // | || [A.2] END_F4    ||
  {                                                                                                                  // | || [A.2] EXT_S     ||
    omni_slice_t s2ok;                                                                                               // | || [A.2] S2_OK     ||
    omni_slice_t s2bd;                                                                                               // | || [A.2] S2_BD     ||
    omni_slice_t srng;                                                                                               // | || [A.2] S_RNG     ||
    omni_slice_t t1;                                                                                                 // | || [A.2] T1        ||
    omni_slice_t t2;                                                                                                 // | || [A.2] T2        ||
    int8_t rmin = 0;                                                                                                 // | || [A.2] RMIN      ||
    int8_t rmax = 0;                                                                                                 // | || [A.2] RMAX      ||
    s2ok.ptr = "X+4 exec_gp"; s2ok.len = 11U;                                                                        // | || [A.2] S2_P1     ||
    s2bd.ptr = "X+4 exec extra"; s2bd.len = 14U;                                                                     // | || [A.2] S2_P2     ||
    srng.ptr = "-13..+13"; srng.len = 8U;                                                                            // | || [A.2] SR_P1     ||
    if (!omni_split_two_tokens(s2ok, &t1, &t2) || !omni_slice_eq(t1, "X+4") ||                                       // | || [A.2] CHK_S2A   ||
        !omni_slice_eq(t2, "exec_gp") || omni_split_two_tokens(s2bd, &t1, &t2) ||                                    // | || [A.2] CHK_S2B   ||
        omni_split_two_tokens(s2ok, OMNI_NULL, &t2) ||                                                               // | || [A.2] CHK_S2N   ||
        !omni_parse_i8_range(srng, &rmin, &rmax) || rmin != -13 || rmax != 13 ||                                     // | || [A.2] CHK_RGA   ||
        omni_parse_i8_range(s2ok, &rmin, &rmax) || omni_parse_i8_range(srng, OMNI_NULL, &rmax)) {                    // | || [A.2] CHK_RGB   ||
      return false;                                                                                                  // | || [A.2] RET_F5    ||
    }                                                                                                                // | || [A.2] EXT_CK    ||
  }                                                                                                                  // | || [A.2] EXT_E     ||
  return true;                                                                                                       // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] END_SA    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] ASCII Span Catch / Throw / Tripwire Interlock | AUDIT --> CLOSING ]----------------------------+ || [A.3] TRIAD     ||
// ||   + - [ Signal Triad & DAR Cell (+1/0/-1/NULL) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] TRIAD    ||
// ||   : Catch: valid ASCII/len | Throw: empty/non-ASCII (-1) | Tripwire: OMNI_TRIPWIRE_GATE (+1/0/-1/NULL)            : || [A.3] SIGNALS   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_SCAN_PARSE_INTERFACE_REV == OMNI_U_CONST(5)) &&                                                            // | || [A.3] WIRE_2    ||
        (OMNI_SCAN_ASCII_MIN < OMNI_SCAN_ASCII_MAX),                                                                 // | || [A.3] WIRE_2B   ||
    scan_parse_ascii_wire,                                                                                           // | || [A.3] WIRE_3    ||
    "Tripwire: Floor 2B scan/parse.h must pin Rev 5 and printable 7-bit ASCII envelope"                              // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/// @brief Gate candidate ASCII buffer through Catch / Throw / Tripwire (+1, 0, -1, -2).                             // | || [A.3] DOC_TG1   ||
/// @param[in] buf Candidate ASCII buffer pointer.                                                                   // | || [A.3] DOC_TG2   ||
/// @param[in] len Byte length of buffer.                                                                            // | || [A.3] DOC_TG3   ||
/// @return +1 (non-empty ASCII), 0 (valid empty), -1 (non-ASCII/OMNI_NULL), or -2 (halt).                           // | || [A.3] DOC_TG4   ||
OMNI_NODISCARD static inline int                                                                                     // | || [A.3] RET_TG    ||
omni_scan_parse_triad_gate(const char *buf, size_t len) OMNI_NOEXCEPT {                                              // | || [A.3] FN_TG     ||
  OMNI_TRIPWIRE_GATE(omni_scan_parse_self_audit(), -2);                                                              // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(buf == OMNI_NULL || !omni_validate_ascii_span(buf, len), -1);                                        // | || [A.3] TG_THROW  ||
  return OMNI_CATCH_OR(len > 0U, 1, 0);                                                                              // | || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] END_TG    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] Dual WHY & @audit_contract Handshake | Z=0 EMERGENCE ]----------------------------------------+ || [A.4] EMERGE    ||
// ||   : For Everyday Builders: Confirms slice matching, 7-bit ASCII checks & overflow traps align cleanly.            : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Locks 4 compile checks (3 asserts + 1 wire) & Leaf 1 self-audit cleanly.: || [A.4] ENGINE    ||
// ||   : @audit_contract archetype=c_header_abi|verify=static_asserts|validate=self_audit|static_asserts=4             : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                              : || [A.4] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & T4 WEB ECHO | AUDIT --> CLOSING | Scan Parse Epilogue | [Z:+1] CLOSE  || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Closing Index | [C.1] [OMIT] | [C.2] Seal & T4 | [C.3] Polyglot | [C.4] WHY | [C.5] 3rd Key    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.5) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] [EXEC] [OMITTED] Pure Atomic Leaf  : Leaf exports pure inline slice & decoder primitives (no main()).   | || [C.0] ITEM_1    ||
// || | - [C.2] Header Seal & Quad-State T4 Switch : OMNI_SCAN_PARSE_HEADER_ID & +1/0/-1/NULL switch states.            | || [C.0] ITEM_2    ||
// || | - [C.3] Polyglot Extern-C & ASM Guard Pop  : Closes O.2 !__ASSEMBLER__ & extern "C" cleanly before scan/vault.h.| || [C.0] ITEM_3    ||
// || | - [C.4] Dual WHY & @closing_contract       : Readable sign-off & zero Block 1..4 leakage.                       | || [C.0] ITEM_4    ||
// || | - [C.5] Outward 3rd Key & EOF Guard Close  : Final #endif closes OMNICODE_TRACK0_BEDROCK_SCAN_PARSE_H cleanly.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: [EXEC] [OMITTED] Pure Atomic Scan Parse Leaf | Z=0 EXEC ]----------------------------------------------+ || [C.1] OMITTED   ||
// || | NOTE (Drivers & Pure Headers): Pure Floor 2B Leaf 1 omits runtime entrypoints & passes cleanly to scan/vault.h. | || [C.1] FORM_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: Header Identity Seal, Quad-State T4 Switch & Batons | Z=0 PORT ]---------------------------------------+ || [C.2] PORT      ||
/** @brief Canonical Track 0 Floor 2B Leaf 1 identity seal matching Block 1 @id. */                                  // | || [C.2] DOC_ID    ||
#define OMNI_SCAN_PARSE_HEADER_ID "omnicode.track0.bedrock.scan.parse.h"                                             // | || [C.2] SEAL_ID   ||
// || | - proceed  : +1:PROCEED   ( Verified 25 slice/ASCII/radix decoders, overflow traps & OMNI_NULL guards cleanly ) | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Empty valid ASCII span paused cleanly prior to vault.h line parsing )               | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Non-ASCII byte, radix overflow, hex width error, or null slice pointer caught )     | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Failed static ASCII envelope pin or omni_scan_parse_self_audit locks decoder bus )  | || [C.2] POS_4     ||
// || | - batons   : scan/vault.h | bedrock/scan/scan.h | readers/sentinels.h | readers/registers.h | scan/parse.rs     | || [C.2] CONSUMERS ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.3: Polyglot Extern-C & Assembler Firewall Closure | Z=0 CLOSURE ]-----------------------------------------+ || [C.3] CPP_ASM   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_OPEN    ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
}                                                                                                                    // | || [C++] EXTERN_CL ||
#endif /* __cplusplus */                                                                                             // | || [C++] EXTERN_EN ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_CLOSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.4: Dual-Audience Closing WHY & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - + || [C.4] WHY_SEAL  ||
// ||   : For Everyday Builders: Confirms slice helpers & safe number decoders seal cleanly without libc or heap leaks. : || [C.4] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Pops extern "C" + !__ASSEMBLER__ cleanly ahead of scan/vault.h & scan.h. : || [C.4] ENGINE    ||
// ||   : @closing_contract archetype=c_header|seal_macro=true|guard_close=true|extern_c_close=true                     : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                  : || [C.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.5: OUTWARD 3RD KEY WITNESS (FROM M.7 KJV+WEB) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - -+ || [C.5] THIRD_KEY ||
// ||   : @scripture_third_key Ezra 5:1 (open:WEB) [C49.230[++00+]]                                                     : || [C.5] THIRD_REF ||
// ||   :   "Now the prophets, Haggai the prophet, and Zechariah the son of Iddo, prophesied to the Jews who were"      : || [C.5] THIRD_TXT ||
// ||   :   "in Judah and Jerusalem; in the name of the God of Israel [prophesied they] to them."                       : || [C.5] THIRD_TX2 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_SCAN_PARSE_H */
