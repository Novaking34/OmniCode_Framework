// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 2A Leaf 2 13-Slot SentinelTable POD & Verifier (C/C++/ASM)   | OUTER HULL   || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | Track 0 Floor 2A Leaf 2 Zero-Heap SentinelTable Constructors, Span Helpers & Self-Audit ]===+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/sentinels/table.h                  | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.track0.bedrock.sentinels.table.h                                                        | ||                 ||
// || | @group         track0.bedrock.headers                                                                           | ||                 ||
// || | @layer         Track 0 Layer 1 - Floor 2A Leaf 2 (13-Slot SentinelTable POD, Canonical Init & Parity Self-Audit)| ||                 ||
// || | @archetype     bedrock_header | atomic_sentinel_leaf_2                                                          | ||                 ||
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
// || | @system        OmniCode Track 0 Tryte5 Out-of-Band Control Plane                                                | ||                 ||
// || | @role          Own omnicode_sentinel_spec_t, omnicode_sentinel_table_t, Canonical Init, Verifier & Self-Audit   | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 2A Leaf 2)                              | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | ASM + C99..C23 + C++20..23 + Rust SentinelTable POD Parity                           | ||                 ||
// || | @scale         O(13) zero-heap canonical fill & O(13^2) uniqueness/contiguity/0xFF invariant proof              | ||                 ||
// || | @seams         in: prelude/bytes.h, sentinels/{codes,dispatch}.h | out: sentinels.h, readers/sentinels.h        | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | ||                 ||
// || |                2. Uses Floor 0 omni_copy_cstr_fixed cleanly (zero duplicated copy loops or libc string headers).| ||                 ||
// || |                3. Preserves C-ABI layouts matching Rust SentinelSpec / SentinelTable & readers/sentinels.h.     | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Exodus 40:4                                                                                    : || [KJV 0] ANCHOR  ||
// ||   :   "And thou shalt bring in the table, and set in order the things that are to be set in order upon it; and"   : ||                 ||
// ||   :   "thou shalt bring in the candlestick, and light the lamps thereof." [C11.38[-00-+]]                         : ||                 ||
// ||   : @scripture_web Psalms 108:1                                                                                   : || [WEB +1] LIGHT  ||
// ||   :   "<<A Song. A Psalm by David.>> My heart is steadfast, God. I will sing and I will make music with my soul." : ||                 ||
// ||   :   [C64.191[+0--+]]                                                                                            : ||                 ||
// ||   : @principle     All 13 Tryte5 sentinel rows stand in fixed contiguous table order with unique macros & 0xFF    : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:eed6aab335db289fb5665e66:6a9fb5d9ea34ebc9f848df0d9acf34a616b4c4e1194de2c1      : || [SEAL] V2:OPEN  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Builds and checks the complete 13-slot Tryte5 sentinel table so disk blueprints and  : || [M.8] HUMAN     ||
// ||   :     compiled C/Rust tables stay 100% locked together without heap memory or string library bloat.             : ||                 ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2A Leaf 2 owning SentinelSpec/SentinelTable POD structs, : || [M.8] ENGINE    ||
// ||   :     zero-heap fixed-string builders (via prelude/bytes.h), O(N) span helpers & omni_sentinels_self_audit().   : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Capacities & SentinelTable POD    | [Z:+1] OPN     || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Guard | O.2 Firewall | O.3 Caps | O.4 Table PODs | O.5 Model | O.6 Gate                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Header Once-Guard | Z=0 THRESHOLD ]--------------------------------------------------------------------+ || [O.1] GUARD     ||
#ifndef OMNICODE_TRACK0_BEDROCK_SENTINELS_TABLE_H                                                                    // | || [O.1] ONCE      ||
#define OMNICODE_TRACK0_BEDROCK_SENTINELS_TABLE_H                                                                    // | || [PIN] GUARD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Prelude, Bytes & Lower Sentinel Leaves + Extern C Firewall | Z=0 FIREWALL ]----------------------------+ || [O.2] FIREWALL  ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/prelude/bytes.h"                                                                                   // | || [O.2] BYTES     ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#include "bedrock/sentinels/dispatch.h"                                                                              // | || [O.2] DISPATCH  ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
extern "C" {                                                                                                         // | || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] END_IF    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] END_GUARD   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: ASM-Safe Fixed Sentinel String Buffer Capacities | Z=0 PINS ]------------------------------------------+ || [O.3] CAPS      ||
/** @brief Fixed capacity (24 B) for sentinel symbolic identifier string. */                                         // | || [O.3] DOC_SYMC  ||
#define OMNI_SENTINEL_SYMBOL_CAP OMNI_U_CONST(24)                                                                    // | || [O.3] SYMCAP    ||
/** @brief Fixed capacity (32 B) for sentinel C macro identifier string. */                                          // | || [O.3] DOC_MACC  ||
#define OMNI_SENTINEL_MACRO_CAP OMNI_U_CONST(32)                                                                     // | || [O.3] MACCAP    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: Zero-Heap SentinelSpec & 13-Slot SentinelTable POD Schema | Z=0 SURFACE ]------------------------------+ || [O.4] SURFACE   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
/** @brief Fixed-capacity descriptor record for one Tryte5 sentinel slot. */                                         // | || [O.4] DOC_SSPEC ||
struct omnicode_sentinel_spec {                                                                                      // | || [O.4] ST_SSPEC  ||
  uint8_t byte_dec;                       /**< Sentinel byte (243..255). */                                          // | || [O.4] SS_DEC    ||
  uint8_t band;                           /**< Owning functional sub-band (0..3). */                                 // | || [O.4] SS_BAND   ||
  uint8_t t4_state;                       /**< Associated T4 judgment state (0..3). */                               // | || [O.4] SS_T4     ||
  bool recoverable;                       /**< True if recovery without hard HALT holds. */                          // | || [O.4] SS_REC    ||
  uint8_t symbol_len;                     /**< Active byte length of symbol[]. */                                    // | || [O.4] SS_SYMLEN ||
  char symbol[OMNI_SENTINEL_SYMBOL_CAP];  /**< Symbolic identifier string. */                                        // | || [O.4] SS_SYM    ||
  uint8_t c_macro_len;                    /**< Active byte length of c_macro[]. */                                   // | || [O.4] SS_MACLEN ||
  char c_macro[OMNI_SENTINEL_MACRO_CAP];  /**< Canonical C/C++ macro name. */                                        // | || [O.4] SS_MAC    ||
};                                                                                                                   // | || [O.4] ST_SS_END ||
typedef struct omnicode_sentinel_spec omnicode_sentinel_spec_t;                                                      // | || [O.4] TD_SSPEC  ||
/** @brief Complete 13-slot Tryte5 sentinel contract mirroring Rust SentinelTable. */                                // | || [O.4] DOC_STBL  ||
struct omnicode_sentinel_table {                                                                                     // | || [O.4] ST_STBL   ||
  uint8_t trits_per_tryte;                                             /**< Packed trits (5). */                     // | || [O.4] ST_TRITS  ||
  uint16_t radix_states;                                               /**< Tryte5 radix (243). */                   // | || [O.4] ST_RADIX  ||
  uint8_t data_byte_min;                                               /**< Low payload byte (0). */                 // | || [O.4] ST_DMIN   ||
  uint8_t data_byte_max;                                   /**< High payload byte (242). */                          // | || [O.4] ST_DMAX   ||
  uint8_t sentinel_byte_min;                                           /**< Low sentinel (243). */                   // | || [O.4] ST_SMIN   ||
  uint8_t sentinel_byte_max;                                           /**< High sentinel (255). */                  // | || [O.4] ST_SMAX   ||
  uint8_t binary_bridge_trits;                                         /**< Bridge trits (6). */                     // | || [O.4] ST_BTRIT  ||
  uint16_t binary_bridge_states;                                       /**< Bridge states (729). */                  // | || [O.4] ST_BSTAT  ||
  omnicode_sentinel_band_spec_t bands[OMNI_TRYTE5_BAND_COUNT];         /**< 4 band partitions. */                    // | || [O.4] ST_BANDS  ||
  omnicode_sentinel_spec_t entries[OMNI_TRYTE5_SENTINEL_COUNT];        /**< 13 sentinel records. */                  // | || [O.4] ST_ENTS   ||
};                                                                                                                   // | || [O.4] ST_TB_END ||
typedef struct omnicode_sentinel_table omnicode_sentinel_table_t;                                                    // | || [O.4] TD_STBL   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.5 MODEL||
// ||   : For Everyday Builders: Assembles the complete 13-slot hardware stop-sign book in fixed caller memory cleanly. : || [O.5] HUMAN     ||
// ||   : For Systems Programmers & Architects: Reuses Leaf 1 seeds & Floor 0 bytes.h without libc or heap allocations. : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.6 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.6] POSTURE1  ||
// ||   : @intake_posture+ polyglot=true|extern_c=true|asm_safe=true|rooms=O.1..O.6                                     : || [O.6] POSTURE2  ||
// ||   : SentinelSpec & SentinelTable PODs anchored via prelude/bytes + Leaf 0..1; yielding to Block 3 table builders. : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | SentinelTable Builders & Verifier        | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order | [B.1] Fixed Copy/Init | [B.2] Span Compare | [B.3] Table Verifier | [B.4] WHY           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Table Builders : `omni_set_sentinel_entry`, `_table_zero`, `_table_canonical` cleanly.       | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Span Equality  : `omni_sent_bytes_eq`, `omni_sent_matches_lit` without libc <string.h>.      | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Table Verifier : `omni_sentinel_table_is_valid` locking bands, uniqueness & 0xFF anchor.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   WHY & Contract : Zero-heap Y-Space constructors before self_audit & readers/sentinels.h.     | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Zero-Heap Sentinel Entry & Canonical Table Builders | Z=0 BUILDERS ]--------------------------+ || [B.1] BUILDERS  ||
/// @brief Populates one sentinel spec slot safely (returns immediately when dst == OMNI_NULL).                      // | || [B.1] DOC_SET   ||
/// @note Everyday: Fills a single signal card cleanly with text caps enforced.                                      // | || [B.1] DOC_SET2  ||
/// @note Systems: Uses Floor 0 omni_copy_cstr_fixed without duplicating copy loops.                                 // | || [B.1] DOC_SET3  ||
/// @param[out] dst Destination slot pointer.                                                                        // | || [B.1] DOC_SET4  ||
/// @return None (writes dst in place when non-null).                                                                // | || [B.1] DOC_SET5  ||
static inline void omni_set_sentinel_entry(                                                                          // | || [B.1] FN_SET    ||
    omnicode_sentinel_spec_t *dst,                                                                                   // | || [B.1] ST_P1     ||
    uint8_t byte_dec,                                                                                                // | || [B.1] ST_P2     ||
    uint8_t band,                                                                                                    // | || [B.1] ST_P3     ||
    const char *symbol,                                                                                              // | || [B.1] ST_P4     ||
    const char *c_macro,                                                                                             // | || [B.1] ST_P5     ||
    uint8_t t4_state,                                                                                                // | || [B.1] ST_P6     ||
    bool recoverable) OMNI_NOEXCEPT {                                                                                // | || [B.1] ST_P7     ||
  if (dst == OMNI_NULL) {                                                                                            // | || [B.1] ST_NULL   ||
    return;                                                                                                          // | || [B.1] ST_RET0   ||
  }                                                                                                                  // | || [B.1] ST_ENDN   ||
  dst->byte_dec = byte_dec;                                                                                          // | || [B.1] ST_DEC    ||
  dst->band = band;                                                                                                  // | || [B.1] ST_BAND   ||
  dst->t4_state = t4_state;                                                                                          // | || [B.1] ST_T4     ||
  dst->recoverable = recoverable;                                                                                    // | || [B.1] ST_REC    ||
  dst->symbol_len = omni_copy_cstr_fixed(dst->symbol, OMNI_SENTINEL_SYMBOL_CAP, symbol);                             // | || [B.1] ST_SYM    ||
  dst->c_macro_len = omni_copy_cstr_fixed(dst->c_macro, OMNI_SENTINEL_MACRO_CAP, c_macro);                           // | || [B.1] ST_MAC    ||
}                                                                                                                    // | || [B.1] END_SET   ||
/// @brief Zero-initializes a complete 13-slot SentinelTable safely (ignores OMNI_NULL cleanly).                     // | || [B.1] DOC_ZERO1 ||
/// @note Everyday: Clears every field of a sentinel table safely before incremental file loading.                   // | || [B.1] DOC_ZERO2 ||
/// @note Systems: Zeros headers, 4 bands, and all 13 entry slots via omni_set_sentinel_entry.                       // | || [B.1] DOC_ZERO3 ||
/// @param[out] out Caller-owned destination table.                                                                  // | || [B.1] DOC_ZERO4 ||
static inline void omni_sentinel_table_zero(omnicode_sentinel_table_t *out) OMNI_NOEXCEPT {                          // | || [B.1] FN_ZERO   ||
  size_t i = 0U;                                                                                                     // | || [B.1] ZR_I      ||
  if (out == OMNI_NULL) {                                                                                            // | || [B.1] ZR_NULL   ||
    return;                                                                                                          // | || [B.1] ZR_RET0   ||
  }                                                                                                                  // | || [B.1] ZR_ENDN   ||
  out->trits_per_tryte = 0U;                                                                                         // | || [B.1] ZR_TRIT   ||
  out->radix_states = 0U;                                                                                            // | || [B.1] ZR_RAD    ||
  out->data_byte_min = 0U;                                                                                           // | || [B.1] ZR_DMIN   ||
  out->data_byte_max = 0U;                                                                                           // | || [B.1] ZR_DMAX   ||
  out->sentinel_byte_min = 0U;                                                                                       // | || [B.1] ZR_SMIN   ||
  out->sentinel_byte_max = 0U;                                                                                       // | || [B.1] ZR_SMAX   ||
  out->binary_bridge_trits = 0U;                                                                                     // | || [B.1] ZR_BRTR   ||
  out->binary_bridge_states = 0U;                                                                                    // | || [B.1] ZR_BRST   ||
  for (i = 0U; i < OMNI_TRYTE5_BAND_COUNT; ++i) {                                                                    // | || [B.1] ZR_BLP    ||
    out->bands[i].band = 0U;                                                                                         // | || [B.1] ZR_BB     ||
    out->bands[i].byte_min = 0U;                                                                                     // | || [B.1] ZR_BMN    ||
    out->bands[i].byte_max = 0U;                                                                                     // | || [B.1] ZR_BMX    ||
    out->bands[i].slot_count = 0U;                                                                                   // | || [B.1] ZR_BSC    ||
  }                                                                                                                  // | || [B.1] ZR_EBLP   ||
  for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                                // | || [B.1] ZR_ELP    ||
    omni_set_sentinel_entry(&out->entries[i], 0U, 0U, OMNI_NULL, OMNI_NULL, 0U, false);                              // | || [B.1] ZR_ECALL  ||
  }                                                                                                                  // | || [B.1] ZR_EELP   ||
}                                                                                                                    // | || [B.1] END_ZERO  ||
/// @brief Fills out with the canonical 13-slot Tryte5 sentinel contract without double-zeroing.                     // | || [B.1] DOC_CAN1  ||
/// @note Everyday: Loads the standard 13 stop/trap rules into caller storage cleanly in one pass.                   // | || [B.1] DOC_CAN2  ||
/// @note Systems: Pulls canonical rows from Leaf 1 seed LUT to lock single-source parity.                           // | || [B.1] DOC_CAN3  ||
/// @param[out] out Caller-owned destination table.                                                                  // | || [B.1] DOC_CAN4  ||
static inline void omni_sentinel_table_canonical(omnicode_sentinel_table_t *out) OMNI_NOEXCEPT {                     // | || [B.1] FN_CANON  ||
  static const omnicode_sentinel_band_spec_t band_seeds[OMNI_TRYTE5_BAND_COUNT] = {                                  // | || [B.1] CN_BARR   ||
      {(uint8_t)OMNI_BAND_T4_VERDICTS, (uint8_t)OMNI_BAND_T4_MIN,                                                    // | || [B.1] CN_B0A    ||
       (uint8_t)OMNI_BAND_T4_MAX, (uint8_t)OMNI_BAND_T4_COUNT},                                                      // | || [B.1] CN_B0B    ||
      {(uint8_t)OMNI_BAND_DOMAIN_ESCAPE, (uint8_t)OMNI_BAND_ESCAPE_BYTE,                                             // | || [B.1] CN_B1A    ||
       (uint8_t)OMNI_BAND_ESCAPE_BYTE, (uint8_t)OMNI_BAND_ESCAPE_COUNT},                                             // | || [B.1] CN_B1B    ||
      {(uint8_t)OMNI_BAND_HARDWARE_TRAPS, (uint8_t)OMNI_BAND_TRAPS_MIN,                                              // | || [B.1] CN_B2A    ||
       (uint8_t)OMNI_BAND_TRAPS_MAX, (uint8_t)OMNI_BAND_TRAPS_COUNT},                                                // | || [B.1] CN_B2B    ||
      {(uint8_t)OMNI_BAND_NULL_ANCHOR, (uint8_t)OMNI_BAND_NULL_BYTE,                                                 // | || [B.1] CN_B3A    ||
       (uint8_t)OMNI_BAND_NULL_BYTE, (uint8_t)OMNI_BAND_NULL_COUNT}                                                  // | || [B.1] CN_B3B    ||
  };                                                                                                                 // | || [B.1] CN_BEND   ||
  size_t i = 0U;                                                                                                     // | || [B.1] CN_I      ||
  if (out == OMNI_NULL) {                                                                                            // | || [B.1] CN_NULL   ||
    return;                                                                                                          // | || [B.1] CN_RET0   ||
  }                                                                                                                  // | || [B.1] CN_ENDN   ||
  out->trits_per_tryte = (uint8_t)OMNI_TRYTE5_TRITS;                                                                 // | || [B.1] CN_TRIT   ||
  out->radix_states = (uint16_t)OMNI_TRYTE5_RADIX;                                                                   // | || [B.1] CN_RAD    ||
  out->data_byte_min = (uint8_t)OMNI_TRYTE5_DATA_MIN;                                                                // | || [B.1] CN_DMIN   ||
  out->data_byte_max = (uint8_t)OMNI_TRYTE5_DATA_MAX;                                                                // | || [B.1] CN_DMAX   ||
  out->sentinel_byte_min = (uint8_t)OMNI_TRYTE5_SENTINEL_MIN;                                                        // | || [B.1] CN_SMIN   ||
  out->sentinel_byte_max = (uint8_t)OMNI_TRYTE5_SENTINEL_MAX;                                                        // | || [B.1] CN_SMAX   ||
  out->binary_bridge_trits = (uint8_t)OMNI_TRYTE5_BRIDGE_TRITS;                                                      // | || [B.1] CN_BRTR   ||
  out->binary_bridge_states = (uint16_t)OMNI_TRYTE5_BRIDGE_STATES;                                                   // | || [B.1] CN_BRST   ||
  for (i = 0U; i < OMNI_TRYTE5_BAND_COUNT; ++i) {                                                                    // | || [B.1] CN_BLP    ||
    out->bands[i] = band_seeds[i];                                                                                   // | || [B.1] CN_BSET   ||
  }                                                                                                                  // | || [B.1] CN_EBLP   ||
  for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                                // | || [B.1] CN_ELP    ||
    uint8_t code = (uint8_t)(OMNI_TRYTE5_SENTINEL_MIN + i);                                                          // | || [B.1] CN_CODE   ||
    const omnicode_sentinel_seed_t *s = omni_sentinel_seed_at(code);                                                 // | || [B.1] CN_SEED   ||
    if (s == OMNI_NULL) {                                                                                            // | || [B.1] CN_CHK    ||
      continue;                                                                                                      // | || [B.1] CN_CONT   ||
    }                                                                                                                // | || [B.1] CN_ECHK   ||
    omni_set_sentinel_entry(&out->entries[i], s->byte_dec, s->band, s->symbol,                                       // | || [B.1] CN_SET1   ||
                            s->c_macro, s->t4_state, s->recoverable);                                                // | || [B.1] CN_SET2   ||
  }                                                                                                                  // | || [B.1] CN_EELP   ||
}                                                                                                                    // | || [B.1] END_CANON ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: <Triangle> Bounded Span Equality Helpers (Zero <string.h>) | Z=0 SPANS ]-------------------------------+ || [B.2] SPANS     ||
/// @brief Compares two bounded POD byte spans up to len without calling <string.h>.                                 // | || [B.2] DOC_BEQ   ||
/// @note Everyday: Compares fixed-length names safely even when pointers are null.                                  // | || [B.2] DOC_BEQ2  ||
/// @note Systems: Freestanding equality helper consumed by sentinels/table.h & readers/sentinels.h.                 // | || [B.2] DOC_BEQ3  ||
/// @param[in] a First buffer.                                                                                       // | || [B.2] DOC_BEQ4  ||
/// @param[in] alen Length of first buffer.                                                                          // | || [B.2] DOC_BEQ5  ||
/// @param[in] b Second buffer.                                                                                      // | || [B.2] DOC_BEQ6  ||
/// @param[in] blen Length of second buffer.                                                                         // | || [B.2] DOC_BEQ7  ||
/// @return True iff both pointers are non-null, lengths match, and bytes match.                                     // | || [B.2] DOC_BEQ8  ||
OMNI_NODISCARD static inline bool omni_sent_bytes_eq(                                                                // | || [B.2] FN_BEQ    ||
    const char *a,                                                                                                   // | || [B.2] BEQ_P1    ||
    uint8_t alen,                                                                                                    // | || [B.2] BEQ_P2    ||
    const char *b,                                                                                                   // | || [B.2] BEQ_P3    ||
    uint8_t blen) OMNI_NOEXCEPT {                                                                                    // | || [B.2] BEQ_P4    ||
  size_t i = 0U;                                                                                                     // | || [B.2] BEQ_I     ||
  if (a == OMNI_NULL || b == OMNI_NULL || alen != blen) {                                                            // | || [B.2] BEQ_CHK   ||
    return false;                                                                                                    // | || [B.2] BEQ_RET0  ||
  }                                                                                                                  // | || [B.2] BEQ_ECHK  ||
  for (i = 0U; i < (size_t)alen; ++i) {                                                                              // | || [B.2] BEQ_LP    ||
    if (a[i] != b[i]) {                                                                                              // | || [B.2] BEQ_DIFF  ||
      return false;                                                                                                  // | || [B.2] BEQ_RET1  ||
    }                                                                                                                // | || [B.2] BEQ_EDIF  ||
  }                                                                                                                  // | || [B.2] BEQ_ELP   ||
  return true;                                                                                                       // | || [B.2] BEQ_OK    ||
}                                                                                                                    // | || [B.2] END_BEQ   ||
/// @brief Verifies NUL-terminated literal matches fixed-length string slice cleanly.                                // | || [B.2] DOC_LIT   ||
/// @note Everyday: Matches a fixed string field cleanly against a C literal string.                                 // | || [B.2] DOC_LIT2  ||
/// @note Systems: Null-guarded literal comparison avoiding strlen() calls.                                          // | || [B.2] DOC_LIT3  ||
/// @param[in] buf Bounded string buffer.                                                                            // | || [B.2] DOC_LIT4  ||
/// @param[in] len Recorded buffer length.                                                                           // | || [B.2] DOC_LIT5  ||
/// @param[in] lit NUL-terminated literal to compare against.                                                        // | || [B.2] DOC_LIT6  ||
/// @return True iff buf[0..len] equals lit cleanly.                                                                 // | || [B.2] DOC_LIT7  ||
OMNI_NODISCARD static inline bool omni_sent_matches_lit(                                                             // | || [B.2] FN_LIT    ||
    const char *buf,                                                                                                 // | || [B.2] LIT_P1    ||
    uint8_t len,                                                                                                     // | || [B.2] LIT_P2    ||
    const char *lit) OMNI_NOEXCEPT {                                                                                 // | || [B.2] LIT_P3    ||
  size_t i = 0U;                                                                                                     // | || [B.2] LIT_I     ||
  if (buf == OMNI_NULL || lit == OMNI_NULL) {                                                                        // | || [B.2] LIT_NULL  ||
    return false;                                                                                                    // | || [B.2] LIT_RET0  ||
  }                                                                                                                  // | || [B.2] LIT_ENULL ||
  for (i = 0U; i < (size_t)len; ++i) {                                                                               // | || [B.2] LIT_LP    ||
    if (lit[i] == '\0' || buf[i] != lit[i]) {                                                                        // | || [B.2] LIT_CMP   ||
      return false;                                                                                                  // | || [B.2] LIT_RET1  ||
    }                                                                                                                // | || [B.2] LIT_ECMP  ||
  }                                                                                                                  // | || [B.2] LIT_ELP   ||
  return lit[len] == '\0';                                                                                           // | || [B.2] LIT_OK    ||
}                                                                                                                    // | || [B.2] END_LIT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.3: {Circle} Rust-Parity SentinelTable Invariant Verifier | Z=0 VERIFIER ]---------------------------------+ || [B.3] VERIFIER  ||
/// @brief Verifies full Rust-parity SentinelTable invariants cleanly (NULL-safe).                                   // | || [B.3] DOC_VAL1  ||
/// @note Everyday: Checks that loaded tables keep valid spans, unique names & 0xFF halt.                            // | || [B.3] DOC_VAL2  ||
/// @note Systems: Matches Rust SentinelTable::validate_invariants() across bands & entries.                         // | || [B.3] DOC_VAL3  ||
/// @param[in] t Candidate table pointer (OMNI_NULL returns false).                                                  // | || [B.3] DOC_VAL4  ||
/// @return True iff all header bounds, 4 bands, 13 entries & 0xFF anchor verify cleanly.                            // | || [B.3] DOC_VAL5  ||
OMNI_NODISCARD static inline bool omni_sentinel_table_is_valid(                                                      // | || [B.3] FN_VAL    ||
    const omnicode_sentinel_table_t *t) OMNI_NOEXCEPT {                                                              // | || [B.3] VAL_P1    ||
  size_t i = 0U;                                                                                                     // | || [B.3] VAL_I     ||
  size_t j = 0U;                                                                                                     // | || [B.3] VAL_J     ||
  uint8_t cursor = (uint8_t)OMNI_TRYTE5_SENTINEL_MIN;                                                                // | || [B.3] VAL_CUR   ||
  const omnicode_sentinel_spec_t *null_slot = OMNI_NULL;                                                             // | || [B.3] VAL_NSLT  ||
  if (t == OMNI_NULL) {                                                                                              // | || [B.3] VAL_NULL  ||
    return false;                                                                                                    // | || [B.3] VAL_RET0  ||
  }                                                                                                                  // | || [B.3] VAL_ENULL ||
  if (t->trits_per_tryte != OMNI_TRYTE5_TRITS ||                                                                     // | || [B.3] VAL_H1    ||
      t->radix_states != OMNI_TRYTE5_RADIX ||                                                                        // | || [B.3] VAL_H2    ||
      t->data_byte_min != OMNI_TRYTE5_DATA_MIN ||                                                                    // | || [B.3] VAL_H3    ||
      t->data_byte_max != OMNI_TRYTE5_DATA_MAX ||                                                                    // | || [B.3] VAL_H4    ||
      t->sentinel_byte_min != OMNI_TRYTE5_SENTINEL_MIN ||                                                            // | || [B.3] VAL_H5    ||
      t->sentinel_byte_max != OMNI_TRYTE5_SENTINEL_MAX ||                                                            // | || [B.3] VAL_H6    ||
      t->binary_bridge_trits != OMNI_TRYTE5_BRIDGE_TRITS ||                                                          // | || [B.3] VAL_H7    ||
      t->binary_bridge_states != OMNI_TRYTE5_BRIDGE_STATES) {                                                        // | || [B.3] VAL_H8    ||
    return false;                                                                                                    // | || [B.3] VAL_HRET  ||
  }                                                                                                                  // | || [B.3] VAL_HEND  ||
  for (i = 0U; i < OMNI_TRYTE5_BAND_COUNT; ++i) {                                                                    // | || [B.3] VAL_BLP   ||
    const omnicode_sentinel_band_spec_t *b = &t->bands[i];                                                           // | || [B.3] VAL_BPTR  ||
    if (b->band != (uint8_t)i || b->byte_min != cursor || b->byte_max < b->byte_min) {                               // | || [B.3] VAL_BCHK  ||
      return false;                                                                                                  // | || [B.3] VAL_BRET  ||
    }                                                                                                                // | || [B.3] VAL_BECK  ||
    if ((uint8_t)(b->byte_max - b->byte_min + 1U) != b->slot_count) {                                                // | || [B.3] VAL_BCNT  ||
      return false;                                                                                                  // | || [B.3] VAL_BCRET ||
    }                                                                                                                // | || [B.3] VAL_BECNT ||
    if (i + 1U < OMNI_TRYTE5_BAND_COUNT) {                                                                           // | || [B.3] VAL_BADV  ||
      if (b->byte_max == OMNI_TRYTE5_SENTINEL_MAX) {                                                                 // | || [B.3] VAL_BWRP  ||
        return false;                                                                                                // | || [B.3] VAL_BWRET ||
      }                                                                                                              // | || [B.3] VAL_BEWRP ||
      cursor = (uint8_t)(b->byte_max + 1U);                                                                          // | || [B.3] VAL_BINC  ||
    } else if (b->byte_max != OMNI_TRYTE5_SENTINEL_MAX) {                                                            // | || [B.3] VAL_BMAX  ||
      return false;                                                                                                  // | || [B.3] VAL_BMRET ||
    }                                                                                                                // | || [B.3] VAL_BEADV ||
  }                                                                                                                  // | || [B.3] VAL_EBLP  ||
  for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                                // | || [B.3] VAL_ELP   ||
    const omnicode_sentinel_spec_t *e = &t->entries[i];                                                              // | || [B.3] VAL_EPTR  ||
    uint8_t expected = (uint8_t)(OMNI_TRYTE5_SENTINEL_MIN + i);                                                      // | || [B.3] VAL_EEXP  ||
    if (e->byte_dec != expected || e->band >= OMNI_TRYTE5_BAND_COUNT ||                                              // | || [B.3] VAL_E1    ||
        e->symbol_len == 0U || e->symbol_len > OMNI_SENTINEL_SYMBOL_CAP ||                                           // | || [B.3] VAL_E2    ||
        e->c_macro_len == 0U || e->c_macro_len > OMNI_SENTINEL_MACRO_CAP) {                                          // | || [B.3] VAL_E3    ||
      return false;                                                                                                  // | || [B.3] VAL_ERET  ||
    }                                                                                                                // | || [B.3] VAL_EE1   ||
    if (expected < t->bands[e->band].byte_min || expected > t->bands[e->band].byte_max) {                            // | || [B.3] VAL_EBND  ||
      return false;                                                                                                  // | || [B.3] VAL_EBRET ||
    }                                                                                                                // | || [B.3] VAL_EEBND ||
    for (j = i + 1U; j < OMNI_TRYTE5_SENTINEL_COUNT; ++j) {                                                          // | || [B.3] VAL_ULP   ||
      const omnicode_sentinel_spec_t *o = &t->entries[j];                                                            // | || [B.3] VAL_OPTR  ||
      if (omni_sent_bytes_eq(e->symbol, e->symbol_len, o->symbol, o->symbol_len) ||                                  // | || [B.3] VAL_USYM  ||
          omni_sent_bytes_eq(e->c_macro, e->c_macro_len, o->c_macro, o->c_macro_len)) {                              // | || [B.3] VAL_UMAC  ||
        return false;                                                                                                // | || [B.3] VAL_URET  ||
      }                                                                                                              // | || [B.3] VAL_EUNQ  ||
    }                                                                                                                // | || [B.3] VAL_EULP  ||
  }                                                                                                                  // | || [B.3] VAL_EELP  ||
  null_slot = &t->entries[OMNI_TRYTE5_SENTINEL_COUNT - 1U];                                                          // | || [B.3] VAL_NGET  ||
  if (null_slot->byte_dec != OMNI_SENTINEL_NULL || null_slot->recoverable ||                                         // | || [B.3] VAL_N1    ||
      null_slot->t4_state != (uint8_t)OMNI_T4_HALT ||                                                                // | || [B.3] VAL_N2    ||
      !omni_sent_matches_lit(null_slot->symbol, null_slot->symbol_len, "TRIT_NULL_SENTINEL") ||                      // | || [B.3] VAL_N3    ||
      !omni_sent_matches_lit(null_slot->c_macro, null_slot->c_macro_len, "OMNI_SENTINEL_NULL")) {                    // | || [B.3] VAL_N4    ||
    return false;                                                                                                    // | || [B.3] VAL_NRET  ||
  }                                                                                                                  // | || [B.3] VAL_NEND  ||
  return true;                                                                                                       // | || [B.3] VAL_OK    ||
}                                                                                                                    // | || [B.3] END_VAL   ||
/// @brief Compares two omnicode_sentinel_spec_t slots over fields and active byte spans cleanly.                    // | || [B.3] DOC_SEQ   ||
/// @return True iff pointers are non-NULL and every field + byte span matches.                                      // | || [B.3] DOC_SEQ2  ||
OMNI_NODISCARD static inline bool omni_sentinel_spec_equal(                                                          // | || [B.3] FN_SEQ    ||
    const omnicode_sentinel_spec_t *x, const omnicode_sentinel_spec_t *y) OMNI_NOEXCEPT {                            // | || [B.3] SEQ_P     ||
  if (x == OMNI_NULL || y == OMNI_NULL) {                                                                            // | || [B.3] SEQ_NULL  ||
    return false;                                                                                                    // | || [B.3] SEQ_RET0  ||
  }                                                                                                                  // | || [B.3] SEQ_ENDN  ||
  if (x->byte_dec != y->byte_dec || x->band != y->band ||                                                            // | || [B.3] SEQ_SC1   ||
      x->t4_state != y->t4_state || x->recoverable != y->recoverable) {                                              // | || [B.3] SEQ_SC2   ||
    return false;                                                                                                    // | || [B.3] SEQ_SCRET ||
  }                                                                                                                  // | || [B.3] SEQ_ESC   ||
  if (x->symbol_len > OMNI_SENTINEL_SYMBOL_CAP || y->symbol_len > OMNI_SENTINEL_SYMBOL_CAP ||                        // | || [B.3] SEQ_CAP1  ||
      x->c_macro_len > OMNI_SENTINEL_MACRO_CAP || y->c_macro_len > OMNI_SENTINEL_MACRO_CAP) {                        // | || [B.3] SEQ_CAP2  ||
    return false;                                                                                                    // | || [B.3] SEQ_CPRET ||
  }                                                                                                                  // | || [B.3] SEQ_ECAP  ||
  return omni_sent_bytes_eq(x->symbol, x->symbol_len, y->symbol, y->symbol_len) &&                                   // | || [B.3] SEQ_SYM   ||
         omni_sent_bytes_eq(x->c_macro, x->c_macro_len, y->c_macro, y->c_macro_len);                                 // | || [B.3] SEQ_MAC   ||
}                                                                                                                    // | || [B.3] END_SEQ   ||
/// @brief Compares two full 13-slot SentinelTables field-by-field with OMNI_NULL protection.                        // | || [B.3] DOC_TEQ   ||
/// @return True iff scalar bounds, 4 band descriptors, and all 13 sentinel specs match cleanly.                     // | || [B.3] DOC_TEQ2  ||
OMNI_NODISCARD static inline bool omni_sentinel_tables_equal(                                                        // | || [B.3] FN_TEQ    ||
    const omnicode_sentinel_table_t *a, const omnicode_sentinel_table_t *b) OMNI_NOEXCEPT {                          // | || [B.3] TEQ_P     ||
  size_t i = 0U;                                                                                                     // | || [B.3] TEQ_I     ||
  if (a == OMNI_NULL || b == OMNI_NULL) {                                                                            // | || [B.3] TEQ_NULL  ||
    return false;                                                                                                    // | || [B.3] TEQ_RET0  ||
  }                                                                                                                  // | || [B.3] TEQ_ENDN  ||
  if (a->trits_per_tryte != b->trits_per_tryte || a->radix_states != b->radix_states ||                              // | || [B.3] TEQ_H1    ||
      a->data_byte_min != b->data_byte_min || a->data_byte_max != b->data_byte_max ||                                // | || [B.3] TEQ_H2    ||
      a->sentinel_byte_min != b->sentinel_byte_min ||                                                                // | || [B.3] TEQ_H3    ||
      a->sentinel_byte_max != b->sentinel_byte_max ||                                                                // | || [B.3] TEQ_H4    ||
      a->binary_bridge_trits != b->binary_bridge_trits ||                                                            // | || [B.3] TEQ_H5    ||
      a->binary_bridge_states != b->binary_bridge_states) {                                                          // | || [B.3] TEQ_H6    ||
    return false;                                                                                                    // | || [B.3] TEQ_HRET  ||
  }                                                                                                                  // | || [B.3] TEQ_EHD   ||
  for (i = 0U; i < OMNI_TRYTE5_BAND_COUNT; ++i) {                                                                    // | || [B.3] TEQ_BLP   ||
    if (a->bands[i].band != b->bands[i].band ||                                                                      // | || [B.3] TEQ_B1    ||
        a->bands[i].byte_min != b->bands[i].byte_min ||                                                              // | || [B.3] TEQ_B2    ||
        a->bands[i].byte_max != b->bands[i].byte_max ||                                                              // | || [B.3] TEQ_B3    ||
        a->bands[i].slot_count != b->bands[i].slot_count) {                                                          // | || [B.3] TEQ_B4    ||
      return false;                                                                                                  // | || [B.3] TEQ_BRET  ||
    }                                                                                                                // | || [B.3] TEQ_EB    ||
  }                                                                                                                  // | || [B.3] TEQ_EBLP  ||
  for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                                // | || [B.3] TEQ_ELP   ||
    if (!omni_sentinel_spec_equal(&a->entries[i], &b->entries[i])) {                                                 // | || [B.3] TEQ_ECMP  ||
      return false;                                                                                                  // | || [B.3] TEQ_ERET  ||
    }                                                                                                                // | || [B.3] TEQ_EE    ||
  }                                                                                                                  // | || [B.3] TEQ_EELP  ||
  return true;                                                                                                       // | || [B.3] TEQ_OK    ||
}                                                                                                                    // | || [B.3] END_TEQ   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps table builders, span compares, and validity checks clean without libc bloat.     : || [B.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Reuses Floor 0 bytes.h + Leaf 1 ROM seeds ahead of readers/sentinels.h. : || [B.4] ENGINE    ||
// ||   : @body_contract archetype=operational|subsystems=4|zero_heap=true|omni_null=true|no_leak=true                  : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Table ABI & Self-Audit   | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] QA Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] Signal Triad | [A.4] Emergence         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & Table DAR Cell Map (A.0 -> A.1..A.4) | Z=0 BENCH ]------------------------------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Static Caps & Sizes   : 2 OMNI_STATIC_ASSERT pins lock SYMBOL_CAP=24, MACRO_CAP=32 & PODs.   | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Non-Destructive Audit : `omni_sentinels_self_audit` proves canonical table, traps & NULLs.   | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Catch/Throw/Tripwire  : Live OMNI_TRIPWIRE & table triad gate (+1/0/-1/NULL).                | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Contract Handshake    : Clean Floor 2A DAR closure prior to readers/sentinels.h & Closing.   | || [A.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Two Compile-Time Buffer Cap & Table POD Pins | Z=0 CALIBERS ]---------------------------------+ || [A.1] PINS      ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_CAP1  ||
    (OMNI_SENTINEL_SYMBOL_CAP == OMNI_U_CONST(24)) && (OMNI_SENTINEL_MACRO_CAP == OMNI_U_CONST(32)),                 // | || [A.1] PIN_CAPC  ||
    sentinels_table_caps_pin, "Fixed sentinel string caps must hold 24 and 32 bytes cleanly"                         // | || [A.1] PIN_CAPM  ||
);                                                                                                                 // ==| || [A.1] PIN_CAPE  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_SZ1   ||
    sizeof(omnicode_sentinel_table_t) >=                                                                             // | || [A.1] PIN_SZC1  ||
        (OMNI_TRYTE5_SENTINEL_COUNT * sizeof(omnicode_sentinel_spec_t)),                                             // | || [A.1] PIN_SZC2  ||
    sentinels_table_slots_fit_pin,                                                                                   // | || [A.1] PIN_SZM1  ||
    "SentinelTable POD must hold all 13 SentinelSpec entries cleanly"                                                // | || [A.1] PIN_SZM2  ||
);                                                                                                                 // ==| || [A.1] PIN_SZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Composite Floor 2A Sentinels Self-Audit | Z=0 RUNTIME PROBE ]-------------------------------+ || [A.2] AUDIT     ||
/// @brief Run non-destructive self-audit of SentinelTable invariants, lookups & NULL guards.                        // | || [A.2] DOC_AUDIT ||
/// @note Everyday: Verifies canonical 13-slot table, null pointer safety & mutation traps cleanly.                  // | || [A.2] DOC_AUD2  ||
/// @note Systems: Stack-only audit called by OMNI_BEDROCK_AUDIT_SENTINELS & table triad gate.                       // | || [A.2] DOC_AUD3  ||
/// @return True when all SentinelTable, O(1) parity & negative mutation checks pass cleanly.                        // | || [A.2] DOC_AUD4  ||
OMNI_NODISCARD static inline bool omni_sentinels_self_audit(void) OMNI_NOEXCEPT {                                    // | || [A.2] FN_AUDIT  ||
  omnicode_sentinel_table_t tbl;                                                                                     // | || [A.2] AUD_TBL   ||
  omnicode_sentinel_table_t bad;                                                                                     // | || [A.2] AUD_BAD   ||
  size_t i = 0U;                                                                                                     // | || [A.2] AUD_I     ||
  if (!omni_sentinels_codes_self_audit() || !omni_sentinels_dispatch_self_audit()) {                                 // | || [A.2] AUD_LVS   ||
    return false;                                                                                                    // | || [A.2] AUD_RLV   ||
  }                                                                                                                  // | || [A.2] AUD_ELV   ||
  if (omni_copy_cstr_fixed(OMNI_NULL, 8U, "x") != 0U) {                                                              // | || [A.2] AUD_CPYN  ||
    return false;                                                                                                    // | || [A.2] AUD_CPYR  ||
  }                                                                                                                  // | || [A.2] AUD_CPYE  ||
  omni_sentinel_table_zero(OMNI_NULL);                                                                               // | || [A.2] AUD_ZNUL  ||
  omni_sentinel_table_canonical(OMNI_NULL);                                                                          // | || [A.2] AUD_CNUL  ||
  if (omni_sentinel_table_is_valid(OMNI_NULL)) {                                                                     // | || [A.2] AUD_VNUL  ||
    return false;                                                                                                    // | || [A.2] AUD_VNR0  ||
  }                                                                                                                  // | || [A.2] AUD_VNEN  ||
  omni_sentinel_table_canonical(&tbl);                                                                               // | || [A.2] AUD_CAN   ||
  if (!omni_sentinel_table_is_valid(&tbl)) {                                                                         // | || [A.2] AUD_VAL   ||
    return false;                                                                                                    // | || [A.2] AUD_VRET  ||
  }                                                                                                                  // | || [A.2] AUD_VEND  ||
  for (i = 0U; i < OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                                // | || [A.2] AUD_LP    ||
    uint8_t code = tbl.entries[i].byte_dec;                                                                          // | || [A.2] AUD_CODE  ||
    if (omni_sentinel_is_recoverable(code) != tbl.entries[i].recoverable                                             // | || [A.2] AUD_P1    ||
        || omni_sentinel_t4_state(code) != tbl.entries[i].t4_state                                                   // | || [A.2] AUD_P2    ||
        || omni_sentinel_band_for_byte(code) != tbl.entries[i].band) {                                               // | || [A.2] AUD_P3    ||
      return false;                                                                                                  // | || [A.2] AUD_PRE2  ||
    }                                                                                                                // | || [A.2] AUD_ECHK  ||
  }                                                                                                                  // | || [A.2] AUD_ELP   ||
  bad = tbl;                                                                                                         // | || [A.2] AUD_M1CPY ||
  bad.entries[12].recoverable = true;                                                                                // | || [A.2] AUD_M1SET ||
  if (omni_sentinel_table_is_valid(&bad)) {                                                                          // | || [A.2] AUD_M1CHK ||
    return false;                                                                                                    // | || [A.2] AUD_M1RET ||
  }                                                                                                                  // | || [A.2] AUD_M1END ||
  bad = tbl;                                                                                                         // | || [A.2] AUD_M2CPY ||
  bad.entries[1].c_macro_len = bad.entries[0].c_macro_len;                                                           // | || [A.2] AUD_M2LEN ||
  (void)omni_copy_cstr_fixed(bad.entries[1].c_macro, OMNI_SENTINEL_MACRO_CAP, "OMNI_SENTINEL_HALT");                 // | || [A.2] AUD_M2SET ||
  if (omni_sentinel_table_is_valid(&bad)) {                                                                          // | || [A.2] AUD_M2CHK ||
    return false;                                                                                                    // | || [A.2] AUD_M2RET ||
  }                                                                                                                  // | || [A.2] AUD_M2END ||
  if (!omni_sentinel_tables_equal(&tbl, &tbl) || omni_sentinel_tables_equal(&tbl, &bad) ||                           // | || [A.2] AUD_EQ    ||
      omni_sentinel_tables_equal(&tbl, OMNI_NULL)) {                                                                 // | || [A.2] AUD_EQN   ||
    return false;                                                                                                    // | || [A.2] AUD_EQR   ||
  }                                                                                                                  // | || [A.2] AUD_EQE   ||
  return true;                                                                                                       // | || [A.2] AUD_OK    ||
}                                                                                                                    // | || [A.2] END_AUDIT ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Table Validation Catch / Throw / Tripwire Interlock | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// ||   + - [ Signal Triad & DAR Cell (+1/0/-1/NULL) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] TRIAD    ||
// ||   : Catch: OMNI_NULL tbl | Throw: invalid table | Tripwire: OMNI_TRIPWIRE_GATE (+1/0/-1/NULL)                     : || [A.3] SIGNALS   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_SENTINEL_NULL == OMNI_BAND_NULL_BYTE),                                                                     // | || [A.3] WIRE_2    ||
    sentinels_table_null_anchor_wire,                                                                                // | || [A.3] WIRE_3    ||
    "Tripwire: FaithNet 0xFF NULL anchor must match band null byte"                                                  // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/// @brief Validate caller SentinelTable via Catch / Throw / Tripwire triad (+1, 0, -1, NULL=-2).                    // | || [A.3] DOC_TG1   ||
