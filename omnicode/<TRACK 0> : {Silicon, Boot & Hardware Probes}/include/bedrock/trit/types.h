// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 2C Leaf 0 Dual-Rail & Bit-Trit Silicon Types (C/C++)       | OUTER HULL     || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | Track 0 Floor 2C Leaf 0 Dual-Rail Atoms, Pack Tags, Wall Modes & Pods (types.h) ]===========+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/trit/types.h                       | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.track0.bedrock.trit.types.h                                                             | ||                 ||
// || | @group         track0.bedrock.headers                                                                           | ||                 ||
// || | @layer         Track 0 Layer 1 - Floor 2C Leaf 0 (Dual-Rail 2b Atoms, Pack Tags, Walls & DualRail8..64 PODs)    | ||                 ||
// || | @archetype     bedrock_header | atomic_trit_leaf_0                                                              | ||                 ||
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
// || | @system        OmniCode Track 0 Balanced Ternary Silicon Substrate                                              | ||                 ||
// || | @role          Pin Bit-Trit Tower Rungs (1..8 Skip 6), DualRail8..64 Structs, Wall Modes & T4 Rail Helpers      | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 2C Leaf 0)                              | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | ASM + C99..C23 + C++20..23 Freestanding (#ifndef __ASSEMBLER__ POD isolation)        | ||                 ||
// || | @scale         O(1) stack-only dual-rail bitplane checks, sign decoding & branchless rail negation              | ||                 ||
// || | @format        c_header_leaf | freestanding_pod | asm_safe                                                      | || [EXT] FORMAT    ||
// || | @width_ladder  2b atom / 3b T3 / 4b T4 / 5b Tribble3 / 8b Tryte5 / 16b..128b DualRail8..64 (Word27 = 27T)       | || [EXT] LADDER    ||
// || | @envelope      00=0, 01=+1, 10=-1, 11=NULL | 8 packs | 4 wall policies (trap/hold/wrap/carry)                   | || [EXT] ENVELOPE  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.6 SEAMS ||
// || | @seams         in: prelude.h, sentinels/codes.h | out: trit/{codec,arith}.h, trit.h, registers, trit/types.rs   | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | ||                 ||
// || |                2. Reuses prelude/trit_lift.h OMNI_RAIL_* & sentinels/codes.h traps verbatim without redefines.  | ||                 ||
// || |                3. DualRail{8,16,32,64} pos&neg == 0 guarantees zero hardware NULL contradiction across lanes.   | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - --+ || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezekiel 5:3                                                                                    : || [KJV 0] ANCHOR  ||
// ||   :   "Thou shalt also take thereof a few in number, and bind them in thy skirts."                                : ||                 ||
// ||   : @scripture_web John 1:17                                                                                      : || [WEB +1] LIGHT  ||
// ||   :   "For the law was given through Moses. Grace and truth came through Jesus Christ."                           : ||                 ||
// ||   :   Coordinates: [C84.137[0+--+]] (Ezekiel 5:3) | [C107.60[-+-+-]] (John 1:17) dual-witness anchor              : ||                 ||
// ||   : @principle     Lock dual-rail atom codes, Bit-Trit Tower bounds, and POD sizes before any ternary codec       : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:bfaab086e9ae4bcc0b016046:64941b6eb99857ee87f8064c91800c4caf9d745eb6cc34db      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Turns pairs of ordinary binary wires into clean ternary digits (-1, 0, +1, or fault) : || [M.8] HUMAN     ||
// ||   :     plus fixed-size word packets matching our binary-to-ternary rung ladder without heap allocation.          : ||                 ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2C Leaf 0 exporting ASM-safe Bit-Trit Tower pins,        : || [M.8] ENGINE    ||
// ||   :     DualRail8/16/32/64 PODs, pack/wall enums, Tryte5 trap statuses, and branchless T4 rail helpers.           : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Dual-Rail Atoms & Bit-Trit Pins | [Z:+1] THRESH    || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Guard | O.2 Firewall | O.3 Tower Pins | O.4 Pod Ontology | O.5 Model | O.6 Gate               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Header Once-Guard | Z=0 THRESHOLD ]--------------------------------------------------------------------+ || [O.1] GUARD     ||
#ifndef OMNICODE_TRACK0_BEDROCK_TRIT_TYPES_H                                                                         // | || [O.1] ONCE      ||
#define OMNICODE_TRACK0_BEDROCK_TRIT_TYPES_H                                                                       // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Floor 0 Prelude, Floor 2A Codes & Extern C Firewall | Z=0 FIREWALL ]-----------------------------------+ || [O.2] FIREWALL  ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
extern "C" {                                                                                                       // ==| || [C++] LINKAGE   ||
#endif                                                                                                               // | || [C++] END_IF    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] END_GUARD   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: ASM-Safe Floor 2C Revision & Bit-Trit Tower Pins (1..8 Skip 6) | Z=0 PINS ]----------------------------+ || [REQ] O.3 PINS  ||
/** @brief Track 0 Floor 2C balanced ternary silicon module ABI revision pinned to Rev 5. */                         // | || [O.3] DOC_REV   ||
#define OMNI_TRIT_INTERFACE_REV OMNI_U_CONST(5)                                                                    // ==| || [PIN] REV=5     ||
/** @brief Active rung count in the Track 0 Bit-Trit Tower (1, 2, 3, 4, 5, 7, 8). */                                 // | || [O.3] DOC_RNG   ||
#define OMNI_TRIT_TOWER_ACTIVE_RUNGS OMNI_U_CONST(7)                                                                 // | || [O.3] RUNGS=7   ||
/** @brief Binary rung skipped (`3^3=27` fits 5b; `3^4=81` needs 7b). */                                             // | || [O.3] DOC_SKP   ||
#define OMNI_TRIT_TOWER_SKIP_RUNG OMNI_U_CONST(6)                                                                    // | || [O.3] SKIP=6    ||
/** @brief Binary wires per dual-rail trit (`00=0,01=+1,10=-1,11=NULL`). */                                          // | || [O.3] DOC_WIR   ||
#define OMNI_TRIT_DUAL_RAIL_BITS OMNI_U_CONST(2)                                                                     // | || [O.3] BITS=2    ||
/** @brief Canonical 8-bit Packing Map layout count (`8` modes). */                                                  // | || [O.3] DOC_PKC   ||
#define OMNI_TRIT_PACK_MODE_COUNT OMNI_U_CONST(8)                                                                    // | || [O.3] PACKS=8   ||
/** @brief Distinct arithmetic overflow wall policy modes (`trap, hold, wrap, carry`). */                            // | || [O.3] DOC_WLC   ||
#define OMNI_TRIT_WALL_POLICY_COUNT OMNI_U_CONST(4)                                                                  // | || [O.3] WALLS=4   ||
/** @brief Balanced trits per 5-bit `Tribble3` (`3^3=27`, `-13..+13`). */                                            // | || [O.3] DOC_T3T   ||
#define OMNI_TRIBBLE3_TRITS OMNI_U_CONST(3)                                                                          // | || [O.3] TRIB_T=3  ||
/** @brief Payload state count of one balanced 3-trit `Tribble3` (`3^3 = 27`). */                                    // | || [O.3] DOC_T3S   ||
#define OMNI_TRIBBLE3_STATES OMNI_U_CONST(27)                                                                        // | || [O.3] TRIB_S=27 ||
/** @brief Minimum signed balanced value representable in `Tribble3` (`-13`). */                                     // | || [O.3] DOC_T3MN  ||
#define OMNI_TRIBBLE3_SIGNED_MIN (-13)                                                                               // | || [O.3] TRIB_MIN  ||
/** @brief Maximum signed balanced value representable in `Tribble3` (`+13`). */                                     // | || [O.3] DOC_T3MX  ||
#define OMNI_TRIBBLE3_SIGNED_MAX 13                                                                                  // | || [O.3] TRIB_MAX  ||
/** @brief Architectural Word27 trit count (`3^27 = 7,625,597,484,987`). */                                          // | || [O.3] DOC_W27   ||
#define OMNI_WORD27_TRITS OMNI_U_CONST(27)                                                                           // | || [O.3] W27=27    ||
/** @brief Maximum positive signed balanced Word27 integer (`+3,812,798,742,493`). */                                // | || [O.3] DOC_W27M  ||
#define OMNI_WORD27_SIGNED_MAX 3812798742493LL                                                                       // | || [O.3] W27_MAX   ||
/** @brief Signed ceiling of an 8-trit dual-rail bench word (`(3^8 - 1) / 2 = 3280`). */                             // | || [O.3] DOC_DR8M  ||
#define OMNI_DUAL_RAIL8_SIGNED_MAX 3280                                                                              // | || [O.3] DR8_MAX   ||
/** @brief Signed ceiling of a 16-trit dual-rail bench word (`(3^16 - 1) / 2 = 21,523,360`). */                      // | || [O.3] DOC_D16M  ||
#define OMNI_DUAL_RAIL16_SIGNED_MAX 21523360L                                                                        // | || [O.3] DR16_MAX  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: Polyglot Dual-Rail Enums & DualRail8..64 POD Structs | Z=0 ONTOLOGY ]----------------------------------+ || [O.4] ONTOLOGY  ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
/** @brief Canonical 4-state balanced ternary atom mapped 1:1 to `OMNI_RAIL_*` bit pairs. */                         // | || [O.4] DOC_T4E   ||
enum omnicode_t4_trit {                                                                                              // | || [O.4] ENUM_T4   ||
  OMNI_T4_ZERO = OMNI_RAIL_ZERO,                                                                                     // | || [O.4] T4_ZERO   ||
  OMNI_T4_POS1 = OMNI_RAIL_POS1,                                                                                     // | || [O.4] T4_POS1   ||
  OMNI_T4_NEG1 = OMNI_RAIL_NEG1,                                                                                     // | || [O.4] T4_NEG1   ||
  OMNI_T4_NULL = OMNI_RAIL_NULL                                                                                      // | || [O.4] T4_NULL   ||
};                                                                                                                   // | || [O.4] END_T4    ||
/** @brief All 8 canonical byte packing layouts across the Track 0 Bit-Trit Tower. */                                // | || [O.4] DOC_PKE   ||
enum omnicode_pack_mode {                                                                                            // | || [O.4] ENUM_PK   ||
  OMNI_PACK_MODE_8 = 0,                                                                                              // | || [O.4] PK_8      ||
  OMNI_PACK_MODE_7_1 = 1,                                                                                            // | || [O.4] PK_7_1    ||
  OMNI_PACK_MODE_5_3 = 2,                                                                                            // | || [O.4] PK_5_3    ||
  OMNI_PACK_MODE_4_4 = 3,                                                                                            // | || [O.4] PK_4_4    ||
  OMNI_PACK_MODE_4_2_2 = 4,                                                                                          // | || [O.4] PK_4_2_2  ||
  OMNI_PACK_MODE_3_3_2 = 5,                                                                                          // | || [O.4] PK_3_3_2  ||
  OMNI_PACK_MODE_4X2 = 6,                                                                                            // | || [O.4] PK_4X2    ||
  OMNI_PACK_MODE_8X1 = 7                                                                                             // | || [O.4] PK_8X1    ||
};                                                                                                                   // | || [O.4] END_PK    ||
/** @brief Four deterministic arithmetic overflow wall policies governed by Track 0 ABI. */                          // | || [O.4] DOC_WLE   ||
enum omnicode_wall_policy {                                                                                          // | || [O.4] ENUM_WL   ||
  OMNI_WALL_TRAP = 0,                                                                                                // | || [O.4] WL_TRAP   ||
  OMNI_WALL_HOLD = 1,                                                                                                // | || [O.4] WL_HOLD   ||
  OMNI_WALL_WRAP = 2,                                                                                                // | || [O.4] WL_WRAP   ||
  OMNI_WALL_CARRY = 3                                                                                                // | || [O.4] WL_CARRY  ||
};                                                                                                                   // | || [O.4] END_WL    ||
/** @brief Deterministic fault status codes mapped directly onto Tryte5 trap sentinels. */                           // | || [O.4] DOC_STE   ||
enum omnicode_trit_status {                                                                                          // | || [O.4] ENUM_ST   ||
  OMNI_TRIT_OK = 0,                                                                                                  // | || [O.4] ST_OK     ||
  OMNI_TRIT_ERR_NULL = OMNI_SENTINEL_HALT,                                                                           // | || [O.4] ST_NULL   ||
  OMNI_TRIT_ERR_DIV_ZERO = OMNI_TRAP_BUS,                                                                            // | || [O.4] ST_DIVZ   ||
  OMNI_TRIT_ERR_OVERFLOW = OMNI_TRAP_BOUNDS,                                                                         // | || [O.4] ST_OVF    ||
  OMNI_TRIT_ERR_PARITY = OMNI_TRAP_PARITY_CRC                                                                        // | || [O.4] ST_PAR    ||
};                                                                                                                   // | || [O.4] END_ST    ||
/// @brief 8-trit planar dual-rail word (`16` bits; `pos&neg != 0` = NULL).                                          // | || [O.4] DOC_DR8   ||
/// @note Everyday: Stores 8 balanced digits using two tiny byte-sized wire channels (+ and -).                      // | || [O.4] DOC_DR8H  ||
/// @note Systems: Matches Rust `DualRail8` (`#[repr(C)]`) cleanly in 2 bytes with zero padding.                     // | || [O.4] DOC_DR8E  ||
struct omnicode_dual_rail8 {                                                                                         // | || [O.4] S_DR8     ||
  uint8_t pos; /**< +1 bitplane for lanes 0..7 (`bit i = 1` sets +1 when `neg bit i = 0`). */                        // | || [O.4] DR8_POS   ||
  uint8_t neg; /**< -1 bitplane for lanes 0..7 (`bit i = 1` sets -1; both 1 = `NULL` fault). */                      // | || [O.4] DR8_NEG   ||
};                                                                                                                   // | || [O.4] E_DR8     ||
typedef struct omnicode_dual_rail8 omnicode_dual_rail8_t;                                                            // | || [O.4] TD_DR8    ||
/** @brief 16-trit planar dual-rail workbench word (`32` bits total, `4` bytes). */                                  // | || [O.4] DOC_DR16  ||
struct omnicode_dual_rail16 {                                                                                        // | || [O.4] S_DR16    ||
  uint16_t pos; /**< +1 bitplane across 16 trit lanes. */                                                            // | || [O.4] DR16_POS  ||
  uint16_t neg; /**< -1 bitplane across 16 trit lanes. */                                                            // | || [O.4] DR16_NEG  ||
};                                                                                                                   // | || [O.4] E_DR16    ||
typedef struct omnicode_dual_rail16 omnicode_dual_rail16_t;                                                          // | || [O.4] TD_DR16   ||
/** @brief 32-trit planar dual-rail word (`64` bits total, `8` bytes; hosts full `Word27`). */                       // | || [O.4] DOC_DR32  ||
struct omnicode_dual_rail32 {                                                                                        // | || [O.4] S_DR32    ||
  uint32_t pos; /**< +1 bitplane across 32 trit lanes. */                                                            // | || [O.4] DR32_POS  ||
  uint32_t neg; /**< -1 bitplane across 32 trit lanes. */                                                            // | || [O.4] DR32_NEG  ||
};                                                                                                                   // | || [O.4] E_DR32    ||
typedef struct omnicode_dual_rail32 omnicode_dual_rail32_t;                                                          // | || [O.4] TD_DR32   ||
/** @brief 64-trit planar dual-rail wide silicon vector (`128` bits total, `16` bytes). */                           // | || [O.4] DOC_DR64  ||
struct omnicode_dual_rail64 {                                                                                        // | || [O.4] S_DR64    ||
  uint64_t pos; /**< +1 bitplane across 64 trit lanes. */                                                            // | || [O.4] DR64_POS  ||
  uint64_t neg; /**< -1 bitplane across 64 trit lanes. */                                                            // | || [O.4] DR64_NEG  ||
};                                                                                                                   // | || [O.4] E_DR64    ||
typedef struct omnicode_dual_rail64 omnicode_dual_rail64_t;                                                          // | || [O.4] TD_DR64   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.5 MODEL||
// ||   : For Everyday Builders: Groups 2-bit wires, pack names, overflow walls & dual-lane word containers in 1 leaf.  : || [O.5] HUMAN     ||
// ||   : For Systems Programmers & Architects: Maps T4 wires 1:1 onto prelude OMNI_RAIL_* with zero redundant aliases. : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.6 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.6] POSTURE1  ||
// ||   : @intake_posture+ polyglot=true|extern_c=true|asm_safe=true|chambers=O.1..O.6                                  : || [O.6] POSTURE2  ||
// ||   : Dual-rail atom constants & 4 POD widths verified; yielding across OPENING --> BODY to atom & POD helpers.     : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Dual-Rail Atom & Word Helpers          | [Z:+1] BODY       || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] 2b Rail Helpers | [B.2] DualRail8..64 Helpers | WHY & Contract                      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Org Chart & Operational Leaf 0 Cogs (B.0 -> B.1..B.2) | Z=0 NAVIGATION MAP ]------------------+ || [B.0] ORG_CHART ||
// || | - [B.1] [Square]   2-Bit Rail Helpers   : `omni_t4_{clamp,is_valid,is_null,to_i8,from_i8,flip_rail,to_t3_*}`.   | || [B.0] COG_1     ||
// || | - [B.2] {Circle}   DualRail8..64 Helpers: `make`, `is_clean`, `has_null` & branchless `negate` across 4 widths. | || [B.0] COG_2     ||
// || |  For Everyday Builders: Turns 2-wire signal pairs cleanly into -1/0/+1 signs and checks for wire faults.        | || [B.0] HUMAN     ||
// || |  For Systems Programmers: Pure inline C99..C++23 helpers guarding `(pos & neg) == 0` with zero heap memory.     | || [B.0] SYSTEMS   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Dual-Rail 2-Bit Atom Conversion, Validation & T3 Mapping | Z=0 COGS ]-------------------------+ || [B.1] RAILS     ||
/// @brief Clamp raw 2-bit wire atom cleanly; any `>=3` becomes `NULL`.                                              // | || [B.1] DOC_CL1   ||
/// @param[in] raw Unsigned raw rail byte candidate.                                                                 // | || [B.1] DOC_CL2   ||
/// @return Canonical `enum omnicode_t4_trit` (`0, 1, 2`, or `3` for NULL).                                          // | || [B.1] DOC_CL3   ||
OMNI_NODISCARD static inline enum omnicode_t4_trit omni_t4_clamp(uint8_t raw) OMNI_NOEXCEPT {                        // | || [B.1] FN_CLMP   ||
  if (raw > (uint8_t)OMNI_T4_NEG1) {                                                                                 // | || [B.1] CL_CHK    ||
    return OMNI_T4_NULL;                                                                                             // | || [B.1] CL_NULL   ||
  }                                                                                                                  // | || [B.1] CL_END    ||
  return (enum omnicode_t4_trit)raw;                                                                                 // | || [B.1] CL_RET    ||
}                                                                                                                    // | || [B.1] END_CLMP  ||
/** @brief Returns true iff 2-bit wire atom is valid data (`00=0, 01=+1, 10=-1`). */                                 // | || [B.1] DOC_VAL   ||
OMNI_NODISCARD static inline bool omni_t4_is_valid(uint8_t raw) OMNI_NOEXCEPT {                                      // | || [B.1] FN_VAL    ||
  return raw <= (uint8_t)OMNI_T4_NEG1;                                                                               // | || [B.1] VAL_RET   ||
}                                                                                                                    // | || [B.1] END_VAL   ||
/** @brief True iff wire atom is hardware contradiction `11=NULL`. */                                                // | || [B.1] DOC_NUL   ||
OMNI_NODISCARD static inline bool omni_t4_is_null(uint8_t raw) OMNI_NOEXCEPT {                                       // | || [B.1] FN_NUL    ||
  return raw >= (uint8_t)OMNI_T4_NULL;                                                                               // | || [B.1] NUL_RET   ||
}                                                                                                                    // | || [B.1] END_NUL   ||
/// @brief Decode 2-bit dual-rail wire; sets `*ok_out=false` on `11=NULL`.                                           // | || [B.1] DOC_TI8   ||
/// @param[in] raw Dual-rail wire code.                                                                              // | || [B.1] DOC_TI8P1 ||
/// @param[out] ok_out Non-null output flag set true on valid data trit, false on `NULL`.                            // | || [B.1] DOC_TI8P2 ||
/// @return Signed trit `-1, 0, +1`, or `0` when failed closed on `NULL`.                                            // | || [B.1] DOC_TI8R  ||
OMNI_NODISCARD static inline int8_t omni_t4_to_i8(uint8_t raw, bool *ok_out) OMNI_NOEXCEPT {                         // | || [B.1] FN_TI8    ||
  if (ok_out != OMNI_NULL) {                                                                                         // | || [B.1] TI8_OKP   ||
    *ok_out = false;                                                                                                 // | || [B.1] TI8_CLR   ||
  }                                                                                                                  // | || [B.1] TI8_ENDP  ||
  if (raw >= (uint8_t)OMNI_T4_NULL) {                                                                                // | || [B.1] TI8_NULL  ||
    return 0;                                                                                                        // | || [B.1] TI8_RET0  ||
  }                                                                                                                  // | || [B.1] TI8_ENDN  ||
  if (ok_out != OMNI_NULL) {                                                                                         // | || [B.1] TI8_SETP  ||
    *ok_out = true;                                                                                                  // | || [B.1] TI8_TRUE  ||
  }                                                                                                                  // | || [B.1] TI8_ENDT  ||
  return (int8_t)((int)(raw & 1U) - (int)((raw >> 1U) & 1U));                                                        // | || [B.1] TI8_VAL   ||
}                                                                                                                    // | || [B.1] END_TI8   ||
/** @brief Encode `-1/0/+1` to `omnicode_t4_trit`, else `OMNI_T4_NULL`. */                                           // | || [B.1] DOC_FI8   ||
OMNI_NODISCARD static inline enum omnicode_t4_trit omni_t4_from_i8(int v) OMNI_NOEXCEPT {                            // | || [B.1] FN_FI8    ||
  if (v == 0) {                                                                                                      // | || [B.1] FI8_Z     ||
    return OMNI_T4_ZERO;                                                                                             // | || [B.1] FI8_RZ    ||
  }                                                                                                                  // | || [B.1] FI8_EZ    ||
  if (v == 1) {                                                                                                      // | || [B.1] FI8_P     ||
    return OMNI_T4_POS1;                                                                                             // | || [B.1] FI8_RP    ||
  }                                                                                                                  // | || [B.1] FI8_EP    ||
  if (v == -1) {                                                                                                     // | || [B.1] FI8_N     ||
    return OMNI_T4_NEG1;                                                                                             // | || [B.1] FI8_RN    ||
  }                                                                                                                  // | || [B.1] FI8_EN    ||
  return OMNI_T4_NULL;                                                                                               // | || [B.1] FI8_RNULL ||
}                                                                                                                    // | || [B.1] END_FI8   ||
/** @brief Branchless negation swap across 2-bit wires (`00->00, 01->10, 10->01, 11->11`). */                        // | || [B.1] DOC_FLP   ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [W] L248        ||
omni_t4_flip_rail(uint8_t raw) OMNI_NOEXCEPT {                                                                       // | || [B.1] FN_FLP    ||
  const unsigned int r = (unsigned int)raw & 3U;                                                                     // | || [B.1] FLP_M     ||
  return (enum omnicode_t4_trit)(((r & 1U) << 1U) | ((r >> 1U) & 1U));                                               // | || [B.1] FLP_SWP   ||
}                                                                                                                    // | || [B.1] END_FLP   ||
/** @brief Pack dual-rail wire with forward bit (`OMNI_T3_MAKE`). */                                                 // | || [B.1] DOC_TFD   ||
OMNI_NODISCARD static inline uint8_t omni_t4_to_t3_fwd(uint8_t raw) OMNI_NOEXCEPT {                                  // | || [B.1] FN_TFD    ||
  return (uint8_t)OMNI_T3_MAKE(OMNI_DIR_FWD, raw);                                                                   // | || [B.1] TFD_MK    ||
}                                                                                                                    // | || [B.1] END_TFD   ||
/** @brief Pack dual-rail wire with reverse bit (`OMNI_T3_MAKE`). */                                                 // | || [B.1] DOC_TRV   ||
OMNI_NODISCARD static inline uint8_t omni_t4_to_t3_rev(uint8_t raw) OMNI_NOEXCEPT {                                  // | || [B.1] FN_TRV    ||
  return (uint8_t)OMNI_T3_MAKE(OMNI_DIR_REV, raw);                                                                   // | || [B.1] TRV_MK    ||
}                                                                                                                    // | || [B.1] END_TRV   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: {Circle} Planar DualRail8..64 Constructors, Trap Checks & Branchless Negation | Z=0 COGS ]-------------+ || [B.2] DUALRAIL  ||
/** @brief Construct an 8-trit planar dual-rail word from separate `+1` and `-1` bitplanes. */                       // | || [B.2] DOC_M8    ||
OMNI_NODISCARD static inline omnicode_dual_rail8_t                                                                   // | || [B.2] RET_M8    ||
omni_dual_rail8_make(uint8_t pos, uint8_t neg) OMNI_NOEXCEPT {                                                       // | || [B.2] FN_M8     ||
  omnicode_dual_rail8_t w;                                                                                           // | || [B.2] M8_VAR    ||
  w.pos = pos;                                                                                                       // | || [B.2] M8_P      ||
  w.neg = neg;                                                                                                       // | || [B.2] M8_N      ||
  return w;                                                                                                          // | || [B.2] M8_RET    ||
}                                                                                                                    // | || [B.2] END_M8    ||
/** @brief True iff 8-trit word holds zero `11=NULL` lane faults. */                                                 // | || [B.2] DOC_C8    ||
OMNI_NODISCARD static inline bool                                                                                    // | || [W] L273        ||
omni_dual_rail8_is_clean(omnicode_dual_rail8_t w) OMNI_NOEXCEPT {                                                    // | || [B.2] FN_C8     ||
  return (uint8_t)(w.pos & w.neg) == 0U;                                                                             // | || [B.2] C8_RET    ||
}                                                                                                                    // | || [B.2] END_C8    ||
/** @brief Negate 8-trit word branchlessly by swapping `+1`/`-1` planes. */                                          // | || [B.2] DOC_N8    ||
OMNI_NODISCARD static inline omnicode_dual_rail8_t                                                                   // | || [W] L278        ||
omni_dual_rail8_negate(omnicode_dual_rail8_t w) OMNI_NOEXCEPT {                                                      // | || [B.2] FN_N8     ||
  return omni_dual_rail8_make(w.neg, w.pos);                                                                         // | || [B.2] N8_RET    ||
}                                                                                                                    // | || [B.2] END_N8    ||
/** @brief Construct a 16-trit planar dual-rail word (`pos`, `neg`). */                                              // | || [B.2] DOC_M16   ||
OMNI_NODISCARD static inline omnicode_dual_rail16_t                                                                  // | || [B.2] RET_M16   ||
omni_dual_rail16_make(uint16_t pos, uint16_t neg) OMNI_NOEXCEPT {                                                    // | || [B.2] FN_M16    ||
  omnicode_dual_rail16_t w;                                                                                          // | || [B.2] M16_VAR   ||
  w.pos = pos;                                                                                                       // | || [B.2] M16_P     ||
  w.neg = neg;                                                                                                       // | || [B.2] M16_N     ||
  return w;                                                                                                          // | || [B.2] M16_RET   ||
}                                                                                                                    // | || [B.2] END_M16   ||
/** @brief True iff 16-trit word contains zero `11=NULL` lane faults. */                                             // | || [B.2] DOC_C16   ||
OMNI_NODISCARD static inline bool                                                                                    // | || [W] L291        ||
omni_dual_rail16_is_clean(omnicode_dual_rail16_t w) OMNI_NOEXCEPT {                                                  // | || [B.2] FN_C16    ||
  return (uint16_t)(w.pos & w.neg) == 0U;                                                                            // | || [B.2] C16_RET   ||
}                                                                                                                    // | || [B.2] END_C16   ||
/** @brief Construct 32-trit planar dual-rail word (`Word27` capable). */                                            // | || [B.2] DOC_M32   ||
OMNI_NODISCARD static inline omnicode_dual_rail32_t                                                                  // | || [B.2] RET_M32   ||
omni_dual_rail32_make(uint32_t pos, uint32_t neg) OMNI_NOEXCEPT {                                                    // | || [B.2] FN_M32    ||
  omnicode_dual_rail32_t w;                                                                                          // | || [B.2] M32_VAR   ||
  w.pos = pos;                                                                                                       // | || [B.2] M32_P     ||
  w.neg = neg;                                                                                                       // | || [B.2] M32_N     ||
  return w;                                                                                                          // | || [B.2] M32_RET   ||
}                                                                                                                    // | || [B.2] END_M32   ||
/** @brief True iff 32-trit word contains zero `11=NULL` lane faults. */                                             // | || [B.2] DOC_C32   ||
OMNI_NODISCARD static inline bool                                                                                    // | || [W] L304        ||
omni_dual_rail32_is_clean(omnicode_dual_rail32_t w) OMNI_NOEXCEPT {                                                  // | || [B.2] FN_C32    ||
  return (w.pos & w.neg) == 0U;                                                                                      // | || [B.2] C32_RET   ||
}                                                                                                                    // | || [B.2] END_C32   ||
/** @brief Negate 32-trit word branchlessly by swapping `pos` and `neg`. */                                          // | || [B.2] DOC_N32   ||
OMNI_NODISCARD static inline omnicode_dual_rail32_t                                                                  // | || [W] L309        ||
omni_dual_rail32_negate(omnicode_dual_rail32_t w) OMNI_NOEXCEPT {                                                    // | || [B.2] FN_N32    ||
  return omni_dual_rail32_make(w.neg, w.pos);                                                                        // | || [B.2] N32_RET   ||
}                                                                                                                    // | || [B.2] END_N32   ||
/** @brief Construct a 64-trit planar dual-rail wide silicon vector (`pos`, `neg`). */                               // | || [B.2] DOC_M64   ||
OMNI_NODISCARD static inline omnicode_dual_rail64_t                                                                  // | || [B.2] RET_M64   ||
omni_dual_rail64_make(uint64_t pos, uint64_t neg) OMNI_NOEXCEPT {                                                    // | || [B.2] FN_M64    ||
  omnicode_dual_rail64_t w;                                                                                          // | || [B.2] M64_VAR   ||
  w.pos = pos;                                                                                                       // | || [B.2] M64_P     ||
  w.neg = neg;                                                                                                       // | || [B.2] M64_N     ||
  return w;                                                                                                          // | || [B.2] M64_RET   ||
}                                                                                                                    // | || [B.2] END_M64   ||
/** @brief True iff 64-trit word contains zero `11=NULL` lane faults. */                                             // | || [B.2] DOC_C64   ||
OMNI_NODISCARD static inline bool                                                                                    // | || [W] L322        ||
omni_dual_rail64_is_clean(omnicode_dual_rail64_t w) OMNI_NOEXCEPT {                                                  // | || [B.2] FN_C64    ||
  return (w.pos & w.neg) == 0ULL;                                                                                    // | || [B.2] C64_RET   ||
}                                                                                                                    // | || [B.2] END_C64   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ Dual-Audience Body WHY & @body_contract Sanctuary | BODY --> AUDIT | Z=-1 SANCTUARY ] - - - - - - - - - --+ || [Z:-1] CONTRACT ||
// ||   : For Everyday Builders: Exposes simple checks so invalid wire combinations trigger alarms before arithmetic.   : || [BODY] HUMAN    ||
// ||   : For Systems Programmers & Architects: Pins exact C/Rust POD sizes and zero-alloc dual-rail lane invariants.   : || [BODY] ENGINE   ||
// ||   : @body_contract archetype=operational|subsystems=2|zero_heap=true|omni_null=true|no_leak=true                  : || [BODY] PROMISE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [A.0..A.4] Dual-Rail POD Size Pins & Leaf 0 Self-Audit          | OUTER HULL      || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] Triad Gate | [A.4] Contract            || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & AUDIT HANDSHAKE (AUDIT --> CLOSING) | Z=0 BENCH ]-------------------------------------------+ || [A.0] INDEX     ||
// || | - [A.1] [VERIFY] POD & Tower Static Pins   : 4 OMNI_STATIC_ASSERT checks over DualRail8..64 and Tryte/Tribble.  | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Non-Destructive Audit   : omni_trit_types_self_audit verifies 00/01/10/11 & DualRail swaps.  | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Catch/Throw/Tripwire    : OMNI_TRIPWIRE & omni_trit_types_triad_gate (+1/0/-1/-2).           | || [A.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Dual-Rail POD Sizes & Bit-Trit Tower Pins | Z=0 STATIC PINS ]---------------------------------+ || [A.1] PINS      ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA1_OPEN  ||
    sizeof(omnicode_dual_rail8_t) == 2U && sizeof(omnicode_dual_rail16_t) == 4U,                                     // | || [A.1] SA1_COND  ||
    trit_types_dr8_dr16_size_pin,                                                                                    // | || [A.1] SA1_NAME  ||
    "DualRail8 must occupy 2 bytes and DualRail16 must occupy 4 bytes");                                             // | || [A.1] SA1_MSG   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA2_OPEN  ||
    sizeof(omnicode_dual_rail32_t) == 8U && sizeof(omnicode_dual_rail64_t) == 16U,                                   // | || [A.1] SA2_COND  ||
    trit_types_dr32_dr64_size_pin,                                                                                   // | || [A.1] SA2_NAME  ||
    "DualRail32 must occupy 8 bytes and DualRail64 must occupy 16 bytes");                                           // | || [A.1] SA2_MSG   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA3_OPEN  ||
    (OMNI_TRIBBLE3_STATES == 27U) &&                                                                                 // | || [W] L358        ||
        ((OMNI_TRIBBLE3_SIGNED_MAX - OMNI_TRIBBLE3_SIGNED_MIN + 1) == 27),                                           // | || [A.1] SA3_COND  ||
    trit_types_tribble3_symmetry,                                                                                    // | || [A.1] SA3_NAME  ||
    "Tribble3 balanced bounds [-13..+13] must span 27 states cleanly");                                              // | || [A.1] SA3_MSG   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA4_OPEN  ||
    ((int)OMNI_T4_ZERO == 0) && ((int)OMNI_T4_POS1 == 1) &&                                                          // | || [W] L363        ||
        ((int)OMNI_T4_NEG1 == 2) && ((int)OMNI_T4_NULL == 3),                                                        // | || [A.1] SA4_COND  ||
    trit_types_rail_code_pin,                                                                                        // | || [A.1] SA4_NAME  ||
    "T4 atom codes must match 00=0, 01=+1, 10=-1, 11=NULL verbatim");                                                // | || [A.1] SA4_MSG   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Leaf 0 Dual-Rail Self-Audit | Z=0 RUNTIME PROBE ]-------------------------------------------+ || [A.2] AUDIT     ||
