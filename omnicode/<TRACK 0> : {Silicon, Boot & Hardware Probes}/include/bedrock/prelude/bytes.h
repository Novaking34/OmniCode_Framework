// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 0 Zero-Libc Fixed Buffer & Byte Primitives              | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | Track 0 Floor 0 Bounded Copy, Equality, Scrub & Constant-Time Compare ]=====================+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/prelude/bytes.h                    | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.track0.bedrock.prelude.bytes.h                                                          | ||                 ||
// || | @group         track0.bedrock.headers                                                                           | ||                 ||
// || | @layer         Track 0 Layer 1 - Floor 0 Prelude Leaf 3B (Zero-Libc Fixed Byte Primitives)                      | ||                 ||
// || | @archetype     bedrock_header | freestanding_byte_primitives                                                    | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.3 VER   ||
// || | @version       0.1.3-dev                                                                                        | ||                 ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | ||                 ||
// || | @interface_rev Rev 5                                                                                            | ||                 ||
// || | @created       2026-11-27                                                                                       | ||                 ||
// || | @updated       2026-11-27                                                                                       | ||                 ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | ||                 ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation                                                   | ||                 ||
// || | @role          OMNI_NULL-Safe Fixed Copy, Slice Equality, Volatile Memory Scrub & Constant-Time Compare         | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 0 Leaf 3B Byte Primitives)                              | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | Zero <string.h> | OMNI_NULL-Guarded | Non-Eliding Volatile Scrub                     | ||                 ||
// || | @scale         O(cap)/O(len) stack-only linear scans with constant-time compare option                          | ||                 ||
// || | @format        c_header_leaf | fixed_buffer_ops | constant_time_bytes                                           | || [EXT] FORMAT    ||
// || | @width_ladder  C99..C23 + C++11..23 bounded uint8_t / size_t spans with zero heap allocation                    | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT | MIN=0B Empty | IDEAL=24B..64B IDs | MAX=caller cap <= 255 for copy length return     | || [EXT] ENVELOPE  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.6 SEAMS ||
// || | @seams         in: bedrock/prelude/triad.h | out: sentinels/table.h, registers.h, chassis.h, prelude.h          | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | ||                 ||
// || |                2. Zero <string.h>, zero strlen/memcpy/memset; every helper guards OMNI_NULL upfront.            | ||                 ||
// || |                3. omni_memzero_fixed uses volatile store; omni_ct_bytes_eq avoids data-dependent branches.      | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Psalms 119:140                                                                                 : || [KJV 0] ANCHOR  ||
// ||   :   "Thy word is very pure: therefore thy servant loveth it." [C66.0]                                           : ||                 ||
// ||   : @scripture_web Psalms 119:13                                                                                  : || [WEB +1] LIGHT  ||
// ||   :   "With my lips, I have declared all the ordinances of your mouth."                                           : ||                 ||
// ||   :   Coordinates: [C66.0[-----]] (Psalms 119:140) | [C65.116[00-++]] (Psalms 119:13)                             : ||                 ||
// ||   : @principle     Pure byte helpers copy, scrub, and compare every fixed span without leaking unzeroed tail data : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:56194e871b702eed214124f7:605124934c8db2eb1c877a7562ce24f5f549305b09d18bd5      : || [SEAL] V2:OPEN  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Safely copies text labels into fixed buffers, compares exact spans, and wipes        : || [M.8] HUMAN     ||
// ||   :     leftover memory clean without any standard C string library dependency.                                   : ||                 ||
// ||   :   For Systems Programmers & Architects: Lifts omni_copy_cstr_fixed & byte comparators out of sentinels.h      : || [M.8] ENGINE    ||
// ||   :     to Floor 0 alongside omni_memzero_fixed and omni_ct_bytes_eq for sentinels, registers, scan & crypto.     : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Byte Primitives Staging         | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
// || Chambers O.1..O.8: Guard | Firewall | Pins | Envelope | Dialects | O.6[OMIT] | Model | Gate                         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Header Once-Guard | Z=0 THRESHOLD ]--------------------------------------------------------------------+ || [O.1] GUARD     ||
#ifndef OMNICODE_TRACK0_BEDROCK_PRELUDE_BYTES_H                                                                      // | ||                 ||
#define OMNICODE_TRACK0_BEDROCK_PRELUDE_BYTES_H                                                                      // | || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Floor 0 Leaf 2 Dependency & Extern C Baton | Z=0 FIREWALL ]--------------------------------------------+ || [O.2] FIREWALL  ||
#include "bedrock/prelude/triad.h"                                                                                   // | || [O.2] TRIAD     ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                         // | || [C++] EXTERN_C  ||
#endif                                                                                                               // | ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: ASM-Safe Revision Pin | Z=0 SILICON PINS ]-------------------------------------------------------------+ || [REQ] O.3 PINS  ||
#ifndef OMNI_PRELUDE_BYTES_REV                                                                                       // | ||                 ||
#define OMNI_PRELUDE_BYTES_REV OMNI_PRELUDE_INTERFACE_REV                                                            // | || [PIN] BYTES_REV ||
#endif /* OMNI_PRELUDE_BYTES_REV */                                                                                  // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: Bounded Byte Span Corridor | Z=0 ENVELOPE ]------------------------------------------------------------+ || [O.4] ENVELOPE  ||
// ||   : Governs fixed-capacity spans [0..255B] with zero libc calls, zero heap allocation, and explicit NULL checks.  : || [O.4] CORRIDOR  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.5: Dialect & Triad Dependency Latch | Z=0 HOST/DIALECTS ]-------------------------------------------------+ || [O.5] DIALECTS  ||
// ||   : Consumes uint8_t, size_t, OMNI_NULL, OMNI_NODISCARD, OMNI_NOEXCEPT & Signal Triad from triad.h.               : || [O.5] LAT_LINK  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.6: [OMITTED] Domain Ontology & POD Structs | Z=0 DEFERRED TO FLOOR 1 ]------------------------------------+ || [O.6] OMITTED   ||
// ||   : Buffered POD structs belong on Floor 1..3; bytes leaf exports strictly stateless inline byte primitives.      : ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.7: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.7 MODEL||
// ||   : For Everyday Builders: Gives every Track 0 module one clean drawer of zero-dependency buffer copy/wipe tools. : || [O.7] HUMAN     ||
// ||   : For Systems Programmers & Architects: Eliminates sentinels.h coupling in registers.h by housing fixed copy,   : || [O.7] ENGINE    ||
// ||   :   span equality, non-eliding scrub, and constant-time equality in Floor 0 Leaf 3B cleanly over triad.h.       : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.8: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.8 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.8] POSTURE1  ||
// ||   : @intake_posture+ polyglot=true|extern_c=true|asm_safe=true|omit=O.6                                           : || [O.8] POSTURE2  ||
// ||   : Signal triad primitives ready; yielding cleanly to Block 3 Zero-Libc Fixed Buffer Helper Bodies.              : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Zero-Libc Byte Primitives                 | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order | [B.1] Copy & Fixed Span Compare | [B.2] Volatile Scrub & Constant-Time Compare          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.2) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Fixed Copy & Bounded Compare : omni_copy_cstr_fixed, fixed_bytes_eq, fixed_matches_lit.      | || [B.0] ITEM_1    ||
// || | - [B.2] {Circle}   Scrub & Constant-Time Check  : omni_memzero_fixed (volatile) & omni_ct_bytes_eq.             | || [B.0] ITEM_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] OMNI_NULL-Safe Fixed Copy & Bounded Span Equality | Z=0 COGS ]--------------------------------+ || [B.1] COPY_EQ   ||
/** @brief Copies src into zero-padded fixed dst[cap] cleanly; safe when dst or src is OMNI_NULL. */                 // | || [B.1] DOC_CPY   ||
static inline uint8_t omni_copy_cstr_fixed(char *dst, size_t cap, const char *src) OMNI_NOEXCEPT {                   // | || [B.1] FN_CPY    ||
  size_t i = 0U;                                                                                                     // | || [B.1] CPY_I     ||
  size_t len = 0U;                                                                                                   // | || [B.1] CPY_LEN   ||
  if (dst == OMNI_NULL) {                                                                                            // | || [B.1] CPY_NULL  ||
    return 0U;                                                                                                       // | || [B.1] CPY_RET0  ||
  }                                                                                                                  // | || [B.1] CPY_ENDN  ||
  while (src != OMNI_NULL && src[len] != '\0' && len < cap) {                                                        // | || [B.1] CPY_LOOP  ||
    dst[len] = src[len];                                                                                             // | || [B.1] CPY_CHR   ||
    len += 1U;                                                                                                       // | || [B.1] CPY_INC   ||
  }                                                                                                                  // | || [B.1] CPY_ELOOP ||
  for (i = len; i < cap; ++i) {                                                                                      // | || [B.1] CPY_ZLP   ||
    dst[i] = '\0';                                                                                                   // | || [B.1] CPY_ZERO  ||
  }                                                                                                                  // | || [B.1] CPY_EZLP  ||
  return (uint8_t)len;                                                                                               // | || [B.1] CPY_RET   ||
}                                                                                                                    // | || [B.1] END_CPY   ||
/** @brief Compares two bounded POD byte spans up to len without calling <string.h>. */                              // | || [B.1] DOC_BEQ   ||
OMNI_NODISCARD static inline bool omni_fixed_bytes_eq(                                                               // | || [B.1] FN_BEQ    ||
    const char *a,                                                                                                   // | || [B.1] BEQ_P1    ||
    uint8_t alen,                                                                                                    // | || [B.1] BEQ_P2    ||
    const char *b,                                                                                                   // | || [B.1] BEQ_P3    ||
    uint8_t blen) OMNI_NOEXCEPT {                                                                                    // | || [B.1] BEQ_P4    ||
  size_t i = 0U;                                                                                                     // | || [B.1] BEQ_I     ||
  if (a == OMNI_NULL || b == OMNI_NULL || alen != blen) {                                                            // | || [B.1] BEQ_CHK   ||
    return false;                                                                                                    // | || [B.1] BEQ_RET0  ||
  }                                                                                                                  // | || [B.1] BEQ_ECHK  ||
  for (i = 0U; i < (size_t)alen; ++i) {                                                                              // | || [B.1] BEQ_LP    ||
    if (a[i] != b[i]) {                                                                                              // | || [B.1] BEQ_DIFF  ||
      return false;                                                                                                  // | || [B.1] BEQ_RET1  ||
    }                                                                                                                // | || [B.1] BEQ_EDIF  ||
  }                                                                                                                  // | || [B.1] BEQ_ELP   ||
  return true;                                                                                                       // | || [B.1] BEQ_OK    ||
}                                                                                                                    // | || [B.1] END_BEQ   ||
/** @brief Verifies NUL-terminated literal matches fixed-length string slice cleanly. */                             // | || [B.1] DOC_LIT   ||
OMNI_NODISCARD static inline bool omni_fixed_matches_lit(                                                            // | || [B.1] FN_LIT    ||
    const char *buf,                                                                                                 // | || [B.1] LIT_P1    ||
    uint8_t len,                                                                                                     // | || [B.1] LIT_P2    ||
    const char *lit) OMNI_NOEXCEPT {                                                                                 // | || [B.1] LIT_P3    ||
  size_t i = 0U;                                                                                                     // | || [B.1] LIT_I     ||
  if (buf == OMNI_NULL || lit == OMNI_NULL) {                                                                        // | || [B.1] LIT_NULL  ||
    return false;                                                                                                    // | || [B.1] LIT_RET0  ||
  }                                                                                                                  // | || [B.1] LIT_ENULL ||
  for (i = 0U; i < (size_t)len; ++i) {                                                                               // | || [B.1] LIT_LP    ||
    if (lit[i] == '\0' || buf[i] != lit[i]) {                                                                        // | || [B.1] LIT_CMP   ||
      return false;                                                                                                  // | || [B.1] LIT_RET1  ||
    }                                                                                                                // | || [B.1] LIT_ECMP  ||
  }                                                                                                                  // | || [B.1] LIT_ELP   ||
  return lit[len] == '\0';                                                                                           // | || [B.1] LIT_OK    ||
}                                                                                                                    // | || [B.1] END_LIT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: {Circle} Non-Eliding Memory Scrub & Constant-Time Compare | Z=0 SECURITY ]-----------------------------+ || [B.2] SCRUB_CT  ||
/** @brief Scrubs cap bytes at dst to zero via volatile writes without elision. */                                   // | || [B.2] DOC_ZM    ||
static inline void omni_memzero_fixed(void *dst, size_t cap) OMNI_NOEXCEPT {                                         // | || [B.2] FN_ZM     ||
  volatile uint8_t *p = (volatile uint8_t *)dst;                                                                     // | || [B.2] ZM_PTR    ||
  size_t i = 0U;                                                                                                     // | || [B.2] ZM_I      ||
  if (p == OMNI_NULL) {                                                                                              // | || [B.2] ZM_NULL   ||
    return;                                                                                                          // | || [B.2] ZM_RET    ||
  }                                                                                                                  // | || [B.2] ZM_ENULL  ||
  for (i = 0U; i < cap; ++i) {                                                                                       // | || [B.2] ZM_LOOP   ||
    p[i] = 0U;                                                                                                       // | || [B.2] ZM_CLR    ||
  }                                                                                                                  // | || [B.2] ZM_ELOOP  ||
}                                                                                                                    // | || [B.2] END_ZM    ||
/** @brief Compares two uint8_t buffers of len bytes in constant time cleanly. */                                    // | || [B.2] DOC_CT    ||
OMNI_NODISCARD static inline bool omni_ct_bytes_eq(                                                                  // | || [B.2] FN_CT     ||
    const uint8_t *a,                                                                                                // | || [B.2] CT_P1     ||
    const uint8_t *b,                                                                                                // | || [B.2] CT_P2     ||
    size_t len) OMNI_NOEXCEPT {                                                                                      // | || [B.2] CT_P3     ||
  uint8_t diff = 0U;                                                                                                 // | || [B.2] CT_DIFF   ||
  size_t i = 0U;                                                                                                     // | || [B.2] CT_I      ||
  if (a == OMNI_NULL || b == OMNI_NULL) {                                                                            // | || [B.2] CT_NULL   ||
    return false;                                                                                                    // | || [B.2] CT_RET0   ||
  }                                                                                                                  // | || [B.2] CT_ENULL  ||
  for (i = 0U; i < len; ++i) {                                                                                       // | || [B.2] CT_LOOP   ||
    diff = (uint8_t)(diff | (uint8_t)(a[i] ^ b[i]));                                                                 // | || [B.2] CT_XOR    ||
  }                                                                                                                  // | || [B.2] CT_ELOOP  ||
  return diff == 0U;                                                                                                 // | || [B.2] CT_RET    ||
}                                                                                                                    // | || [B.2] END_CT    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ Dual-Audience Mental Model & @body_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Copies strings cleanly with zero-padding, wipes sensitive memory, and compares bytes.  : || [BODY] HUMAN    ||
// ||   : For Systems Programmers & Architects: Pure Floor 0 zero-<string.h> buffer primitives consumed cleanly by      : || [BODY] ENGINE   ||
// ||   :   sentinels/table.h, registers.h, and upper Track 0..7 modules without pulling sentinels upward.              : ||                 ||
// ||   : @body_contract archetype=operational|subsystems=2|zero_heap=true|omni_null=true|no_leak=true                  : || [BODY] CONTRACT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Bytes DAR Cell & Probe    | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] QA Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] Signal Triad | [A.4] Emergence & Why   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & Bytes DAR Cell Map (A.0 -> A.1..A.4) | Z=0 BENCH ]------------------------------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Static Byte & Rev Pins     : 2 OMNI_STATIC_ASSERT pins verify uint8_t=1B & Rev 5 parity.     | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Pure Non-Destructive Audit : omni_prelude_bytes_self_audit tests copy, scrub & ct compare.   | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Catch/Throw/Tripwire Gate  : OMNI_TRIPWIRE + omni_prelude_bytes_triad_gate (+1/0/-1/-2).     | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Leaf Contract & Dual WHY   : Documents zero-libc buffer invariants & @audit_contract.        | || [A.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.1: [VERIFY] Two Compile-Time Byte Size & Rev 5 Pins | Z=0 CALIBERS ]--------------------------------------+ || [A.1] PINS      ||
OMNI_STATIC_ASSERT(sizeof(uint8_t) == 1U, prelude_bytes_u8_pin, "uint8_t requires 1-byte span");                     // | || [A.1] PIN_U8    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_RV_1  ||
    OMNI_PRELUDE_BYTES_REV == OMNI_U_CONST(5),                                                                       // | || [A.1] PIN_RV_2  ||
    prelude_bytes_rev_pin,                                                                                           // | || [A.1] PIN_RV_3  ||
    "Floor 0 bytes leaf must preserve Rev 5 ABI parity"                                                              // | || [A.1] PIN_RV_4  ||
);                                                                                                                 // ==| || [A.1] PIN_RV_5  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Pure Non-Destructive Copy, Scrub & Constant-Time Self-Audit | Z=0 RUNTIME PROBE ]-----------+ || [A.2] AUDIT     ||
/// @brief Verify OMNI_NULL guards, copy/zero-pad, fixed match, wipe & ct equality.                                  // | || [A.2] DOC_SA1   ||
/// @note Everyday: Exercises all five safe text/byte utilities on stack buffers cleanly.                            // | || [A.2] DOC_SA2   ||
/// @note Systems: Zero heap use; verifies non-elided zero wipe & timing-safe compare.                               // | || [A.2] DOC_SA3   ||
/// @return True when every byte utility invariant passes cleanly, false on drift.                                   // | || [A.2] DOC_SA4   ||
OMNI_NODISCARD static inline bool omni_prelude_bytes_self_audit(void) OMNI_NOEXCEPT {                                // | || [A.2] SELF      ||
  char buf[8];                                                                                                       // | || [A.2] BUF_A     ||
  uint8_t raw_a[4];                                                                                                  // | || [A.2] RAW_A     ||
  uint8_t raw_b[4];                                                                                                  // | || [A.2] RAW_B     ||
  uint8_t len = 0U;                                                                                                  // | || [A.2] LEN_VAR   ||
  if (!omni_prelude_triad_self_audit()) {                                                                            // | || [A.2] CHK_PAR   ||
    return false;                                                                                                    // | || [A.2] RET_PAR   ||
  }                                                                                                                  // | || [A.2] EPAR      ||
  if (omni_copy_cstr_fixed((char *)OMNI_NULL, 8U, "x") != 0U) {                                                      // | || [A.2] CHK_NULLC ||
    return false;                                                                                                    // | || [A.2] RET_NULLC ||
  }                                                                                                                  // | || [A.2] ENULLC    ||
  len = omni_copy_cstr_fixed(buf, sizeof(buf), "OMNI");                                                              // | || [A.2] DO_COPY   ||
  if ((len != 4U) || !omni_fixed_matches_lit(buf, len, "OMNI") || (buf[7] != '\0')) {                                // | || [A.2] CHK_COPY  ||
    return false;                                                                                                    // | || [A.2] RET_COPY  ||
  }                                                                                                                  // | || [A.2] ECOPY     ||
  if (!omni_fixed_bytes_eq(buf, len, "OMNI", 4U) || omni_fixed_bytes_eq(buf, len, "OMN", 3U)) {                      // | || [A.2] CHK_EQ    ||
    return false;                                                                                                    // | || [A.2] RET_EQ    ||
  }                                                                                                                  // | || [A.2] EEQ       ||
  raw_a[0] = 1U; raw_a[1] = 2U; raw_a[2] = 3U; raw_a[3] = 4U;                                                        // | || [A.2] SET_A     ||
  raw_b[0] = 1U; raw_b[1] = 2U; raw_b[2] = 3U; raw_b[3] = 4U;                                                        // | || [A.2] SET_B     ||
  if (!omni_ct_bytes_eq(raw_a, raw_b, sizeof(raw_a))) {                                                              // | || [A.2] CHK_CT1   ||
    return false;                                                                                                    // | || [A.2] RET_CT1   ||
  }                                                                                                                  // | || [A.2] ECT1      ||
  raw_b[3] = 9U;                                                                                                     // | || [A.2] FLIP_B    ||
  if (omni_ct_bytes_eq(raw_a, raw_b, sizeof(raw_a))) {                                                               // | || [A.2] CHK_CT2   ||
    return false;                                                                                                    // | || [A.2] RET_CT2   ||
  }                                                                                                                  // | || [A.2] ECT2      ||
  omni_memzero_fixed((void *)OMNI_NULL, 4U);                                                                         // | || [A.2] SCRUB_NL  ||
  omni_memzero_fixed(raw_a, sizeof(raw_a));                                                                          // | || [A.2] SCRUB_A   ||
  omni_memzero_fixed(buf, sizeof(buf));                                                                              // | || [A.2] SCRUB_BUF ||
  return (raw_a[0] == 0U) && (raw_a[3] == 0U) && (buf[0] == '\0');                                                   // | || [A.2] SELF_DONE ||
}                                                                                                                    // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Fail-Closed Byte Span Signal Triad Gate | Z=0 INTERLOCK ]--------------------------------------+ || [A.3] TRIAD     ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (sizeof(uint8_t) == 1U) && (OMNI_PRELUDE_BYTES_REV == OMNI_U_CONST(5)),                                          // | || [A.3] WIRE_2    ||
    prelude_bytes_leaf_wire,                                                                                         // | || [A.3] WIRE_3    ||
    "Tripwire: Floor 0 bytes leaf 1B byte & Rev 5 ABI invariant must hold"                                           // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/// @brief Classify fixed buffer slice comparison through the Signal Triad gate (+1/0/-1/-2).                        // | || [A.3] DOC_TG1   ||
