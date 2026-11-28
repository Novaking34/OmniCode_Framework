// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 2B Leaf 0 Vault Bounds, PODs & Origins (C/C++/ASM)          | OUTER HULL    || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | Track 0 Floor 2B Leaf 0 Geometry Bounds, Traps, Slice, Origin & Identity PODs (types.h) ]===+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/scan/types.h                       | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.track0.bedrock.scan.types.h                                                             | ||                 ||
// || | @group         track0.bedrock.headers                                                                           | ||                 ||
// || | @layer         Track 0 Layer 1 - Floor 2B Leaf 0 (Scanner Bounds, Status Enum, Slice, Origin & Identity PODs)   | ||                 ||
// || | @archetype     bedrock_header | pure_types                                                                      | ||                 ||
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
// || | @role          Own 143/140/100 Vault Constants, Status Traps, omni_slice_t, SourceOrigin & DataIdentity PODs    | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 2B Leaf 0)                              | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | ASM + C99..C23 + C++20..23 + Rust #[repr(C)] + Go CGO Freestanding                   | ||                 ||
// || | @scale         O(1) stack PODs & ASM-safe vault column constants without libc or dynamic allocation             | ||                 ||
// || | @format        c_header_leaf | pure_scan_types | asm_safe                                                       | || [EXT] FORMAT    ||
// || | @width_ladder  143-col Option A [3..120] / 140-col [3..117] / 100-col [2..74]                                   | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT=0xF3 | TRAP_BOUNDS=0xF9 | TRAP_PARITY=0xFB | 24..64B schema caps                       | || [EXT] ENVELOPE  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.6 SEAMS ||
// || | @seams         in: bedrock/prelude.h, bedrock/sentinels/sentinels.h | out: scan/{parse,vault}.h, scan.h         | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | ||                 ||
// || |                2. Zero libc includes; ASM probes receive pure column and schema capacity constants cleanly.     | ||                 ||
// || |                3. POD enums & struct tags align 1:1 with Rust bedrock/scan/types.rs without padding surprise.   | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Deuteronomy 21:2                                                                               : || [KJV 0] ANCHOR  ||
// ||   :   "Then thy elders and thy judges shall come forth, and they shall measure unto the cities which are"         : ||                 ||
// ||   :   "round about him that is slain:"                                                                            : ||                 ||
// ||   : @scripture_web Matthew 7:2                                                                                    : || [WEB +1] LIGHT  ||
// ||   :   "For with whatever judgment you judge, you will be judged; and with whatever measure you measure,"          : ||                 ||
// ||   :   "it will be measured to you."                                                                               : ||                 ||
// ||   :   Coordinates: [C22.103[0-+00]] (Deuteronomy 21:2) | [C95.233[++0++]] (Matthew 7:2) dual-witness anchor       : ||                 ||
// ||   : @principle     Measure every wall column, byte slice, and schema buffer bound before parsing any token        : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:f12fb9bd9b682ea441519ed4:476b222b18128aebcd2eeb328033360096b4a82b75f0dfe4      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Defines the shared ruler sizes (143/140/100 columns), stop-error tags, and postcard  : || [M.8] HUMAN     ||
// ||   :     records that track exactly which block, room, and line every setting came from.                           : ||                 ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2B Leaf 0 isolating ASM-safe vault geometry, Tryte5 trap : || [M.8] ENGINE    ||
// ||   :     status codes, omni_slice_t, SourceOrigin, DataIdentity & O(1) constructors beneath scan/parse.h & vault.h.: ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Bounds, Traps & POD Types       | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Guard | O.2 Firewall | O.3 Pins | O.4 Envelope | O.5 OMIT | O.6 PODs | O.7 Model | O.8 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Header Once-Guard & ASM/C Threshold | Z=0 THRESHOLD ]--------------------------------------------------+ || [O.1] GUARD     ||
#ifndef OMNICODE_TRACK0_BEDROCK_SCAN_TYPES_H                                                                         // | || [O.1] ONCE      ||
#define OMNICODE_TRACK0_BEDROCK_SCAN_TYPES_H                                                                       // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Floor 0 Prelude, Floor 2A Sentinels & Extern C Firewall | Z=0 FIREWALL ]-------------------------------+ || [O.2] FIREWALL  ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/sentinels/sentinels.h"                                                                             // | || [O.2] SENTINELS ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
extern "C" {                                                                                                       // ==| || [C++] LINKAGE   ||
#endif                                                                                                               // | || [C++] END_IF    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] END_GUARD   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: ASM-Safe Immutable Interface Revision & 143/140/100 Vault Geometry Pins | Z=0 PINS ]-------------------+ || [REQ] O.3 PINS  ||
/** @brief Track 0 Floor 2B scanner types ABI revision pinned to Rev 5. */                                           // | || [O.3] DOC_REV   ||
#define OMNI_SCAN_TYPES_INTERFACE_REV OMNI_U_CONST(5)                                                              // ==| || [PIN] REV=5     ||
/** @brief Canonical byte width of Option A Track 0 .tablet Vault rows (143 + LF). */                                // | || [O.3] DOC_V143  ||
#define OMNI_TABLET_VAULT_COLS OMNI_U_CONST(143)                                                                     // | || [O.3] V143      ||
/** @brief Zero-based byte index (122, cols 123..124) of Option A || central pillar. */                              // | || [O.3] DOC_P143  ||
#define OMNI_TABLET_PILLAR_IDX OMNI_U_CONST(122)                                                                     // | || [O.3] P143      ||
/** @brief Outer wall start index (3) for Option A inner-court .tablet rooms. */                                     // | || [O.3] DOC_RMIN  ||
#define OMNI_TABLET_ROOM_MIN_COL OMNI_U_CONST(3)                                                                     // | || [O.3] RMIN_143  ||
/** @brief Outer wall end index (120, col 121 = L(10)) for Option A room walls. */                                   // | || [O.3] DOC_RMAX  ||
#define OMNI_TABLET_ROOM_MAX_COL OMNI_U_CONST(120)                                                                   // | || [O.3] RMAX_143  ||
/** @brief Transitional 140-col .tablet vault width (0:PASSED_OUTDATED). */                                          // | || [O.3] DOC_V140  ||
#define OMNI_TABLET_TRANSITIONAL_COLS OMNI_U_CONST(140)                                                              // | || [O.3] V140      ||
/** @brief Transitional 140-col central pillar index (119, cols 120..121). */                                        // | || [O.3] DOC_P140  ||
#define OMNI_TABLET_TRANSITIONAL_PILLAR_IDX OMNI_U_CONST(119)                                                        // | || [O.3] P140      ||
/** @brief Transitional 140-col inner room right wall index (117). */                                                // | || [O.3] DOC_TRMAX ||
#define OMNI_TABLET_TRANSITIONAL_ROOM_MAX_COL OMNI_U_CONST(117)                                                      // | || [O.3] RMAX_140  ||
/** @brief Legacy 100-col .tablet compatibility vault width (0:PASSED_OUTDATED). */                                  // | || [O.3] DOC_V100  ||
#define OMNI_TABLET_LEGACY_COLS OMNI_U_CONST(100)                                                                    // | || [O.3] V100      ||
/** @brief Legacy 100-col central pillar index (76, col 77). */                                                      // | || [O.3] DOC_P100  ||
#define OMNI_TABLET_LEGACY_PILLAR_IDX OMNI_U_CONST(76)                                                               // | || [O.3] P100      ||
/** @brief Legacy 100-col inner room left wall index (2). */                                                         // | || [O.3] DOC_LMIN  ||
#define OMNI_TABLET_LEGACY_ROOM_MIN_COL OMNI_U_CONST(2)                                                              // | || [O.3] RMIN_100  ||
/** @brief Legacy 100-col inner room right wall index (74). */                                                       // | || [O.3] DOC_LMAX  ||
#define OMNI_TABLET_LEGACY_ROOM_MAX_COL OMNI_U_CONST(74)                                                             // | || [O.3] RMAX_100  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: ASM-Safe Fixed Schema Pod Buffer Capacities | Z=0 ENVELOPE ]-------------------------------------------+ || [O.4] ENVELOPE  ||
/** @brief Fixed capacity (64 B) for schema id and name POD character arrays. */                                     // | || [O.4] DOC_SCAP  ||
#define OMNI_SCHEMA_STR_CAP OMNI_U_CONST(64)                                                                         // | || [O.4] SCAP      ||
/** @brief Fixed capacity (32 B) for schema layer identifier strings. */                                             // | || [O.4] DOC_LCAP  ||
#define OMNI_SCHEMA_LAYER_CAP OMNI_U_CONST(32)                                                                       // | || [O.4] LCAP      ||
/** @brief Fixed capacity (24 B) for semantic version identifier strings. */                                         // | || [O.4] DOC_VCAP  ||
#define OMNI_SCHEMA_VER_CAP OMNI_U_CONST(24)                                                                         // | || [O.4] VCAP      ||
/** @brief Sentinel rank value (255) marking an unset schema rank prior to decode. */                                // | || [O.4] DOC_RKUN  ||
#define OMNI_SCHEMA_RANK_UNSET OMNI_U_CONST(255)                                                                     // | || [O.4] RKUN      ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.5: Host Width Bridge | [OMITTED] (Inherited from prelude.h) | Z=0 HOST ]----------------------------------+ || [O.5] OMITTED   ||
// || | NOTE: Host bit/trit widths remain pinned inside Floor 0 prelude.h without redundant Leaf 0 aliases.             | || [O.5] NOTE      ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.6: Polyglot Status Enum, Slice, Provenance & DataIdentity PODs | Z=0 ONTOLOGY ]---------------------------+ || [O.6] ONTOLOGY  ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
/** @brief Deterministic fault taxonomy mapping scanner errors onto Tryte5 trap sentinels. */                        // | || [O.6] DOC_STAT  ||
enum omnicode_scan_status {                                                                                          // | || [O.6] ENUM_STAT ||
  OMNI_SCAN_OK = 0,                                                                                                  // | || [O.6] ST_OK     ||
  OMNI_SCAN_ERR_WX_HALT = OMNI_SENTINEL_HALT,                                                                        // | || [O.6] ST_HALT   ||
  OMNI_SCAN_ERR_BOUNDS = OMNI_TRAP_BOUNDS,                                                                           // | || [O.6] ST_BOUNDS ||
  OMNI_SCAN_ERR_PARITY = OMNI_TRAP_PARITY_CRC                                                                        // | || [O.6] ST_PARITY ||
};                                                                                                                   // | || [O.6] END_STAT  ||
/// @brief Non-owning view over a caller-supplied immutable ASCII span (zero allocation).                            // | || [O.6] DOC_SL1   ||
/// @note Everyday: Points to an existing line window on stack or in memory without copying bytes.                   // | || [O.6] DOC_SL2   ||
/// @note Systems: Pair (ptr, len) mirrors Rust &[u8] and C++ std::string_view layouts cleanly.                      // | || [O.6] DOC_SL3   ||
struct omni_slice {                                                                                                  // | || [O.6] SLICE_S   ||
  const char *ptr; /**< Borrowed pointer to 7-bit ASCII bytes (or OMNI_NULL if len=0). */                            // | || [O.6] SL_PTR    ||
  size_t len;      /**< Exact byte length valid to dereference from ptr. */                                          // | || [O.6] SL_LEN    ||
};                                                                                                                   // | || [O.6] END_SLICE ||
typedef struct omni_slice omni_slice_t;                                                                              // | || [O.6] SLICE_TD  ||
/** @brief Source representation tag identifying compiled, TOML, or Sovereign Tablet origin. */                      // | || [O.6] DOC_FMT   ||
enum omnicode_source_format {                                                                                        // | || [O.6] ENUM_FMT  ||
  OMNI_FMT_COMPILED = 0,                                                                                             // | || [O.6] FMT_CMP   ||
  OMNI_FMT_TOML = 1,                                                                                                 // | || [O.6] FMT_TOML  ||
  OMNI_FMT_TABLET = 2                                                                                                // | || [O.6] FMT_TAB   ||
};                                                                                                                   // | || [O.6] END_FMT   ||
/** @brief Structural sub-region within a parsed source buffer for precise line tracing. */                          // | || [O.6] DOC_ZONE  ||
enum omnicode_source_zone {                                                                                          // | || [O.6] ENUM_ZONE ||
  OMNI_ZONE_WHOLE_FILE = 0,                                                                                          // | || [O.6] ZN_FILE   ||
  OMNI_ZONE_TOML_SECTION = 1,                                                                                        // | || [O.6] ZN_TOML   ||
  OMNI_ZONE_TABLET_INNER = 2,                                                                                        // | || [O.6] ZN_INN    ||
  OMNI_ZONE_TABLET_INNER_GUTTER = 3                                                                                  // | || [O.6] ZN_GUT    ||
};                                                                                                                   // | || [O.6] END_ZONE  ||
/// @brief Fixed 8-byte provenance coordinate pinpointing format, block, room & line span.                           // | || [O.6] DOC_OR1   ||
/// @note Everyday: Tells builders the exact room and line number where any value came from on disk.                 // | || [O.6] DOC_OR2   ||
struct omnicode_source_origin {                                                                                      // | || [O.6] ORIG_S    ||
  uint8_t format;      /**< Source format enum (omnicode_source_format). */                                          // | || [O.6] OR_FMT    ||
  uint8_t zone;        /**< Structural zone enum (omnicode_source_zone). */                                          // | || [O.6] OR_ZONE   ||
  uint8_t block;       /**< 1-based Block number (1..5), or 0 when unblocked. */                                     // | || [O.6] OR_BLK    ||
  uint8_t room_major;  /**< Room major coordinate (matches Block 1..5 in .tablet). */                                // | || [O.6] OR_RMAJ   ||
  uint8_t room_minor;  /**< Room minor coordinate within the enclosing Block. */                                     // | || [O.6] OR_RMIN   ||
  uint16_t line_start; /**< First 1-based source line contributing to this item. */                                  // | || [O.6] OR_LS     ||
  uint16_t line_end;   /**< Last 1-based source line contributing to this item. */                                   // | || [O.6] OR_LE     ||
};                                                                                                                   // | || [O.6] END_ORIG  ||
typedef struct omnicode_source_origin omnicode_source_origin_t;                                                      // | || [O.6] ORIG_TD   ||
/// @brief Unified schema identity contract extracted identically from TOML or Tablet twins.                         // | || [O.6] DOC_ID1   ||
/// @note Systems: Bounded char buffers match data/*.toml [schema] and .tablet ROOM 2.1 fields.                      // | || [O.6] DOC_ID2   ||
struct omnicode_data_identity {                                                                                      // | || [O.6] ID_S      ||
  uint8_t rank;                          /**< Track 0 layer rank (0 for passive data contracts). */                  // | || [O.6] ID_RANK   ||
  char id[OMNI_SCHEMA_STR_CAP];          /**< Null-terminated canonical schema @id string. */                        // | || [O.6] ID_ID     ||
  char name[OMNI_SCHEMA_STR_CAP];        /**< Null-terminated short dataset stem name. */                            // | || [O.6] ID_NAME   ||
  char layer[OMNI_SCHEMA_LAYER_CAP];     /**< Null-terminated Track layer identifier. */                             // | || [O.6] ID_LAYER  ||
  char version[OMNI_SCHEMA_VER_CAP];     /**< Null-terminated semantic version string. */                            // | || [O.6] ID_VER    ||
  omnicode_source_origin_t origin;       /**< Disk provenance coordinate where identity parsed. */                   // | || [O.6] ID_ORIG   ||
};                                                                                                                   // | || [O.6] END_ID    ||
typedef struct omnicode_data_identity omnicode_data_identity_t;                                                      // | || [O.6] ID_TD     ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.7: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.7 MODEL||
// ||   : For Everyday Builders: Sets fixed card dimensions, stop-light codes, and line tracker tags before reading.    : || [O.7] HUMAN     ||
// ||   : For Systems Programmers & Architects: Isolates ASM-safe vault/schema pins & C-ABI PODs beneath parse & vault. : || [O.7] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.8: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.8 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.8] POSTURE1  ||
// ||   : @intake_posture+ polyglot=true|extern_c=true|asm_safe=true|chambers=O.1..O.8|omit=O.5                         : || [O.8] POSTURE2  ||
// ||   : Vault bounds, trap enums & POD contracts settled cleanly; yielding across OPENING --> BODY to origin helpers. : || [O.8] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Origin Constructors & Span Helpers        | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] omni_origin_empty/toml | [B.2] omni_origin_tablet | [B.3] record_line        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   omni_origin_empty/toml : Construct zeroed or TOML section provenance tags without allocation.| || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> omni_origin_tablet     : Construct Block/Room/Line provenance coordinate clamped to uint16.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   omni_origin_record_line: Monotonic [line_start, line_end] span widening with OMNI_NULL check.| || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY & Contract    : Pure provenance constructors handing cleanly to Block 4 DAR checks. | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Empty & TOML Section Origin Constructors | Z=0 CONSTRUCTORS ]---------------------------------+ || [B.1] ORIG_BASE ||
/// @brief Construct an empty source provenance origin stamped with format tag `fmt`.                                // | || [B.1] DOC_OEMP1 ||
/// @note Everyday: Creates a clean empty location badge ready to fill as lines are scanned.                         // | || [B.1] DOC_OEMP2 ||
/// @note Systems: Zero-heap value return zeroing zone/block/room/line fields deterministically.                     // | || [B.1] DOC_OEMP3 ||
/// @param[in] fmt Source representation tag (enum omnicode_source_format).                                          // | || [B.1] DOC_OEMP4 ||
/// @return Stack-initialized omnicode_source_origin_t with line_start == 0 and line_end == 0.                       // | || [B.1] DOC_OEMP5 ||
static inline omnicode_source_origin_t omni_origin_empty(uint8_t fmt) OMNI_NOEXCEPT {                                // | || [B.1] FN_OEMP   ||
  omnicode_source_origin_t o;                                                                                        // | || [B.1] EMP_VAR   ||
  o.format = fmt;                                                                                                    // | || [B.1] EMP_FMT   ||
  o.zone = (uint8_t)OMNI_ZONE_WHOLE_FILE;                                                                            // | || [B.1] EMP_ZONE  ||
  o.block = 0U;                                                                                                      // | || [B.1] EMP_BLK   ||
  o.room_major = 0U;                                                                                                 // | || [B.1] EMP_RMAJ  ||
  o.room_minor = 0U;                                                                                                 // | || [B.1] EMP_RMIN  ||
  o.line_start = 0U;                                                                                                 // | || [B.1] EMP_LS    ||
  o.line_end = 0U;                                                                                                   // | || [B.1] EMP_LE    ||
  return o;                                                                                                          // | || [B.1] EMP_RET   ||
}                                                                                                                    // | || [B.1] END_OEMP  ||
/// @brief Construct a TOML section provenance span `[start_line, end_line]` clamped to uint16.                      // | || [B.1] DOC_TOML1 ||
/// @note Everyday: Records which lines in a .toml file produced one parsed setting.                                 // | || [B.1] DOC_TOML2 ||
/// @note Systems: Clamps lines above 65535U and locks zone to OMNI_ZONE_TOML_SECTION.                               // | || [B.1] DOC_TOML3 ||
/// @param[in] start_line First 1-based TOML line in span.                                                           // | || [B.1] DOC_TOML4 ||
/// @param[in] end_line Last 1-based TOML line in span.                                                              // | || [B.1] DOC_TOML5 ||
/// @return Populated omnicode_source_origin_t tagged as OMNI_FMT_TOML.                                              // | || [B.1] DOC_TOML6 ||
static inline omnicode_source_origin_t                                                                               // | || [B.1] FN_OTOML1 ||
omni_origin_toml(size_t start_line, size_t end_line) OMNI_NOEXCEPT {                                                 // | || [B.1] FN_OTOML2 ||
  omnicode_source_origin_t o = omni_origin_empty((uint8_t)OMNI_FMT_TOML);                                            // | || [B.1] TOML_INIT ||
  o.zone = (uint8_t)OMNI_ZONE_TOML_SECTION;                                                                          // | || [B.1] TOML_ZN   ||
  o.line_start = (start_line > 65535U) ? 65535U : (uint16_t)start_line;                                              // | || [B.1] TOML_LS   ||
  o.line_end = (end_line > 65535U) ? 65535U : (uint16_t)end_line;                                                    // | || [B.1] TOML_LE   ||
  return o;                                                                                                          // | || [B.1] TOML_RET  ||
}                                                                                                                    // | || [B.1] END_OTOML ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: <Triangle> Sovereign Tablet Provenance Origin Constructor | Z=0 FALLBACK / TABLET ]--------------------+ || [B.2] ORIG_TAB  ||
/// @brief Construct a Sovereign `.tablet` provenance coordinate for Block, Room & line_no.                          // | || [B.2] DOC_OTAB1 ||
/// @note Everyday: Tags values with the exact block and room number from a framed .tablet sheet.                    // | || [B.2] DOC_OTAB2 ||
/// @note Systems: Sets OMNI_FMT_TABLET, clamps line_no <= 65535U & initializes line bounds.                         // | || [B.2] DOC_OTAB3 ||
/// @return Populated omnicode_source_origin_t with line_start == line_end.                                          // | || [B.2] DOC_OTAB4 ||
static inline omnicode_source_origin_t                                                                               // | || [B.2] FN_OTAB1  ||
omni_origin_tablet(uint8_t zone, uint8_t block, uint8_t rmaj,                                                        // | || [B.2] FN_OTAB2  ||
                   uint8_t rmin, size_t line_no) OMNI_NOEXCEPT {                                                     // | || [B.2] FN_OTAB3  ||
  omnicode_source_origin_t o = omni_origin_empty((uint8_t)OMNI_FMT_TABLET);                                          // | || [B.2] TAB_INIT  ||
  o.zone = zone;                                                                                                     // | || [B.2] TAB_ZN    ||
  o.block = block;                                                                                                   // | || [B.2] TAB_BLK   ||
  o.room_major = rmaj;                                                                                               // | || [B.2] TAB_RMAJ  ||
  o.room_minor = rmin;                                                                                               // | || [B.2] TAB_RMIN  ||
  o.line_start = (line_no > 65535U) ? 65535U : (uint16_t)line_no;                                                    // | || [B.2] TAB_LS    ||
  o.line_end = o.line_start;                                                                                         // | || [B.2] TAB_LE    ||
  return o;                                                                                                          // | || [B.2] TAB_RET   ||
}                                                                                                                    // | || [B.2] END_OTAB  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.3: {Circle} Monotonic Provenance Span Widener | Z=0 SPAN TRACKER ]----------------------------------------+ || [B.3] REC_LINE  ||
/// @brief Widen an origin span `[line_start, line_end]` monotonically with `line_no`.                               // | || [B.3] DOC_OREC1 ||
/// @note Everyday: Grows the remembered start..end line window safely without losing earlier lines.                 // | || [B.3] DOC_OREC2 ||
/// @note Systems: Null-safe via OMNI_NULL check; clamps line_no to 65535U cleanly.                                  // | || [B.3] DOC_OREC3 ||
/// @param[in,out] o Origin struct to update (no-op if OMNI_NULL).                                                   // | || [B.3] DOC_OREC4 ||
/// @param[in] line_no Next 1-based line number observed for this record.                                            // | || [B.3] DOC_OREC5 ||
static inline void                                                                                                   // | || [B.3] FN_OREC1  ||
omni_origin_record_line(omnicode_source_origin_t *o, size_t line_no) OMNI_NOEXCEPT {                                 // | || [B.3] FN_OREC2  ||
  uint16_t l = (line_no > 65535U) ? 65535U : (uint16_t)line_no;                                                      // | || [B.3] REC_LINE  ||
  if (o == OMNI_NULL) {                                                                                              // | || [B.3] REC_NULL  ||
    return;                                                                                                          // | || [B.3] REC_RET   ||
  }                                                                                                                  // | || [B.3] END_NULL  ||
  if (o->line_start == 0U || l < o->line_start) {                                                                    // | || [B.3] REC_MIN   ||
    o->line_start = l;                                                                                               // | || [B.3] SET_MIN   ||
  }                                                                                                                  // | || [B.3] END_MIN   ||
  if (l > o->line_end) {                                                                                             // | || [B.3] REC_MAX   ||
    o->line_end = l;                                                                                                 // | || [B.3] SET_MAX   ||
  }                                                                                                                  // | || [B.3] END_MAX   ||
}                                                                                                                    // | || [B.3] END_OREC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps origin tracking tiny and reusable across TOML and .tablet without allocation.    : || [B.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Pure Y-space provenance helpers over Block 2 PODs yielding to Block 4.  : || [B.4] ENGINE    ||
// ||   : @body_contract archetype=operational|subsystems=4|zero_heap=true|omni_null=true|no_leak=true                  : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Scan Types DAR Bench   | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] QA Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] Signal Triad | [A.4] Emergence & Edge  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & Cell-Level DAR Map (A.0 -> A.1..A.4) | Z=0 BENCH ]------------------------------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Static ABI Calipers   : 4 OMNI_STATIC_ASSERT pins locking Rev5, 143/140/100, traps & PODs.   | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Non-Destructive Audit : omni_scan_types_self_audit verifies origins, clamps & OMNI_NULL safe.| || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Catch/Throw/Tripwire  : Live OMNI_TRIPWIRE & omni_scan_types_triad_gate (+1/0/-1/NULL).      | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Dual WHY & Contract   : Boundary closure & @audit_contract cleanly before Block 5 epilogue.  | || [A.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Four Compile-Time Vault, Trap & POD Calipers | Z=0 CALIBERS ]---------------------------------+ || [A.1] PINS      ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_R5_A  ||
    OMNI_SCAN_TYPES_INTERFACE_REV == OMNI_U_CONST(5),                                                                // | || [A.1] PIN_R5_B  ||
    scan_types_rev5_pin, "Floor 2B scan types ABI must stay pinned to Rev 5"                                         // | || [A.1] PIN_REV5  ||
);                                                                                                                 // ==| || [A.1] PIN_R5_E  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_GM_1  ||
    OMNI_TABLET_VAULT_COLS == 143U && OMNI_TABLET_PILLAR_IDX == 122U &&                                              // | || [A.1] PIN_GM_2  ||
        OMNI_TABLET_TRANSITIONAL_COLS == 140U && OMNI_TABLET_LEGACY_COLS == 100U &&                                  // | || [A.1] PIN_GM_3  ||
        OMNI_TABLET_ROOM_MAX_COL < OMNI_TABLET_PILLAR_IDX,                                                           // | || [A.1] PIN_GM_4  ||
    scan_types_vault_geometry_pin, "143/140/100 geometry & pillar indices must hold"                                 // | || [A.1] PIN_GM_5  ||
);                                                                                                                 // ==| || [A.1] PIN_GM_E  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_TP_1  ||
    OMNI_SCAN_ERR_WX_HALT == OMNI_SENTINEL_HALT &&                                                                   // | || [A.1] PIN_TP_2  ||
        OMNI_SCAN_ERR_BOUNDS == OMNI_TRAP_BOUNDS &&                                                                  // | || [A.1] PIN_TP_3  ||
        OMNI_SCAN_ERR_PARITY == OMNI_TRAP_PARITY_CRC,                                                                // | || [A.1] PIN_TP_4  ||
    scan_types_trap_parity_pin, "Scan status traps must match Tryte5 sentinels"                                      // | || [A.1] PIN_TP_5  ||
);                                                                                                                 // ==| || [A.1] PIN_TP_E  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_PD_1  ||
    OMNI_SCHEMA_STR_CAP >= 64U && OMNI_SCHEMA_LAYER_CAP == 32U &&                                                    // | || [A.1] PIN_PD_2  ||
        sizeof(omnicode_data_identity_t) > sizeof(omnicode_source_origin_t),                                         // | || [A.1] PIN_PD_3  ||
    scan_types_pod_layout_pin, "DataIdentity buffers must match schema capacities"                                   // | || [A.1] PIN_PD_4  ||
);                                                                                                                 // ==| || [A.1] PIN_PD_E  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Non-Destructive Types Self-Audit | Z=0 RUNTIME PROBE ]--------------------------------------+ || [A.2] AUDIT     ||
/// @brief Verify Leaf 0 provenance constructors, uint16 line clamping & OMNI_NULL resilience.                       // | || [A.2] DOC_SA1   ||
/// @note Everyday: Checks location badges record line numbers without crashing on empty input.                      // | || [A.2] DOC_SA2   ||
/// @note Systems: Tests omni_origin_{empty,toml,tablet,record_line} clamping & OMNI_NULL guards.                    // | || [A.2] DOC_SA3   ||
/// @return True when all provenance invariants hold cleanly.                                                        // | || [A.2] DOC_SA4   ||
OMNI_NODISCARD static inline bool omni_scan_types_self_audit(void) OMNI_NOEXCEPT {                                   // | || [A.2] FN_SA     ||
  omnicode_source_origin_t orig = omni_origin_tablet(                                                                // | || [A.2] SA_VAR1   ||
      (uint8_t)OMNI_ZONE_TABLET_INNER_GUTTER, 2U, 2U, 1U, 88U);                                                      // | || [A.2] SA_VAR2   ||
  const omnicode_source_origin_t tm = omni_origin_toml(10U, 99999U);                                                 // | || [A.2] SA_TM     ||
  omni_origin_record_line(OMNI_NULL, 42U);                                                                           // | || [A.2] SA_NUL    ||
  omni_origin_record_line(&orig, 75U);                                                                               // | || [A.2] SA_MIN    ||
  omni_origin_record_line(&orig, 95U);                                                                               // | || [A.2] SA_MAX    ||
  return (orig.format == (uint8_t)OMNI_FMT_TABLET) && (orig.line_start == 75U) &&                                    // | || [A.2] SA_OK1    ||
         (orig.line_end == 95U) && (tm.format == (uint8_t)OMNI_FMT_TOML) &&                                          // | || [A.2] SA_OK2    ||
         (tm.line_start == 10U) && (tm.line_end == 65535U);                                                          // | || [A.2] SA_OK3    ||
}                                                                                                                    // | || [A.2] END_SA    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Status Code Catch / Throw / Tripwire Interlock | AUDIT --> CLOSING ]---------------------------+ || [A.3] TRIAD     ||
// ||   + - [ Signal Triad & DAR Cell (+1/0/-1/NULL) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] TRIAD    ||
// ||   : Catch: OMNI_SCAN_OK | Throw: trap status (-1) | Tripwire: OMNI_TRIPWIRE_GATE (+1/0/-1/NULL)                   : || [A.3] SIGNALS   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_SCAN_TYPES_INTERFACE_REV == OMNI_U_CONST(5)) && (OMNI_TABLET_VAULT_COLS == 143U),                          // | || [A.3] WIRE_2    ||
    scan_types_vault_wire,                                                                                           // | || [A.3] WIRE_3    ||
    "Tripwire: Floor 2B scan/types.h must pin Rev 5 and 143-col Option A width"                                      // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/// @brief Evaluate candidate scan status code through Catch / Throw / Tripwire (+1, 0, -1, -2).                     // | || [A.3] DOC_TG1   ||