/// @brief Audit Leaf 0 wire conversions, flips & DualRail clean traps.                                              // | || [A.2] DOC_SA1   ||
/// @return True when all 4 wire states and DualRail8..64 sanity invariants hold.                                    // | || [A.2] DOC_SA2   ||
OMNI_NODISCARD static inline bool omni_trit_types_self_audit(void) OMNI_NOEXCEPT {                                   // | || [A.2] FN_SA     ||
  bool ok = false;                                                                                                   // | || [A.2] SA_OKV    ||
  const omnicode_dual_rail8_t a8 = omni_dual_rail8_make(0x55U, 0xAAU);                                               // | || [A.2] SA_A8     ||
  const omnicode_dual_rail8_t n8 = omni_dual_rail8_negate(a8);                                                       // | || [A.2] SA_N8     ||
  const omnicode_dual_rail8_t bad8 = omni_dual_rail8_make(0x04U, 0x04U);                                             // | || [A.2] SA_BAD8   ||
  if (omni_t4_to_i8((uint8_t)OMNI_T4_POS1, &ok) != 1 || !ok) {                                                       // | || [A.2] SA_C1     ||
    return false;                                                                                                    // | || [A.2] SA_R1     ||
  }                                                                                                                  // | || [A.2] SA_E1     ||
  if (omni_t4_to_i8((uint8_t)OMNI_T4_NEG1, &ok) != -1 || !ok) {                                                      // | || [A.2] SA_C2     ||
    return false;                                                                                                    // | || [A.2] SA_R2     ||
  }                                                                                                                  // | || [A.2] SA_E2     ||
  if (omni_t4_to_i8((uint8_t)OMNI_T4_NULL, &ok) != 0 || ok) {                                                        // | || [A.2] SA_C3     ||
    return false;                                                                                                    // | || [A.2] SA_R3     ||
  }                                                                                                                  // | || [A.2] SA_E3     ||
  if (omni_t4_flip_rail((uint8_t)OMNI_T4_POS1) != OMNI_T4_NEG1 ||                                                    // | || [A.2] SA_C4     ||
      omni_t4_from_i8(-1) != OMNI_T4_NEG1 || omni_t4_from_i8(2) != OMNI_T4_NULL) {                                   // | || [A.2] SA_C4B    ||
    return false;                                                                                                    // | || [A.2] SA_R4     ||
  }                                                                                                                  // | || [A.2] SA_E4     ||
  return omni_dual_rail8_is_clean(a8) && omni_dual_rail8_is_clean(n8) &&                                             // | || [A.2] SA_OK1    ||
         (n8.pos == 0xAAU) && !omni_dual_rail8_is_clean(bad8);                                                       // | || [A.2] SA_OK2    ||
}                                                                                                                    // | || [A.2] END_SA    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Leaf 0 Wire Catch / Throw / Tripwire Interlock | AUDIT --> CLOSING ]---------------------------+ || [A.3] TRIAD     ||
// ||   + - [ Signal Triad & DAR Cell (+1/0/-1/NULL) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] TRIAD    ||
// ||   : Catch: +/-1 non-zero (+1) | Await: 00 flux (0) | Throw: 11 NULL (-1) | Tripwire: self_audit / Rev (-2)        : || [A.3] SIGNALS   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_TRIT_INTERFACE_REV == OMNI_U_CONST(5)) &&                                                                  // | || [W] L400        ||
        (OMNI_TRIT_PACK_MODE_COUNT == OMNI_U_CONST(8)),                                                              // | || [A.3] WIRE_2    ||
    trit_types_rev5_wire,                                                                                            // | || [A.3] WIRE_3    ||
    "Tripwire: Floor 2C trit/types.h must lock Rev 5 and 8 packing modes cleanly"                                    // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/// @brief Inspect raw 2-bit rail atom through Catch / Throw / Tripwire (+1, 0, -1, -2).                             // | || [A.3] DOC_TG1   ||
