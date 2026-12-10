// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 2B Leaf 3 Freestanding Schema DataIdentity Extractor         | OUTER HULL   || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | Track 0 Floor 2B Leaf 3 Dual .toml & .tablet DataIdentity Extractor (identity.h) ]==========+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/scan/identity.h                    | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.track0.bedrock.scan.identity.h                                                          | ||                 ||
// || | @group         track0.bedrock.headers                                                                           | ||                 ||
// || | @layer         Track 0 Layer 1 - Floor 2B Leaf 3 (Freestanding TOML & Tablet DataIdentity Schema Extractor)     | ||                 ||
// || | @archetype     bedrock_header | operational                                                                     | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.3 VER   ||
// || | @version       0.1.3-dev                                                                                        | ||                 ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | ||                 ||
// || | @interface_rev Rev 5                                                                                            | ||                 ||
// || | @created       2026-12-06                                                                                       | ||                 ||
// || | @updated       2026-12-06                                                                                       | ||                 ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | ||                 ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation                                                   | ||                 ||
// || | @role          Own Zero-Heap DataIdentity Zero/Equal, [schema] TOML & ROOM 2.1/1.1 Tablet Identity Extractors   | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 2B Leaf 3)                              | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | ASM-safe C99..C23 + C++20..23 Freestanding (#ifndef __ASSEMBLER__ over scan/parse.h) | ||                 ||
// || | @scale         O(N) single-pass stack-only [schema] TOML & Option A .tablet DataIdentity parity extraction      | ||                 ||
// || | @format        c_header_leaf | freestanding_identity_parser | asm_safe                                          | || [EXT] FORMAT    ||
// || | @width_ladder  Strict 143-col Option A via vault.h policy (optional legacy override only when unlocked)         | || [EXT] LADDER    ||
// || | @envelope      WX_HALT (shebang #!) | ASCII/NULL BOUNDS (0xF9) | SCHEMA PARITY (0xFB)                           | || [EXT] ENVELOPE  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.6 SEAMS ||
// || | @seams         in: prelude.h, scan/{types,parse,vault}.h | out: bedrock/scan/scan.h, readers, scan/identity.rs  | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | ||                 ||
// || |                2. Guards C/C++ scan/parse.h include with !__ASSEMBLER__ so .S probes mount identity.h cleanly.  | ||                 ||
// || |                3. Enforces 5-field completeness (id, name, layer, version, rank) & exact TOML <-> .tablet match.| ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Chronicles 31:19                                                                             : || [KJV 0] ANCHOR  ||
// ||   :   "Also of the sons of Aaron the priests, which were in the fields of the suburbs of their cities, in every"  : ||                 ||
// ||   :   "several city, the men that were expressed by name, to give portions to all the males among the priests,"   : ||                 ||
// ||   :   "and to all that were reckoned by genealogies among the Levites."                                           : ||                 ||
// ||   : @scripture_web Isaiah 8:2                                                                                     : || [WEB +1] LIGHT  ||
// ||   :   "and I will take for myself faithful witnesses to testify: Uriah the priest, and Zechariah the son of"      : ||                 ||
// ||   :   "Jeberechiah."                                                                                              : ||                 ||
// ||   :   Coordinates: [C48.209[+0+-+]] (2 Chronicles 31:19) | [C73.74[-++-+]] (Isaiah 8:2) dual-witness anchor       : ||                 ||
// ||   : @principle     Faithful twin witnesses bind every named schema identity across TOML and tablet registers      : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:a0b2d8c09ce38b785cfc3207:eb184c201eb1f2a8b521eaa961dc270cb401f5e72dccc89e      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Reads the name card (`[schema]` or `ROOM 2.1`) from both .toml and .tablet sheets    : || [M.8] HUMAN     ||
// ||   :     and verifies both sides agree word-for-word without borrowing heap memory.                                : ||                 ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2B Leaf 3 carved cleanly out of scan/vault.h owning 5    : || [M.8] ENGINE    ||
// ||   :     freestanding DataIdentity extractors/comparators atop scan/{types,parse,vault}.h with full ASM safety.    : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Schema Identity Intake          | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Guard | O.2 Firewall | O.3 Pins | O.4 Policy | O.5 OMIT | O.6 OMIT | O.7 Model | O.8 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Header Once-Guard & ASM/C Threshold | Z=0 THRESHOLD ]--------------------------------------------------+ || [O.1] GUARD     ||
#ifndef OMNICODE_TRACK0_BEDROCK_SCAN_IDENTITY_H                                                                      // | || [O.1] ONCE      ||
#define OMNICODE_TRACK0_BEDROCK_SCAN_IDENTITY_H                                                                    // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Prelude, Scan Types, Vault, Guarded Parse & Extern C Firewall | Z=0 FIREWALL ]-------------------------+ || [O.2] FIREWALL  ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/scan/types.h"                                                                                      // | || [O.2] SCAN_TYPS ||
#include "bedrock/scan/vault.h"                                                                                      // | || [O.2] SCAN_VLT  ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#include "bedrock/scan/parse.h"                                                                                      // | || [O.2] SCAN_PRS  ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
extern "C" {                                                                                                       // ==| || [C++] LINKAGE   ||
#endif                                                                                                               // | || [C++] END_IF    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] END_GUARD   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: ASM-Safe Immutable Schema Identity ABI Revision Pin | Z=0 PINS ]---------------------------------------+ || [REQ] O.3 PINS  ||
/** @brief Track 0 Floor 2B Leaf 3 schema identity extractor ABI revision pinned to Rev 5. */                        // | || [O.3] DOC_REV   ||
#define OMNI_SCAN_IDENTITY_INTERFACE_REV OMNI_U_CONST(5)                                                           // ==| || [PIN] REV=5     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: Configurable Schema Completeness Valve (bedrock_config Overrideable) | Z=0 POLICY ]--------------------+ || [O.4] POLICY    ||
/** @brief Default 1: enforce all 5 schema fields (id, name, layer, version, rank) on parse. */                      // | || [O.4] DOC_REQ   ||
#ifndef OMNI_SCAN_IDENTITY_REQUIRE_COMPLETE                                                                          // | || [O.4] IF_REQ    ||
#define OMNI_SCAN_IDENTITY_REQUIRE_COMPLETE 1                                                                        // | || [O.4] DEF_REQ   ||
#endif /* OMNI_SCAN_IDENTITY_REQUIRE_COMPLETE */                                                                     // | || [O.4] END_REQ   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.5..O.6: [OMITTED] Owned Below by scan/types.h, scan/parse.h & scan/vault.h | Z=0 OMITTED ]----------------+ || [O.5] OMITTED   ||
// || | NOTE: Vault bounds, POD types & collider helpers live cleanly below in Leaves 0..2 without Leaf 3 duplication.  | || [O.5] NOTE      ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.7: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.7 MODEL||
// ||   : For Everyday Builders: Separates reading name cards (`[schema]`/`ROOM 2.1`) from measuring outer box walls.   : || [O.7] HUMAN     ||
// ||   : For Systems Programmers & Architects: Exposes ASM-safe Rev 5 & policy switches while guarding C/C++ extractors: || [O.7] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.8: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.8 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.8] POSTURE1  ||
// ||   : @intake_posture+ polyglot=true|extern_c=true|asm_safe=true|chambers=O.1..O.8|omit=O.5..O.6                    : || [O.8] POSTURE2  ||
// ||   : Identity Rev 5 pin, policy valve & Leaf 0..2 intake settled cleanly; yielding across OPENING --> BODY.        : || [O.8] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | 5 Freestanding Identity Cogs              | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] DataIdentity Extractors & Comparators (5) | [B.2] Dual WHY & Contract        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.2) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   DataIdentity (5)       : zero, identities_equal, toml & tablet extractors + schema cell pair.| || [B.0] ITEM_1    ||
// || | - [B.2] {Circle}   Dual WHY & Contract    : Pure Y-space identity checks yielding cleanly to Block 4 DAR checks.| || [B.0] ITEM_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Freestanding Data Identity Extractor & Dual Comparator (5 Helpers) | Z=0 IDENTITY ]-----------+ || [B.1] IDENTITY  ||
/** @brief Clear omnicode_data_identity_t storage and reset rank sentinel to 255. */                                 // | || [B.1] DOC_ZERO  ||
static inline void omni_data_identity_zero(omnicode_data_identity_t *id) OMNI_NOEXCEPT {                             // | || [B.1] FN_ZERO   ||
  size_t i = 0U;                                                                                                     // | || [B.1] ZR_IDX    ||
  if (id == OMNI_NULL) {                                                                                             // | || [B.1] ZR_NULL   ||
    return;                                                                                                          // | || [B.1] ZR_RET    ||
  }                                                                                                                  // | || [B.1] ZR_E1     ||
  id->rank = (uint8_t)OMNI_SCHEMA_RANK_UNSET;                                                                        // | || [B.1] ZR_RANK   ||
  for (i = 0U; i < sizeof(id->id); ++i) {                                                                            // | || [B.1] ZR_L1     ||
    id->id[i] = '\0';                                                                                                // | || [B.1] ZR_ID     ||
  }                                                                                                                  // | || [B.1] ZR_EL1    ||
  for (i = 0U; i < sizeof(id->name); ++i) {                                                                          // | || [B.1] ZR_L2     ||
    id->name[i] = '\0';                                                                                              // | || [B.1] ZR_NM     ||
  }                                                                                                                  // | || [B.1] ZR_EL2    ||
  for (i = 0U; i < sizeof(id->layer); ++i) {                                                                         // | || [B.1] ZR_L3     ||
    id->layer[i] = '\0';                                                                                             // | || [B.1] ZR_LYR    ||
  }                                                                                                                  // | || [B.1] ZR_EL3    ||
  for (i = 0U; i < sizeof(id->version); ++i) {                                                                       // | || [B.1] ZR_L4     ||
    id->version[i] = '\0';                                                                                           // | || [B.1] ZR_VER    ||
  }                                                                                                                  // | || [B.1] ZR_EL4    ||
  id->origin = omni_origin_empty((uint8_t)OMNI_FMT_COMPILED);                                                        // | || [B.1] ZR_ORIG   ||
}                                                                                                                    // | || [B.1] END_ZERO  ||
/** @brief Return true when a and b match on rank, id, name, layer, and version. */                                  // | || [B.1] DOC_IEQ   ||
OMNI_NODISCARD static inline bool omni_data_identities_equal(                                                        // | || [B.1] FN_IEQA   ||
    const omnicode_data_identity_t *a, const omnicode_data_identity_t *b) OMNI_NOEXCEPT {                            // | || [B.1] FN_IEQB   ||
  if (a == OMNI_NULL || b == OMNI_NULL) {                                                                            // | || [B.1] IEQ_NULL  ||
    return false;                                                                                                    // | || [B.1] IEQ_F1    ||
  }                                                                                                                  // | || [B.1] IEQ_E1    ||
  return a->rank == b->rank &&                                                                                       // | || [B.1] IEQ_RNK   ||
         omni_fixed_bytes_equal(a->id, b->id, sizeof(a->id)) &&                                                      // | || [B.1] IEQ_ID    ||
         omni_fixed_bytes_equal(a->name, b->name, sizeof(a->name)) &&                                                // | || [B.1] IEQ_NM    ||
         omni_fixed_bytes_equal(a->layer, b->layer, sizeof(a->layer)) &&                                             // | || [B.1] IEQ_LYR   ||
         omni_fixed_bytes_equal(a->version, b->version, sizeof(a->version));                                         // | || [B.1] RET_IEQ   ||
}                                                                                                                    // | || [B.1] END_IEQ   ||
/** @brief Parse [schema] identity (id, name, layer, rank, version) from Track 0 .toml. */                           // | || [B.1] DOC_TOML  ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_schema_identity_toml(                              // | || [B.1] FN_TOMLA  ||
    const char *buf, size_t len, omnicode_data_identity_t *out) OMNI_NOEXCEPT {                                      // | || [B.1] FN_TOMLB  ||
  size_t cursor = 0U;                                                                                                // | || [B.1] TM_CUR    ||
  size_t line_no = 0U;                                                                                               // | || [B.1] TM_LN     ||
  omni_slice_t raw;                                                                                                  // | || [B.1] TM_RAW    ||
  bool in_schema = false;                                                                                            // | || [B.1] TM_INSC   ||
  if (buf == OMNI_NULL || out == OMNI_NULL || !omni_validate_ascii_span(buf, len)) {                                 // | || [B.1] TM_CHK    ||
    return OMNI_SCAN_ERR_BOUNDS;                                                                                     // | || [B.1] TM_EB1    ||
  }                                                                                                                  // | || [B.1] TM_E1     ||
  omni_data_identity_zero(out);                                                                                      // | || [B.1] TM_ZERO   ||
  out->origin = omni_origin_empty((uint8_t)OMNI_FMT_TOML);                                                           // | || [B.1] TM_ORIG1  ||
  out->origin.zone = (uint8_t)OMNI_ZONE_TOML_SECTION;                                                                // | || [B.1] TM_ORIG2  ||
  while (omni_next_line(buf, len, &cursor, &raw)) {                                                                  // | || [B.1] TM_LOOP   ||
    omni_slice_t line = omni_strip_toml_comment(raw);                                                                // | || [B.1] TM_LINE   ||
    omni_slice_t k;                                                                                                  // | || [B.1] TM_KEY    ||
    omni_slice_t v;                                                                                                  // | || [B.1] TM_VAL    ||
    omni_slice_t uq;                                                                                                 // | || [B.1] TM_UQ     ||
    uint8_t cpy = 0U;                                                                                                // | || [B.1] TM_CPY    ||
    line_no += 1U;                                                                                                   // | || [B.1] TM_LINC   ||
    if (line_no == 1U && omni_slice_starts_with(raw, "#!")) {                                                        // | || [B.1] TM_WX     ||
      return OMNI_SCAN_ERR_WX_HALT;                                                                                  // | || [B.1] TM_HALT   ||
    }                                                                                                                // | || [B.1] TM_E2     ||
    if (line.len == 0U) {                                                                                            // | || [B.1] TM_EMP    ||
      continue;                                                                                                      // | || [B.1] TM_CONT1  ||
    }                                                                                                                // | || [B.1] TM_E3     ||
    if (line.ptr[0] == '[') {                                                                                        // | || [B.1] TM_SEC    ||
      in_schema = omni_slice_eq(line, "[schema]");                                                                   // | || [B.1] TM_EQSC   ||
      if (in_schema) {                                                                                               // | || [B.1] TM_REC1   ||
        omni_origin_record_line(&out->origin, line_no);                                                              // | || [B.1] TM_OREC1  ||
      }                                                                                                              // | || [B.1] TM_E4     ||
      continue;                                                                                                      // | || [B.1] TM_CONT2  ||
    }                                                                                                                // | || [B.1] TM_E5     ||
    if (!in_schema || !omni_split_once_char(line, '=', &k, &v)) {                                                    // | || [B.1] TM_KVCHK  ||
      continue;                                                                                                      // | || [B.1] TM_CONT3  ||
    }                                                                                                                // | || [B.1] TM_E6     ||
    k = omni_slice_trim(k);                                                                                          // | || [B.1] TM_KTRM   ||
    v = omni_slice_trim(v);                                                                                          // | || [B.1] TM_VTRM   ||
    omni_origin_record_line(&out->origin, line_no);                                                                  // | || [B.1] TM_OREC2  ||
    if (omni_slice_eq(k, "id") && omni_unquote_toml(v, &uq)) {                                                       // | || [B.1] TM_IFID   ||
      cpy = omni_copy_slice_fixed(out->id, sizeof(out->id), uq);                                                     // | || [B.1] TM_CPID   ||
    } else if (omni_slice_eq(k, "name") && omni_unquote_toml(v, &uq)) {                                              // | || [B.1] TM_IFNM   ||
      cpy = omni_copy_slice_fixed(out->name, sizeof(out->name), uq);                                                 // | || [B.1] TM_CPNM   ||
    } else if (omni_slice_eq(k, "layer") && omni_unquote_toml(v, &uq)) {                                             // | || [B.1] TM_IFLYR  ||
      cpy = omni_copy_slice_fixed(out->layer, sizeof(out->layer), uq);                                               // | || [B.1] TM_CPLYR  ||
    } else if (omni_slice_eq(k, "version") && omni_unquote_toml(v, &uq)) {                                           // | || [B.1] TM_IFVER  ||
      cpy = omni_copy_slice_fixed(out->version, sizeof(out->version), uq);                                           // | || [B.1] TM_CPVER  ||
    } else if (omni_slice_eq(k, "rank")) {                                                                           // | || [B.1] TM_IFRNK  ||
      uint8_t r = 0U;                                                                                                // | || [B.1] TM_RNKVAR ||
      if (!omni_parse_u8_slice(v, &r)) {                                                                             // | || [B.1] TM_PRSRNK ||
        return OMNI_SCAN_ERR_PARITY;                                                                                 // | || [B.1] TM_ERRRNK ||
      }                                                                                                              // | || [B.1] TM_E7     ||
      out->rank = r;                                                                                                 // | || [B.1] TM_SETRNK ||
    }                                                                                                                // | || [B.1] TM_E8     ||
    (void)cpy;                                                                                                       // | || [B.1] TM_VCPY   ||
  }                                                                                                                  // | || [B.1] TM_ELOOP  ||
  if (out->id[0] == '\0' || out->name[0] == '\0' || out->layer[0] == '\0' ||                                         // | || [B.1] TM_REQ1   ||
      out->version[0] == '\0' || out->rank == (uint8_t)OMNI_SCHEMA_RANK_UNSET) {                                     // | || [B.1] TM_REQ2   ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.1] TM_EPAR   ||
  }                                                                                                                  // | || [B.1] TM_E9     ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.1] RET_TOML  ||
}                                                                                                                    // | || [B.1] END_TOML  ||
/** @brief Apply one key: value tablet cell to schema identity out with provenance trace. */                         // | || [B.1] DOC_TPAIR ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_apply_tablet_schema_pair(                                // | || [B.1] FN_TPAIR1 ||
    omni_slice_t seg, size_t line_no, omnicode_data_identity_t *out) OMNI_NOEXCEPT {                                 // | || [B.1] FN_TPAIR2 ||
  omni_slice_t k;                                                                                                    // | || [B.1] TP_KEY    ||
  omni_slice_t v;                                                                                                    // | || [B.1] TP_VAL    ||
  uint8_t cpy = 0U;                                                                                                  // | || [B.1] TP_CPY    ||
  if (out == OMNI_NULL) {                                                                                            // | || [B.1] TP_NULL   ||
    return OMNI_SCAN_ERR_BOUNDS;                                                                                     // | || [B.1] TP_RNUL   ||
  }                                                                                                                  // | || [B.1] TP_ENUL   ||
  if (!omni_split_once_char(seg, ':', &k, &v)) {                                                                     // | || [B.1] TP_SPL    ||
    return OMNI_SCAN_OK;                                                                                             // | || [B.1] TP_SKIP   ||
  }                                                                                                                  // | || [B.1] TP_E1     ||
  k = omni_slice_trim(k);                                                                                            // | || [B.1] TP_KTRM   ||
  v = omni_leading_token(v);                                                                                         // | || [B.1] TP_VTOK   ||
  omni_origin_record_line(&out->origin, line_no);                                                                    // | || [B.1] TP_OREC   ||
  if (omni_slice_eq(k, "id")) {                                                                                      // | || [B.1] TP_IFID   ||
    cpy = omni_copy_slice_fixed(out->id, sizeof(out->id), v);                                                        // | || [B.1] TP_CPID   ||
  } else if (omni_slice_eq(k, "name")) {                                                                             // | || [B.1] TP_IFNM   ||
    cpy = omni_copy_slice_fixed(out->name, sizeof(out->name), v);                                                    // | || [B.1] TP_CPNM   ||
  } else if (omni_slice_eq(k, "layer")) {                                                                            // | || [B.1] TP_IFLYR  ||
    cpy = omni_copy_slice_fixed(out->layer, sizeof(out->layer), v);                                                  // | || [B.1] TP_CPLYR  ||
  } else if (omni_slice_eq(k, "version")) {                                                                          // | || [B.1] TP_IFVER  ||
    cpy = omni_copy_slice_fixed(out->version, sizeof(out->version), v);                                              // | || [B.1] TP_CPVER  ||
  } else if (omni_slice_eq(k, "rank")) {                                                                             // | || [B.1] TP_IFRNK  ||
    uint8_t r = 0U;                                                                                                  // | || [B.1] TP_RNKVAR ||
    if (!omni_parse_u8_slice(v, &r)) {                                                                               // | || [B.1] TP_PRSRNK ||
      return OMNI_SCAN_ERR_PARITY;                                                                                   // | || [B.1] TP_ERRRNK ||
    }                                                                                                                // | || [B.1] TP_E2     ||
    out->rank = r;                                                                                                   // | || [B.1] TP_SETRNK ||
  }                                                                                                                  // | || [B.1] TP_E3     ||
  (void)cpy;                                                                                                         // | || [B.1] TP_VCPY   ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.1] RET_TPAIR ||
}                                                                                                                    // | || [B.1] END_TPAIR ||
/** @brief Validate Option A .tablet and extract [schema] identity (ROOM 2.1/1.1). */                                // | || [B.1] DOC_TAB   ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_schema_identity_tablet(                            // | || [B.1] FN_TABA   ||
    const char *buf, size_t len, omnicode_data_identity_t *out) OMNI_NOEXCEPT {                                      // | || [B.1] FN_TABB   ||
  size_t cursor = 0U;                                                                                                // | || [B.1] TB_CUR    ||
  size_t line_no = 0U;                                                                                               // | || [B.1] TB_LN     ||
  omni_slice_t raw;                                                                                                  // | || [B.1] TB_RAW    ||
  uint8_t block = 0U;                                                                                                // | || [B.1] TB_BLK    ||
  uint8_t rmaj = 0U;                                                                                                 // | || [B.1] TB_MAJ    ||
  uint8_t rmin = 0U;                                                                                                 // | || [B.1] TB_MIN    ||
  bool seen_r21 = false;                                                                                             // | || [B.1] TB_R21    ||
  if (buf == OMNI_NULL || out == OMNI_NULL || !omni_validate_ascii_span(buf, len)) {                                 // | || [B.1] TB_CHK    ||
    return OMNI_SCAN_ERR_BOUNDS;                                                                                     // | || [B.1] TB_EB1    ||
  }                                                                                                                  // | || [B.1] TB_E1     ||
  omni_data_identity_zero(out);                                                                                      // | || [B.1] TB_ZERO   ||
  out->origin = omni_origin_tablet((uint8_t)OMNI_ZONE_TABLET_INNER, 1U, 1U, 1U, 0U);                                 // | || [B.1] TB_ORIG   ||
  while (omni_next_line(buf, len, &cursor, &raw)) {                                                                  // | || [B.1] TB_LOOP   ||
    omni_slice_t inner;                                                                                              // | || [B.1] TB_INN    ||
    omni_slice_t gutter;                                                                                             // | || [B.1] TB_GUT    ||
    bool is_body = false;                                                                                            // | || [B.1] TB_ISBD   ||
    enum omnicode_scan_status st;                                                                                    // | || [B.1] TB_ST     ||
    uint8_t nb = 0U;                                                                                                 // | || [B.1] TB_NB     ||
    uint8_t nmaj = 0U;                                                                                               // | || [B.1] TB_NMAJ   ||
    uint8_t nmin = 0U;                                                                                               // | || [B.1] TB_NMIN   ||
    line_no += 1U;                                                                                                   // | || [B.1] TB_LINC   ||
    if (raw.len == 0U && cursor > len) {                                                                             // | || [B.1] TB_EOF    ||
      break;                                                                                                         // | || [B.1] TB_BRK    ||
    }                                                                                                                // | || [B.1] TB_E2     ||
    st = omni_validate_tablet_row(raw, line_no, &inner, &gutter, &is_body);                                          // | || [B.1] TB_VROW   ||
    if (st != OMNI_SCAN_OK) {                                                                                        // | || [B.1] TB_CHK1   ||
      return st;                                                                                                     // | || [B.1] TB_EST1   ||
    }                                                                                                                // | || [B.1] TB_E3     ||
    if (!is_body) {                                                                                                  // | || [B.1] TB_NONBD  ||
      continue;                                                                                                      // | || [B.1] TB_CONT1  ||
    }                                                                                                                // | || [B.1] TB_E4     ||
    if (!omni_validate_tablet_room_row(inner)) {                                                                     // | || [B.1] TB_VRROW  ||
      return OMNI_SCAN_ERR_BOUNDS;                                                                                   // | || [B.1] TB_EB2    ||
    }                                                                                                                // | || [B.1] TB_E5     ||
    if (omni_parse_block_marker(inner, &nb)) {                                                                       // | || [B.1] TB_PBLK   ||
      block = nb;                                                                                                    // | || [B.1] TB_SETB   ||
      rmaj = 0U;                                                                                                     // | || [B.1] TB_RSTMAJ ||
      rmin = 0U;                                                                                                     // | || [B.1] TB_RSTMIN ||
      continue;                                                                                                      // | || [B.1] TB_CONT2  ||
    }                                                                                                                // | || [B.1] TB_E6     ||
    if (omni_parse_room_marker(inner, &nmaj, &nmin)) {                                                               // | || [B.1] TB_PRM    ||
      if (!omni_room_matches_block(block, nmaj)) {                                                                   // | || [B.1] TB_MRM    ||
        return OMNI_SCAN_ERR_BOUNDS;                                                                                 // | || [B.1] TB_EB3    ||
      }                                                                                                              // | || [B.1] TB_E7     ||
      rmaj = nmaj;                                                                                                   // | || [B.1] TB_SETMJ  ||
      rmin = nmin;                                                                                                   // | || [B.1] TB_SETMN  ||
      if (block == 2U && rmaj == 2U && rmin == 1U && !seen_r21) {                                                    // | || [B.1] TB_R21IF  ||
        seen_r21 = true;                                                                                             // | || [B.1] TB_SETR21 ||
        omni_data_identity_zero(out);                                                                                // | || [B.1] TB_RSTOUT ||
        out->origin = omni_origin_tablet(                                                                            // | || [B.1] TB_RORIG1 ||
            (uint8_t)OMNI_ZONE_TABLET_INNER, 2U, 2U, 1U, line_no);                                                   // | || [B.1] TB_RORIG2 ||
      }                                                                                                              // | || [B.1] TB_E8     ||
      continue;                                                                                                      // | || [B.1] TB_CONT3  ||
    }                                                                                                                // | || [B.1] TB_E9     ||
    if ((block == 2U && rmaj == 2U && rmin == 1U) ||                                                                 // | || [B.1] TB_DATA1  ||
        (!seen_r21 && block == 1U && rmaj == 1U && rmin == 1U)) {                                                    // | || [B.1] TB_DATA2  ||
      omni_slice_t trimmed = omni_slice_trim(inner);                                                                 // | || [B.1] TB_TRM    ||
      if (trimmed.len >= 2U && trimmed.ptr[0] == '|' &&                                                              // | || [B.1] TB_PIP1   ||
          trimmed.ptr[trimmed.len - 1U] == '|') {                                                                    // | || [B.1] TB_PIP2   ||
        omni_slice_t rest;                                                                                           // | || [B.1] TB_REST   ||
        omni_slice_t seg;                                                                                            // | || [B.1] TB_SEG    ||
        omni_slice_t next;                                                                                           // | || [B.1] TB_NEXT   ||
        rest.ptr = trimmed.ptr + 1U;                                                                                 // | || [B.1] TB_RPTR   ||
        rest.len = trimmed.len - 2U;                                                                                 // | || [B.1] TB_RLEN   ||
        while (omni_split_once_char(rest, '|', &seg, &next)) {                                                       // | || [B.1] TB_SPLLP  ||
          st = omni_apply_tablet_schema_pair(seg, line_no, out);                                                     // | || [B.1] TB_AP1    ||
          if (st != OMNI_SCAN_OK) {                                                                                  // | || [B.1] TB_AP1CHK ||
            return st;                                                                                               // | || [B.1] TB_AP1ERR ||
          }                                                                                                          // | || [B.1] TB_E10    ||
          rest = next;                                                                                               // | || [B.1] TB_ADV    ||
        }                                                                                                            // | || [B.1] TB_ESPL   ||
        st = omni_apply_tablet_schema_pair(rest, line_no, out);                                                      // | || [B.1] TB_AP2    ||
        if (st != OMNI_SCAN_OK) {                                                                                    // | || [B.1] TB_AP2CHK ||
          return st;                                                                                                 // | || [B.1] TB_AP2ERR ||
        }                                                                                                            // | || [B.1] TB_E11    ||
      }                                                                                                              // | || [B.1] TB_E12    ||
      if (!seen_r21) {                                                                                               // | || [B.1] TB_GUTIF  ||
        st = omni_apply_tablet_schema_pair(omni_slice_trim(gutter), line_no, out);                                   // | || [B.1] TB_GUTAP  ||
        if (st != OMNI_SCAN_OK) {                                                                                    // | || [B.1] TB_GUTCHK ||
          return st;                                                                                                 // | || [B.1] TB_GUTERR ||
        }                                                                                                            // | || [B.1] TB_E13    ||
      }                                                                                                              // | || [B.1] TB_E14    ||
    }                                                                                                                // | || [B.1] TB_E15    ||
  }                                                                                                                  // | || [B.1] TB_ELOOP  ||
  if (out->id[0] == '\0' || out->name[0] == '\0' || out->layer[0] == '\0' ||                                         // | || [B.1] TB_REQ1   ||
      out->version[0] == '\0' || out->rank == (uint8_t)OMNI_SCHEMA_RANK_UNSET) {                                     // | || [B.1] TB_REQ2   ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.1] TB_EPAR   ||
  }                                                                                                                  // | || [B.1] TB_E16    ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.1] RET_TAB   ||
}                                                                                                                    // | || [B.1] END_TAB   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ B.2: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.2 WHY  ||
// ||   : For Everyday Builders: Keeps twin TOML and tablet identity card readers cleanly separate from box geometry.   : || [B.2] HUMAN     ||
// ||   : For Systems Programmers & Architects: Pure Y-space freestanding DataIdentity engine over scan/{parse,vault}.h.: || [B.2] ENGINE    ||
// ||   : @body_contract archetype=operational|subsystems=2|zero_heap=true|omni_null=true|no_leak=true                  : || [B.2] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Identity DAR Bench      | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] QA Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] Signal Triad | [A.4] Emergence & Edge  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & Cell-Level DAR Map (A.0 -> A.1..A.4) | Z=0 BENCH ]------------------------------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Static ABI Calipers   : 2 OMNI_STATIC_ASSERT pins locking Rev5 & schema stack buffer caps.   | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Non-Destructive Audit : omni_scan_identity_self_audit tests TOML, #! W^X, missing rank & NUL.| || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Catch/Throw/Tripwire  : Live OMNI_TRIPWIRE & omni_scan_identity_triad_gate (+1/-1/-2).       | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Dual WHY & Contract   : Boundary closure & @audit_contract cleanly before Block 5 epilogue.  | || [A.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Two Compile-Time Schema Identity Calipers | Z=0 CALIBERS ]------------------------------------+ || [A.1] PINS      ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_R5_A  ||
    OMNI_SCAN_IDENTITY_INTERFACE_REV == OMNI_U_CONST(5),                                                             // | || [A.1] PIN_R5_B  ||
    scan_identity_rev5_pin, "Floor 2B scan identity ABI must stay pinned to Rev 5"                                   // | || [A.1] PIN_REV5  ||
);                                                                                                                 // ==| || [A.1] PIN_R5_E  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_CP_1  ||
    (OMNI_SCHEMA_STR_CAP >= OMNI_U_CONST(32)) && (OMNI_SCHEMA_STR_CAP <= OMNI_U_CONST(128)) &&                       // | || [A.1] PIN_CP_2  ||
        (OMNI_SCHEMA_LAYER_CAP >= OMNI_U_CONST(16)) && (OMNI_SCHEMA_VER_CAP >= OMNI_U_CONST(16)),                    // | || [A.1] PIN_CP_3  ||
    scan_identity_caps_pin, "Schema identity stack buffer capacities must stay within safe bounds"                   // | || [A.1] PIN_CP_4  ||
);                                                                                                                 // ==| || [A.1] PIN_CP_E  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Non-Destructive Schema Identity Self-Audit | Z=0 RUNTIME PROBE ]----------------------------+ || [A.2] AUDIT     ||
/// @brief Verify Leaf 3 TOML schema parse, self-equality, #! W^X halt, missing rank & null trap.                    // | || [A.2] DOC_SA1   ||
/// @note Everyday: Confirms valid name cards pass and broken or half-filled cards fail cleanly.                     // | || [A.2] DOC_SA2   ||
/// @note Systems: Tests omni_parse_schema_identity_toml & omni_data_identities_equal zero-heap.                     // | || [A.2] DOC_SA3   ||
/// @return True when all Leaf 3 DataIdentity checks hold cleanly.                                                   // | || [A.2] DOC_SA4   ||
OMNI_NODISCARD static inline bool omni_scan_identity_self_audit(void) OMNI_NOEXCEPT {                                // | || [A.2] FN_SA     ||
  static const char id_toml[] =                                                                                      // | || [A.2] VAR_ID1   ||
      "[schema]\nid = \"omnicode.t0\"\nname = \"n\"\nlayer = \"L0\"\n"                                               // | || [A.2] VAR_ID2   ||
      "version = \"0.1.3-dev\"\nrank = 0\n";                                                                         // | || [A.2] VAR_ID3   ||
  static const char wx_toml[] = "#!/bin/sh\n[schema]\nid = \"x\"\n";                                                 // | || [A.2] VAR_WX    ||
  static const char inc_toml[] = "[schema]\nid = \"omnicode.t0\"\nname = \"n\"\n";                                   // | || [A.2] VAR_INC   ||
  omnicode_data_identity_t tid;                                                                                      // | || [A.2] ID_REC    ||
  if (omni_parse_schema_identity_toml(id_toml, sizeof(id_toml) - 1U, &tid) != OMNI_SCAN_OK ||                        // | || [A.2] CHK_ID1   ||
      tid.rank != 0U || !omni_data_identities_equal(&tid, &tid)) {                                                   // | || [A.2] CHK_ID2   ||
    return false;                                                                                                    // | || [A.2] RET_F1    ||
  }                                                                                                                  // | || [A.2] END_F1    ||
  if (omni_parse_schema_identity_toml(wx_toml, sizeof(wx_toml) - 1U, &tid) !=                                        // | || [A.2] CHK_WX1   ||
      OMNI_SCAN_ERR_WX_HALT) {                                                                                       // | || [A.2] CHK_WX2   ||
    return false;                                                                                                    // | || [A.2] RET_F2    ||
  }                                                                                                                  // | || [A.2] END_F2    ||
  if (omni_parse_schema_identity_toml(inc_toml, sizeof(inc_toml) - 1U, &tid) !=                                      // | || [A.2] CHK_INC1  ||
      OMNI_SCAN_ERR_PARITY) {                                                                                        // | || [A.2] CHK_INC2  ||
    return false;                                                                                                    // | || [A.2] RET_F3    ||
  }                                                                                                                  // | || [A.2] END_F3    ||
  if (omni_parse_schema_identity_toml(OMNI_NULL, 4U, &tid) != OMNI_SCAN_ERR_BOUNDS) {                                // | || [A.2] CHK_NUL   ||
    return false;                                                                                                    // | || [A.2] RET_F4    ||
  }                                                                                                                  // | || [A.2] END_F4    ||
  return true;                                                                                                       // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] END_SA    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Schema Identity Catch / Throw / Tripwire Interlock | AUDIT --> CLOSING ]-----------------------+ || [A.3] TRIAD     ||
// ||   + - [ Signal Triad & DAR Cell (+1/0/-1/NULL) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] TRIAD    ||
// ||   : Catch: valid TOML/tablet (+1) | Throw: bounds/parity (-1) | Tripwire: self_audit / W^X #! (-2)                : || [A.3] SIGNALS   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_SCAN_IDENTITY_INTERFACE_REV == OMNI_U_CONST(5)) &&                                                         // | || [A.3] WIRE_2    ||
        (OMNI_SCAN_IDENTITY_REQUIRE_COMPLETE == 1),                                                                  // | || [A.3] WIRE_2B   ||
    scan_identity_rev5_wire,                                                                                         // | || [A.3] WIRE_3    ||
    "Tripwire: Floor 2B scan/identity.h must pin Rev 5 and full 5-field completeness"                                // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/// @brief Validate candidate TOML or Option A .tablet identity buffer via Triad (+1, -1, -2).                       // | || [A.3] DOC_TG1   ||
/// @param[in] buf Candidate 7-bit ASCII TOML or Option A .tablet buffer.                                            // | || [A.3] DOC_TG2   ||
/// @param[in] len Byte length of buf.                                                                               // | || [A.3] DOC_TG3   ||
/// @return +1 (valid identity), -1 (bounds or parity fault), or -2 (W^X #! halt / self-audit fail).                 // | || [A.3] DOC_TG4   ||
OMNI_NODISCARD static inline int                                                                                     // | || [A.3] RET_TG    ||
omni_scan_identity_triad_gate(const char *buf, size_t len) OMNI_NOEXCEPT {                                           // | || [A.3] FN_TG     ||
  omnicode_data_identity_t id;                                                                                       // | || [A.3] TG_ID     ||
  enum omnicode_scan_status st;                                                                                      // | || [A.3] TG_ST     ||
  OMNI_TRIPWIRE_GATE(omni_scan_identity_self_audit(), -2);                                                           // | || [A.3] TG_WIRE   ||
  st = omni_parse_schema_identity_toml(buf, len, &id);                                                               // | || [A.3] TG_TOML   ||
  if (st == OMNI_SCAN_OK) {                                                                                          // | || [A.3] TG_TOK    ||
    return 1;                                                                                                        // | || [A.3] TG_RET1   ||
  }                                                                                                                  // | || [A.3] TG_ETOK   ||
  OMNI_THROW_IF(st == OMNI_SCAN_ERR_WX_HALT, -2);                                                                    // | || [A.3] TG_HALT1  ||
  st = omni_parse_schema_identity_tablet(buf, len, &id);                                                             // | || [A.3] TG_TAB    ||
  OMNI_THROW_IF(st == OMNI_SCAN_ERR_WX_HALT, -2);                                                                    // | || [A.3] TG_HALT2  ||
  OMNI_THROW_IF(st != OMNI_SCAN_OK, -1);                                                                             // | || [A.3] TG_THROW  ||
  return 1;                                                                                                          // | || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] END_TG    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] Dual WHY & @audit_contract Handshake | Z=0 EMERGENCE ]----------------------------------------+ || [A.4] EMERGE    ||
// ||   : For Everyday Builders: Confirms schema name-card extractors stay honest across valid, partial & hostile data. : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Locks 3 compile checks (2 asserts + 1 wire) & Leaf 3 self-audit cleanly.: || [A.4] ENGINE    ||
// ||   : @audit_contract archetype=c_header_abi|verify=static_asserts|validate=self_audit|static_asserts=3             : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                              : || [A.4] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & T4 WEB ECHO | AUDIT --> CLOSING | Identity Epilogue   | [Z:+1] CLOSE  || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Closing Index | [C.1] [OMIT] | [C.2] Seal & T4 | [C.3] Polyglot | [C.4] WHY | [C.5] 3rd Key    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.5) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] [EXEC] [OMITTED] Pure Atomic Leaf  : Leaf exports inline schema DataIdentity extractors (no main()).    | || [C.0] ITEM_1    ||
// || | - [C.2] Header Seal & Quad-State T4 Switch : OMNI_SCAN_IDENTITY_HEADER_ID & +1/0/-1/NULL switch states.         | || [C.0] ITEM_2    ||
// || | - [C.3] Polyglot Extern-C & ASM Guard Pop  : Closes O.2 !__ASSEMBLER__ & extern "C" cleanly before scan.h hub.  | || [C.0] ITEM_3    ||
// || | - [C.4] Dual WHY & @closing_contract       : Readable sign-off & zero Block 1..4 leakage.                       | || [C.0] ITEM_4    ||
// || | - [C.5] Outward 3rd Key & EOF Guard Close  : Final #endif closes OMNICODE_TRACK0_BEDROCK_SCAN_IDENTITY_H.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: [EXEC] [OMITTED] Pure Atomic Scan Identity Leaf | Z=0 EXEC ]-------------------------------------------+ || [C.1] OMITTED   ||
// || | NOTE (Drivers & Pure Headers): Pure Floor 2B Leaf 3 omits runtime entrypoints & passes cleanly to scan.h hub.   | || [C.1] FORM_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: Header Identity Seal, Quad-State T4 Switch & Batons | Z=0 PORT ]---------------------------------------+ || [C.2] PORT      ||
/** @brief Canonical Track 0 Floor 2B Leaf 3 identity seal matching Block 1 @id. */                                  // | || [C.2] DOC_ID    ||
#define OMNI_SCAN_IDENTITY_HEADER_ID "omnicode.track0.bedrock.scan.identity.h"                                       // | || [C.2] SEAL_ID   ||
// || | - proceed  : +1:PROCEED   ( Verified 5-field DataIdentity extraction & TOML <-> Option A .tablet exact parity ) | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Identity storage cleanly zeroed with OMNI_SCHEMA_RANK_UNSET awaiting scan intake )  | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Missing schema key, non-ASCII span, null ptr, or wall bounds fault rejected cleanly)| || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( W^X shebang #! on line 1 or identity self-audit drift locks reader execution )      | || [C.2] POS_4     ||
// || | - batons   : bedrock/scan/scan.h | readers/tablet.h | readers/readers.h | scan/identity.rs                      | || [C.2] CONSUMERS ||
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
// ||   : For Everyday Builders: Confirms twin TOML and tablet identity readers seal cleanly ahead of Floor 4 readers.  : || [C.4] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Pops extern "C" + !__ASSEMBLER__ cleanly ahead of scan.h 0x0F hub.       : || [C.4] ENGINE    ||
// ||   : @closing_contract archetype=c_header|seal_macro=true|guard_close=true|extern_c_close=true                     : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                  : || [C.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.5: OUTWARD 3RD KEY WITNESS (FROM M.7 KJV+WEB) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - -+ || [C.5] THIRD_KEY ||
// ||   : @scripture_third_key Isaiah 38:10 (open:WEB) [C75.179[+-0++]]                                                 : || [C.5] THIRD_REF ||
// ||   :   "I said, In the middle of my life I go into the gates of Sheol. I am deprived of the residue of my years."  : || [C.5] THIRD_TXT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_SCAN_IDENTITY_H */
