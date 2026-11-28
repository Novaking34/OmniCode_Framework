// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 3 Leaf 0 Signed Tribble Bounds & Types (C/C++)            | OUTER HULL      || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | Track 0 Floor 3 Leaf 0 Signed Tribble Register Bounds, Enums & Polarity (types.h) ]=========+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/registers/types.h                  | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.track0.bedrock.registers.types.h                                                        | ||                 ||
// || | @group         track0.bedrock.headers                                                                           | ||                 ||
// || | @layer         Track 0 Layer 1 - Floor 3 Leaf 0 (Signed Tribble Bounds, Plane Enums & Slot Geometry)            | ||                 ||
// || | @archetype     bedrock_header | atomic_registers_leaf_0                                                         | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.3 VER   ||
// || | @version       0.1.3-dev                                                                                        | ||                 ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | ||                 ||
// || | @interface_rev Rev 5                                                                                            | ||                 ||
// || | @created       2026-11-28                                                                                       | ||                 ||
// || | @updated       2026-11-28                                                                                       | ||                 ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | ||                 ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon ABI (-13..0..+13 Signed Tribble Registers)                              | ||                 ||
// || | @role          Pin 27-Slot Tribble Geometry, Plane/Index Enums & Stateless Span/Tribble Helpers                 | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 3 Leaf 0)                               | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | ASM + C99..C23 + C++20..23 Freestanding (#ifndef __ASSEMBLER__ isolation)            | ||                 ||
// || | @scale         O(1) slot/offset/plane mapping across 27 signed tribble registers & 4 polarity planes            | ||                 ||
// || | @seams         in: prelude.h, sentinels/codes.h, trit/trit.h | out: registers/{bank,table,registers}.h, readers/| ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | ||                 ||
// || |                2. Zero libc headers & zero scan/ dep; reuses prelude.h & trit.h Tribble3 parity cleanly.        | ||                 ||
// || |                3. Every enum, inline, assert & wire sits inside #ifndef __ASSEMBLER__ cleanly for .S probes.    | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - --+ || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Proverbs 16:15                                                                                 : || [KJV 0] ANCHOR  ||
// ||   :   "In the light of the king's countenance is life; and his favour is as a cloud of the latter rain."          : ||                 ||
// ||   : @scripture_web John 3:21                                                                                      : || [WEB +1] LIGHT  ||
// ||   :   "But he who does the truth comes to the light, that his works may be revealed, that they have been done"    : ||                 ||
// ||   :   "in God."                                                                                                   : ||                 ||
// ||   : @principle     Lock balanced 27-slot register bounds and plane enums ahead of RegBank storage                 : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:d0ef2970f11069d33a3238bf:0195ba5337f0b31be80ae485f13b5bfb9b6074492a984236      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Names all 27 CPU pockets (discard, pronouns it/self, and hardware gauges) so         : || [M.8] HUMAN     ||
// ||   :     every higher module agrees on exact numbers and polarities cleanly.                                       : ||                 ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 3 Leaf 0 holding ASM-safe register geometry macros,      : || [M.8] ENGINE    ||
// ||   :     omnicode_reg_plane/index enums, byte comparators, plane parser & tribble negation over prelude + trit.    : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Bounds, Enums & Firewall       | [Z:+1] OPN        || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Guard | O.2 Firewall | O.3 Bounds | O.4 Enums | O.5 Model | O.6 Gate                          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Header Once-Guard | Z=0 THRESHOLD ]--------------------------------------------------------------------+ || [O.1] GUARD     ||
#ifndef OMNICODE_TRACK0_BEDROCK_REGISTERS_TYPES_H                                                                    // | || [O.1] ONCE      ||
#define OMNICODE_TRACK0_BEDROCK_REGISTERS_TYPES_H                                                                    // | || [PIN] ONCE_GRD  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Floor 0 Prelude, Floor 2A Codes & Floor 2C Trit Firewall | Z=0 FIREWALL ]------------------------------+ || [O.2] FIREWALL  ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#include "bedrock/trit/trit.h"                                                                                       // | || [O.2] TRIT      ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
extern "C" {                                                                                                         // | || [C++] LINKAGE   ||
#endif                                                                                                               // | || [C++] END_IF    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] END_GUARD   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: ASM-Safe Signed Tribble Bounds & 208-Byte Geometry Constants | Z=0 BOUNDS ]----------------------------+ || [REQ] O.3 PINS  ||
/** @brief Track 0 Floor 3 registers ABI revision pinned to Rev 5. */                                                // | || [O.3] DOC_REV   ||
#ifndef OMNI_REGISTERS_INTERFACE_REV                                                                                 // | || [O.3] CHK_REV   ||
#define OMNI_REGISTERS_INTERFACE_REV OMNI_U_CONST(5)                                                                 // | || [O.3] SET_REV   ||
#endif /* OMNI_REGISTERS_INTERFACE_REV */                                                                            // | || [O.3] END_REV   ||
/** @brief Minimum signed tribble register address (-13 / E-13 / ---). */                                            // | || [O.3] DOC_AMIN  ||
#define OMNI_REG_ADDR_MIN (-13)                                                                                      // | || [O.3] ADDR_MIN  ||
/** @brief Maximum signed tribble register address (+13 / X+13 / +++). */                                            // | || [O.3] DOC_AMAX  ||
#define OMNI_REG_ADDR_MAX 13                                                                                         // | || [O.3] ADDR_MAX  ||
/** @brief Total architectural register slots across -13..0..+13 (27). */                                            // | || [O.3] DOC_TOT   ||
#define OMNI_REG_SLOTS_TOTAL OMNI_U_CONST(27)                                                                        // | || [O.3] SLOTS_TOT ||
/** @brief Stored RAM-backed 64-bit register slots inside RegBank (26, excluding Z0). */                             // | || [O.3] DOC_STOR  ||
#define OMNI_REG_STORED_SLOTS OMNI_U_CONST(26)                                                                       // | || [O.3] STORED    ||
/** @brief Architectural index of the unbacked center equilibrium zero sink (0). */                                  // | || [O.3] DOC_ZSINK ||
#define OMNI_REG_ZERO_SINK_INDEX 0                                                                                   // | || [O.3] ZERO_SINK ||
/** @brief Number of positive execution & pronoun register slots (+1..+13 = 13). */                                  // | || [O.3] DOC_EXCNT ||
#define OMNI_REG_EXEC_COUNT OMNI_U_CONST(13)                                                                         // | || [O.3] EXEC_CNT  ||
/** @brief Number of negative silicon CSR register slots (-1..-8 = 8). */                                            // | || [O.3] DOC_CRCNT ||
#define OMNI_REG_CSR_COUNT OMNI_U_CONST(8)                                                                           // | || [O.3] CSR_CNT   ||
/** @brief Number of negative reserved extension register slots (-9..-13 = 5). */                                    // | || [O.3] DOC_EX2   ||
#define OMNI_REG_EXT_COUNT OMNI_U_CONST(5)                                                                           // | || [O.3] EXT_CNT   ||
/** @brief Bit width of every stored Track 0 register word (64 bits). */                                             // | || [O.3] DOC_WBITS ||
#define OMNI_REG_WORD_BITS OMNI_U_CONST(64)                                                                          // | || [O.3] WORD_BITS ||
/** @brief Byte width of every stored Track 0 register word (8 bytes). */                                            // | || [O.3] DOC_WBYTE ||
#define OMNI_REG_WORD_BYTES OMNI_U_CONST(8)                                                                          // | || [O.3] WORD_BYTE ||
/** @brief Exact packed RegBank footprint in bytes (26 * 8 = 208B). */                                               // | || [O.3] DOC_RBSZ  ||
#define OMNI_REGBANK_SIZE_BYTES OMNI_U_CONST(208)                                                                    // | || [O.3] RB_SIZE   ||
/** @brief Byte offset of positive execution plane (+1..+13) inside RegBank (0). */                                  // | || [O.3] DOC_EXOFF ||
#define OMNI_REGBANK_EXEC_OFFSET OMNI_U_CONST(0)                                                                     // | || [O.3] EXEC_OFF  ||
/** @brief Byte size of positive execution plane inside RegBank (13 * 8 = 104B). */                                  // | || [O.3] DOC_EXSZ  ||
#define OMNI_REGBANK_EXEC_SIZE_BYTES OMNI_U_CONST(104)                                                               // | || [O.3] EXEC_SIZE ||
/** @brief Byte offset of negative silicon CSR plane (-1..-8) inside RegBank (104). */                               // | || [O.3] DOC_CROFF ||
#define OMNI_REGBANK_CSR_OFFSET OMNI_U_CONST(104)                                                                    // | || [O.3] CSR_OFF   ||
/** @brief Byte size of negative silicon CSR plane inside RegBank (8 * 8 = 64B). */                                  // | || [O.3] DOC_CRSZ  ||
#define OMNI_REGBANK_CSR_SIZE_BYTES OMNI_U_CONST(64)                                                                 // | || [O.3] CSR_SIZE  ||
/** @brief Byte offset of negative extension plane (-9..-13) inside RegBank (168). */                                // | || [O.3] DOC_ETOFF ||
#define OMNI_REGBANK_EXT_OFFSET OMNI_U_CONST(168)                                                                    // | || [O.3] EXT_OFF   ||
/** @brief Byte size of negative extension plane inside RegBank (5 * 8 = 40B). */                                    // | || [O.3] DOC_ETSZ  ||
#define OMNI_REGBANK_EXT_SIZE_BYTES OMNI_U_CONST(40)                                                                 // | || [O.3] EXT_SIZE  ||
/** @brief Combined byte size of negative CSR + extension planes (104B). */                                          // | || [O.3] DOC_NEGSZ ||
#define OMNI_REGBANK_NEG_SIZE_BYTES OMNI_U_CONST(104)                                                                // | || [O.3] NEG_SIZE  ||
/** @brief Standard disk/FaithNet sector boundary (512B) verifying half-sector fit. */                               // | || [O.3] DOC_SECT  ||
#define OMNI_SECTOR_SIZE_BYTES OMNI_U_CONST(512)                                                                     // | || [O.3] SECTOR    ||
/** @brief Number of symmetric register polarity planes (center, +exec, -csr, -ext). */                              // | || [O.3] DOC_PLCNT ||
#define OMNI_REG_PLANE_COUNT OMNI_U_CONST(4)                                                                         // | || [O.3] PLANES    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: Prefix Sigils, Register Plane Enum & Signed Index Ontology | Z=0 SURFACE ]-----------------------------+ || [O.4] SURFACE   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
/** @brief Canonical OmniCode register addressing prefix sigil ('@'). */                                             // | || [O.4] DOC_APFX  ||
#define OMNI_REG_ADDR_PREFIX '@'                                                                                     // | || [O.4] ADDR_PFX  ||
/** @brief Retired ratio sigil ('%') kept disjoint from register addressing. */                                      // | || [O.4] DOC_RPFX  ||
#define OMNI_REG_RETIRED_PREFIX '%'                                                                                  // | || [O.4] RET_PFX   ||
/** @brief Symmetric polarity partition of the 27-slot signed tribble register bank. */                              // | || [O.4] DOC_PLANE ||
enum omnicode_reg_plane {                                                                                            // | || [O.4] EN_PLANE  ||
  OMNI_PLANE_CENTER_EQUILIBRIUM = 0,                                                                                 // | || [O.4] PL_CENTER ||
  OMNI_PLANE_EXEC_POSITIVE = 1,                                                                                      // | || [O.4] PL_EXEC   ||
  OMNI_PLANE_CSR_NEGATIVE = 2,                                                                                       // | || [O.4] PL_CSR    ||
  OMNI_PLANE_EXT_RESERVED = 3                                                                                        // | || [O.4] PL_EXT    ||
};                                                                                                                   // | || [O.4] EN_PL_END ||
/** @brief Signed tribble register slot indices across -13..0..+13. */                                               // | || [O.4] DOC_IDX   ||
enum omnicode_reg_index {                                                                                            // | || [O.4] EN_IDX    ||
  OMNI_REG_DISCARD = 0,                                                                                              // | || [O.4] IDX_0     ||
  OMNI_REG_HEAD = 1,                                                                                                 // | || [O.4] IDX_P1    ||
  OMNI_REG_HOME = 2,                                                                                                 // | || [O.4] IDX_P2    ||
  OMNI_REG_SPOOL = 3,                                                                                                // | || [O.4] IDX_P3    ||
  OMNI_REG_IT = 4,                                                                                                   // | || [O.4] IDX_P4    ||
  OMNI_REG_SELF = 5,                                                                                                 // | || [O.4] IDX_P5    ||
  OMNI_REG_CALLER = 6,                                                                                               // | || [O.4] IDX_P6    ||
  OMNI_REG_OTHER = 7,                                                                                                // | || [O.4] IDX_P7    ||
  OMNI_REG_STATE = 8,                                                                                                // | || [O.4] IDX_P8    ||
  OMNI_REG_TURN = 9,                                                                                                 // | || [O.4] IDX_P9    ||
  OMNI_REG_BOUND = 10,                                                                                               // | || [O.4] IDX_P10   ||
  OMNI_REG_FROM = 11,                                                                                                // | || [O.4] IDX_P11   ||
  OMNI_REG_INTO = 12,                                                                                                // | || [O.4] IDX_P12   ||
  OMNI_REG_LINK = 13,                                                                                                // | || [O.4] IDX_P13   ||
  OMNI_REG_ROOT = -1,                                                                                                // | || [O.4] IDX_N1    ||
  OMNI_REG_PART = -2,                                                                                                // | || [O.4] IDX_N2    ||
  OMNI_REG_TRANS = -3,                                                                                               // | || [O.4] IDX_N3    ||
  OMNI_REG_TRUTH = -4,                                                                                               // | || [O.4] IDX_N4    ||
  OMNI_REG_GUARD = -5,                                                                                               // | || [O.4] IDX_N5    ||
  OMNI_REG_CLOCK = -6,                                                                                               // | || [O.4] IDX_N6    ||
  OMNI_REG_BUS = -7,                                                                                                 // | || [O.4] IDX_N7    ||
  OMNI_REG_CAP = -8,                                                                                                 // | || [O.4] IDX_N8    ||
  OMNI_REG_EXT1 = -9,                                                                                                // | || [O.4] IDX_N9    ||
  OMNI_REG_EXT2 = -10,                                                                                               // | || [O.4] IDX_N10   ||
  OMNI_REG_EXT3 = -11,                                                                                               // | || [O.4] IDX_N11   ||
  OMNI_REG_EXT4 = -12,                                                                                               // | || [O.4] IDX_N12   ||
  OMNI_REG_EXT5 = -13                                                                                                // | || [O.4] IDX_N13   ||
};                                                                                                                   // | || [O.4] EN_IX_END ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] END_SURFACE ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] O.5 MODEL||
// ||   : For Everyday Builders: Fixes all 27 pocket IDs (-13..0..+13) and sigils ('@' vs '%') cleanly in one place.    : || [O.5] HUMAN     ||
// ||   : For Systems Programmers & Architects: Exposes ASM-safe geometry constants and enums atop Floor 2C Tribble3.   : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.6 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.6] POSTURE1  ||
// ||   : @intake_posture+ polyglot=true|extern_c=true|asm_safe=true|zero_scan_dep=true                                 : || [O.6] POSTURE2  ||
// ||   : Signed tribble bounds & plane enums anchored cleanly; yielding to Block 3 pure slot, tribble & span helpers.  : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Slot, Polarity & Span Primitives         | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order | [B.1] Slot & Plane Maps | [B.2] Tribble, Span Eq & Plane ID | [Z:-1] WHY & Contract     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.2) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Slot & Plane Mapping : canonical_slot, storage_offset, plane_polarity, plane_for_index.      | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> Tribble & Byte Ops   : omni_tribble_negate, omni_reg_bytes_eq, omni_parse_plane_id_bytes.    | || [B.0] COG_2     ||
// || |  For Everyday Builders: Translates pocket labels cleanly between human names, storage offsets, and +/- tribbles.| || [B.0] HUMAN     ||
// || |  For Systems Programmers: Pure freestanding inline primitives with OMNI_NULL guards and zero scan/ imports.     | || [B.0] SYSTEMS   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] O(1) Slot, Offset & Plane Polarity Mapping | Z=0 COGS ]---------------------------------------+ || [B.1] SLOT_MAPS ||
/** @brief Maps signed register index (-13..+13) to canonical table slot (0..26) or -1. */                           // | || [B.1] DOC_CSLOT ||
OMNI_NODISCARD static inline int omni_reg_canonical_slot(int8_t index) OMNI_NOEXCEPT {                               // | || [B.1] FN_CSLOT  ||
  if (index == 0) { return 0; }                                                                                      // | || [B.1] CS_ZERO   ||
  if (index >= 1 && index <= OMNI_REG_ADDR_MAX) { return (int)index; }                                               // | || [B.1] CS_POS    ||
  if (index <= -1 && index >= OMNI_REG_ADDR_MIN) {                                                                   // | || [B.1] CS_NEG_IF ||
    return (int)OMNI_REG_EXEC_COUNT + (int)(-index);                                                                 // | || [B.1] CS_NEG    ||
  }                                                                                                                  // | || [B.1] CS_NEG_E  ||
  return -1;                                                                                                         // | || [B.1] CS_BAD    ||
}                                                                                                                    // | || [B.1] END_CSLOT ||
/** @brief Returns RegBank byte offset (-1 for Z0, 0..200 for backed slots, -2 invalid). */                          // | || [B.1] DOC_OFF   ||
OMNI_NODISCARD static inline int16_t omni_reg_storage_offset(int8_t index) OMNI_NOEXCEPT {                           // | || [B.1] FN_OFF    ||
  if (index == 0) { return -1; }                                                                                     // | || [B.1] OFF_ZERO  ||
  if (index >= 1 && index <= OMNI_REG_ADDR_MAX) {                                                                    // | || [B.1] OFF_POS   ||
    return (int16_t)(((int)index - 1) * (int)OMNI_REG_WORD_BYTES);                                                   // | || [B.1] OFF_RETP  ||
  }                                                                                                                  // | || [B.1] OFF_ENDP  ||
  if (index <= -1 && index >= OMNI_REG_ADDR_MIN) {                                                                   // | || [B.1] OFF_NEG   ||
    return (int16_t)((int)OMNI_REGBANK_CSR_OFFSET +                                                                  // | || [B.1] OFF_RETN1 ||
                     (((int)(-index) - 1) * (int)OMNI_REG_WORD_BYTES));                                              // | || [B.1] OFF_RETN2 ||
  }                                                                                                                  // | || [B.1] OFF_ENDN  ||
  return -2;                                                                                                         // | || [B.1] OFF_BAD   ||
}                                                                                                                    // | || [B.1] END_OFF   ||
/** @brief Returns ternary plane polarity (0, +1, or -1) matching Rust RegisterPlane::polarity(). */                 // | || [B.1] DOC_PPOL  ||
OMNI_NODISCARD static inline int8_t omni_reg_plane_polarity(uint8_t plane) OMNI_NOEXCEPT {                           // | || [B.1] FN_PPOL   ||
  if (plane == (uint8_t)OMNI_PLANE_EXEC_POSITIVE) { return 1; }                                                      // | || [B.1] PP_EXEC   ||
  if (plane == (uint8_t)OMNI_PLANE_CSR_NEGATIVE || plane == (uint8_t)OMNI_PLANE_EXT_RESERVED) {                      // | || [B.1] PP_NEG_IF ||
    return -1;                                                                                                       // | || [B.1] PP_NEG    ||
  }                                                                                                                  // | || [B.1] PP_NEG_E  ||
  return 0;                                                                                                          // | || [B.1] PP_ZERO   ||
}                                                                                                                    // | || [B.1] END_PPOL  ||
/** @brief Maps signed slot index (-13..+13) to its owning plane enum or OMNI_REG_PLANE_COUNT. */                    // | || [B.1] DOC_PIND  ||
OMNI_NODISCARD static inline uint8_t omni_reg_plane_for_index(int8_t index) OMNI_NOEXCEPT {                          // | || [B.1] FN_PIND   ||
  if (index == 0) { return (uint8_t)OMNI_PLANE_CENTER_EQUILIBRIUM; }                                                 // | || [B.1] PI_ZERO   ||
  if (index >= 1 && index <= OMNI_REG_ADDR_MAX) { return (uint8_t)OMNI_PLANE_EXEC_POSITIVE; }                        // | || [B.1] PI_EXEC   ||
  if (index <= -1 && index >= -8) { return (uint8_t)OMNI_PLANE_CSR_NEGATIVE; }                                       // | || [B.1] PI_CSR    ||
  if (index <= -9 && index >= OMNI_REG_ADDR_MIN) { return (uint8_t)OMNI_PLANE_EXT_RESERVED; }                        // | || [B.1] PI_EXT    ||
  return (uint8_t)OMNI_REG_PLANE_COUNT;                                                                              // | || [B.1] PI_BAD    ||
}                                                                                                                    // | || [B.1] END_PIND  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: <Triangle> Tribble Negation, Fixed Span Compare & Plane ID Bytes Parser | Z=0 COGS ]-------------------+ || [B.2] TRIB_BYTES||
/** @brief Flips a 3-trit balanced tribble ('+' <-> '-', '0' -> '0') into NUL-terminated out[4]. */                  // | || [B.2] DOC_TNEG  ||
static inline void omni_tribble_negate(const char tri[3], char out[4]) OMNI_NOEXCEPT {                               // | || [B.2] FN_TNEG   ||
  size_t i = 0U;                                                                                                     // | || [B.2] TN_I      ||
  if (tri == OMNI_NULL || out == OMNI_NULL) { return; }                                                              // | || [B.2] TN_NULL   ||
  for (i = 0U; i < 3U; ++i) {                                                                                        // | || [B.2] TN_LOOP   ||
    if (tri[i] == '+') { out[i] = '-'; }                                                                             // | || [B.2] TN_PLUS   ||
    else if (tri[i] == '-') { out[i] = '+'; }                                                                        // | || [B.2] TN_MINUS  ||
    else { out[i] = '0'; }                                                                                           // | || [B.2] TN_ZERO   ||
  }                                                                                                                  // | || [B.2] TN_ENDLP  ||
  out[3] = '\0';                                                                                                     // | || [B.2] TN_NUL    ||
}                                                                                                                    // | || [B.2] END_TNEG  ||
/** @brief Compares two fixed char spans of length n without libc memcmp. */                                         // | || [B.2] DOC_BEQ   ||
OMNI_NODISCARD static inline bool omni_reg_bytes_eq(                                                                 // | || [B.2] FN_BEQ    ||
    const char *a,                                                                                                   // | || [B.2] BEQ_A     ||
    const char *b,                                                                                                   // | || [B.2] BEQ_B     ||
    size_t n) OMNI_NOEXCEPT {                                                                                        // | || [B.2] BEQ_N     ||
  size_t i = 0U;                                                                                                     // | || [B.2] BEQ_I     ||
  if (a == OMNI_NULL || b == OMNI_NULL) { return false; }                                                            // | || [B.2] BEQ_NULL  ||
  for (i = 0U; i < n; ++i) {                                                                                         // | || [B.2] BEQ_LOOP  ||
    if (a[i] != b[i]) { return false; }                                                                              // | || [B.2] BEQ_DIFF  ||
  }                                                                                                                  // | || [B.2] BEQ_ENDLP ||
  return true;                                                                                                       // | || [B.2] BEQ_RET1  ||
}                                                                                                                    // | || [B.2] END_BEQ   ||
/** @brief Parses trimmed raw ASCII byte span into omnicode_reg_plane enum without scan/ headers. */                 // | || [B.2] DOC_PID   ||
OMNI_NODISCARD static inline bool omni_parse_plane_id_bytes(                                                         // | || [B.2] FN_PID    ||
    const char *ptr,                                                                                                 // | || [B.2] PID_PTR   ||
    size_t len,                                                                                                      // | || [B.2] PID_LEN   ||
    uint8_t *out) OMNI_NOEXCEPT {                                                                                    // | || [B.2] PID_OUT   ||
  size_t start = 0U;                                                                                                 // | || [B.2] PID_ST    ||
  size_t end = len;                                                                                                  // | || [B.2] PID_ED    ||
  size_t trimmed = 0U;                                                                                               // | || [B.2] PID_TRM   ||
  const char *s = OMNI_NULL;                                                                                         // | || [B.2] PID_S     ||
  if (ptr == OMNI_NULL || out == OMNI_NULL) { return false; }                                                        // | || [B.2] PID_NULL  ||
  while (start < end && (ptr[start] == ' ' || ptr[start] == '\t' ||                                                  // | || [B.2] PID_L1    ||
                         ptr[start] == '\r' || ptr[start] == '\n')) {                                                // | || [B.2] PID_LTRIM ||
    start += 1U;                                                                                                     // | || [B.2] PID_LINC  ||
  }                                                                                                                  // | || [B.2] PID_ELTRM ||
  while (end > start && (ptr[end - 1U] == ' ' || ptr[end - 1U] == '\t' || ptr[end - 1U] == '\r' ||                   // | || [B.2] PID_RTRM1 ||
                         ptr[end - 1U] == '\n')) {                                                                   // | || [B.2] PID_RTRM2 ||
    end -= 1U;                                                                                                       // | || [B.2] PID_RDEC  ||
  }                                                                                                                  // | || [B.2] PID_ERTRM ||
  trimmed = end - start;                                                                                             // | || [B.2] PID_SLEN  ||
  s = ptr + start;                                                                                                   // | || [B.2] PID_SPTR  ||
  if (trimmed == 18U && omni_reg_bytes_eq(s, "center_equilibrium", 18U)) {                                           // | || [B.2] PID_C     ||
    *out = (uint8_t)OMNI_PLANE_CENTER_EQUILIBRIUM;                                                                   // | || [B.2] PID_SETC  ||
    return true;                                                                                                     // | || [B.2] PID_RETC  ||
  }                                                                                                                  // | || [B.2] PID_ENDC  ||
  if (trimmed == 13U && omni_reg_bytes_eq(s, "exec_positive", 13U)) {                                                // | || [B.2] PID_E     ||
    *out = (uint8_t)OMNI_PLANE_EXEC_POSITIVE;                                                                        // | || [B.2] PID_SETE  ||
    return true;                                                                                                     // | || [B.2] PID_RETE  ||
  }                                                                                                                  // | || [B.2] PID_ENDE  ||
  if (trimmed == 12U && omni_reg_bytes_eq(s, "csr_negative", 12U)) {                                                 // | || [B.2] PID_S     ||
    *out = (uint8_t)OMNI_PLANE_CSR_NEGATIVE;                                                                         // | || [B.2] PID_SETS  ||
    return true;                                                                                                     // | || [B.2] PID_RETS  ||
  }                                                                                                                  // | || [B.2] PID_ENDS  ||
  if (trimmed == 12U && omni_reg_bytes_eq(s, "ext_reserved", 12U)) {                                                 // | || [B.2] PID_X     ||
    *out = (uint8_t)OMNI_PLANE_EXT_RESERVED;                                                                         // | || [B.2] PID_SETX  ||
    return true;                                                                                                     // | || [B.2] PID_RETX  ||
  }                                                                                                                  // | || [B.2] PID_ENDX  ||
  return false;                                                                                                      // | || [B.2] PID_BAD   ||
}                                                                                                                    // | || [B.2] END_PID   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] END_BODY    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ WHY: Dual-Audience Body WHY & @body_contract Handshake | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Turns pocket names and +/-13 signs into verified byte slots without file parser code.  : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero-heap, scan-free Floor 3 Leaf 0 geometry & plane decoder cleanly.   : || [Z:-1] ENGINE   ||
// ||   : @body_contract archetype=operational|subsystems=2|zero_heap=true|omni_null=true|no_leak=true                  : || [Z:-1] CONTRACT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [A.0..A.4] Register Types Pins, Self-Audit & Triad             | OUTER HULL       || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] Triad Gate | [A.4] Contract            || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & AUDIT HANDSHAKE (AUDIT --> CLOSING) | Z=0 BENCH ]-------------------------------------------+ || [A.0] INDEX     ||
// || | - [A.1] [VERIFY] Static Tribble3 Parity : Locks 27 slots == 3^3, -13..+13 bounds & 13+8+5+1 sum.                | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Leaf 0 Self-Audit    : Proves offsets, plane maps, tribble flip & plane_id_bytes parser.     | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Catch/Throw/Tripwire : OMNI_TRIPWIRE + omni_reg_types_triad_gate (-13..+13 bounds gate).     | || [A.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Compile-Time Tribble3 Symmetry & Slot Sum Pins | Z=0 PINS ]-----------------------------------+ || [A.1] PINS      ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_27_A  ||
    OMNI_REG_SLOTS_TOTAL == OMNI_TRIBBLE3_STATES,                                                                    // | || [A.1] PIN_27_B  ||
    reg_types_slots_match_tribble3,                                                                                  // | || [A.1] PIN_27_U  ||
    "Register slots must equal Floor 2C Tribble3 3^3 = 27 states");                                                  // | || [A.1] PIN_27_C  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_MM_A  ||
    (OMNI_REG_ADDR_MIN == OMNI_TRIBBLE3_SIGNED_MIN) &&                                                               // | || [A.1] PIN_MM_B  ||
        (OMNI_REG_ADDR_MAX == OMNI_TRIBBLE3_SIGNED_MAX),                                                             // | || [A.1] PIN_MM_C  ||
    reg_types_bounds_match_tribble3,                                                                                 // | || [A.1] PIN_MM_U  ||
    "Register address range must stay [-13..+13] matching Tribble3");                                                // | || [A.1] PIN_MM_D  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_SM_A  ||
    (OMNI_REG_EXEC_COUNT + OMNI_REG_CSR_COUNT + OMNI_REG_EXT_COUNT) == OMNI_REG_STORED_SLOTS &&                      // | || [A.1] PIN_SM_B  ||
        (OMNI_REG_STORED_SLOTS + 1U) == OMNI_REG_SLOTS_TOTAL,                                                        // | || [A.1] PIN_SM_C  ||
    reg_types_slot_partition_sum,                                                                                    // | || [A.1] PIN_SM_U  ||
    "Execution (13) + CSR (8) + Ext (5) + Z0 (1) must sum to 27");                                                   // | || [A.1] PIN_SM_D  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Leaf 0 Non-Destructive Runtime Self-Audit | Z=0 AUDIT ]-------------------------------------+ || [A.2] AUDIT     ||