/// @param[in] st Candidate enum omnicode_scan_status verdict to inspect.                                            // | || [A.3] DOC_TG2   ||
/// @return +1 (OMNI_SCAN_OK), -1 (BOUNDS/PARITY), or -2 (WX_HALT or self_audit failure).                            // | || [A.3] DOC_TG3   ||
OMNI_NODISCARD static inline int                                                                                     // | || [A.3] RET_TG    ||
omni_scan_types_triad_gate(enum omnicode_scan_status st) OMNI_NOEXCEPT {                                             // | || [A.3] FN_TG     ||
  OMNI_TRIPWIRE_GATE(omni_scan_types_self_audit(), -2);                                                              // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(st == OMNI_SCAN_ERR_WX_HALT, -2);                                                                    // | || [A.3] TG_HALT   ||
  OMNI_THROW_IF(st != OMNI_SCAN_OK, -1);                                                                             // | || [A.3] TG_THROW  ||
  return OMNI_CATCH_OR(st == OMNI_SCAN_OK, 1, 0);                                                                    // | || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] END_TG    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] Dual WHY & @audit_contract Handshake | Z=0 EMERGENCE ]----------------------------------------+ || [A.4] EMERGE    ||
// ||   : For Everyday Builders: Confirms column bounds, error traps & line trackers align cleanly before parsing.      : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Locks 5 compile checks (4 asserts + 1 wire) & Leaf 0 self-audit cleanly.: || [A.4] ENGINE    ||
// ||   : @audit_contract archetype=c_header_abi|verify=static_asserts|validate=self_audit|static_asserts=5             : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                              : || [A.4] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & T4 WEB ECHO | AUDIT --> CLOSING | Scan Types Epilogue | [Z:+1] CLOSE  || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Closing Index | [C.1] [OMIT] | [C.2] Seal & T4 | [C.3] Polyglot | [C.4] WHY | [C.5] 3rd Key    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.5) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] [EXEC] [OMITTED] Pure Atomic Leaf  : Leaf exports pure POD types & origin constructors (no main()).     | || [C.0] ITEM_1    ||
// || | - [C.2] Header Seal & Quad-State T4 Switch : OMNI_SCAN_TYPES_HEADER_ID & +1/0/-1/NULL switch states.            | || [C.0] ITEM_2    ||
// || | - [C.3] Polyglot Extern-C & ASM Guard Pop  : Closes O.2 !__ASSEMBLER__ & extern "C" cleanly before parse.h.     | || [C.0] ITEM_3    ||
// || | - [C.4] Dual WHY & @closing_contract       : Readable sign-off & zero Block 1..4 leakage.                       | || [C.0] ITEM_4    ||
// || | - [C.5] Outward 3rd Key & EOF Guard Close  : Final #endif closes OMNICODE_TRACK0_BEDROCK_SCAN_TYPES_H cleanly.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: [EXEC] [OMITTED] Pure Atomic Scan Types Leaf | Z=0 EXEC ]----------------------------------------------+ || [C.1] OMITTED   ||
// || | NOTE (Drivers & Pure Headers): Pure Floor 2B Leaf 0 omits runtime entrypoints & passes cleanly to scan/parse.h. | || [C.1] FORM_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: Header Identity Seal, Quad-State T4 Switch & Batons | Z=0 PORT ]---------------------------------------+ || [C.2] PORT      ||
/** @brief Canonical Track 0 Floor 2B Leaf 0 identity seal matching Block 1 @id. */                                  // | || [C.2] DOC_ID    ||
#define OMNI_SCAN_TYPES_HEADER_ID "omnicode.track0.bedrock.scan.types.h"                                             // | || [C.2] SEAL_ID   ||
// || | - proceed  : +1:PROCEED   ( Verified 143/140/100 vault pins, 0xF3/F9/FB trap alignment & origin self_audit )    | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Origin zeroed cleanly prior to parse.h / vault.h slice scanning )                   | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Bounds or parity trap returned cleanly across parser boundaries )                   | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( W^X shebang trap or failed POD layout/geometry assertion stops pipeline )           | || [C.2] POS_4     ||
// || | - batons   : bedrock/scan/parse.h | bedrock/scan/vault.h | bedrock/scan.h | bedrock/scan/types.rs               | || [C.2] CONSUMERS ||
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
// ||   : For Everyday Builders: Confirms column bounds, stop codes & origin PODs seal cleanly before parsing begins.   : || [C.4] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Pops extern "C" + !__ASSEMBLER__ cleanly ahead of scan/{parse,vault}.h.  : || [C.4] ENGINE    ||
// ||   : @closing_contract archetype=c_header|seal_macro=true|guard_close=true|extern_c_close=true                     : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                  : || [C.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.5: OUTWARD 3RD KEY WITNESS (FROM M.7 KJV+WEB) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - -+ || [C.5] THIRD_KEY ||
// ||   : @scripture_third_key Romans 14:21 (open:WEB) [C116.121[00000]]                                                : || [C.5] THIRD_REF ||
// ||   :   "It is good to not eat meat, drink wine, nor do anything by which your brother stumbles, is offended, or is": || [C.5] THIRD_TXT ||
// ||   :   "made weak."                                                                                                : || [C.5] THIRD_TX2 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_SCAN_TYPES_H */