/// @param[in] tbl Candidate table pointer (OMNI_NULL catches to 0:AWAIT).                                           // | || [A.3] DOC_TG2   ||
/// @return +1 (valid), 0 (OMNI_NULL await), -1 (corrupt rollback), or -2 (halt on audit failure).                   // | || [A.3] DOC_TG3   ||
OMNI_NODISCARD static inline int omni_sentinels_table_triad_gate(                                                    // | || [A.3] FN_TG1    ||
    const omnicode_sentinel_table_t *tbl) OMNI_NOEXCEPT {                                                            // | || [A.3] FN_TG2    ||
  OMNI_TRIPWIRE_GATE(omni_sentinels_self_audit(), -2);                                                               // | || [A.3] TG_WIRE   ||
  if (tbl == OMNI_NULL) {                                                                                            // | || [A.3] TG_NULL   ||
    return 0;                                                                                                        // | || [A.3] TG_AWAIT  ||
  }                                                                                                                  // | || [A.3] TG_ENULL  ||
  OMNI_THROW_IF(!omni_sentinel_table_is_valid(tbl), -1);                                                             // | || [A.3] TG_THROW  ||
  return OMNI_CATCH_OR(tbl->entries[12].byte_dec == OMNI_SENTINEL_NULL, 1, -1);                                      // | || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] TG_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] Dual WHY & @audit_contract Handshake | Z=0 EMERGENCE ]----------------------------------------+ || [A.4] EMERGE    ||
// ||   : For Everyday Builders: Confirms full 13-slot sentinel table builds, copies & mutation traps verify cleanly.   : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Locks 3 compile checks (2 asserts + 1 wire) & composite self-audit.     : || [A.4] ENGINE    ||
// ||   : @audit_contract archetype=c_header_abi|verify=static_asserts|validate=self_audit|static_asserts=3             : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                              : || [A.4] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & T4 WEB ECHO | AUDIT --> CLOSING | Table Epilogue       | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Closing Index | [C.1] Identity & T4 | [C.2] Polyglot Close | [C.3] WHY & Contract | [C.4] WEB  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.4) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] Header Seal & Quad-State T4 Switch : OMNI_SENTINELS_TABLE_HEADER_ID & 4 T4 switch states.               | || [C.0] ITEM_1    ||
// || | - [C.2] Polyglot Extern-C & ASM Guard Pop  : Closes O.2 !__ASSEMBLER__ & extern "C" cleanly before sentinels.h. | || [C.0] ITEM_2    ||
// || | - [C.3] Dual WHY & @closing_contract       : Readable sign-off & zero Block 1..4 leakage.                       | || [C.0] ITEM_3    ||
// || | - [C.4] Triadic 3rd Key & EOF Guard Close  : Final #endif at logical EOF below hull.                            | || [C.0] ITEM_4    ||
// || | - [EXEC] [OMITTED] Pure Atomic Leaf Header : Leaf exports no main() entrypoint.                                 | || [C.0] ITEM_OMIT ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: Header Identity Seal, Quad-State T4 Switch & Batons | Z=0 PORT ]---------------------------------------+ || [C.1] PORT      ||
/** @brief Canonical Track 0 Floor 2A Leaf 2 identity seal matching Block 1 @id. */                                  // | || [C.1] DOC_ID    ||
#define OMNI_SENTINELS_TABLE_HEADER_ID "omnicode.track0.bedrock.sentinels.table.h"                                   // | || [C.1] SEAL_ID   ||
// || | - proceed  : +1:PROCEED   ( Verified 13-slot SentinelTable POD, zero/canonical init, span eq & self_audit )     | || [C.1] POS_1     ||
// || | - await    : 0:AWAIT      ( Null table pointer cleanly held before parser fills slots from disk blueprints )    | || [C.1] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Band gap, duplicate c_macro/symbol, or recoverable 0xFF tamper rejected cleanly )   | || [C.1] POS_3     ||
// || | - halt     : NULL:HALT    ( Compiled table invariant drift or FaithNet 0xFF anchor skew trips abort closed )    | || [C.1] POS_4     ||
// || | - batons   : bedrock/sentinels/sentinels.h | readers/sentinels.h | bedrock.h                                    | || [C.1] CONSUMERS ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: Polyglot Extern-C & Assembler Firewall Closure | Z=0 CLOSURE ]-----------------------------------------+ || [C.2] CPP_ASM   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_OPEN    ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
}                                                                                                                    // | || [C++] EXTERN_CL ||
#endif /* __cplusplus */                                                                                             // | || [C++] EXTERN_EN ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_CLOSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.3: Dual-Audience Closing WHY & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - + || [C.3] WHY_SEAL  ||
// ||   : For Everyday Builders: Confirms 13-slot table builders & verifiers seal cleanly for file parsers above.       : || [C.3] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Pops extern "C" + !__ASSEMBLER__ cleanly before sentinels.h hub.         : || [C.3] ENGINE    ||
// ||   : @closing_contract archetype=c_header|seal_macro=true|guard_close=true|extern_c_close=true                     : || [C.3] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                  : || [C.3] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.4: TRIADIC 3RD KEY WITNESS (OPEN:WEB)    | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - + || [C.4] 3RD_KEY   ||
// ||   : @scripture_third_key John 10:26 (open:WEB) [C109.28[-0--0]]                                                   : || [C.4] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_SENTINELS_TABLE_H */