/** @brief Audits slot/offset/plane mappings, tribble flip & plane parser. */                                        // | || [A.2] DOC_SA    ||
OMNI_NODISCARD static inline bool omni_reg_types_self_audit(void) OMNI_NOEXCEPT {                                    // | || [A.2] FN_SA     ||
  char flip[4];                                                                                                      // | || [A.2] SA_FLIP   ||
  char back[4];                                                                                                      // | || [A.2] SA_BACK   ||
  uint8_t plane = (uint8_t)OMNI_REG_PLANE_COUNT;                                                                     // | || [A.2] SA_PLN    ||
  if (omni_reg_canonical_slot(0) != 0 || omni_reg_canonical_slot(13) != 13 ||                                        // | || [A.2] SA_C1A    ||
      omni_reg_canonical_slot(-13) != 26 || omni_reg_canonical_slot(14) != -1) {                                     // | || [A.2] SA_C1B    ||
    return false;                                                                                                    // | || [A.2] SA_R1     ||
  }                                                                                                                  // | || [A.2] SA_E1     ||
  if (omni_reg_storage_offset(0) != -1 || omni_reg_storage_offset(1) != 0 ||                                         // | || [A.2] SA_C2A    ||
      omni_reg_storage_offset(-1) != 104 || omni_reg_storage_offset(-13) != 200 ||                                   // | || [A.2] SA_C2B    ||
      omni_reg_storage_offset(14) != -2) {                                                                           // | || [A.2] SA_C2C    ||
    return false;                                                                                                    // | || [A.2] SA_R2     ||
  }                                                                                                                  // | || [A.2] SA_E2     ||
  if (omni_reg_plane_for_index(-1) != (uint8_t)OMNI_PLANE_CSR_NEGATIVE ||                                            // | || [A.2] SA_C3A    ||
      omni_reg_plane_polarity((uint8_t)OMNI_PLANE_CSR_NEGATIVE) != -1 ||                                             // | || [A.2] SA_C3B    ||
      omni_reg_plane_for_index(14) != (uint8_t)OMNI_REG_PLANE_COUNT) {                                               // | || [A.2] SA_C3C    ||
    return false;                                                                                                    // | || [A.2] SA_R3     ||
  }                                                                                                                  // | || [A.2] SA_E3     ||
  omni_tribble_negate("0+-", flip);                                                                                  // | || [A.2] SA_NEG1   ||
  omni_tribble_negate(flip, back);                                                                                   // | || [A.2] SA_NEG2   ||
  if (!omni_reg_bytes_eq(flip, "0-+", 3U) || !omni_reg_bytes_eq(back, "0+-", 3U)) { return false; }                  // | || [A.2] SA_R4     ||
  if (!omni_parse_plane_id_bytes("  exec_positive ", 16U, &plane) ||                                                 // | || [A.2] SA_C5A    ||
      plane != (uint8_t)OMNI_PLANE_EXEC_POSITIVE ||                                                                  // | || [A.2] SA_C5B    ||
      omni_parse_plane_id_bytes("bad_plane", 9U, &plane) ||                                                          // | || [A.2] SA_C5C    ||
      omni_parse_plane_id_bytes(OMNI_NULL, 0U, &plane)) {                                                            // | || [A.2] SA_C5D    ||
    return false;                                                                                                    // | || [A.2] SA_R5     ||
  }                                                                                                                  // | || [A.2] SA_E5     ||
  return true;                                                                                                       // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Leaf 0 Register Index Catch / Throw / Tripwire Gate | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// ||   + - [ Signal Triad & DAR Cell (+1/0/-1/NULL) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] TRIAD    ||
// ||   : Catch: slot!=Z0 (+1) | Await: slot==Z0 (0) | Throw: OOB index (-1) | Tripwire: Rev5/27-slot self_audit (-2)   : || [A.3] SIGNALS   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_REGISTERS_INTERFACE_REV == OMNI_U_CONST(5)) &&                                                             // | || [A.3] WIRE_2    ||
        (OMNI_REG_SLOTS_TOTAL == OMNI_U_CONST(27)),                                                                  // | || [A.3] WIRE_3    ||
    reg_types_rev5_wire,                                                                                             // | || [A.3] WIRE_4    ||
    "Tripwire: Floor 3 registers/types.h must lock Rev 5 and 27 tribble slots"                                       // | || [A.3] WIRE_5    ||
);                                                                                                                   // | || [A.3] WIRE_E    ||
/** @brief Gate candidate slot (-13..+13): +1 stored, 0 Z0, -1 OOB, -2 halt. */                                      // | || [A.3] DOC_TG    ||
OMNI_NODISCARD static inline int omni_reg_types_triad_gate(int8_t index) OMNI_NOEXCEPT {                             // | || [A.3] FN_TG     ||
  OMNI_TRIPWIRE_GATE(omni_reg_types_self_audit(), -2);                                                               // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(index < OMNI_REG_ADDR_MIN || index > OMNI_REG_ADDR_MAX, -1);                                         // | || [A.3] TG_THROW  ||
  return OMNI_CATCH_OR(index != OMNI_REG_ZERO_SINK_INDEX, 1, 0);                                                     // | || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] END_TG    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] Dual WHY & @audit_contract Handshake | Z=0 EMERGENCE ]----------------------------------------+ || [A.4] EMERGE    ||
// ||   : For Everyday Builders: Verifies 27 register names and pocket bounds match before storage wakes up.            : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Locks 4 compile pins (3 asserts + 1 wire) & Leaf 0 self-audit cleanly.  : || [A.4] ENGINE    ||
// ||   : @audit_contract archetype=c_header_abi|verify=static_asserts|validate=self_audit|static_asserts=4             : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                              : || [A.4] CONTRACT2 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & T4 WEB ECHO | AUDIT --> CLOSING | Register Types Close | [Z:+1] CLS   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Closing Index | [C.1] [OMIT] | [C.2] Seal & T4 | [C.3] Polyglot | [C.4] WHY | [C.5] 3rd Key    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.5) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] [EXEC] [OMITTED] Pure Atomic Leaf  : Exports bounds, enums & stateless slot helpers only (no main()).   | || [C.0] ITEM_1    ||
// || | - [C.2] Header Seal & Quad-State T4 Switch : OMNI_REG_TYPES_HEADER_ID & +1/0/-1/NULL switch states.             | || [C.0] ITEM_2    ||
// || | - [C.3] Polyglot Extern-C & ASM Guard Pop  : Closes O.2 !__ASSEMBLER__ & extern "C" cleanly ahead of bank.h.    | || [C.0] ITEM_3    ||
// || | - [C.4] Dual WHY & @closing_contract       : Readable sign-off & zero Block 1..4 leakage.                       | || [C.0] ITEM_4    ||
// || | - [C.5] Outward 3rd Key & EOF Guard Close  : Closes OMNICODE_TRACK0_BEDROCK_REGISTERS_TYPES_H cleanly.          | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: [EXEC] [OMITTED] Pure Atomic Floor 3 Leaf 0 | Z=0 EXEC ]-----------------------------------------------+ || [C.1] OMITTED   ||
// || | NOTE (Drivers & Pure Headers): Pure Floor 3 Leaf 0 omits runtime entrypoints & passes cleanly to reg bank.h.    | || [C.1] FORM_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: Header Identity Seal, Quad-State T4 Switch & Batons | Z=0 PORT ]---------------------------------------+ || [C.2] PORT      ||
/** @brief Canonical Track 0 Floor 3 Leaf 0 identity seal matching Block 1 @id. */                                   // | || [C.2] DOC_ID    ||
#define OMNI_REG_TYPES_HEADER_ID "omnicode.track0.bedrock.registers.types.h"                                         // | || [C.2] SEAL_ID   ||
// || | - proceed  : +1:PROCEED   ( Verified 27 tribble slots, -13..+13 geometry, enums & plane byte parser cleanly )   | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Center zero-sink Z0 (000) resting neutrally while awaiting backed slot allocation ) | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Out-of-range index (<-13 / >13) or unknown plane string rejected without fault )    | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Static Tribble3 parity assertion or Rev 5 pin drift locks Floor 3 ABI cleanly )     | || [C.2] POS_4     ||
// || | - batons   : registers/{bank,table,registers}.h | readers/ | registers/types.rs | C/ASM probes                  | || [C.2] CONSUMERS ||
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
// ||   + - [ C.4: Dual-Audience Closing WHY & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - --+ || [C.4] WHY_SEAL  ||
// ||   : For Everyday Builders: Confirms 27 pocket bounds & rules agree with Floor 2C before memory structs wake up.   : || [C.4] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Closes extern "C" + !__ASSEMBLER__ cleanly ahead of bank.h & table.h.    : || [C.4] ENGINE    ||
// ||   : @closing_contract archetype=c_header|seal_macro=true|guard_close=true|extern_c_close=true                     : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                  : || [C.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.5: OUTWARD 3RD KEY WITNESS (FROM M.7 KJV+WEB) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - -+ || [C.5] THIRD_KEY ||
// ||   : @scripture_third_key Numbers 33:21 (open:WEB) [C19.165[+--0-]]                                                : || [C.5] THIRD_REF ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_REGISTERS_TYPES_H */