/// @note Everyday: Safely checks two byte spans, rejecting null inputs cleanly without crashing.                    // | || [A.3] DOC_TG2   ||
/// @note Systems: Executes OMNI_TRIPWIRE_GATE -> OMNI_THROW_IF -> OMNI_CATCH_OR cleanly.                            // | || [A.3] DOC_TG3   ||
/// @param[in] a First buffer pointer to test (NULL yields -1 rollback cleanly).                                     // | || [A.3] DOC_TG4   ||
/// @param[in] b Second buffer pointer to test (NULL yields -1 rollback cleanly).                                    // | || [A.3] DOC_TG5   ||
/// @param[in] len Byte length to compare cleanly in constant time.                                                  // | || [A.3] DOC_TG6   ||
/// @return +1 on match, 0 on mismatch, -1 on NULL pointer, -2 on self-audit halt.                                   // | || [A.3] DOC_TG7   ||
OMNI_NODISCARD static inline int omni_prelude_bytes_triad_gate(                                                      // | || [A.3] TRIAD_FN  ||
    const uint8_t *a,                                                                                                // | || [A.3] PAR_A     ||
    const uint8_t *b,                                                                                                // | || [A.3] PAR_B     ||
    size_t len) OMNI_NOEXCEPT {                                                                                      // | || [A.3] PAR_LEN   ||
  OMNI_TRIPWIRE_GATE(omni_prelude_bytes_self_audit(), -2);                                                           // | || [A.3] GATE_WIRE ||
  OMNI_THROW_IF((a == OMNI_NULL) || (b == OMNI_NULL), -1);                                                           // | || [A.3] THROW_IF  ||
  return OMNI_CATCH_OR(omni_ct_bytes_eq(a, b, len), 1, 0);                                                           // | || [A.3] CATCH_OR  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] Dual WHY & @audit_contract Handshake | Z=0 EMERGENCE ]----------------------------------------+ || [A.4] EMERGE    ||
// ||   + - [ Dual WHY & @audit_contract Handshake | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Verifies copy, zero wipe, and constant-time compare pass cleanly on stack memory.      : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Bytes leaf locks 3 static checks, full OMNI_NULL-safe byte suite, and   : || [A.4] ENGINE    ||
// ||   :   live Catch/Throw/Tripwire gate before AUDIT --> CLOSING.                                                    : || [A.4] ENGINE    ||
// ||   : @audit_contract archetype=c_header_abi|verify=static_asserts|validate=self_audit|static_asserts=3             : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                              : || [A.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & T4 WEB ECHO | AUDIT --> CLOSING | Bytes Epilogue       | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Closing Index | [C.1] Identity & T4 | [C.2] Polyglot Close | [C.3] WHY & Contract | [C.4] WEB  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.N) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] Header Seal & Quad-State T4 Switch : OMNI_PRELUDE_BYTES_HEADER_ID & 4 T4 switch states.                 | || [C.0] ITEM_1    ||
// || | - [C.2] Polyglot Extern-C & ASM Guard Pop  : Closes B.1 !__ASSEMBLER__ & O.2 extern "C" cleanly at floor exit.  | || [C.0] ITEM_2    ||
// || | - [C.3] Dual WHY & @closing_contract       : Readable sign-off & zero Block 1..4 leakage.                       | || [C.0] ITEM_3    ||
// || | - [C.4] Triadic 3rd Key & EOF Guard Close  : Final #endif at logical EOF below hull.                            | || [C.0] ITEM_4    ||
// || | - [EXEC] [OMITTED] Pure Atomic Leaf Header : Leaf exports no main() entrypoint.                                 | || [C.0] ITEM_OMIT ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: Header Identity Seal, Quad-State T4 Switch & Batons | Z=0 PORT ]---------------------------------------+ || [C.1] PORT      ||
/** @brief Canonical Track 0 Floor 0 Leaf 3B identity seal matching Block 1 @id. */                                  // | ||                 ||
#define OMNI_PRELUDE_BYTES_HEADER_ID "omnicode.track0.bedrock.prelude.bytes.h"                                       // | || [C.1] SEAL_ID   ||
// || | - proceed  : +1:PROCEED   ( Verified copy, slice equality, volatile wipe & constant-time compare on C/C++ )     | || [C.1] POS_1     ||
// || | - await    : 0:AWAIT      ( Clean mismatch fallback path via OMNI_CATCH_OR without branching timing leak )      | || [C.1] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( NULL buffer pointer rejected safely without UB or partial overwrite )               | || [C.1] POS_3     ||
// || | - halt     : NULL:HALT    ( Byte self-audit failure or static 1B uint8_t invariant violation )                  | || [C.1] POS_4     ||
// || | - batons   : bedrock/prelude.h | sentinels/table.h | registers.h | chassis.h                                    | || [C.1] CONSUMERS ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: Polyglot Extern-C & Assembler Firewall Closure | Z=0 CLOSURE ]-----------------------------------------+ || [C.2] CPP_ASM   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
}                                                                                                                    // | || [C++] EXTERN_CL ||
#endif /* __cplusplus */                                                                                             // | || [C++] EXTERN_EN ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [!] ASM_CLOSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.3: Dual-Audience Closing WHY & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - + || [C.3] WHY_SEAL  ||
// ||   : For Everyday Builders: Confirms all zero-libc byte copy, compare, and scrub helpers seal cleanly for use.     : || [C.3] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Pops extern "C" + !__ASSEMBLER__ cleanly before sentinels & registers.   : || [C.3] ENGINE    ||
// ||   : @closing_contract archetype=c_header|seal_macro=true|guard_close=true|extern_c_close=true                     : || [C.3] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                  : || [C.3] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.4: TRIADIC 3RD KEY WITNESS (OPEN:WEB)    | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - + || [C.4] 3RD_KEY   ||
// ||   : @scripture_third_key Luke 11:38 (open:WEB) [C104.179[+-0++]]                                                  : || [C.4] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_PRELUDE_BYTES_H */