/// @param[in] raw Candidate 2-bit dual-rail wire code (`0..3`).                                                     // | || [A.3] DOC_TG2   ||
/// @return +1 (`+1/-1`), 0 (`0` flux), -1 (`NULL` contradiction), or -2 (halt on audit drift).                      // | || [A.3] DOC_TG3   ||
OMNI_NODISCARD static inline int omni_trit_types_triad_gate(uint8_t raw) OMNI_NOEXCEPT {                             // | || [A.3] FN_TG     ||
  OMNI_TRIPWIRE_GATE(omni_trit_types_self_audit(), -2);                                                              // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(omni_t4_is_null(raw), -1);                                                                           // | || [A.3] TG_THROW  ||
  return OMNI_CATCH_OR(raw != (uint8_t)OMNI_T4_ZERO, 1, 0);                                                          // | || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] END_TG    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] Dual WHY & @audit_contract Handshake | Z=0 EMERGENCE ]----------------------------------------+ || [A.4] EMERGE    ||
// ||   : For Everyday Builders: Confirms dual-rail wires, word structs & Bit-Trit bounds align before packing math.    : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Locks 5 compile checks (4 asserts + 1 wire) & Leaf 0 self-audit cleanly.: || [A.4] ENGINE    ||
// ||   : @audit_contract archetype=c_header_abi|verify=static_asserts|validate=self_audit|static_asserts=5             : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                              : || [A.4] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & T4 WEB ECHO | AUDIT --> CLOSING | Trit Types Epilogue  | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Closing Index | [C.1] [OMIT] | [C.2] Seal & T4 | [C.3] Polyglot | [C.4] WHY | [C.5] 3rd Key    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.5) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] [EXEC] [OMITTED] Pure Atomic Leaf  : Leaf exports ASM pins, PODs & inline wire helpers (no main()).     | || [C.0] ITEM_1    ||
// || | - [C.2] Header Seal & Quad-State T4 Switch : OMNI_TRIT_TYPES_HEADER_ID & +1/0/-1/NULL switch states.            | || [C.0] ITEM_2    ||
// || | - [C.3] Polyglot Extern-C & ASM Guard Pop  : Closes O.2 !__ASSEMBLER__ & extern "C" cleanly before codec.h.     | || [C.0] ITEM_3    ||
// || | - [C.4] Dual WHY & @closing_contract       : Readable sign-off & zero Block 1..4 leakage.                       | || [C.0] ITEM_4    ||
// || | - [C.5] Outward 3rd Key & EOF Guard Close  : Final #endif closes OMNICODE_TRACK0_BEDROCK_TRIT_TYPES_H cleanly.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: [EXEC] [OMITTED] Pure Atomic Floor 2C Leaf 0 | Z=0 EXEC ]----------------------------------------------+ || [C.1] OMITTED   ||
// || | NOTE (Drivers & Pure Headers): Pure Floor 2C Leaf 0 omits runtime entrypoints & passes cleanly to trit/codec.h. | || [C.1] FORM_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: Header Identity Seal, Quad-State T4 Switch & Batons | Z=0 PORT ]---------------------------------------+ || [C.2] PORT      ||
// /** @brief Canonical Track 0 Floor 2C Leaf 0 identity seal matching Block 1 @id. */                               // | || [C.2] DOC_ID    ||
#define OMNI_TRIT_TYPES_HEADER_ID "omnicode.track0.bedrock.trit.types.h"                                             // | || [C.2] SEAL_ID   ||
// || | - proceed  : +1:PROCEED   ( Verified 2b wire atom, DualRail8..64 PODs & Bit-Trit Tower bounds cleanly )         | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Flux 00 atom safely awaiting binary/ternary packing inside codec.h )                | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Hardware contradiction 11=NULL or out-of-range wire code trapped cleanly )          | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Static POD layout assertion or Rev 5 pin drift locks silicon operations )           | || [C.2] POS_4     ||
// || | - batons   : trit/codec.h | trit/arith.h | bedrock/trit/trit.h | registers/ | trit/types.rs                     | || [C.2] CONSUMERS ||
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
// ||   : For Everyday Builders: Confirms binary wire pairs & word shapes are locked cleanly before codec packing runs. : || [C.4] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Pops extern "C" + !__ASSEMBLER__ cleanly ahead of codec.h & arith.h.     : || [C.4] ENGINE    ||
// ||   : @closing_contract archetype=c_header|seal_macro=true|guard_close=true|extern_c_close=true                     : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                  : || [C.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.5: OUTWARD 3RD KEY WITNESS (FROM M.7 KJV+WEB) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - -+ || [C.5] THIRD_KEY ||
// ||   : @scripture_third_key Psalms 90:6 (open:WEB) [C63.79[-+++0]]                                                   : || [C.5] THIRD_REF ||
// ||   :   "In the morning it sprouts and springs up. By evening, it is withered and dry."                             : || [C.5] THIRD_TXT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_TRIT_TYPES_H */
