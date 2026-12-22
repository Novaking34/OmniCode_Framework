// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 0 Bit & Endian Leaf      | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, stratum, bit/align envelope & invariants.| || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect endian/bitscan brief.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/prelude/bits.h                     | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.prelude.bits.h                                                           | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 0 Prelude Leaf 4A (Endianness, Bitscan, Zero-UB Bitfields & Pow2 Align)  | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | freestanding_bit_primitives                                                     | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-10                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-16                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation                                                   | || [M.4] SYSTEM    ||
// || | @role          Swaps, Unaligned I/O, Bitscan, Checked/Sat Math, Bitfields & size_t/u64 Pow2 Align               | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 0 Leaf 4A Bit, Endian & Alignment Primitives)           | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | c99..c23 + c++11..23 | asm_safe                     | || [M.5] PROFILE   ||
// || | @scale         O(1) hardware/portable bitscan, byte-swap, bitfield extract/insert & overflow-checked pow2 align | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       STANDARD_OS_BEDROCK                                                                              | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | bit_manipulation | endian_alignment                                              | || [EXT] FORMAT    ||
// || | @width_ladder  C99..C23 + C++11..23 8/16/32/64-bit zero-UB shifts, swaps & pow2 align 1..4096B (page ceiling)   | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT | MIN=1B Align | IDEAL=0x0F Full Suite | MAX=4096B page alignment & 64-bit shift trap  | || [EXT] ENVELOPE  ||
// || | @tags          domain:prelude subsystem:bit_primitives subsystems:3 class:c_header floor:0 leaf:4a              | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: bedrock/prelude/width.h | out: prelude/trit_lift.h, prelude.h, chassis/target.h, Floor 5     | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Zero UB on clz/ctz(0), shift >= width, or size_t align_up wraparound; OMNI_NULL-safe always.  | || [M.6] INVAR 2   ||
// || |                3. Mandatory 0x08 SHIFT_TRAP stays armed; inherits canonical OMNI_ENDIAN_* from dialect.h.       | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezekiel 5:1                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "And thou, son of man, take thee a sharp knife, take thee a barber's razor, and cause it to pass upon thine : || [Z:-1] ANCHOR   ||
// ||   :    head and upon thy beard: then take thee balances to weigh, and divide the hair." [C84.135[0+---]]          : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Ezekiel 47:18                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "The east side, between Hauran and Damascus and Gilead, and the land of Israel, shall be the Jordan; from   : || [Z:-1] LIGHT    ||
// ||   :    the [north] border to the east sea shall you measure. This is the east side." [C89.75[-++0-]]              : || [Z:-1] LIGHT+   ||
// ||   : @principle     Exact bit masks, zero-UB shifts, byte swaps, and power-of-two alignments divide every word     : || [M.7] BRIDGE    ||
// ||   :                cleanly                                                                                        : || [M.7] BRIDGE+   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:bcd4e2f4f7452b9a22cbff83:7c09db43047f344626ba55d0bd68b0b5d5b2b3a2700f490e      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Measures, slices, byte-swaps, and aligns raw hardware words and page addresses       : || [M.8] HUMAN     ||
// ||   :     safely so bit-packing bugs, endianness flips, or integer wraparound never corrupt kernel structures.      : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Provides Floor 0 Leaf 4A (0x20 bit / 0x2F branch over width.h)        : || [M.8] ENGINE    ||
// ||   :     endianness latch, bswap16/32/64, zero-safe clz/ctz/popcount, zero-UB bitfields & pow2 alignment helpers.  : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, zero-UB bit corridor, W^X/zero-heap safety & V2 witness locked; yielding Static Hemisphere X->B2.   : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Bit, Endian & Align Axioms       | [Z:+1] THRESHOLD|| [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 0 Bit Primitives Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..C++23 + ASM Floor 0 Leaf 4A manifold.  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Leaf 3A Baton & Extern-C Gate: Includes bedrock/prelude/width.h & opens C++ extern "C" under !ASM.   | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, endian latch, 1..4096B align, 0x01..0x0F modes & baton 0x2F.   | || [O.0] ITEM_3    ||
// || | - [O.4]    Corridor, Mode & POD Cards   : Config seam, pow2 clamps, builtin probe & 8B/20B Twin-Rail POD cards. | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience bit/endian model + verified class=c_header posture.     | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Leaf 4A once-guard matched at EOF in Block 5.            | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents macro re-entry loops across staged prelude.h loads while giving clangd a clean doc root.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_PRELUDE_BITS_H cleanly outside !__ASSEMBLER__ for ASM parity.         | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 0 Leaf 4A endianness, bswap, zero-safe bitscan, bitfields & align. */                 // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_PRELUDE_BITS_H                                                                       // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_PRELUDE_BITS_H                                                                     // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0 Leaf 3A Dependency & Polyglot Extern-C Baton | Z=0 FIREWALL ]----------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls Floor 0 Leaf 3A width.h (0x0F baton) and opens C++ extern "C" cleanly inside !__ASSEMBLER__.  | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (bits -> width -> triad; orthogonal to order.h) for the 0x2F wing.     | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes width.h before !__ASSEMBLER__ so ASM inherits Rev 5, word widths & Leaf 0..3 baton pins.   | || [O.2] DOC_HOW   ||
#include "bedrock/prelude/width.h"                                                                                   // | || [O.2] WIDTH     ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, Endianness Latch, Shift/Align Walls & Baton Axioms | Z=0 AXIOMS ]----------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks immutable Rev 5, endian latch, 1..4096B pow2 wall, shift walls, modes, masks & baton 0x2F.    | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates every bare magic literal in Blocks 3..5 while preserving chassis/target.h endian parity. | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe axioms & endianness; O.3.2 pins typed masks, shift helpers & fault sentinels.   | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Endian Latch, Shift/Align Walls, Modes & Baton Pins ]----------------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 0 Leaf 4A Bit Primitives interface ABI revision pin (Rev 5). */                           // | || [O.3.1] DOC_BRV ||
#define OMNI_BITS_INTERFACE_REV OMNI_U_CONST(5)                                                                    // ==| || [PIN] B_REV=5   ||
#ifndef OMNI_PRELUDE_BITS_REV                                                                                        // | || [O.3.1] PRV_IF  ||
/** @brief Backward-compatible Floor 0 bits revision alias clamped strictly to Rev 5. */                             // | || [O.3.1] DOC_PRV ||
#define OMNI_PRELUDE_BITS_REV OMNI_PRELUDE_INTERFACE_REV                                                           // ==| || [PIN] BITS_REV  ||
#endif /* OMNI_PRELUDE_BITS_REV */                                                                                   // | || [O.3.1] PRV_END ||
#if (OMNI_PRELUDE_BITS_REV != OMNI_BITS_INTERFACE_REV)                                                               // | || [O.3.1] CHK_REV ||
#error "O.3 OMNI_PRELUDE_BITS_REV diverged from Rev 5 bits pin"                                                      // | || [O.3.1] ERR_REV ||
#endif                                                                                                               // | || [O.3.1] END_CHK ||
// || | (OMNI_ENDIAN_LITTLE, OMNI_ENDIAN_BIG, OMNI_HOST_IS_BIG_ENDIAN inherited canonically from prelude/dialect.h.)    | || [O.3.1] END_INH ||
/** @brief Bit primitive lane bit 0 (0x01): power-of-two & overflow-checked alignment helpers. */                    // | || [O.3.1] DOC_M0  ||
#define OMNI_BITS_MODE_POW2_ALIGN OMNI_U_CONST(1)                                                                    // | || [PIN] MD_POW2   ||
/** @brief Bit primitive lane bit 1 (0x02): zero-safe clz32/64, ctz32/64 & popcount32/64. */                         // | || [O.3.1] DOC_M1  ||
#define OMNI_BITS_MODE_BITSCAN OMNI_U_CONST(2)                                                                       // | || [PIN] MD_SCAN   ||
/** @brief Bit primitive lane bit 2 (0x04): explicit bswap16/32/64 & LE/BE host conversion. */                       // | || [O.3.1] DOC_M2  ||
#define OMNI_BITS_MODE_ENDIAN_SWAP OMNI_U_CONST(4)                                                                   // | || [PIN] MD_END    ||
/** @brief Bit primitive lane bit 3 (0x08): mandatory zero-UB shift-width bounds trap. */                            // | || [O.3.1] DOC_M3  ||
#define OMNI_BITS_MODE_SHIFT_TRAP OMNI_U_CONST(8)                                                                    // | || [PIN] MD_STRAP  ||
/** @brief Full 4-lane bit manipulation suite bitmask (0x0F = POW2|BITSCAN|ENDIAN|SHIFT_TRAP). */                    // | || [O.3.1] DOC_MA  ||
#define OMNI_BITS_MODE_ALL OMNI_U_CONST(15)                                                                          // | || [PIN] MODE_0X0F ||
/** @brief Unoverrideable minimum power-of-two alignment floor (1 byte). */                                          // | || [O.3.1] DOC_AMN ||
#define OMNI_BITS_ALIGN_ABS_MIN OMNI_U_CONST(1)                                                                      // | || [PIN] A_MIN=1   ||
/** @brief Unoverrideable maximum power-of-two page alignment ceiling (4096 bytes). */                               // | || [O.3.1] DOC_AMX ||
#define OMNI_BITS_ALIGN_ABS_MAX OMNI_U_CONST(4096)                                                                   // | || [PIN] A_MAX=4K  ||
/** @brief Exclusive shift ceiling for 8-bit bitfield operations (8 bits). */                                        // | || [O.3.1] DOC_S8  ||
#define OMNI_BITS_MAX_SHIFT8 OMNI_U_CONST(8)                                                                         // | || [PIN] SH_MAX8   ||
/** @brief Exclusive shift ceiling for 16-bit bitfield operations (16 bits). */                                      // | || [O.3.1] DOC_S16 ||
#define OMNI_BITS_MAX_SHIFT16 OMNI_U_CONST(16)                                                                       // | || [PIN] SH_MAX16  ||
/** @brief Exclusive shift ceiling for 32-bit bitscan & bitfield operations (32 bits). */                            // | || [O.3.1] DOC_S32 ||
#define OMNI_BITS_MAX_SHIFT32 OMNI_U_CONST(32)                                                                       // | || [PIN] SH_MAX32  ||
/** @brief Exclusive shift ceiling for 64-bit bitscan & checked shift operations (64 bits). */                       // | || [O.3.1] DOC_S64 ||
#define OMNI_BITS_MAX_SHIFT64 OMNI_U_CONST(64)                                                                       // | || [PIN] SH_MAX64  ||
/** @brief Exact stack-only byte footprint of omnicode_bits_cfg_t (8 bytes, 0 padding). */                           // | || [O.3.1] DOC_CFB ||
#define OMNI_BITS_CFG_BYTES OMNI_U_CONST(8)                                                                          // | || [PIN] CFG_8B    ||
/** @brief Exact stack-only byte footprint of omnicode_bits_flight_card_t (20 bytes, 0 pad). */                      // | || [O.3.1] DOC_FCB ||
#define OMNI_BITS_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                                 // | || [PIN] FC_20B    ||
/** @brief Canonical Floor 0 Leaf 4A baton bit (0x20 = OMNI_PRELUDE_BIT_BITS). */                                    // | || [O.3.1] DOC_BTN ||
#define OMNI_BITS_BATON_BIT OMNI_U_CONST(32)                                                                         // | || [PIN] BATON_20  ||
/** @brief Required upstream Floor 0 relay mask beneath Leaf 4A (0x0F = DIA|ATR|TRD|WIDTH). */                       // | || [O.3.1] DOC_UPM ||
#define OMNI_BITS_UPSTREAM_MASK OMNI_U_CONST(15)                                                                     // | || [PIN] UP_0X0F   ||
/** @brief Cumulative Floor 0 branch mask through Leaf 4A (0x2F = 0x0F|BITS; indep of 0x10). */                      // | || [O.3.1] DOC_CUM ||
#define OMNI_BITS_CUMULATIVE_MASK OMNI_U_CONST(47)                                                                   // | || [PIN] MASK_0X2F ||
// || | ---[ O.3.2: Hoverable Bit Axiom Mirrors, Zero-Magic Shift/Mask Constants & Fault Sentinels ]------------------- | || [O.3.2] AX_MIR  ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Typed compile-time mirror of O.3.1 bit walls, mode flags & batons for clangd. */                          // | || [O.3.2] DOC_AXE ||
enum omnicode_prelude_bits_axioms {                                                                                  // | || [O.3.2] AX_ENUM ||
  OMNI_BITS_AXIOM_REV = 5,           /**< Immutable Rev 5 ABI pin (OMNI_BITS_INTERFACE_REV). */                      // | || [O.3.2] AX_REV  ||
  OMNI_BITS_AXIOM_ALIGN_MIN = 1,     /**< Minimum power-of-two alignment floor (1B). */                              // | || [O.3.2] AX_AMN1 ||
  OMNI_BITS_AXIOM_ALIGN_MAX = 4096,  /**< Maximum power-of-two page alignment ceiling (4096B). */                    // | || [O.3.2] AX_AMX4 ||
  OMNI_BITS_AXIOM_SHIFT8 = 8,        /**< 8-bit width / shift ceiling (8). */                                        // | || [O.3.2] AX_SH8  ||
  OMNI_BITS_AXIOM_SHIFT16 = 16,      /**< 16-bit width / shift ceiling (16). */                                      // | || [O.3.2] AX_SH16 ||
  OMNI_BITS_AXIOM_SHIFT32 = 32,      /**< 32-bit width / shift ceiling (32). */                                      // | || [O.3.2] AX_SH32 ||
  OMNI_BITS_AXIOM_SHIFT64 = 64,      /**< 64-bit width / shift ceiling (64). */                                      // | || [O.3.2] AX_SH64 ||
  OMNI_BITS_AXIOM_MODE_POW2 = 1,     /**< Bit lane 0: pow2 & alignment helpers (0x01). */                            // | || [O.3.2] AX_M1   ||
  OMNI_BITS_AXIOM_MODE_SCAN = 2,     /**< Bit lane 1: zero-safe clz/ctz/popcount (0x02). */                          // | || [O.3.2] AX_M2   ||
  OMNI_BITS_AXIOM_MODE_END = 4,      /**< Bit lane 2: explicit bswap & endianness (0x04). */                         // | || [O.3.2] AX_M4   ||
  OMNI_BITS_AXIOM_MODE_TRAP = 8,     /**< Bit lane 3: mandatory zero-UB shift trap (0x08). */                        // | || [O.3.2] AX_M8   ||
  OMNI_BITS_AXIOM_MODE_ALL = 15,     /**< Full 4-lane bit primitive suite mask (0x0F). */                            // | || [O.3.2] AX_MALL ||
  OMNI_BITS_AXIOM_CFG_BYTES = 8,     /**< Stack-only bits cfg POD byte size (8B, 0 pad). */                          // | || [O.3.2] AX_CFG8 ||
  OMNI_BITS_AXIOM_FC_BYTES = 20,     /**< Stack-only bits Flight Card byte size (20B, 0 pad). */                     // | || [O.3.2] AX_FC20 ||
  OMNI_BITS_AXIOM_BATON_BIT = 32,    /**< Leaf 4A DAG baton bit (0x20 = BIT_BITS). */                                // | || [O.3.2] AX_BT32 ||
  OMNI_BITS_AXIOM_UP_MASK = 15,      /**< Required upstream Floor 0 mask (0x0F = DIA..WIDTH). */                     // | || [O.3.2] AX_UP15 ||
  OMNI_BITS_AXIOM_CUM_MASK = 47      /**< Cumulative Floor 0 mask through Leaf 4A (0x2F). */                         // | || [O.3.2] AX_CM47 ||
};                                                                                                                   // | || [O.3.2] AX_END  ||
/** @brief Named shift-width constants (zero bare literals in Block 3 bswap & bitscan logic). */                     // | || [O.3.2] DOC_SHC ||
enum omnicode_bits_shift_consts {                                                                                    // | || [O.3.2] SH_ENUM ||
  OMNI_BITS_SH_MASK7 = 7,   /**< Safe 8-bit shift clamp mask (0..7). */                                              // | || [O.3.2] SH_M7   ||
  OMNI_BITS_SH_MASK15 = 15, /**< Safe 16-bit shift clamp mask (0..15). */                                            // | || [O.3.2] SH_M15  ||
  OMNI_BITS_SH_MASK31 = 31, /**< Safe 32-bit shift clamp mask (0..31). */                                            // | || [O.3.2] SH_M31  ||
  OMNI_BITS_SH_MASK63 = 63, /**< Safe 64-bit shift clamp mask (0..63). */                                            // | || [O.3.2] SH_M63  ||
  OMNI_BITS_SH_8 = 8,       /**< 1-byte shift width (8 bits). */                                                     // | || [O.3.2] SH_8    ||
  OMNI_BITS_SH_16 = 16,     /**< 2-byte shift width (16 bits). */                                                    // | || [O.3.2] SH_16   ||
  OMNI_BITS_SH_24 = 24,     /**< 3-byte shift width (24 bits). */                                                    // | || [O.3.2] SH_24   ||
  OMNI_BITS_SH_32 = 32,     /**< 4-byte shift width (32 bits). */                                                    // | || [O.3.2] SH_32   ||
  OMNI_BITS_SH_40 = 40,     /**< 5-byte shift width (40 bits). */                                                    // | || [O.3.2] SH_40   ||
  OMNI_BITS_SH_48 = 48,     /**< 6-byte shift width (48 bits). */                                                    // | || [O.3.2] SH_48   ||
  OMNI_BITS_SH_56 = 56,     /**< 7-byte shift width (56 bits). */                                                    // | || [O.3.2] SH_56   ||
  OMNI_BITS_IDX_2 = 2,      /**< Byte offset 2 for unaligned multi-byte I/O. */                                      // | || [O.3.2] IDX_2   ||
  OMNI_BITS_IDX_3 = 3,      /**< Byte offset 3 for unaligned multi-byte I/O. */                                      // | || [O.3.2] IDX_3   ||
  OMNI_BITS_IDX_4 = 4       /**< Byte offset 4 (half-64 word stride) for unaligned I/O. */                           // | || [O.3.2] IDX_4   ||
};                                                                                                                   // | || [O.3.2] SH_END  ||
/** @brief Full 8-bit all-ones mask (0xFF). */                                                                       // | || [O.3.2] DOC_FF  ||
#define OMNI_B_FF_ OMNI_U_CONST(0xFF)                                                                                // | || [PIN] B_FF      ||
/** @brief Full 16-bit all-ones mask (0xFFFF). */                                                                    // | || [O.3.2] DOC_F16 ||
#define OMNI_B_F16_ OMNI_U_CONST(0xFFFF)                                                                             // | || [PIN] B_F16     ||
/** @brief Lower-byte mask for 16-bit byte swap (0x00FF). */                                                         // | || [O.3.2] DOC_16L ||
#define OMNI_B_16LO_ OMNI_U_CONST(0x00FF)                                                                            // | || [PIN] B_16LO    ||
/** @brief Upper-byte mask for 16-bit byte swap (0xFF00). */                                                         // | || [O.3.2] DOC_16H ||
#define OMNI_B_16HI_ OMNI_U_CONST(0xFF00)                                                                            // | || [PIN] B_16HI    ||
/** @brief Byte-1 mask for 32-bit byte swap (0x0000FF00). */                                                         // | || [O.3.2] DOC_32B1||
#define OMNI_B_32B1_ ((uint32_t)OMNI_U_CONST(0x0000FF00))                                                            // | || [PIN] B_32B1    ||
/** @brief Byte-2 mask for 32-bit byte swap (0x00FF0000). */                                                         // | || [O.3.2] DOC_32B2||
#define OMNI_B_32B2_ ((uint32_t)OMNI_U_CONST(0x00FF0000))                                                            // | || [PIN] B_32B2    ||
/** @brief Full 32-bit all-ones mask (0xFFFFFFFF). */                                                                // | || [O.3.2] DOC_F32 ||
#define OMNI_B_F32_ ((uint32_t)OMNI_U_CONST(0xFFFFFFFF))                                                             // | || [PIN] B_F32     ||
/** @brief Full 64-bit all-ones mask (~0ULL computed portably without ULL suffix). */                                // | || [O.3.2] DOC_F64 ||
#define OMNI_B_F64_ (~((uint64_t)0U))                                                                                // | || [PIN] B_F64     ||
/** @brief Most-significant bit mask for 32-bit portable clz scan (0x80000000). */                                   // | || [O.3.2] DOC_M32 ||
#define OMNI_B_MSB32_ ((uint32_t)OMNI_U_CONST(0x80000000))                                                           // | || [PIN] B_MSB32   ||
/** @brief Most-significant bit mask for 64-bit portable clz scan (1ULL << 63). */                                   // | || [O.3.2] DOC_M64 ||
#define OMNI_B_MSB64_ (((uint64_t)1U) << OMNI_BITS_SH_MASK63)                                                        // | || [PIN] B_MSB64   ||
/** @brief Maximum representable size_t value (~(size_t)0) for overflow-checked alignment. */                        // | || [O.3.2] DOC_SZX ||
#define OMNI_B_SIZE_MAX_ (~((size_t)0U))                                                                             // | || [PIN] SIZE_MAX  ||
/** @brief Maximum signed 64-bit integer (2^63 - 1) computed portably without <limits.h>. */                         // | || [O.3.2] DOC_IX  ||
#define OMNI_B_I64_MAX_ ((int64_t)(OMNI_B_F64_ >> 1U))                                                               // | || [PIN] I64_MAX   ||
/** @brief Minimum signed 64-bit integer (-2^63) computed portably without C99 literal overflow. */                  // | || [O.3.2] DOC_IN  ||
#define OMNI_B_I64_MIN_ (-OMNI_B_I64_MAX_ - (int64_t)1)                                                              // | || [PIN] I64_MIN   ||
/** @brief Internal helper: true when bit width w >= 8. */                                                           // | || [O.3.2] DOC_G8  ||
#define OMNI_B_GE8_(w) (((unsigned int)(w)) >= OMNI_BITS_MAX_SHIFT8)                                                 // | || [O.3.2] H_GE8   ||
/** @brief Internal helper: true when bit width w >= 16. */                                                          // | || [O.3.2] DOC_G16 ||
#define OMNI_B_GE16_(w) (((unsigned int)(w)) >= OMNI_BITS_MAX_SHIFT16)                                               // | || [O.3.2] H_GE16  ||
/** @brief Internal helper: true when bit width w >= 32. */                                                          // | || [O.3.2] DOC_G32 ||
#define OMNI_B_GE32_(w) (((unsigned int)(w)) >= OMNI_BITS_MAX_SHIFT32)                                               // | || [O.3.2] H_GE32  ||
/** @brief Internal helper: true when bit width w >= 64. */                                                          // | || [O.3.2] DOC_G64 ||
#define OMNI_B_GE64_(w) (((unsigned int)(w)) >= OMNI_BITS_MAX_SHIFT64)                                               // | || [O.3.2] H_GE64  ||
/** @brief Internal helper: safe masked 8-bit shift count (s & 7). */                                                // | || [O.3.2] DOC_K7  ||
#define OMNI_B_S7_(s) (((unsigned int)(s)) & OMNI_BITS_SH_MASK7)                                                     // | || [O.3.2] H_S7    ||
/** @brief Internal helper: safe masked 16-bit shift count (s & 15). */                                              // | || [O.3.2] DOC_K15 ||
#define OMNI_B_S15_(s) (((unsigned int)(s)) & OMNI_BITS_SH_MASK15)                                                   // | || [O.3.2] H_S15   ||
/** @brief Internal helper: safe masked 32-bit shift count (s & 31). */                                              // | || [O.3.2] DOC_K31 ||
#define OMNI_B_S31_(s) (((unsigned int)(s)) & OMNI_BITS_SH_MASK31)                                                   // | || [O.3.2] H_S31   ||
/** @brief Internal helper: safe masked 64-bit shift count (s & 63). */                                              // | || [O.3.2] DOC_K63 ||
#define OMNI_B_S63_(s) (((unsigned int)(s)) & OMNI_BITS_SH_MASK63)                                                   // | || [O.3.2] H_S63   ||
/** @brief Internal helper: masked raw 8-bit low-bit mask ((1U << (w & 7)) - 1U). */                                 // | || [O.3.2] DOC_R8  ||
#define OMNI_B_M8_(w) ((1U << OMNI_B_S7_(w)) - 1U)                                                                   // | || [O.3.2] H_M8    ||
/** @brief Internal helper: masked raw 16-bit low-bit mask ((1U << (w & 15)) - 1U). */                               // | || [O.3.2] DOC_R16 ||
#define OMNI_B_M16_(w) ((1U << OMNI_B_S15_(w)) - 1U)                                                                 // | || [O.3.2] H_M16   ||
/** @brief Internal helper: masked raw 32-bit low-bit mask. */                                                       // | || [O.3.2] DOC_R32 ||
#define OMNI_B_M32_(w) ((((uint32_t)1U) << OMNI_B_S31_(w)) - 1U)                                                     // | || [O.3.2] H_M32   ||
/** @brief Internal helper: masked raw 64-bit low-bit mask. */                                                       // | || [O.3.2] DOC_R64 ||
#define OMNI_B_M64_(w) ((((uint64_t)1U) << OMNI_B_S63_(w)) - 1U)                                                     // | || [O.3.2] H_M64   ||
/** @brief Internal helper: cast expression cleanly to unsigned int. */                                              // | || [O.3.2] DOC_UI  ||
#define OMNI_B_U_(x) ((unsigned int)(x))                                                                             // | || [O.3.2] H_UI    ||
/** @brief Internal helper: cast expression cleanly to uint64_t. */                                                  // | || [O.3.2] DOC_U64 ||
#define OMNI_B_U64_(x) ((uint64_t)(x))                                                                               // | || [O.3.2] H_U64   ||
/** @brief Internal helper: zero 64-bit unsigned sentinel. */                                                        // | || [O.3.2] DOC_Z64 ||
#define OMNI_B_Z64_ OMNI_B_U64_(0U)                                                                                  // | || [O.3.2] H_Z64   ||
/** @brief Internal helper: zero-UB right-shift for 8-bit extract. */                                                // | || [O.3.2] DOC_SR8 ||
#define OMNI_B_SR8_(v, s) (OMNI_B_GE8_(s) ? 0U : (OMNI_B_U_((uint8_t)(v)) >> OMNI_B_S7_(s)))                         // | || [O.3.2] H_SR8   ||
/** @brief Internal helper: zero-UB right-shift for 16-bit extract. */                                               // | || [O.3.2] DOC_SR6 ||
#define OMNI_B_SR16_(v, s) (OMNI_B_GE16_(s) ? 0U : (OMNI_B_U_((uint16_t)(v)) >> OMNI_B_S15_(s)))                     // | || [O.3.2] H_SR16  ||
/** @brief Internal helper: zero-UB right-shift for 32-bit extract. */                                               // | || [O.3.2] DOC_S32 ||
#define OMNI_B_SR32_(v, s) (OMNI_B_GE32_(s) ? 0U : (((uint32_t)(v)) >> OMNI_B_S31_(s)))                              // | || [O.3.2] H_SR32  ||
/** @brief Internal helper: zero-UB right-shift for 64-bit extract. */                                               // | || [O.3.2] DOC_S64 ||
#define OMNI_B_SR64_(v, s) (OMNI_B_GE64_(s) ? OMNI_B_Z64_ : (OMNI_B_U64_(v) >> OMNI_B_S63_(s)))                      // | || [O.3.2] H_SR64  ||
/** @brief Internal helper: shifted field mask for 8-bit insert clear/set. */                                        // | || [O.3.2] DOC_SM8 ||
#define OMNI_B_SM8_(s, w) (OMNI_B_GE8_(s) ? 0U : (OMNI_B_U_(OMNI_BITS_MASK_U8(w)) << OMNI_B_S7_(s)))                 // | || [O.3.2] H_SM8   ||
/** @brief Internal helper: cleared 8-bit destination outside target field. */                                       // | || [O.3.2] DOC_C8  ||
#define OMNI_B_C8_(d, s, w) (OMNI_B_U_((uint8_t)(d)) & (~OMNI_B_SM8_(s, w)))                                         // | || [O.3.2] H_C8    ||
/** @brief Internal helper: shifted 8-bit payload masked into target field. */                                       // | || [O.3.2] DOC_L8  ||
#define OMNI_B_L8_(v, s, w) ((OMNI_B_U_(v) << OMNI_B_S7_(s)) & OMNI_B_SM8_(s, w))                                    // | || [O.3.2] H_L8    ||
/** @brief Internal helper: promoted 16-bit low-bit mask for field insert. */                                        // | || [O.3.2] DOC_KM6 ||
#define OMNI_B_KM16_(w) OMNI_B_U_(OMNI_BITS_MASK_U16(w))                                                             // | || [O.3.2] H_KM16  ||
/** @brief Internal helper: shifted field mask for 16-bit insert clear/set. */                                       // | || [O.3.2] DOC_SM6 ||
#define OMNI_B_SM16_(s, w) (OMNI_B_GE16_(s) ? 0U : (OMNI_B_KM16_(w) << OMNI_B_S15_(s)))                              // | || [O.3.2] H_SM16  ||
/** @brief Internal helper: cleared 16-bit destination outside target field. */                                      // | || [O.3.2] DOC_C16 ||
#define OMNI_B_C16_(d, s, w) (OMNI_B_U_((uint16_t)(d)) & (~OMNI_B_SM16_(s, w)))                                      // | || [O.3.2] H_C16   ||
/** @brief Internal helper: shifted 16-bit payload masked into target field. */                                      // | || [O.3.2] DOC_L16 ||
#define OMNI_B_L16_(v, s, w) ((OMNI_B_U_(v) << OMNI_B_S15_(s)) & OMNI_B_SM16_(s, w))                                 // | || [O.3.2] H_L16   ||
/** @brief Internal helper: shifted field mask for 32-bit insert clear/set. */                                       // | || [O.3.2] DOC_SM3 ||
#define OMNI_B_SM32_(s, w) (OMNI_B_GE32_(s) ? 0U : (OMNI_BITS_MASK_U32(w) << OMNI_B_S31_(s)))                        // | || [O.3.2] H_SM32  ||
/** @brief Internal helper: cleared 32-bit destination outside target field. */                                      // | || [O.3.2] DOC_C32 ||
#define OMNI_B_C32_(d, s, w) (((uint32_t)(d)) & (~OMNI_B_SM32_(s, w)))                                               // | || [O.3.2] H_C32   ||
/** @brief Internal helper: shifted 32-bit payload masked into target field. */                                      // | || [O.3.2] DOC_L32 ||
#define OMNI_B_L32_(v, s, w) ((((uint32_t)(v)) << OMNI_B_S31_(s)) & OMNI_B_SM32_(s, w))                              // | || [O.3.2] H_L32   ||
/** @brief Internal helper: 64-bit low-bit mask alias for field insert. */                                           // | || [O.3.2] DOC_K64 ||
#define OMNI_B_KM64_(w) OMNI_BITS_MASK_U64(w)                                                                        // | || [O.3.2] H_KM64  ||
/** @brief Internal helper: shifted field mask for 64-bit insert clear/set. */                                       // | || [O.3.2] DOC_S64 ||
#define OMNI_B_SM64_(s, w) (OMNI_B_GE64_(s) ? OMNI_B_Z64_ : (OMNI_B_KM64_(w) << OMNI_B_S63_(s)))                     // | || [O.3.2] H_SM64  ||
/** @brief Internal helper: cleared 64-bit destination outside target field. */                                      // | || [O.3.2] DOC_C64 ||
#define OMNI_B_C64_(d, s, w) (OMNI_B_U64_(d) & (~OMNI_B_SM64_(s, w)))                                                // | || [O.3.2] H_C64   ||
/** @brief Internal helper: shifted 64-bit payload masked into target field. */                                      // | || [O.3.2] DOC_L64 ||
#define OMNI_B_L64_(v, s, w) ((OMNI_B_U64_(v) << OMNI_B_S63_(s)) & OMNI_B_SM64_(s, w))                               // | || [O.3.2] H_L64   ||
/** @brief 16-bit void/poison sentinel (0xFFFF = paired 0xFF TRIT_NULL_SENTINEL). */                                 // | || [O.3.2] DOC_V16 ||
#define OMNI_BITS_VOID_U16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                          // | || [PIN] VOID16    ||
/** @brief 32-bit void/poison ABI revision tag sentinel (0xFFFFFFFF). */                                             // | || [O.3.2] DOC_V32 ||
#define OMNI_BITS_VOID_REV32 ((uint32_t)OMNI_U_CONST(0xFFFFFFFF))                                                    // | || [PIN] VOID32    ||
/** @brief Canonical stale ABI revision probe constant (Rev 4 != Rev 5) for fault tests. */                          // | || [O.3.2] DOC_RV4 ||
#define OMNI_BITS_STALE_REV4 ((uint32_t)OMNI_U_CONST(4))                                                             // | || [PIN] STALE_RV4 ||
/** @brief Disarmed shift-trap mode probe mask (0x07 = missing mandatory 0x08 bit -> HALT). */                       // | || [O.3.2] DOC_NT7 ||
#define OMNI_BITS_NO_TRAP_MASK7 ((uint16_t)OMNI_U_CONST(7))                                                          // | || [PIN] NO_TRP7   ||
/** @brief Out-of-range 5-bit mode probe mask (0x1F > 0x0F with 0x08 set -> ROLLBACK). */                            // | || [O.3.2] DOC_O31 ||
#define OMNI_BITS_OVER_MODE31 ((uint16_t)OMNI_U_CONST(31))                                                           // | || [PIN] OVER_M31  ||
/** @brief Non-power-of-two alignment probe value (3 -> ROLLBACK). */                                                // | || [O.3.2] DOC_NP3 ||
#define OMNI_BITS_NON_POW2_3 ((uint16_t)OMNI_U_CONST(3))                                                             // | || [PIN] NON_P2_3  ||
/** @brief Over-ceiling power-of-two alignment probe value (8192 > 4096 -> ROLLBACK). */                             // | || [O.3.2] DOC_O8K ||
#define OMNI_BITS_OVER_ALIGN8192 ((uint16_t)OMNI_U_CONST(8192))                                                      // | || [PIN] OVER_8K   ||
/** @brief 16-bit byte-swap test vector (0x1234 <-> 0x3412). */                                                      // | || [O.3.2] DOC_SW6 ||
#define OMNI_BITS_VEC_SW16 ((uint16_t)OMNI_U_CONST(0x1234))                                                          // | || [PIN] VEC_S16   ||
/** @brief Expected 16-bit swapped vector (0x3412). */                                                               // | || [O.3.2] DOC_SX6 ||
#define OMNI_BITS_EXP_SW16 ((uint16_t)OMNI_U_CONST(0x3412))                                                          // | || [PIN] EXP_S16   ||
/** @brief 32-bit byte-swap test vector (0x12345678 <-> 0x78563412). */                                              // | || [O.3.2] DOC_SW3 ||
#define OMNI_BITS_VEC_SW32 ((uint32_t)OMNI_U_CONST(0x12345678))                                                      // | || [PIN] VEC_S32   ||
/** @brief Expected 32-bit swapped vector (0x78563412). */                                                           // | || [O.3.2] DOC_SX3 ||
#define OMNI_BITS_EXP_SW32 ((uint32_t)OMNI_U_CONST(0x78563412))                                                      // | || [PIN] EXP_S32   ||
/** @brief 64-bit byte-swap upper vector half (0x01234567). */                                                       // | || [O.3.2] DOC_S6H ||
#define OMNI_BITS_VEC_SW64_HI ((uint64_t)OMNI_U_CONST(0x01234567))                                                   // | || [PIN] VEC_64H   ||
/** @brief 64-bit byte-swap lower vector half (0x89ABCDEF). */                                                       // | || [O.3.2] DOC_S6L ||
#define OMNI_BITS_VEC_SW64_LO ((uint64_t)OMNI_U_CONST(0x89ABCDEF))                                                   // | || [PIN] VEC_64L   ||
/** @brief Expected 64-bit swapped upper half (0xEFCDAB89). */                                                       // | || [O.3.2] DOC_E6H ||
#define OMNI_BITS_EXP_SW64_HI ((uint64_t)OMNI_U_CONST(0xEFCDAB89))                                                   // | || [PIN] EXP_64H   ||
/** @brief Expected 64-bit swapped lower half (0x67452301). */                                                       // | || [O.3.2] DOC_E6L ||
#define OMNI_BITS_EXP_SW64_LO ((uint64_t)OMNI_U_CONST(0x67452301))                                                   // | || [PIN] EXP_64L   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Pow2 Align Ceiling, Shift-Trap Lock & POD Ontology | Z=0 FALLBACK ]-----------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes config, clamps pow2 alignment (1..4096B), locks mandatory 0x08 trap & defines 8B/20B PODs.   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Anchors safe shift/alignment corridors so disarming SHIFT_TRAP halts while narrowed lanes await.    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps valves & probes compiler builtins; O.4.3 emits Twin-Rail PODs.    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Bits Override Latch) ]-------------------------------- | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_BITS_HAS_GEN_CONFIG 1                                                                                   // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_BITS_HAS_GEN_CONFIG                                                                                     // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_BITS_HAS_GEN_CONFIG 0                                                                                   // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 0 Leaf 4A O.4.1 intake seam. */                             // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_BITS_HAS_GEN_CONFIG                                                         // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if (OMNI_BITS_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                              // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_BITS_CFG_INJECTED 1                                                                                     // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_BITS_DEF_MODE) || defined(OMNI_BITS_MAX_ALIGN_POW2)                                               // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE or MAX_ALIGN_POW2 override applied. */                        // | || [O.4.1] DOC_IN2 ||
#define OMNI_BITS_CFG_INJECTED 1                                                                                     // | || [O.4.1] INJ_ON2 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 bit-corridor fallback valves apply. */                 // | || [O.4.1] DOC_IN0 ||
#define OMNI_BITS_CFG_INJECTED 0                                                                                     // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Bit/Alignment Valves, Pow2 Clamps & Compiler Builtin Probes ]-------------------------- | || [O.4.2] RUNGS   ||
#ifndef OMNI_BITS_DEF_MODE                                                                                           // | || [O.4.2] IF_DFM  ||
/** @brief Quarantined active bit-primitive mode mask fallback (default 0x0F; keeps SHIFT_TRAP). */                  // | || [O.4.2] DOC_DFM ||
#define OMNI_BITS_DEF_MODE OMNI_BITS_MODE_ALL                                                                        // | || [DFLT] DEF_MODE ||
#endif /* OMNI_BITS_DEF_MODE */                                                                                      // | || [O.4.2] END_DFM ||
#ifndef OMNI_BITS_MAX_ALIGN_POW2                                                                                     // | || [O.4.2] IF_ALN  ||
/** @brief Quarantined maximum pow2 alignment ceiling fallback (default 4096B page size). */                         // | || [O.4.2] DOC_ALN ||
#define OMNI_BITS_MAX_ALIGN_POW2 OMNI_BITS_ALIGN_ABS_MAX                                                             // | || [DFLT] ALN=4096 ||
#endif /* OMNI_BITS_MAX_ALIGN_POW2 */                                                                                // | || [O.4.2] END_ALN ||
#if !(OMNI_BITS_DEF_MODE & OMNI_BITS_MODE_SHIFT_TRAP)                                                                // | || [O.4.2] CLM_TR  ||
#error "O.4 OMNI_BITS_DEF_MODE must retain mandatory 0x08 SHIFT_TRAP bit"                                            // | || [O.4.2] ERR_TR  ||
#endif                                                                                                               // | || [O.4.2] END_CTR ||
#if (OMNI_BITS_DEF_MODE > OMNI_BITS_MODE_ALL)                                                                        // | || [O.4.2] CLM_DFM ||
#error "O.4 OMNI_BITS_DEF_MODE must stay inside 0x08..0x0F bit corridor"                                             // | || [O.4.2] ERR_DFM ||
#endif                                                                                                               // | || [O.4.2] END_CDM ||
#if (OMNI_BITS_MAX_ALIGN_POW2 < OMNI_BITS_ALIGN_ABS_MIN)                                                             // | || [O.4.2] CLM_AMN ||
#error "O.4 OMNI_BITS_MAX_ALIGN_POW2 breached O.3 1B minimum align floor"                                            // | || [O.4.2] ERR_AMN ||
#endif                                                                                                               // | || [O.4.2] END_CMN ||
#if (OMNI_BITS_MAX_ALIGN_POW2 > OMNI_BITS_ALIGN_ABS_MAX)                                                             // | || [O.4.2] CLM_AMX ||
#error "O.4 OMNI_BITS_MAX_ALIGN_POW2 breached O.3 4096B page alignment wall"                                         // | || [O.4.2] ERR_AMX ||
#endif                                                                                                               // | || [O.4.2] END_CAX ||
#if ((OMNI_BITS_MAX_ALIGN_POW2 & (OMNI_BITS_MAX_ALIGN_POW2 - OMNI_U_CONST(1))) != OMNI_U_CONST(0))                   // | || [O.4.2] CLM_PW2 ||
#error "O.4 OMNI_BITS_MAX_ALIGN_POW2 must be an exact power of two"                                                  // | || [O.4.2] ERR_PW2 ||
#endif                                                                                                               // | || [O.4.2] END_CP2 ||
#if defined(__GNUC__) || defined(__clang__)                                                                          // | || [O.4.2] PRB_BLT ||
/** @brief Toolchain probe: 1 when GNU/Clang __builtin_bswap/clz/ctz/popcount intrinsics exist. */                   // | || [O.4.2] DOC_BL1 ||
#define OMNI_BITS_HAS_BUILTINS OMNI_U_CONST(1)                                                                       // | || [PIN] BLT_ON=1  ||
#else                                                                                                                // | || [O.4.2] EL_BLT  ||
/** @brief Toolchain probe: 0 when pure portable C99 bitscan/bswap loops are selected. */                            // | || [O.4.2] DOC_BL0 ||
#define OMNI_BITS_HAS_BUILTINS OMNI_U_CONST(0)                                                                       // | || [PIN] BLT_OFF=0 ||
#endif                                                                                                               // | || [O.4.2] END_BLT ||
#if (OMNI_BITS_HAS_BUILTINS > 0) && defined(__SIZEOF_INT__) && (__SIZEOF_INT__ == 4)                                 // | || [O.4.2] PRB_C32 ||
/** @brief Toolchain probe: 1 when 32-bit __builtin_clz/ctz/popcount match uint32_t width. */                        // | || [O.4.2] DOC_C31 ||
#define OMNI_BITS_HAS_CLZ32 OMNI_U_CONST(1)                                                                          // | || [PIN] CLZ32=1   ||
#else                                                                                                                // | || [O.4.2] EL_C32  ||
/** @brief Toolchain probe: 0 when portable 32-bit bitscan loops are selected. */                                    // | || [O.4.2] DOC_C30 ||
#define OMNI_BITS_HAS_CLZ32 OMNI_U_CONST(0)                                                                          // | || [PIN] CLZ32=0   ||
#endif                                                                                                               // | || [O.4.2] END_C32 ||
#if (OMNI_BITS_HAS_BUILTINS > 0) && defined(__SIZEOF_LONG_LONG__) && (__SIZEOF_LONG_LONG__ == 8)                     // | || [O.4.2] PRB_C64 ||
/** @brief Toolchain probe: 1 when 64-bit __builtin_clzll/ctzll/popcountll match uint64_t width. */                  // | || [O.4.2] DOC_C61 ||
#define OMNI_BITS_HAS_CLZ64 OMNI_U_CONST(1)                                                                          // | || [PIN] CLZ64=1   ||
#else                                                                                                                // | || [O.4.2] EL_C64  ||
/** @brief Toolchain probe: 0 when portable 64-bit bitscan loops are selected. */                                    // | || [O.4.2] DOC_C60 ||
#define OMNI_BITS_HAS_CLZ64 OMNI_U_CONST(0)                                                                          // | || [PIN] CLZ64=0   ||
#endif                                                                                                               // | || [O.4.2] END_C64 ||
// || | ---[ O.4.3: Provenance, Quad-State Twin-Rail & 8B/20B Bit Policy POD Ontology ]-------------------------------- | || [O.4.3] ONTOLOGY||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief 2-bit provenance bitmask: 0=fallback, 1=config/, 2=data/, 3=config/+data/. */                             // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_bits_source OMNI_ENUM_U32 {                                                                    // | || [O.4.3] SRC_ENM ||
  OMNI_BITS_SRC_FALLBACK = 0,    /**< Pure in-file survival fallback (bit 0=0, bit 1=0). */                          // | || [O.4.3] SRC_FLB ||
  OMNI_BITS_SRC_CONFIG = 1,      /**< Loaded from config/ or -D override (bit 0=1). */                               // | || [O.4.3] SRC_CFG ||
  OMNI_BITS_SRC_DATA = 2,        /**< Loaded from data/ or explicit caller card (bit 1=1). */                        // | || [O.4.3] SRC_DAT ||
  OMNI_BITS_SRC_CONFIG_DATA = 3  /**< Merged config/ + data/ provenance (SRC_CONFIG|SRC_DATA). */                    // | || [O.4.3] SRC_BTH ||
} omnicode_bits_source_t;                                                                                            // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI control status for Bit Primitives resolution and gates (+1/0/-1/-2). */                    // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_bits_status {                                                                                  // | || [O.4.3] ST_ENUM ||
  OMNI_BITS_PROCEED = 1,   /**< Nominal +1:PROCEED: full 0x0F suite, valid pow2 & Rev 5 clear. */                    // | || [+1] PROCEED    ||
  OMNI_BITS_AWAIT = 0,     /**< Balanced 0:AWAIT: fallback or narrowed bit-mode step-down. */                        // | || [0] AWAIT       ||
  OMNI_BITS_ROLLBACK = -1, /**< Reject -1:ROLLBACK: NULL ptr, non-pow2 align, overflow or shift. */                  // | || [-1] ROLLBACK   ||
  OMNI_BITS_HALT = -2      /**< Fail-closed NULL:HALT (-2): no 0x08 SHIFT_TRAP or 0xFFFF void. */                    // | || [NULL] HALT     ||
} omnicode_bits_status_t;                                                                                            // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_bits_cpi_signal {                                                                              // | || [O.4.3] CPI_ENM ||
  OMNI_BITS_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed bit/endian ground & upstream 0x0F clear. */                  // | || [+1] CPI_CLEAR  ||
  OMNI_BITS_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on injected O.4.1 override or fallback. */                  // | || [0] CPI_CATCH   ||
  OMNI_BITS_CPI_THROW = -1, /**< -1:THROW: Kinetic signal on non-pow2, shift, or overflow. */                        // | || [-1] CPI_THROW  ||
  OMNI_BITS_CPI_TRIP = -2   /**< NULL:TRIP (-2): Mandatory fail-closed breaker or trap disarm. */                    // | || [NULL] CPI_TRIP ||
} omnicode_bits_cpi_signal_t;                                                                                        // | || [O.4.3] CPI_END ||
/** @brief Stack-only 8B POD Bit Primitives policy card (4B align, 0 pad, #[repr(C)] ABI ready). */                  // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_bits_cfg {                                                                                   // | || [O.4.3] CFG_STR ||
  uint32_t version_tag;    /**< Interface rev matching OMNI_BITS_INTERFACE_REV (bytes 0..3). */                      // | || [POD] VERSION   ||
  uint16_t max_align_pow2; /**< Bounded pow2 align ceiling in [1..MAX_ALIGN_POW2] (bytes 4..5). */                   // | || [POD] MAX_ALIGN ||
  uint16_t mode_mask;      /**< Active bit lanes in 0x08..0x0F (SHIFT_TRAP mandatory, b6..7). */                     // | || [POD] MODE_MASK ||
} omnicode_bits_cfg_t;                                                                                             // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 4A bit policy, 0x0F & 0x2F baton. */                         // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_bits_flight_card {                                                                           // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev;  /**< Interface rev matching OMNI_BITS_INTERFACE_REV (bytes 0..3). */                      // | || [FC] INTF_REV   ||
  uint16_t max_align_pow2; /**< Resolved pow2 alignment ceiling in [1..4096] (bytes 4..5). */                        // | || [FC] MAX_ALIGN  ||
  uint16_t mode_mask;      /**< Active 4-lane bit primitive mode mask in 0x08..0x0F (b6..7). */                      // | || [FC] MODE_MASK  ||
  uint8_t endian_little;   /**< Host OMNI_ENDIAN_LITTLE latch (1=LE, 0=BE, byte 8). */                               // | || [FC] ENDIAN_LE  ||
  uint8_t upstream_mask;   /**< Live upstream Leaf 0..3 readiness mask (0x0F = DIA..WIDTH, b9). */                   // | || [FC] UP_MASK    ||
  uint8_t source;          /**< Provenance omnicode_bits_source_t (0..3, byte 10). */                                // | || [FC] SOURCE     ||
  uint8_t commit_ok;       /**< Closing commit latch (1=pass/rest, 0=refused/locked, byte 11). */                    // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;      /**< Block 4 A.1 static/bit caliber verdict in {-2,+1} (byte 12). */                      // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;    /**< Block 4 A.2 fault-inversion & sink-guard verdict (byte 13). */                       // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;       /**< Block 4 A.3 live 4-Signal Quad triad_gate verdict (byte 14). */                      // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;      /**< Block 4 A.4 boundary-edge & Floor 0/1/5 emergence (byte 15). */                      // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;        /**< Macro CPI- perceptual ground clarity (+1/0/-1/-2, byte 16). */                       // | || [FC] MACRO_CPI  ||
  int8_t micro_si;         /**< Micro -SI execution control state (+1/0/-1/-2, byte 17). */                          // | || [FC] MICRO_SI   ||
  int8_t final_t4;         /**< Twin-rail composite gate meet(macro_cpi, micro_si) (byte 18). */                     // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;      /**< Cumulative Floor 0 branch baton (0x2F on commit_ok=1, else 0). */                    // | || [FC] BATON_MSK  ||
} omnicode_bits_flight_card_t;                                                                                     // ==| || [FC] END_FC     ||
/** @brief Compiled default POD initializer built from O.3 rev, O.4 MAX_ALIGN & DEF_MODE. */                         // | || [O.4.3] DOC_INI ||
#define OMNI_BITS_DEFAULT_CFG {OMNI_BITS_AXIOM_REV, OMNI_BITS_MAX_ALIGN_POW2, OMNI_BITS_DEF_MODE}                    // | || [O.4.3] DFLT_CF ||
/** @brief Pure un-overridden in-file fallback POD initializer (Rev 5, 4096B ceiling, mode 0x0F). */                 // | || [O.4.3] DOC_FLB ||
#define OMNI_BITS_FALLBACK_CFG {OMNI_BITS_AXIOM_REV, OMNI_U_CONST(4096), OMNI_BITS_MODE_ALL}                         // | || [O.4.3] FLBK_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Gives every Track 0 module one clean ruler for byte order, bit counting, field slicing,: || [O.5] HUMAN     ||
// ||   :   and power-of-two page alignment without undefined shifts or silent integer overflow wraparound.             : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Completes Static Hemisphere X for Floor 0 Leaf 4A (Rung 4 over width.h  : || [O.5] ENGINE    ||
// ||   :   0x0F -> 0x2F): endianness parity with target.h, mandatory 0x08 SHIFT_TRAP & 8B/20B Twin-Rail POD cards.     : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Static Hemisphere X settled (Floor 0 Leaf 4A); yielding across OPENING --> BODY to zero-UB bit primitives.    : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Endian, Bitscan, Bitfield & Align Cogs    | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Swap, Scan & Align | [B.2] Policy Resolver | [B.3] Meet & Eval | [B.4] WHY      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cognitive Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4) | Z=0 NAVIGATION ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header : Freestanding Floor 0 Leaf 4A endian swaps, zero-safe bitscan, bitfields & pow2 alignment. | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Swap, Scan & Align : bswap/LE-BE (B.1.1) & clz/ctz/popcnt/bitfield/pow2 align (B.1.2).       | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Policy Validation  : 8B bit-policy validator & atomic OMNI_RESTRICT resolver (B.2.1).        | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Meet & Align Gate  : Monotone t4_meet, eval_align & protocol_status selector (B.3.1).        | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY & Contract: Pure Y-Space boundary yielding cleanly to Block 4 live bit QA bench.    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Byte-Order Swaps, Zero-Safe Bitscan, Zero-UB Bitfields & Pow2 Align | Z=0 BIT OPS ]-----------+ || [B.1] BIT_OPS   ||
// || | DOC: WHAT - Emits bswap16/32/64 + LE/BE converters (B.1.1) & zero-safe clz/ctz/popcnt/bitfield/align (B.1.2).   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates shift UB, clz(0) UB, endianness bugs & size_t align_up wraparound across all floors.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Uses GNU/Clang intrinsics when present with pure C99 fallbacks and zero bare numeric literals.      | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Explicit Byte-Order Swaps (bswap16/32/64) & Host LE/BE Conversion Helpers ]------------------------ | || [B.1.1] ENDIAN  ||
/** @brief Reverse the two bytes of a 16-bit unsigned integer unconditionally. */                                    // | || [B.1.1] DOC_S16 ||
OMNI_NODISCARD static inline uint16_t omni_bswap16(uint16_t v) OMNI_NOEXCEPT {                                       // | || [B.1.1] FN_S16  ||
#if (OMNI_BITS_HAS_BUILTINS > 0)                                                                                     // | || [B.1.1] S16_B1  ||
  return __builtin_bswap16(v);                                                                                     // ==| || [B.1.1] S16_B2  ||
#else                                                                                                                // | || [B.1.1] S16_EL  ||
  const unsigned int lo = ((unsigned int)v & OMNI_B_16LO_) << OMNI_BITS_SH_8;                                        // | || [B.1.1] S16_F1  ||
  const unsigned int hi = ((unsigned int)v & OMNI_B_16HI_) >> OMNI_BITS_SH_8;                                        // | || [B.1.1] S16_F2  ||
  return (uint16_t)(lo | hi);                                                                                      // ==| || [B.1.1] S16_F3  ||
#endif                                                                                                               // | || [B.1.1] S16_EN  ||
}                                                                                                                    // | || [B.1.1] END_S16 ||
/** @brief Reverse the four bytes of a 32-bit unsigned integer unconditionally. */                                   // | || [B.1.1] DOC_S32 ||
OMNI_NODISCARD static inline uint32_t omni_bswap32(uint32_t v) OMNI_NOEXCEPT {                                       // | || [B.1.1] FN_S32  ||
#if (OMNI_BITS_HAS_BUILTINS > 0)                                                                                     // | || [B.1.1] S32_B1  ||
  return __builtin_bswap32(v);                                                                                     // ==| || [B.1.1] S32_B2  ||
#else                                                                                                                // | || [B.1.1] S32_EL  ||
  const uint32_t b0 = (v & OMNI_B_FF_) << OMNI_BITS_SH_24;                                                           // | || [B.1.1] S32_F1  ||
  const uint32_t b1 = (v & OMNI_B_32B1_) << OMNI_BITS_SH_8;                                                          // | || [B.1.1] S32_F2  ||
  const uint32_t b2 = (v & OMNI_B_32B2_) >> OMNI_BITS_SH_8;                                                          // | || [B.1.1] S32_F3  ||
  const uint32_t b3 = (v >> OMNI_BITS_SH_24) & OMNI_B_FF_;                                                           // | || [B.1.1] S32_F4  ||
  return b0 | b1 | b2 | b3;                                                                                        // ==| || [B.1.1] S32_F5  ||
#endif                                                                                                               // | || [B.1.1] S32_EN  ||
}                                                                                                                    // | || [B.1.1] END_S32 ||
/** @brief Reverse the eight bytes of a 64-bit unsigned integer unconditionally. */                                  // | || [B.1.1] DOC_S64 ||
OMNI_NODISCARD static inline uint64_t omni_bswap64(uint64_t v) OMNI_NOEXCEPT {                                       // | || [B.1.1] FN_S64  ||
#if (OMNI_BITS_HAS_BUILTINS > 0)                                                                                     // | || [B.1.1] S64_B1  ||
  return __builtin_bswap64(v);                                                                                     // ==| || [B.1.1] S64_B2  ||
#else                                                                                                                // | || [B.1.1] S64_EL  ||
  const uint64_t lo = (uint64_t)omni_bswap32((uint32_t)(v & OMNI_B_F32_));                                           // | || [B.1.1] S64_F1  ||
  const uint64_t hi = (uint64_t)omni_bswap32((uint32_t)(v >> OMNI_BITS_SH_32));                                      // | || [B.1.1] S64_F2  ||
  return (lo << OMNI_BITS_SH_32) | hi;                                                                             // ==| || [B.1.1] S64_F3  ||
#endif                                                                                                               // | || [B.1.1] S64_EN  ||
}                                                                                                                    // | || [B.1.1] END_S64 ||
/** @brief Convert 16-bit little-endian integer into host CPU byte order. */                                         // | || [B.1.1] DOC_L16 ||
OMNI_NODISCARD static inline uint16_t omni_le16_to_cpu(uint16_t v) OMNI_NOEXCEPT {                                   // | || [B.1.1] FN_L16  ||
  return (OMNI_ENDIAN_LITTLE != 0U) ? v : omni_bswap16(v);                                                         // ==| || [B.1.1] RT_L16  ||
}                                                                                                                    // | || [B.1.1] END_L16 ||
/** @brief Convert 32-bit little-endian integer into host CPU byte order. */                                         // | || [B.1.1] DOC_L32 ||
OMNI_NODISCARD static inline uint32_t omni_le32_to_cpu(uint32_t v) OMNI_NOEXCEPT {                                   // | || [B.1.1] FN_L32  ||
  return (OMNI_ENDIAN_LITTLE != 0U) ? v : omni_bswap32(v);                                                         // ==| || [B.1.1] RT_L32  ||
}                                                                                                                    // | || [B.1.1] END_L32 ||
/** @brief Convert 64-bit little-endian integer into host CPU byte order. */                                         // | || [B.1.1] DOC_L64 ||
OMNI_NODISCARD static inline uint64_t omni_le64_to_cpu(uint64_t v) OMNI_NOEXCEPT {                                   // | || [B.1.1] FN_L64  ||
  return (OMNI_ENDIAN_LITTLE != 0U) ? v : omni_bswap64(v);                                                         // ==| || [B.1.1] RT_L64  ||
}                                                                                                                    // | || [B.1.1] END_L64 ||
/** @brief Convert 16-bit big-endian integer into host CPU byte order. */                                            // | || [B.1.1] DOC_B16 ||
OMNI_NODISCARD static inline uint16_t omni_be16_to_cpu(uint16_t v) OMNI_NOEXCEPT {                                   // | || [B.1.1] FN_B16  ||
  return (OMNI_ENDIAN_BIG != 0U) ? v : omni_bswap16(v);                                                            // ==| || [B.1.1] RT_B16  ||
}                                                                                                                    // | || [B.1.1] END_B16 ||
/** @brief Convert 32-bit big-endian integer into host CPU byte order. */                                            // | || [B.1.1] DOC_B32 ||
OMNI_NODISCARD static inline uint32_t omni_be32_to_cpu(uint32_t v) OMNI_NOEXCEPT {                                   // | || [B.1.1] FN_B32  ||
  return (OMNI_ENDIAN_BIG != 0U) ? v : omni_bswap32(v);                                                            // ==| || [B.1.1] RT_B32  ||
}                                                                                                                    // | || [B.1.1] END_B32 ||
/** @brief Convert 64-bit big-endian integer into host CPU byte order. */                                            // | || [B.1.1] DOC_B64 ||
OMNI_NODISCARD static inline uint64_t omni_be64_to_cpu(uint64_t v) OMNI_NOEXCEPT {                                   // | || [B.1.1] FN_B64  ||
  return (OMNI_ENDIAN_BIG != 0U) ? v : omni_bswap64(v);                                                            // ==| || [B.1.1] RT_B64  ||
}                                                                                                                    // | || [B.1.1] END_B64 ||
/** @brief Convert host CPU 16-bit integer into little-endian wire order. */                                         // | || [B.1.1] DOC_CL6 ||
OMNI_NODISCARD static inline uint16_t omni_cpu_to_le16(uint16_t v) OMNI_NOEXCEPT {                                   // | || [B.1.1] FN_CL6  ||
  return omni_le16_to_cpu(v);                                                                                      // ==| || [B.1.1] RT_CL6  ||
}                                                                                                                    // | || [B.1.1] END_CL6 ||
/** @brief Convert host CPU 32-bit integer into little-endian wire order. */                                         // | || [B.1.1] DOC_CL3 ||
OMNI_NODISCARD static inline uint32_t omni_cpu_to_le32(uint32_t v) OMNI_NOEXCEPT {                                   // | || [B.1.1] FN_CL3  ||
  return omni_le32_to_cpu(v);                                                                                      // ==| || [B.1.1] RT_CL3  ||
}                                                                                                                    // | || [B.1.1] END_CL3 ||
/** @brief Convert host CPU 64-bit integer into little-endian wire order. */                                         // | || [B.1.1] DOC_CL4 ||
OMNI_NODISCARD static inline uint64_t omni_cpu_to_le64(uint64_t v) OMNI_NOEXCEPT {                                   // | || [B.1.1] FN_CL4  ||
  return omni_le64_to_cpu(v);                                                                                      // ==| || [B.1.1] RT_CL4  ||
}                                                                                                                    // | || [B.1.1] END_CL4 ||
/** @brief Convert host CPU 16-bit integer into big-endian network/wire order. */                                    // | || [B.1.1] DOC_CB6 ||
OMNI_NODISCARD static inline uint16_t omni_cpu_to_be16(uint16_t v) OMNI_NOEXCEPT {                                   // | || [B.1.1] FN_CB6  ||
  return omni_be16_to_cpu(v);                                                                                      // ==| || [B.1.1] RT_CB6  ||
}                                                                                                                    // | || [B.1.1] END_CB6 ||
/** @brief Convert host CPU 32-bit integer into big-endian network/wire order. */                                    // | || [B.1.1] DOC_CB3 ||
OMNI_NODISCARD static inline uint32_t omni_cpu_to_be32(uint32_t v) OMNI_NOEXCEPT {                                   // | || [B.1.1] FN_CB3  ||
  return omni_be32_to_cpu(v);                                                                                      // ==| || [B.1.1] RT_CB3  ||
}                                                                                                                    // | || [B.1.1] END_CB3 ||
/** @brief Convert host CPU 64-bit integer into big-endian network/wire order. */                                    // | || [B.1.1] DOC_CB4 ||
OMNI_NODISCARD static inline uint64_t omni_cpu_to_be64(uint64_t v) OMNI_NOEXCEPT {                                   // | || [B.1.1] FN_CB4  ||
  return omni_be64_to_cpu(v);                                                                                      // ==| || [B.1.1] RT_CB4  ||
}                                                                                                                    // | || [B.1.1] END_CB4 ||
/** @brief Unaligned null-safe little-endian uint16_t load from arbitrary byte address. */                           // | || [B.1.1] DOC_UL2 ||
OMNI_NODISCARD static inline uint16_t omni_load_le16_unaligned(const void *ptr) OMNI_NOEXCEPT {                      // | || [B.1.1] FN_UL2  ||
  const uint8_t *p = (const uint8_t *)ptr;                                                                           // | || [B.1.1] UL2_P   ||
  if (p == OMNI_NULL) { return 0U; }                                                                                 // | || [B.1.1] UL2_NUL ||
  return (uint16_t)(((unsigned int)p[0]) | (((unsigned int)p[1]) << OMNI_BITS_SH_8));                              // ==| || [B.1.1] UL2_RET ||
}                                                                                                                    // | || [B.1.1] END_UL2 ||
/** @brief Unaligned null-safe little-endian uint32_t load from arbitrary byte address. */                           // | || [B.1.1] DOC_UL4 ||
OMNI_NODISCARD static inline uint32_t omni_load_le32_unaligned(const void *ptr) OMNI_NOEXCEPT {                      // | || [B.1.1] FN_UL4  ||
  const uint8_t *p = (const uint8_t *)ptr;                                                                           // | || [B.1.1] UL4_P   ||
  if (p == OMNI_NULL) { return 0U; }                                                                                 // | || [B.1.1] UL4_NUL ||
  return ((uint32_t)p[0]) | (((uint32_t)p[1]) << OMNI_BITS_SH_8)                                                     // | || [B.1.1] UL4_A   ||
      | (((uint32_t)p[OMNI_BITS_IDX_2]) << OMNI_BITS_SH_16)                                                          // | || [B.1.1] UL4_B   ||
      | (((uint32_t)p[OMNI_BITS_IDX_3]) << OMNI_BITS_SH_24);                                                       // ==| || [B.1.1] UL4_RET ||
}                                                                                                                    // | || [B.1.1] END_UL4 ||
/** @brief Unaligned null-safe little-endian uint64_t load from arbitrary byte address. */                           // | || [B.1.1] DOC_UL8 ||
OMNI_NODISCARD static inline uint64_t omni_load_le64_unaligned(const void *ptr) OMNI_NOEXCEPT {                      // | || [B.1.1] FN_UL8  ||
  const uint8_t *p = (const uint8_t *)ptr;                                                                           // | || [B.1.1] UL8_P   ||
  if (p == OMNI_NULL) { return 0U; }                                                                                 // | || [B.1.1] UL8_NUL ||
  return ((uint64_t)omni_load_le32_unaligned(p))                                                                     // | || [B.1.1] UL8_LO  ||
      | (((uint64_t)omni_load_le32_unaligned(p + OMNI_BITS_IDX_4)) << OMNI_BITS_SH_32);                            // ==| || [B.1.1] UL8_RET ||
}                                                                                                                    // | || [B.1.1] END_UL8 ||
/** @brief Unaligned null-safe big-endian uint16_t load from arbitrary byte address. */                              // | || [B.1.1] DOC_UB2 ||
OMNI_NODISCARD static inline uint16_t omni_load_be16_unaligned(const void *ptr) OMNI_NOEXCEPT {                      // | || [B.1.1] FN_UB2  ||
  const uint8_t *p = (const uint8_t *)ptr;                                                                           // | || [B.1.1] UB2_P   ||
  if (p == OMNI_NULL) { return 0U; }                                                                                 // | || [B.1.1] UB2_NUL ||
  return (uint16_t)((((unsigned int)p[0]) << OMNI_BITS_SH_8) | ((unsigned int)p[1]));                              // ==| || [B.1.1] UB2_RET ||
}                                                                                                                    // | || [B.1.1] END_UB2 ||
/** @brief Unaligned null-safe big-endian uint32_t load from arbitrary byte address. */                              // | || [B.1.1] DOC_UB4 ||
OMNI_NODISCARD static inline uint32_t omni_load_be32_unaligned(const void *ptr) OMNI_NOEXCEPT {                      // | || [B.1.1] FN_UB4  ||
  const uint8_t *p = (const uint8_t *)ptr;                                                                           // | || [B.1.1] UB4_P   ||
  if (p == OMNI_NULL) { return 0U; }                                                                                 // | || [B.1.1] UB4_NUL ||
  return (((uint32_t)p[0]) << OMNI_BITS_SH_24) | (((uint32_t)p[1]) << OMNI_BITS_SH_16)                               // | || [B.1.1] UB4_A   ||
      | (((uint32_t)p[OMNI_BITS_IDX_2]) << OMNI_BITS_SH_8) | ((uint32_t)p[OMNI_BITS_IDX_3]);                       // ==| || [B.1.1] UB4_RET ||
}                                                                                                                    // | || [B.1.1] END_UB4 ||
/** @brief Unaligned null-safe big-endian uint64_t load from arbitrary byte address. */                              // | || [B.1.1] DOC_UB8 ||
OMNI_NODISCARD static inline uint64_t omni_load_be64_unaligned(const void *ptr) OMNI_NOEXCEPT {                      // | || [B.1.1] FN_UB8  ||
  const uint8_t *p = (const uint8_t *)ptr;                                                                           // | || [B.1.1] UB8_P   ||
  if (p == OMNI_NULL) { return 0U; }                                                                                 // | || [B.1.1] UB8_NUL ||
  return (((uint64_t)omni_load_be32_unaligned(p)) << OMNI_BITS_SH_32)                                                // | || [B.1.1] UB8_HI  ||
      | ((uint64_t)omni_load_be32_unaligned(p + OMNI_BITS_IDX_4));                                                 // ==| || [B.1.1] UB8_RET ||
}                                                                                                                    // | || [B.1.1] END_UB8 ||
/** @brief Unaligned null-safe little-endian uint16_t store to arbitrary byte address. */                            // | || [B.1.1] DOC_SL2 ||
static inline void omni_store_le16_unaligned(void *ptr, uint16_t v) OMNI_NOEXCEPT {                                  // | || [B.1.1] FN_SL2  ||
  uint8_t *p = (uint8_t *)ptr;                                                                                       // | || [B.1.1] SL2_P   ||
  if (p == OMNI_NULL) { return; }                                                                                    // | || [B.1.1] SL2_NUL ||
  p[0] = (uint8_t)(v & OMNI_B_FF_);                                                                                  // | || [B.1.1] SL2_B0  ||
  p[1] = (uint8_t)((v >> OMNI_BITS_SH_8) & OMNI_B_FF_);                                                              // | || [B.1.1] SL2_B1  ||
}                                                                                                                    // | || [B.1.1] END_SL2 ||
/** @brief Unaligned null-safe little-endian uint32_t store to arbitrary byte address. */                            // | || [B.1.1] DOC_SL4 ||
static inline void omni_store_le32_unaligned(void *ptr, uint32_t v) OMNI_NOEXCEPT {                                  // | || [B.1.1] FN_SL4  ||
  uint8_t *p = (uint8_t *)ptr;                                                                                       // | || [B.1.1] SL4_P   ||
  if (p == OMNI_NULL) { return; }                                                                                    // | || [B.1.1] SL4_NUL ||
  p[0] = (uint8_t)(v & OMNI_B_FF_);                                                                                  // | || [B.1.1] SL4_B0  ||
  p[1] = (uint8_t)((v >> OMNI_BITS_SH_8) & OMNI_B_FF_);                                                              // | || [B.1.1] SL4_B1  ||
  p[OMNI_BITS_IDX_2] = (uint8_t)((v >> OMNI_BITS_SH_16) & OMNI_B_FF_);                                               // | || [B.1.1] SL4_B2  ||
  p[OMNI_BITS_IDX_3] = (uint8_t)((v >> OMNI_BITS_SH_24) & OMNI_B_FF_);                                               // | || [B.1.1] SL4_B3  ||
}                                                                                                                    // | || [B.1.1] END_SL4 ||
/** @brief Unaligned null-safe little-endian uint64_t store to arbitrary byte address. */                            // | || [B.1.1] DOC_SL8 ||
static inline void omni_store_le64_unaligned(void *ptr, uint64_t v) OMNI_NOEXCEPT {                                  // | || [B.1.1] FN_SL8  ||
  uint8_t *p = (uint8_t *)ptr;                                                                                       // | || [B.1.1] SL8_P   ||
  if (p == OMNI_NULL) { return; }                                                                                    // | || [B.1.1] SL8_NUL ||
  omni_store_le32_unaligned(p, (uint32_t)(v & OMNI_B_F32_));                                                         // | || [B.1.1] SL8_LO  ||
  omni_store_le32_unaligned(p + OMNI_BITS_IDX_4, (uint32_t)(v >> OMNI_BITS_SH_32));                                  // | || [B.1.1] SL8_HI  ||
}                                                                                                                    // | || [B.1.1] END_SL8 ||
/** @brief Unaligned null-safe big-endian uint16_t store to arbitrary byte address. */                               // | || [B.1.1] DOC_SB2 ||
static inline void omni_store_be16_unaligned(void *ptr, uint16_t v) OMNI_NOEXCEPT {                                  // | || [B.1.1] FN_SB2  ||
  uint8_t *p = (uint8_t *)ptr;                                                                                       // | || [B.1.1] SB2_P   ||
  if (p == OMNI_NULL) { return; }                                                                                    // | || [B.1.1] SB2_NUL ||
  p[0] = (uint8_t)((v >> OMNI_BITS_SH_8) & OMNI_B_FF_);                                                              // | || [B.1.1] SB2_B0  ||
  p[1] = (uint8_t)(v & OMNI_B_FF_);                                                                                  // | || [B.1.1] SB2_B1  ||
}                                                                                                                    // | || [B.1.1] END_SB2 ||
/** @brief Unaligned null-safe big-endian uint32_t store to arbitrary byte address. */                               // | || [B.1.1] DOC_SB4 ||
static inline void omni_store_be32_unaligned(void *ptr, uint32_t v) OMNI_NOEXCEPT {                                  // | || [B.1.1] FN_SB4  ||
  uint8_t *p = (uint8_t *)ptr;                                                                                       // | || [B.1.1] SB4_P   ||
  if (p == OMNI_NULL) { return; }                                                                                    // | || [B.1.1] SB4_NUL ||
  p[0] = (uint8_t)((v >> OMNI_BITS_SH_24) & OMNI_B_FF_);                                                             // | || [B.1.1] SB4_B0  ||
  p[1] = (uint8_t)((v >> OMNI_BITS_SH_16) & OMNI_B_FF_);                                                             // | || [B.1.1] SB4_B1  ||
  p[OMNI_BITS_IDX_2] = (uint8_t)((v >> OMNI_BITS_SH_8) & OMNI_B_FF_);                                                // | || [B.1.1] SB4_B2  ||
  p[OMNI_BITS_IDX_3] = (uint8_t)(v & OMNI_B_FF_);                                                                    // | || [B.1.1] SB4_B3  ||
}                                                                                                                    // | || [B.1.1] END_SB4 ||
/** @brief Unaligned null-safe big-endian uint64_t store to arbitrary byte address. */                               // | || [B.1.1] DOC_SB8 ||
static inline void omni_store_be64_unaligned(void *ptr, uint64_t v) OMNI_NOEXCEPT {                                  // | || [B.1.1] FN_SB8  ||
  uint8_t *p = (uint8_t *)ptr;                                                                                       // | || [B.1.1] SB8_P   ||
  if (p == OMNI_NULL) { return; }                                                                                    // | || [B.1.1] SB8_NUL ||
  omni_store_be32_unaligned(p, (uint32_t)(v >> OMNI_BITS_SH_32));                                                    // | || [B.1.1] SB8_HI  ||
  omni_store_be32_unaligned(p + OMNI_BITS_IDX_4, (uint32_t)(v & OMNI_B_F32_));                                       // | || [B.1.1] SB8_LO  ||
}                                                                                                                    // | || [B.1.1] END_SB8 ||
// || | ---[ B.1.2: Zero-Safe clz/ctz/popcount, Zero-UB Bitfield Macros & Overflow-Checked Pow2 Align ]---------------  | || [B.1.2] BITSCAN ||
/** @brief Count leading zero bits in uint32_t; zero-input safe (returns 32 on v == 0). */                           // | || [B.1.2] DOC_LZ3 ||
OMNI_NODISCARD static inline uint8_t omni_clz32(uint32_t v) OMNI_NOEXCEPT {                                          // | || [B.1.2] FN_LZ3  ||
  if (v == 0U) {                                                                                                     // | || [B.1.2] LZ3_Z   ||
    return (uint8_t)OMNI_BITS_MAX_SHIFT32;                                                                           // | || [B.1.2] LZ3_R32 ||
  }                                                                                                                  // | || [B.1.2] LZ3_EZ  ||
#if (OMNI_BITS_HAS_CLZ32 > 0)                                                                                        // | || [B.1.2] LZ3_BI  ||
  return (uint8_t)__builtin_clz((unsigned int)v);                                                                  // ==| || [B.1.2] LZ3_BR  ||
#else                                                                                                                // | || [B.1.2] LZ3_EL  ||
  uint8_t n = 0U;                                                                                                    // | || [B.1.2] LZ3_FN  ||
  while ((v & OMNI_B_MSB32_) == 0U) {                                                                                // | || [B.1.2] LZ3_LP  ||
    n = (uint8_t)(n + 1U);                                                                                           // | || [B.1.2] LZ3_IN  ||
    v <<= 1U;                                                                                                        // | || [B.1.2] LZ3_SH  ||
  }                                                                                                                  // | || [B.1.2] LZ3_ELP ||
  return n;                                                                                                        // ==| || [B.1.2] LZ3_FR  ||
#endif                                                                                                               // | || [B.1.2] LZ3_EN  ||
}                                                                                                                    // | || [B.1.2] END_LZ3 ||
/** @brief Count leading zero bits in uint64_t; zero-input safe (returns 64 on v == 0). */                           // | || [B.1.2] DOC_LZ6 ||
OMNI_NODISCARD static inline uint8_t omni_clz64(uint64_t v) OMNI_NOEXCEPT {                                          // | || [B.1.2] FN_LZ6  ||
  if (v == 0U) {                                                                                                     // | || [B.1.2] LZ6_Z   ||
    return (uint8_t)OMNI_BITS_MAX_SHIFT64;                                                                           // | || [B.1.2] LZ6_R64 ||
  }                                                                                                                  // | || [B.1.2] LZ6_EZ  ||
#if (OMNI_BITS_HAS_CLZ64 > 0)                                                                                        // | || [B.1.2] LZ6_BI  ||
  return (uint8_t)__builtin_clzll((unsigned long long)v);                                                          // ==| || [B.1.2] LZ6_BR  ||
#else                                                                                                                // | || [B.1.2] LZ6_EL  ||
  uint8_t n = 0U;                                                                                                    // | || [B.1.2] LZ6_FN  ||
  while ((v & OMNI_B_MSB64_) == 0U) {                                                                                // | || [B.1.2] LZ6_LP  ||
    n = (uint8_t)(n + 1U);                                                                                           // | || [B.1.2] LZ6_IN  ||
    v <<= 1U;                                                                                                        // | || [B.1.2] LZ6_SH  ||
  }                                                                                                                  // | || [B.1.2] LZ6_ELP ||
  return n;                                                                                                        // ==| || [B.1.2] LZ6_FR  ||
#endif                                                                                                               // | || [B.1.2] LZ6_EN  ||
}                                                                                                                    // | || [B.1.2] END_LZ6 ||
/** @brief Count trailing zero bits in uint32_t; zero-input safe (returns 32 on v == 0). */                          // | || [B.1.2] DOC_TZ3 ||
OMNI_NODISCARD static inline uint8_t omni_ctz32(uint32_t v) OMNI_NOEXCEPT {                                          // | || [B.1.2] FN_TZ3  ||
  if (v == 0U) {                                                                                                     // | || [B.1.2] TZ3_Z   ||
    return (uint8_t)OMNI_BITS_MAX_SHIFT32;                                                                           // | || [B.1.2] TZ3_R32 ||
  }                                                                                                                  // | || [B.1.2] TZ3_EZ  ||
#if (OMNI_BITS_HAS_CLZ32 > 0)                                                                                        // | || [B.1.2] TZ3_BI  ||
  return (uint8_t)__builtin_ctz((unsigned int)v);                                                                  // ==| || [B.1.2] TZ3_BR  ||
#else                                                                                                                // | || [B.1.2] TZ3_EL  ||
  uint8_t n = 0U;                                                                                                    // | || [B.1.2] TZ3_FN  ||
  while ((v & 1U) == 0U) {                                                                                           // | || [B.1.2] TZ3_LP  ||
    n = (uint8_t)(n + 1U);                                                                                           // | || [B.1.2] TZ3_IN  ||
    v >>= 1U;                                                                                                        // | || [B.1.2] TZ3_SH  ||
  }                                                                                                                  // | || [B.1.2] TZ3_ELP ||
  return n;                                                                                                        // ==| || [B.1.2] TZ3_FR  ||
#endif                                                                                                               // | || [B.1.2] TZ3_EN  ||
}                                                                                                                    // | || [B.1.2] END_TZ3 ||
/** @brief Count trailing zero bits in uint64_t; zero-input safe (returns 64 on v == 0). */                          // | || [B.1.2] DOC_TZ6 ||
OMNI_NODISCARD static inline uint8_t omni_ctz64(uint64_t v) OMNI_NOEXCEPT {                                          // | || [B.1.2] FN_TZ6  ||
  if (v == 0U) {                                                                                                     // | || [B.1.2] TZ6_Z   ||
    return (uint8_t)OMNI_BITS_MAX_SHIFT64;                                                                           // | || [B.1.2] TZ6_R64 ||
  }                                                                                                                  // | || [B.1.2] TZ6_EZ  ||
#if (OMNI_BITS_HAS_CLZ64 > 0)                                                                                        // | || [B.1.2] TZ6_BI  ||
  return (uint8_t)__builtin_ctzll((unsigned long long)v);                                                          // ==| || [B.1.2] TZ6_BR  ||
#else                                                                                                                // | || [B.1.2] TZ6_EL  ||
  uint8_t n = 0U;                                                                                                    // | || [B.1.2] TZ6_FN  ||
  while ((v & 1U) == 0U) {                                                                                           // | || [B.1.2] TZ6_LP  ||
    n = (uint8_t)(n + 1U);                                                                                           // | || [B.1.2] TZ6_IN  ||
    v >>= 1U;                                                                                                        // | || [B.1.2] TZ6_SH  ||
  }                                                                                                                  // | || [B.1.2] TZ6_ELP ||
  return n;                                                                                                        // ==| || [B.1.2] TZ6_FR  ||
#endif                                                                                                               // | || [B.1.2] TZ6_EN  ||
}                                                                                                                    // | || [B.1.2] END_TZ6 ||
/** @brief Count set bits (Hamming weight) in uint32_t across 0..32 bits. */                                         // | || [B.1.2] DOC_PC3 ||
OMNI_NODISCARD static inline uint8_t omni_popcount32(uint32_t v) OMNI_NOEXCEPT {                                     // | || [B.1.2] FN_PC3  ||
#if (OMNI_BITS_HAS_CLZ32 > 0)                                                                                        // | || [B.1.2] PC3_BI  ||
  return (uint8_t)__builtin_popcount((unsigned int)v);                                                             // ==| || [B.1.2] PC3_BR  ||
#else                                                                                                                // | || [B.1.2] PC3_EL  ||
  uint8_t n = 0U;                                                                                                    // | || [B.1.2] PC3_FN  ||
  while (v != 0U) {                                                                                                  // | || [B.1.2] PC3_LP  ||
    v &= (v - 1U);                                                                                                   // | || [B.1.2] PC3_CLR ||
    n = (uint8_t)(n + 1U);                                                                                           // | || [B.1.2] PC3_IN  ||
  }                                                                                                                  // | || [B.1.2] PC3_ELP ||
  return n;                                                                                                        // ==| || [B.1.2] PC3_FR  ||
#endif                                                                                                               // | || [B.1.2] PC3_EN  ||
}                                                                                                                    // | || [B.1.2] END_PC3 ||
/** @brief Count set bits (Hamming weight) in uint64_t across 0..64 bits. */                                         // | || [B.1.2] DOC_PC6 ||
OMNI_NODISCARD static inline uint8_t omni_popcount64(uint64_t v) OMNI_NOEXCEPT {                                     // | || [B.1.2] FN_PC6  ||
#if (OMNI_BITS_HAS_CLZ64 > 0)                                                                                        // | || [B.1.2] PC6_BI  ||
  return (uint8_t)__builtin_popcountll((unsigned long long)v);                                                     // ==| || [B.1.2] PC6_BR  ||
#else                                                                                                                // | || [B.1.2] PC6_EL  ||
  uint8_t n = 0U;                                                                                                    // | || [B.1.2] PC6_FN  ||
  while (v != 0U) {                                                                                                  // | || [B.1.2] PC6_LP  ||
    v &= (v - 1U);                                                                                                   // | || [B.1.2] PC6_CLR ||
    n = (uint8_t)(n + 1U);                                                                                           // | || [B.1.2] PC6_IN  ||
  }                                                                                                                  // | || [B.1.2] PC6_ELP ||
  return n;                                                                                                        // ==| || [B.1.2] PC6_FR  ||
#endif                                                                                                               // | || [B.1.2] PC6_EN  ||
}                                                                                                                    // | || [B.1.2] END_PC6 ||
/** @brief Return odd parity (popcount mod 2: 0 or 1) of uint32_t in O(1). */                                        // | || [B.1.2] DOC_PR3 ||
OMNI_NODISCARD static inline uint8_t omni_parity32(uint32_t v) OMNI_NOEXCEPT {                                       // | || [B.1.2] FN_PR3  ||
  return (uint8_t)(omni_popcount32(v) & 1U);                                                                       // ==| || [B.1.2] RT_PR3  ||
}                                                                                                                    // | || [B.1.2] END_PR3 ||
/** @brief Return odd parity (popcount mod 2: 0 or 1) of uint64_t in O(1). */                                        // | || [B.1.2] DOC_PR6 ||
OMNI_NODISCARD static inline uint8_t omni_parity64(uint64_t v) OMNI_NOEXCEPT {                                       // | || [B.1.2] FN_PR6  ||
  return (uint8_t)(omni_popcount64(v) & 1U);                                                                       // ==| || [B.1.2] RT_PR6  ||
}                                                                                                                    // | || [B.1.2] END_PR6 ||
/** @brief Zero-UB constant-expression 8-bit low-bit mask of width w (w >= 8 yields 0xFF). */                        // | || [B.1.2] DOC_MU8 ||
#define OMNI_BITS_MASK_U8(w) ((uint8_t)(OMNI_B_GE8_(w) ? OMNI_B_FF_ : OMNI_B_M8_(w)))                                // | || [B.1.2] MAC_M8  ||
/** @brief Zero-UB constant-expression 16-bit low-bit mask of width w (w >= 16 yields 0xFFFF). */                    // | || [B.1.2] DOC_M16 ||
#define OMNI_BITS_MASK_U16(w) ((uint16_t)(OMNI_B_GE16_(w) ? OMNI_B_F16_ : OMNI_B_M16_(w)))                           // | || [B.1.2] MAC_M16 ||
/** @brief Zero-UB constant-expression 32-bit low-bit mask of width w (w >= 32 -> 0xFFFFFFFF). */                    // | || [B.1.2] DOC_M32 ||
#define OMNI_BITS_MASK_U32(w) ((uint32_t)(OMNI_B_GE32_(w) ? OMNI_B_F32_ : OMNI_B_M32_(w)))                           // | || [B.1.2] MAC_M32 ||
/** @brief Zero-UB constant-expression 64-bit low-bit mask of width w (w >= 64 yields ~0ULL). */                     // | || [B.1.2] DOC_M64 ||
#define OMNI_BITS_MASK_U64(w) ((uint64_t)(OMNI_B_GE64_(w) ? OMNI_B_F64_ : OMNI_B_M64_(w)))                           // | || [B.1.2] MAC_M64 ||
/** @brief Zero-UB constant-expression 8-bit bitfield extract (shift >= 8 yields 0). */                              // | || [B.1.2] DOC_EX8 ||
#define OMNI_BITS_EXTRACT_U8(v, s, w) ((uint8_t)(OMNI_B_SR8_(v, s) & OMNI_BITS_MASK_U8(w)))                          // | || [B.1.2] MAC_E8  ||
/** @brief Zero-UB constant-expression 16-bit bitfield extract (shift >= 16 yields 0). */                            // | || [B.1.2] DOC_E16 ||
#define OMNI_BITS_EXTRACT_U16(v, s, w) ((uint16_t)(OMNI_B_SR16_(v, s) & OMNI_BITS_MASK_U16(w)))                      // | || [B.1.2] MAC_E16 ||
/** @brief Zero-UB constant-expression 32-bit bitfield extract (shift >= 32 yields 0). */                            // | || [B.1.2] DOC_E32 ||
#define OMNI_BITS_EXTRACT_U32(v, s, w) ((uint32_t)(OMNI_B_SR32_(v, s) & OMNI_BITS_MASK_U32(w)))                      // | || [B.1.2] MAC_E32 ||
/** @brief Zero-UB constant-expression 64-bit bitfield extract (shift >= 64 yields 0). */                            // | || [B.1.2] DOC_E64 ||
#define OMNI_BITS_EXTRACT_U64(v, s, w) ((uint64_t)(OMNI_B_SR64_(v, s) & OMNI_BITS_MASK_U64(w)))                      // | || [B.1.2] MAC_E64 ||
/** @brief Zero-UB constant-expression 8-bit bitfield insert preserving untouched bits. */                           // | || [B.1.2] DOC_IN8 ||
#define OMNI_BITS_INSERT_U8(d, v, s, w) ((uint8_t)(OMNI_B_C8_(d, s, w) | OMNI_B_L8_(v, s, w)))                       // | || [B.1.2] MAC_I8  ||
/** @brief Zero-UB constant-expression 16-bit bitfield insert preserving untouched bits. */                          // | || [B.1.2] DOC_I16 ||
#define OMNI_BITS_INSERT_U16(d, v, s, w) ((uint16_t)(OMNI_B_C16_(d, s, w) | OMNI_B_L16_(v, s, w)))                   // | || [B.1.2] MAC_I16 ||
/** @brief Zero-UB constant-expression 32-bit bitfield insert preserving untouched bits. */                          // | || [B.1.2] DOC_I32 ||
#define OMNI_BITS_INSERT_U32(d, v, s, w) ((uint32_t)(OMNI_B_C32_(d, s, w) | OMNI_B_L32_(v, s, w)))                   // | || [B.1.2] MAC_I32 ||
/** @brief Zero-UB constant-expression 64-bit bitfield insert preserving untouched bits. */                          // | || [B.1.2] DOC_I64 ||
#define OMNI_BITS_INSERT_U64(d, v, s, w) ((uint64_t)(OMNI_B_C64_(d, s, w) | OMNI_B_L64_(v, s, w)))                   // | || [B.1.2] MAC_I64 ||
/** @brief Checked 64-bit left shift trapping shift >= 64 or OMNI_NULL sink as -1:ROLLBACK. */                       // | || [B.1.2] DOC_SHL ||
OMNI_NODISCARD static inline enum omnicode_bits_status omni_bits_shl64_checked(                                      // | || [B.1.2] FN_SHL  ||
    uint64_t val,                                                                                                    // | || [B.1.2] SHL_P1  ||
    uint8_t shift,                                                                                                   // | || [B.1.2] SHL_P2  ||
    uint64_t *OMNI_RESTRICT out_val                                                                                  // | || [B.1.2] SHL_P3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] SHL_OPN ||
  OMNI_THROW_IF(                                                                                                     // | || [B.1.2] SHL_TH1 ||
      (out_val == OMNI_NULL) || ((unsigned int)shift >= OMNI_BITS_MAX_SHIFT64), OMNI_BITS_ROLLBACK);                 // | || [B.1.2] SHL_TH2 ||
  *out_val = val << shift;                                                                                           // | || [B.1.2] SHL_WR  ||
  return OMNI_BITS_PROCEED;                                                                                        // ==| || [B.1.2] SHL_OK  ||
}                                                                                                                    // | || [B.1.2] END_SHL ||
/** @brief Checked 64-bit right shift trapping shift >= 64 or OMNI_NULL sink as -1:ROLLBACK. */                      // | || [B.1.2] DOC_SHR ||
OMNI_NODISCARD static inline enum omnicode_bits_status omni_bits_shr64_checked(                                      // | || [B.1.2] FN_SHR  ||
    uint64_t val,                                                                                                    // | || [B.1.2] SHR_P1  ||
    uint8_t shift,                                                                                                   // | || [B.1.2] SHR_P2  ||
    uint64_t *OMNI_RESTRICT out_val                                                                                  // | || [B.1.2] SHR_P3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] SHR_OPN ||
  OMNI_THROW_IF(                                                                                                     // | || [B.1.2] SHR_TH1 ||
      (out_val == OMNI_NULL) || ((unsigned int)shift >= OMNI_BITS_MAX_SHIFT64), OMNI_BITS_ROLLBACK);                 // | || [B.1.2] SHR_TH2 ||
  *out_val = val >> shift;                                                                                           // | || [B.1.2] SHR_WR  ||
  return OMNI_BITS_PROCEED;                                                                                        // ==| || [B.1.2] SHR_OK  ||
}                                                                                                                    // | || [B.1.2] END_SHR ||
/** @brief Zero-UB branchless 32-bit rotate-left (mod 32; safe at shift == 0 and >= 32). */                          // | || [B.1.2] DOC_RL3 ||
OMNI_NODISCARD static inline uint32_t omni_rotl32(uint32_t v, uint8_t shift) OMNI_NOEXCEPT {                         // | || [B.1.2] FN_RL3  ||
  const unsigned int k = OMNI_B_S31_(shift);                                                                         // | || [B.1.2] RL3_K   ||
  const unsigned int rk = OMNI_B_S31_(OMNI_BITS_MAX_SHIFT32 - k);                                                    // | || [B.1.2] RL3_RK  ||
  return (v << k) | (v >> rk);                                                                                     // ==| || [B.1.2] RL3_RET ||
}                                                                                                                    // | || [B.1.2] END_RL3 ||
/** @brief Zero-UB branchless 32-bit rotate-right (mod 32; safe at shift == 0 and >= 32). */                         // | || [B.1.2] DOC_RR3 ||
OMNI_NODISCARD static inline uint32_t omni_rotr32(uint32_t v, uint8_t shift) OMNI_NOEXCEPT {                         // | || [B.1.2] FN_RR3  ||
  const unsigned int k = OMNI_B_S31_(shift);                                                                         // | || [B.1.2] RR3_K   ||
  const unsigned int lk = OMNI_B_S31_(OMNI_BITS_MAX_SHIFT32 - k);                                                    // | || [B.1.2] RR3_LK  ||
  return (v >> k) | (v << lk);                                                                                     // ==| || [B.1.2] RR3_RET ||
}                                                                                                                    // | || [B.1.2] END_RR3 ||
/** @brief Zero-UB branchless 64-bit rotate-left (mod 64; safe at shift == 0 and >= 64). */                          // | || [B.1.2] DOC_RL6 ||
OMNI_NODISCARD static inline uint64_t omni_rotl64(uint64_t v, uint8_t shift) OMNI_NOEXCEPT {                         // | || [B.1.2] FN_RL6  ||
  const unsigned int k = OMNI_B_S63_(shift);                                                                         // | || [B.1.2] RL6_K   ||
  const unsigned int rk = OMNI_B_S63_(OMNI_BITS_MAX_SHIFT64 - k);                                                    // | || [B.1.2] RL6_RK  ||
  return (v << k) | (v >> rk);                                                                                     // ==| || [B.1.2] RL6_RET ||
}                                                                                                                    // | || [B.1.2] END_RL6 ||
/** @brief Zero-UB branchless 64-bit rotate-right (mod 64; safe at shift == 0 and >= 64). */                         // | || [B.1.2] DOC_RR6 ||
OMNI_NODISCARD static inline uint64_t omni_rotr64(uint64_t v, uint8_t shift) OMNI_NOEXCEPT {                         // | || [B.1.2] FN_RR6  ||
  const unsigned int k = OMNI_B_S63_(shift);                                                                         // | || [B.1.2] RR6_K   ||
  const unsigned int lk = OMNI_B_S63_(OMNI_BITS_MAX_SHIFT64 - k);                                                    // | || [B.1.2] RR6_LK  ||
  return (v >> k) | (v << lk);                                                                                     // ==| || [B.1.2] RR6_RET ||
}                                                                                                                    // | || [B.1.2] END_RR6 ||
/** @brief Constant-expression power-of-two predicate for unsigned 64-bit values (0 -> false). */                    // | || [B.1.2] DOC_PW2 ||
#define OMNI_IS_POW2_U64(x) (OMNI_B_U64_(x) != 0U && (OMNI_B_U64_(x) & (OMNI_B_U64_(x) - 1U)) == 0U)                 // | || [B.1.2] MAC_P2  ||
/** @brief Return true iff 32-bit unsigned integer x is a strict power of two (x > 0). */                            // | || [B.1.2] DOC_P32 ||
OMNI_NODISCARD static inline bool omni_is_pow2_u32(uint32_t x) OMNI_NOEXCEPT {                                       // | || [B.1.2] FN_P32  ||
  return (x != 0U) && ((x & (x - 1U)) == 0U);                                                                      // ==| || [B.1.2] RT_P32  ||
}                                                                                                                    // | || [B.1.2] END_P32 ||
/** @brief Return true iff 64-bit unsigned integer x is a strict power of two (x > 0). */                            // | || [B.1.2] DOC_P64 ||
OMNI_NODISCARD static inline bool omni_is_pow2_u64(uint64_t x) OMNI_NOEXCEPT {                                       // | || [B.1.2] FN_P64  ||
  return (x != 0U) && ((x & (x - 1U)) == 0U);                                                                      // ==| || [B.1.2] RT_P64  ||
}                                                                                                                    // | || [B.1.2] END_P64 ||
/** @brief Return true iff size_t x is a strict power of two (x > 0). */                                             // | || [B.1.2] DOC_PSZ ||
OMNI_NODISCARD static inline bool omni_is_pow2_size(size_t x) OMNI_NOEXCEPT {                                        // | || [B.1.2] FN_PSZ  ||
  return (x != 0U) && ((x & (x - 1U)) == 0U);                                                                      // ==| || [B.1.2] RT_PSZ  ||
}                                                                                                                    // | || [B.1.2] END_PSZ ||
/** @brief Round val down to nearest multiple of pow2 align; returns 0 if align is not pow2. */                      // | || [B.1.2] DOC_ADN ||
OMNI_NODISCARD static inline size_t omni_align_down_size(size_t val, size_t align) OMNI_NOEXCEPT {                   // | || [B.1.2] FN_ADN  ||
  if (!omni_is_pow2_size(align)) {                                                                                   // | || [B.1.2] ADN_CHK ||
    return 0U;                                                                                                       // | || [B.1.2] ADN_RT0 ||
  }                                                                                                                  // | || [B.1.2] ADN_ECH ||
  return val & (~(align - 1U));                                                                                    // ==| || [B.1.2] ADN_RET ||
}                                                                                                                    // | || [B.1.2] END_ADN ||
/** @brief Overflow-checked round up to pow2 align: +1 PROCEED, -1 ROLLBACK on non-pow2/wrap. */                     // | || [B.1.2] DOC_AUP ||
OMNI_NODISCARD static inline enum omnicode_bits_status omni_align_up_size(                                           // | || [B.1.2] FN_AUP  ||
    size_t val,                                                                                                      // | || [B.1.2] AUP_P1  ||
    size_t align,                                                                                                    // | || [B.1.2] AUP_P2  ||
    size_t *OMNI_RESTRICT out_aligned                                                                                // | || [B.1.2] AUP_P3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] AUP_OPN ||
  size_t mask;                                                                                                       // | || [B.1.2] AUP_MSK ||
  OMNI_THROW_IF((out_aligned == OMNI_NULL) || !omni_is_pow2_size(align), OMNI_BITS_ROLLBACK);                        // | || [B.1.2] AUP_TH1 ||
  mask = align - 1U;                                                                                                 // | || [B.1.2] AUP_SM  ||
  OMNI_THROW_IF(val > (OMNI_B_SIZE_MAX_ - mask), OMNI_BITS_ROLLBACK);                                                // | || [B.1.2] AUP_OVF ||
  *out_aligned = (val + mask) & (~mask);                                                                             // | || [B.1.2] AUP_WR  ||
  return OMNI_BITS_PROCEED;                                                                                        // ==| || [B.1.2] AUP_OK  ||
}                                                                                                                    // | || [B.1.2] END_AUP ||
/** @brief Return true iff non-null pointer ptr is aligned to pow2 byte boundary align. */                           // | || [B.1.2] DOC_APT ||
OMNI_NODISCARD static inline bool omni_is_aligned_ptr(const void *ptr, size_t align) OMNI_NOEXCEPT {                 // | || [B.1.2] FN_APT  ||
  if ((ptr == OMNI_NULL) || !omni_is_pow2_size(align)) {                                                             // | || [B.1.2] APT_CHK ||
    return false;                                                                                                    // | || [B.1.2] APT_RT0 ||
  }                                                                                                                  // | || [B.1.2] APT_ECH ||
  return (((uintptr_t)ptr) & ((uintptr_t)(align - 1U))) == 0U;                                                     // ==| || [B.1.2] APT_RET ||
}                                                                                                                    // | || [B.1.2] END_APT ||
/** @brief Return true iff 64-bit physical address val is aligned to pow2 boundary align. */                         // | || [B.1.2] DOC_IA6 ||
OMNI_NODISCARD static inline bool omni_is_aligned_u64(uint64_t val, uint64_t align) OMNI_NOEXCEPT {                  // | || [B.1.2] FN_IA6  ||
  if (!omni_is_pow2_u64(align)) { return false; }                                                                    // | || [B.1.2] IA6_CHK ||
  return (val & (align - 1U)) == 0U;                                                                               // ==| || [B.1.2] IA6_RET ||
}                                                                                                                    // | || [B.1.2] END_IA6 ||
/** @brief Round 64-bit physical address val down to pow2 align; returns 0 if align not pow2. */                     // | || [B.1.2] DOC_AD6 ||
OMNI_NODISCARD static inline uint64_t                                                                                // | || [B.1.2] RT_AD6  ||
omni_align_down_u64(uint64_t val, uint64_t align) OMNI_NOEXCEPT {                                                    // | || [B.1.2] FN_AD6  ||
  if (!omni_is_pow2_u64(align)) { return 0U; }                                                                       // | || [B.1.2] AD6_CHK ||
  return val & (~(align - 1U));                                                                                    // ==| || [B.1.2] AD6_RET ||
}                                                                                                                    // | || [B.1.2] END_AD6 ||
/** @brief Overflow-checked 64-bit physical-address round-up; Validate-Before-Write (-1 on wrap). */                 // | || [B.1.2] DOC_AU6 ||
OMNI_NODISCARD static inline enum omnicode_bits_status omni_align_up_u64(                                            // | || [B.1.2] FN_AU61 ||
    uint64_t val, uint64_t align, uint64_t *OMNI_RESTRICT out_aligned) OMNI_NOEXCEPT {                               // | || [B.1.2] FN_AU62 ||
  uint64_t mask;                                                                                                     // | || [B.1.2] AU6_MSK ||
  OMNI_THROW_IF((out_aligned == OMNI_NULL) || !omni_is_pow2_u64(align), OMNI_BITS_ROLLBACK);                         // | || [B.1.2] AU6_TH1 ||
  mask = align - 1U;                                                                                                 // | || [B.1.2] AU6_SM  ||
  OMNI_THROW_IF(val > (OMNI_B_F64_ - mask), OMNI_BITS_ROLLBACK);                                                     // | || [B.1.2] AU6_OVF ||
  *out_aligned = (val + mask) & (~mask);                                                                             // | || [B.1.2] AU6_WR  ||
  return OMNI_BITS_PROCEED;                                                                                        // ==| || [B.1.2] AU6_OK  ||
}                                                                                                                    // | || [B.1.2] END_AU6 ||
/** @brief Checked uint64_t addition; Validate-Before-Write (-1 ROLLBACK on overflow/NULL). */                       // | || [B.1.2] DOC_CA6 ||
OMNI_NODISCARD static inline enum omnicode_bits_status omni_add_u64_checked(                                         // | || [B.1.2] FN_CA61 ||
    uint64_t a, uint64_t b, uint64_t *OMNI_RESTRICT out) OMNI_NOEXCEPT {                                             // | || [B.1.2] FN_CA62 ||
  OMNI_THROW_IF((out == OMNI_NULL) || (a > (OMNI_B_F64_ - b)), OMNI_BITS_ROLLBACK);                                  // | || [B.1.2] CA6_CHK ||
  *out = a + b;                                                                                                      // | || [B.1.2] CA6_WR  ||
  return OMNI_BITS_PROCEED;                                                                                        // ==| || [B.1.2] CA6_OK  ||
}                                                                                                                    // | || [B.1.2] END_CA6 ||
/** @brief Checked uint64_t subtraction; Validate-Before-Write (-1 ROLLBACK on underflow/NULL). */                   // | || [B.1.2] DOC_CS6 ||
OMNI_NODISCARD static inline enum omnicode_bits_status omni_sub_u64_checked(                                         // | || [B.1.2] FN_CS61 ||
    uint64_t a, uint64_t b, uint64_t *OMNI_RESTRICT out) OMNI_NOEXCEPT {                                             // | || [B.1.2] FN_CS62 ||
  OMNI_THROW_IF((out == OMNI_NULL) || (a < b), OMNI_BITS_ROLLBACK);                                                  // | || [B.1.2] CS6_CHK ||
  *out = a - b;                                                                                                      // | || [B.1.2] CS6_WR  ||
  return OMNI_BITS_PROCEED;                                                                                        // ==| || [B.1.2] CS6_OK  ||
}                                                                                                                    // | || [B.1.2] END_CS6 ||
/** @brief Portable 32x32->128b widening uint64_t multiply (zero __int128, atomic on NULL). */                       // | || [B.1.2] DOC_MW6 ||
OMNI_NODISCARD static inline enum omnicode_bits_status omni_mul_u64_wide(                                            // | || [B.1.2] FN_MW61 ||
    uint64_t a, uint64_t b, uint64_t *OMNI_RESTRICT out_hi,                                                          // | || [B.1.2] FN_MW62 ||
    uint64_t *OMNI_RESTRICT out_lo) OMNI_NOEXCEPT {                                                                  // | || [B.1.2] FN_MW63 ||
  const uint64_t a_lo = a & (uint64_t)OMNI_B_F32_;                                                                   // | || [B.1.2] MW6_AL  ||
  const uint64_t a_hi = a >> OMNI_BITS_SH_32;                                                                        // | || [B.1.2] MW6_AH  ||
  const uint64_t b_lo = b & (uint64_t)OMNI_B_F32_;                                                                   // | || [B.1.2] MW6_BL  ||
  const uint64_t b_hi = b >> OMNI_BITS_SH_32;                                                                        // | || [B.1.2] MW6_BH  ||
  const uint64_t p0 = a_lo * b_lo;                                                                                   // | || [B.1.2] MW6_P0  ||
  const uint64_t p1 = a_lo * b_hi;                                                                                   // | || [B.1.2] MW6_P1  ||
  const uint64_t p2 = a_hi * b_lo;                                                                                   // | || [B.1.2] MW6_P2  ||
  const uint64_t p3 = a_hi * b_hi;                                                                                   // | || [B.1.2] MW6_P3  ||
  const uint64_t mid = (p0 >> OMNI_BITS_SH_32)                                                                       // | || [B.1.2] MW6_MD1 ||
      + (p1 & (uint64_t)OMNI_B_F32_) + (p2 & (uint64_t)OMNI_B_F32_);                                                 // | || [B.1.2] MW6_MD2 ||
  OMNI_THROW_IF((out_hi == OMNI_NULL) || (out_lo == OMNI_NULL), OMNI_BITS_ROLLBACK);                                 // | || [B.1.2] MW6_NUL ||
  *out_lo = (p0 & (uint64_t)OMNI_B_F32_) | (mid << OMNI_BITS_SH_32);                                                 // | || [B.1.2] MW6_WLO ||
  *out_hi = p3 + (p1 >> OMNI_BITS_SH_32)                                                                             // | || [B.1.2] MW6_WH1 ||
      + (p2 >> OMNI_BITS_SH_32) + (mid >> OMNI_BITS_SH_32);                                                          // | || [B.1.2] MW6_WH2 ||
  return OMNI_BITS_PROCEED;                                                                                        // ==| || [B.1.2] MW6_OK  ||
}                                                                                                                    // | || [B.1.2] END_MW6 ||
/** @brief Exact 128-bit by 64-bit unsigned restoring division (zero __int128, optional rem). */                     // | || [B.1.2] DOC_D12 ||
OMNI_NODISCARD static inline enum omnicode_bits_status omni_div_u128_by_u64(                                         // | || [B.1.2] FN_D12A ||
    uint64_t hi, uint64_t lo, uint64_t den, uint64_t *OMNI_RESTRICT out_quo,                                         // | || [B.1.2] FN_D12B ||
    uint64_t *OMNI_RESTRICT out_rem) OMNI_NOEXCEPT {                                                                 // | || [B.1.2] FN_D12C ||
  uint64_t rem = hi;                                                                                                 // | || [B.1.2] D12_RM  ||
  uint64_t quo = 0U;                                                                                                 // | || [B.1.2] D12_QU  ||
  unsigned int bit = 0U;                                                                                             // | || [B.1.2] D12_BT  ||
  OMNI_THROW_IF((out_quo == OMNI_NULL) || (den == 0U) || (hi >= den), OMNI_BITS_ROLLBACK);                           // | || [B.1.2] D12_CHK ||
  if (hi == 0U) {                                                                                                    // | || [B.1.2] D12_FST ||
    *out_quo = lo / den;                                                                                             // | || [B.1.2] D12_FDV ||
    if (out_rem != OMNI_NULL) { *out_rem = lo % den; }                                                               // | || [B.1.2] D12_FRM ||
    return OMNI_BITS_PROCEED;                                                                                        // | || [B.1.2] D12_FOK ||
  }                                                                                                                  // | || [B.1.2] D12_EFS ||
  for (bit = 0U; bit < OMNI_BITS_MAX_SHIFT64; ++bit) {                                                               // | || [B.1.2] D12_LP  ||
    const uint64_t carry = rem >> OMNI_BITS_SH_MASK63;                                                               // | || [B.1.2] D12_CRY ||
    const uint64_t nxt = (lo >> (OMNI_BITS_SH_MASK63 - bit)) & (uint64_t)1U;                                         // | || [B.1.2] D12_NXT ||
    rem = (rem << 1U) | nxt;                                                                                         // | || [B.1.2] D12_SHF ||
    quo <<= 1U;                                                                                                      // | || [B.1.2] D12_QSH ||
    if ((carry != 0U) || (rem >= den)) {                                                                             // | || [B.1.2] D12_CMP ||
      rem -= den;                                                                                                    // | || [B.1.2] D12_SUB ||
      quo |= (uint64_t)1U;                                                                                           // | || [B.1.2] D12_SET ||
    }                                                                                                                // | || [B.1.2] D12_ECM ||
  }                                                                                                                  // | || [B.1.2] D12_ELP ||
  *out_quo = quo;                                                                                                    // | || [B.1.2] D12_WQ  ||
  if (out_rem != OMNI_NULL) { *out_rem = rem; }                                                                      // | || [B.1.2] D12_WR  ||
  return OMNI_BITS_PROCEED;                                                                                        // ==| || [B.1.2] D12_OK  ||
}                                                                                                                    // | || [B.1.2] END_D12 ||
/** @brief Portable 64-bit checked multiply via omni_mul_u64_wide (zero __int128, atomic). */                        // | || [B.1.2] DOC_CM6 ||
OMNI_NODISCARD static inline enum omnicode_bits_status omni_mul_u64_checked(                                         // | || [B.1.2] FN_CM61 ||
    uint64_t a, uint64_t b, uint64_t *OMNI_RESTRICT out) OMNI_NOEXCEPT {                                             // | || [B.1.2] FN_CM62 ||
  uint64_t hi = 0U;                                                                                                  // | || [B.1.2] CM6_HI  ||
  uint64_t lo = 0U;                                                                                                  // | || [B.1.2] CM6_LO  ||
  OMNI_THROW_IF(out == OMNI_NULL, OMNI_BITS_ROLLBACK);                                                               // | || [B.1.2] CM6_CK1 ||
  OMNI_THROW_IF(omni_mul_u64_wide(a, b, &hi, &lo) != OMNI_BITS_PROCEED, OMNI_BITS_ROLLBACK);                         // | || [B.1.2] CM6_CK2 ||
  OMNI_THROW_IF(hi != 0U, OMNI_BITS_ROLLBACK);                                                                       // | || [B.1.2] CM6_CK3 ||
  *out = lo;                                                                                                         // | || [B.1.2] CM6_WR  ||
  return OMNI_BITS_PROCEED;                                                                                        // ==| || [B.1.2] CM6_OK  ||
}                                                                                                                    // | || [B.1.2] END_CM6 ||
/** @brief Checked signed int64_t addition; zero UB, Validate-Before-Write (-1 on overflow). */                      // | || [B.1.2] DOC_AI6 ||
OMNI_NODISCARD static inline enum omnicode_bits_status omni_add_i64_checked(                                         // | || [B.1.2] FN_AI61 ||
    int64_t a, int64_t b, int64_t *OMNI_RESTRICT out) OMNI_NOEXCEPT {                                                // | || [B.1.2] FN_AI62 ||
  OMNI_THROW_IF(out == OMNI_NULL, OMNI_BITS_ROLLBACK);                                                               // | || [B.1.2] AI6_NUL ||
  OMNI_THROW_IF(((b > (int64_t)0) && (a > (OMNI_B_I64_MAX_ - b)))                                                    // | || [B.1.2] AI6_OV1 ||
      || ((b < (int64_t)0) && (a < (OMNI_B_I64_MIN_ - b))), OMNI_BITS_ROLLBACK);                                     // | || [B.1.2] AI6_OV2 ||
  *out = a + b;                                                                                                      // | || [B.1.2] AI6_WR  ||
  return OMNI_BITS_PROCEED;                                                                                        // ==| || [B.1.2] AI6_OK  ||
}                                                                                                                    // | || [B.1.2] END_AI6 ||
/** @brief Checked signed int64_t subtraction; zero UB, Validate-Before-Write (-1 on wrap). */                       // | || [B.1.2] DOC_SI6 ||
OMNI_NODISCARD static inline enum omnicode_bits_status omni_sub_i64_checked(                                         // | || [B.1.2] FN_SI61 ||
    int64_t a, int64_t b, int64_t *OMNI_RESTRICT out) OMNI_NOEXCEPT {                                                // | || [B.1.2] FN_SI62 ||
  OMNI_THROW_IF(out == OMNI_NULL, OMNI_BITS_ROLLBACK);                                                               // | || [B.1.2] SI6_NUL ||
  OMNI_THROW_IF(((b < (int64_t)0) && (a > (OMNI_B_I64_MAX_ + b)))                                                    // | || [B.1.2] SI6_OV1 ||
      || ((b > (int64_t)0) && (a < (OMNI_B_I64_MIN_ + b))), OMNI_BITS_ROLLBACK);                                     // | || [B.1.2] SI6_OV2 ||
  *out = a - b;                                                                                                      // | || [B.1.2] SI6_WR  ||
  return OMNI_BITS_PROCEED;                                                                                        // ==| || [B.1.2] SI6_OK  ||
}                                                                                                                    // | || [B.1.2] END_SI6 ||
/** @brief Euclidean floor division/mod for signed int64_t (den > 0 -> 0 <= rem < den, 0 UB). */                     // | || [B.1.2] DOC_EUC ||
OMNI_NODISCARD static inline enum omnicode_bits_status omni_divmod_floor_i64(                                        // | || [B.1.2] FN_EU1  ||
    int64_t num, int64_t den, int64_t *OMNI_RESTRICT out_quo,                                                        // | || [B.1.2] FN_EU2  ||
    int64_t *OMNI_RESTRICT out_rem) OMNI_NOEXCEPT {                                                                  // | || [B.1.2] FN_EU3  ||
  int64_t q = 0;                                                                                                     // | || [B.1.2] EU_Q    ||
  int64_t r = 0;                                                                                                     // | || [B.1.2] EU_R    ||
  OMNI_THROW_IF((den <= (int64_t)0) || ((out_quo == OMNI_NULL) && (out_rem == OMNI_NULL)),                           // | || [B.1.2] EU_CHK1 ||
      OMNI_BITS_ROLLBACK);                                                                                           // | || [B.1.2] EU_CHK2 ||
  q = num / den;                                                                                                     // | || [B.1.2] EU_DIV  ||
  r = num % den;                                                                                                     // | || [B.1.2] EU_MOD  ||
  if (r < (int64_t)0) {                                                                                              // | || [B.1.2] EU_NEG  ||
    r += den;                                                                                                        // | || [B.1.2] EU_RAD  ||
    q -= (int64_t)1;                                                                                                 // | || [B.1.2] EU_QSB  ||
  }                                                                                                                  // | || [B.1.2] EU_ENG  ||
  if (out_quo != OMNI_NULL) { *out_quo = q; }                                                                        // | || [B.1.2] EU_WQ   ||
  if (out_rem != OMNI_NULL) { *out_rem = r; }                                                                        // | || [B.1.2] EU_WR   ||
  return OMNI_BITS_PROCEED;                                                                                        // ==| || [B.1.2] EU_OK   ||
}                                                                                                                    // | || [B.1.2] END_EUC ||
/** @brief Saturating uint64_t addition clamping at UINT64_MAX instead of wrapping. */                               // | || [B.1.2] DOC_SA6 ||
OMNI_NODISCARD static inline uint64_t omni_add_u64_sat(uint64_t a, uint64_t b) OMNI_NOEXCEPT {                       // | || [B.1.2] FN_SA6  ||
  return (a > (OMNI_B_F64_ - b)) ? OMNI_B_F64_ : (a + b);                                                          // ==| || [B.1.2] SA6_RET ||
}                                                                                                                    // | || [B.1.2] END_SA6 ||
/** @brief Saturating uint64_t subtraction clamping at 0 instead of underflowing. */                                 // | || [B.1.2] DOC_SS6 ||
OMNI_NODISCARD static inline uint64_t omni_sub_u64_sat(uint64_t a, uint64_t b) OMNI_NOEXCEPT {                       // | || [B.1.2] FN_SS6  ||
  return (a < b) ? 0U : (a - b);                                                                                   // ==| || [B.1.2] SS6_RET ||
}                                                                                                                    // | || [B.1.2] END_SS6 ||
/** @brief Checked size_t addition; Validate-Before-Write (-1 ROLLBACK on overflow/NULL). */                         // | || [B.1.2] DOC_ASZ ||
OMNI_NODISCARD static inline enum omnicode_bits_status omni_add_size_checked(                                        // | || [B.1.2] FN_ASZ1 ||
    size_t a, size_t b, size_t *OMNI_RESTRICT out) OMNI_NOEXCEPT {                                                   // | || [B.1.2] FN_ASZ2 ||
  OMNI_THROW_IF((out == OMNI_NULL) || (a > (OMNI_B_SIZE_MAX_ - b)), OMNI_BITS_ROLLBACK);                             // | || [B.1.2] ASZ_CHK ||
  *out = a + b;                                                                                                      // | || [B.1.2] ASZ_WR  ||
  return OMNI_BITS_PROCEED;                                                                                        // ==| || [B.1.2] ASZ_OK  ||
}                                                                                                                    // | || [B.1.2] END_ASZ ||
/** @brief Checked size_t multiply via portable 64-bit product; Validate-Before-Write. */                            // | || [B.1.2] DOC_MSZ ||
OMNI_NODISCARD static inline enum omnicode_bits_status omni_mul_size_checked(                                        // | || [B.1.2] FN_MSZ1 ||
    size_t a, size_t b, size_t *OMNI_RESTRICT out) OMNI_NOEXCEPT {                                                   // | || [B.1.2] FN_MSZ2 ||
  uint64_t prod64 = 0U;                                                                                              // | || [B.1.2] MSZ_P64 ||
  OMNI_THROW_IF(out == OMNI_NULL, OMNI_BITS_ROLLBACK);                                                               // | || [B.1.2] MSZ_NUL ||
  OMNI_THROW_IF(omni_mul_u64_checked((uint64_t)a, (uint64_t)b, &prod64) != OMNI_BITS_PROCEED,                        // | || [B.1.2] MSZ_CK1 ||
      OMNI_BITS_ROLLBACK);                                                                                           // | || [B.1.2] MSZ_CK2 ||
  OMNI_THROW_IF(prod64 > (uint64_t)OMNI_B_SIZE_MAX_, OMNI_BITS_ROLLBACK);                                            // | || [B.1.2] MSZ_RNG ||
  *out = (size_t)prod64;                                                                                             // | || [B.1.2] MSZ_WR  ||
  return OMNI_BITS_PROCEED;                                                                                        // ==| || [B.1.2] MSZ_OK  ||
}                                                                                                                    // | || [B.1.2] END_MSZ ||
/** @brief Overflow-free ceiling division ceil(num / den); Validate-Before-Write (-1 on den==0). */                  // | || [B.1.2] DOC_DC6 ||
OMNI_NODISCARD static inline enum omnicode_bits_status omni_div_ceil_u64(                                            // | || [B.1.2] FN_DC61 ||
    uint64_t num, uint64_t den, uint64_t *OMNI_RESTRICT out) OMNI_NOEXCEPT {                                         // | || [B.1.2] FN_DC62 ||
  OMNI_THROW_IF((out == OMNI_NULL) || (den == 0U), OMNI_BITS_ROLLBACK);                                              // | || [B.1.2] DC6_CHK ||
  *out = (num == 0U) ? 0U : (((num - 1U) / den) + 1U);                                                               // | || [B.1.2] DC6_WR  ||
  return OMNI_BITS_PROCEED;                                                                                        // ==| || [B.1.2] DC6_OK  ||
}                                                                                                                    // | || [B.1.2] END_DC6 ||
/** @brief Return minimum of two uint64_t values without macro double-evaluation hazards. */                         // | || [B.1.2] DOC_MN6 ||
OMNI_NODISCARD static inline uint64_t omni_min_u64(uint64_t a, uint64_t b) OMNI_NOEXCEPT {                           // | || [B.1.2] FN_MN6  ||
  return (a < b) ? a : b;                                                                                          // ==| || [B.1.2] MN6_RET ||
}                                                                                                                    // | || [B.1.2] END_MN6 ||
/** @brief Return maximum of two uint64_t values without macro double-evaluation hazards. */                         // | || [B.1.2] DOC_MX6 ||
OMNI_NODISCARD static inline uint64_t omni_max_u64(uint64_t a, uint64_t b) OMNI_NOEXCEPT {                           // | || [B.1.2] FN_MX6  ||
  return (a > b) ? a : b;                                                                                          // ==| || [B.1.2] MX6_RET ||
}                                                                                                                    // | || [B.1.2] END_MX6 ||
/** @brief Clamp uint64_t val cleanly into [lo..hi] (if lo > hi, returns lo). */                                     // | || [B.1.2] DOC_CL6 ||
OMNI_NODISCARD static inline uint64_t omni_clamp_u64(                                                                // | || [B.1.2] FN_CL61 ||
    uint64_t val, uint64_t lo, uint64_t hi) OMNI_NOEXCEPT {                                                          // | || [B.1.2] FN_CL62 ||
  if (val < lo) { return lo; }                                                                                       // | || [B.1.2] CL6_LO  ||
  if (val > hi) { return (lo > hi) ? lo : hi; }                                                                      // | || [B.1.2] CL6_HI  ||
  return val;                                                                                                      // ==| || [B.1.2] CL6_RET ||
}                                                                                                                    // | || [B.1.2] END_CL6 ||
/** @brief Saturating uint16_t addition clamping cleanly at 0xFFFF instead of wrapping. */                           // | || [B.1.2] DOC_S16 ||
OMNI_NODISCARD static inline uint16_t omni_add_u16_sat(uint16_t a, uint16_t b) OMNI_NOEXCEPT {                       // | || [B.1.2] FN_S16  ||
  const uint32_t sum = (uint32_t)a + (uint32_t)b;                                                                    // | || [B.1.2] S16_SUM ||
  return (sum > (uint32_t)OMNI_B_F16_) ? (uint16_t)OMNI_B_F16_ : (uint16_t)sum;                                    // ==| || [B.1.2] S16_RET ||
}                                                                                                                    // | || [B.1.2] END_S16 ||
/** @brief Compute floor(log2(v)) in [0..63] via omni_clz64; zero-input safe (returns 0 on 0). */                    // | || [B.1.2] DOC_LG6 ||
OMNI_NODISCARD static inline uint8_t omni_log2_floor_u64(uint64_t v) OMNI_NOEXCEPT {                                 // | || [B.1.2] FN_LG6  ||
  if (v == 0U) { return 0U; }                                                                                        // | || [B.1.2] LG6_Z0  ||
  return (uint8_t)((unsigned int)OMNI_BITS_SH_MASK63 - (unsigned int)omni_clz64(v));                               // ==| || [B.1.2] LG6_RET ||
}                                                                                                                    // | || [B.1.2] END_LG6 ||
/** @brief Checked next power of two >= v (0 -> 1; v > 2^63 -> -1:ROLLBACK, atomic). */                              // | || [B.1.2] DOC_NP6 ||
OMNI_NODISCARD static inline enum omnicode_bits_status omni_next_pow2_u64(                                           // | || [B.1.2] FN_NP61 ||
    uint64_t v, uint64_t *OMNI_RESTRICT out) OMNI_NOEXCEPT {                                                         // | || [B.1.2] FN_NP62 ||
  OMNI_THROW_IF((out == OMNI_NULL) || (v > OMNI_B_MSB64_), OMNI_BITS_ROLLBACK);                                      // | || [B.1.2] NP6_CHK ||
  if (v <= (uint64_t)1U) {                                                                                           // | || [B.1.2] NP6_ONE ||
    *out = (uint64_t)1U;                                                                                             // | || [B.1.2] NP6_W1  ||
    return OMNI_BITS_PROCEED;                                                                                        // | || [B.1.2] NP6_R1  ||
  }                                                                                                                  // | || [B.1.2] NP6_E1  ||
  const unsigned int sh = (unsigned int)OMNI_BITS_MAX_SHIFT64                                                        // | || [B.1.2] NP6_SH1 ||
      - (unsigned int)omni_clz64(v - (uint64_t)1U);                                                                  // | || [B.1.2] NP6_SH2 ||
  *out = ((uint64_t)1U) << sh;                                                                                       // | || [B.1.2] NP6_WR  ||
  return OMNI_BITS_PROCEED;                                                                                        // ==| || [B.1.2] NP6_OK  ||
}                                                                                                                    // | || [B.1.2] END_NP6 ||
/** @brief Checked size_t next power of two >= v via omni_next_pow2_u64 (32/64b safe, atomic). */                    // | || [B.1.2] DOC_NPS ||
OMNI_NODISCARD static inline enum omnicode_bits_status omni_next_pow2_size(                                          // | || [B.1.2] FN_NPS1 ||
    size_t v, size_t *OMNI_RESTRICT out) OMNI_NOEXCEPT {                                                             // | || [B.1.2] FN_NPS2 ||
  uint64_t p64 = 0U;                                                                                                 // | || [B.1.2] NPS_P64 ||
  OMNI_THROW_IF(out == OMNI_NULL, OMNI_BITS_ROLLBACK);                                                               // | || [B.1.2] NPS_NUL ||
  OMNI_THROW_IF(omni_next_pow2_u64((uint64_t)v, &p64) != OMNI_BITS_PROCEED, OMNI_BITS_ROLLBACK);                     // | || [B.1.2] NPS_RUN ||
  OMNI_THROW_IF(p64 > (uint64_t)OMNI_B_SIZE_MAX_, OMNI_BITS_ROLLBACK);                                               // | || [B.1.2] NPS_RNG ||
  *out = (size_t)p64;                                                                                                // | || [B.1.2] NPS_WR  ||
  return OMNI_BITS_PROCEED;                                                                                        // ==| || [B.1.2] NPS_OK  ||
}                                                                                                                    // | || [B.1.2] END_NPS ||
/** @brief Compute [base, base+len) end without 64-bit wraparound; atomic on out_end. */                             // | || [B.1.2] DOC_RE6 ||
OMNI_NODISCARD static inline bool omni_range_end_u64_checked(                                                        // | || [B.1.2] FN_RE61 ||
    uint64_t base, uint64_t len, uint64_t *OMNI_RESTRICT out_end) OMNI_NOEXCEPT {                                    // | || [B.1.2] FN_RE62 ||
  if ((out_end == OMNI_NULL) || (len > (OMNI_B_F64_ - base))) {                                                      // | || [B.1.2] RE6_CK  ||
    return false;                                                                                                    // | || [B.1.2] RE6_BAD ||
  }                                                                                                                  // | || [B.1.2] RE6_EK  ||
  *out_end = base + len;                                                                                             // | || [B.1.2] RE6_WR  ||
  return true;                                                                                                     // ==| || [B.1.2] RE6_OK  ||
}                                                                                                                    // | || [B.1.2] END_RE6 ||
/** @brief Return true if [a_base,+a_len) and [b_base,+b_len) overlap (wrap fails closed true). */                   // | || [B.1.2] DOC_ROV ||
OMNI_NODISCARD static inline bool omni_ranges_overlap_u64(                                                           // | || [B.1.2] FN_ROV1 ||
    uint64_t a_base, uint64_t a_len, uint64_t b_base, uint64_t b_len) OMNI_NOEXCEPT {                                // | || [B.1.2] FN_ROV2 ||
  uint64_t a_end = 0U;                                                                                               // | || [B.1.2] ROV_AE  ||
  uint64_t b_end = 0U;                                                                                               // | || [B.1.2] ROV_BE  ||
  if ((a_len == 0U) || (b_len == 0U)) { return false; }                                                              // | || [B.1.2] ROV_ZRO ||
  if (!omni_range_end_u64_checked(a_base, a_len, &a_end)                                                             // | || [B.1.2] ROV_CK1 ||
      || !omni_range_end_u64_checked(b_base, b_len, &b_end)) {                                                       // | || [B.1.2] ROV_CK2 ||
    return true;                                                                                                     // | || [B.1.2] ROV_WRP ||
  }                                                                                                                  // | || [B.1.2] ROV_ECK ||
  return (a_base < b_end) && (b_base < a_end);                                                                     // ==| || [B.1.2] ROV_RET ||
}                                                                                                                    // | || [B.1.2] END_ROV ||
/** @brief True iff non-wrapping [inner_base,+inner_len) fits in [outer_base,+outer_len). */                         // | || [B.1.2] DOC_RCN ||
OMNI_NODISCARD static inline bool omni_range_contains_u64(                                                           // | || [B.1.2] FN_RCN1 ||
    uint64_t outer_base, uint64_t outer_len,                                                                         // | || [B.1.2] FN_RCN2 ||
    uint64_t inner_base, uint64_t inner_len) OMNI_NOEXCEPT {                                                         // | || [B.1.2] FN_RCN3 ||
  uint64_t outer_end = 0U;                                                                                           // | || [B.1.2] RCN_OE  ||
  uint64_t inner_end = 0U;                                                                                           // | || [B.1.2] RCN_IE  ||
  if (!omni_range_end_u64_checked(outer_base, outer_len, &outer_end)                                                 // | || [B.1.2] RCN_CK1 ||
      || !omni_range_end_u64_checked(inner_base, inner_len, &inner_end)) {                                           // | || [B.1.2] RCN_CK2 ||
    return false;                                                                                                    // | || [B.1.2] RCN_BAD ||
  }                                                                                                                  // | || [B.1.2] RCN_ECK ||
  return (inner_base >= outer_base) && (inner_end <= outer_end);                                                   // ==| || [B.1.2] RCN_RET ||
}                                                                                                                    // | || [B.1.2] END_RCN ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Stack-Only 8B Bit Policy Validator & Atomic Resolver | Z=0 POLICY SURFACE ]-----------------+ || [B.2] POLICY    ||
// || | DOC: WHAT - Validates 8B bit-policy cards & resolves provenance into non-aliasing OMNI_RESTRICT stack sinks.    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Dogfoods triad.h 4-Signal Quad: disarming 0x08 SHIFT_TRAP halts (-2) with zero sink mutation.       | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 checks void/shift-trap first (-2), pow2/corridor second (-1), then commits resolved sinks.    | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Stack-Only 8B Bit Policy Validator & Validate-Before-Write Atomic Resolver ]----------------------- | || [B.2.1] RESOLVE ||
/** @brief Validate 8B bit card: +1 PROCEED, -1 ROLLBACK (skew/non-pow2/cap), -2 HALT (no 0x08). */                  // | || [B.2.1] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_bits_status                                                               // | || [B.2.1] RET_VAL ||
omni_bits_validate_cfg(const omnicode_bits_cfg_t *cfg) OMNI_NOEXCEPT {                                               // | || [B.2.1] FN_VAL  ||
  unsigned int mmask;                                                                                                // | || [B.2.1] VAR_MM  ||
  unsigned int trap_bit;                                                                                             // | || [B.2.1] VAR_TB  ||
  bool healthy;                                                                                                      // | || [B.2.1] VAR_HL  ||
  OMNI_THROW_IF(cfg == OMNI_NULL, OMNI_BITS_ROLLBACK);                                                               // | || [B.2.1] NUL_THW ||
  mmask = (unsigned int)cfg->mode_mask;                                                                              // | || [B.2.1] GET_MM  ||
  trap_bit = (unsigned int)OMNI_BITS_MODE_SHIFT_TRAP;                                                                // | || [B.2.1] GET_TB  ||
  healthy = (cfg->version_tag != 0U) && (cfg->version_tag != OMNI_BITS_VOID_REV32)                                   // | || [B.2.1] HL_1    ||
      && (cfg->max_align_pow2 != 0U) && (cfg->max_align_pow2 != OMNI_BITS_VOID_U16)                                  // | || [B.2.1] HL_2    ||
      && (cfg->mode_mask != 0U) && (cfg->mode_mask != OMNI_BITS_VOID_U16)                                            // | || [B.2.1] HL_3    ||
      && ((mmask & trap_bit) != 0U);                                                                                 // | || [B.2.1] HL_4    ||
  OMNI_TRIPWIRE_GATE(healthy, OMNI_BITS_HALT);                                                                       // | || [B.2.1] HLT_GT  ||
  OMNI_THROW_IF(                                                                                                     // | || [B.2.1] BAD_OPN ||
      (cfg->version_tag != (uint32_t)OMNI_BITS_INTERFACE_REV)                                                        // | || [B.2.1] REV_CHK ||
          || !omni_is_pow2_u32((uint32_t)cfg->max_align_pow2)                                                        // | || [B.2.1] PW2_CHK ||
          || (cfg->max_align_pow2 < (uint16_t)OMNI_BITS_ALIGN_ABS_MIN)                                               // | || [B.2.1] MIN_CHK ||
          || (cfg->max_align_pow2 > (uint16_t)OMNI_BITS_MAX_ALIGN_POW2)                                              // | || [B.2.1] MAX_CHK ||
          || (mmask > (unsigned int)OMNI_BITS_MODE_ALL),                                                             // | || [B.2.1] MM_CHK  ||
      OMNI_BITS_ROLLBACK);                                                                                           // | || [B.2.1] BAD_THW ||
  return OMNI_BITS_PROCEED;                                                                                        // ==| || [B.2.1] OK_RET  ||
}                                                                                                                    // | || [B.2.1] END_VAL ||
/** @brief Return true iff src is a legal 2-bit bits provenance tag in {0,1,2,3}. */                                 // | || [B.2.1] DOC_SVL ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.1] RT_SVL  ||
omni_bits_source_is_valid(omnicode_bits_source_t src) OMNI_NOEXCEPT {                                                // | || [B.2.1] FN_SVL  ||
  return ((unsigned int)src <= (unsigned int)OMNI_BITS_SRC_CONFIG_DATA);                                           // ==| || [B.2.1] SVL_RET ||
}                                                                                                                    // | || [B.2.1] END_SVL ||
/** @brief Return true iff src is pure in-file fallback (SRC_FALLBACK == 0). */                                      // | || [B.2.1] DOC_SFB ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.1] RT_SFB  ||
omni_bits_source_is_fallback(omnicode_bits_source_t src) OMNI_NOEXCEPT {                                             // | || [B.2.1] FN_SFB  ||
  return (src == OMNI_BITS_SRC_FALLBACK);                                                                          // ==| || [B.2.1] SFB_RET ||
}                                                                                                                    // | || [B.2.1] END_SFB ||
/** @brief Return true iff src carries config/ provenance (bit 0: SRC_CONFIG or SRC_CONFIG_DATA). */                 // | || [B.2.1] DOC_SCG ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.1] RT_SCG  ||
omni_bits_source_has_config(omnicode_bits_source_t src) OMNI_NOEXCEPT {                                              // | || [B.2.1] FN_SCG  ||
  return omni_bits_source_is_valid(src)                                                                              // | || [B.2.1] SCG_VLD ||
      && ((((unsigned int)src) & ((unsigned int)OMNI_BITS_SRC_CONFIG)) != 0U);                                     // ==| || [B.2.1] SCG_RET ||
}                                                                                                                    // | || [B.2.1] END_SCG ||
/** @brief Return true iff src carries data/ provenance (bit 1: SRC_DATA or SRC_CONFIG_DATA). */                     // | || [B.2.1] DOC_SDT ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.1] RT_SDT  ||
omni_bits_source_has_data(omnicode_bits_source_t src) OMNI_NOEXCEPT {                                                // | || [B.2.1] FN_SDT  ||
  return omni_bits_source_is_valid(src)                                                                              // | || [B.2.1] SDT_VLD ||
      && ((((unsigned int)src) & ((unsigned int)OMNI_BITS_SRC_DATA)) != 0U);                                       // ==| || [B.2.1] SDT_RET ||
}                                                                                                                    // | || [B.2.1] END_SDT ||
/** @brief Return active compiled default Leaf 4A bit-policy card reflecting O.4.1/O.4.2 valves. */                  // | || [B.2.1] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_bits_cfg_t omni_bits_default_cfg(void) OMNI_NOEXCEPT {                         // | || [B.2.1] FN_DCF  ||
  const omnicode_bits_cfg_t cfg = OMNI_BITS_DEFAULT_CFG;                                                             // | || [B.2.1] DCF_VAL ||
  return cfg;                                                                                                      // ==| || [B.2.1] DCF_RET ||
}                                                                                                                    // | || [B.2.1] END_DCF ||
/** @brief Return pure un-overridden in-file fallback Leaf 4A bit-policy card (4096B, 0x0F). */                      // | || [B.2.1] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_bits_cfg_t omni_bits_fallback_cfg(void) OMNI_NOEXCEPT {                        // | || [B.2.1] FN_FCF  ||
  const omnicode_bits_cfg_t cfg = OMNI_BITS_FALLBACK_CFG;                                                            // | || [B.2.1] FCF_VAL ||
  return cfg;                                                                                                      // ==| || [B.2.1] FCF_RET ||
}                                                                                                                    // | || [B.2.1] END_FCF ||
/** @brief Resolve Leaf 4A bit-primitive policy card and explicit 2-bit provenance into sinks. */                    // | || [B.2.1] DOC_RSF ||
OMNI_NODISCARD static inline enum omnicode_bits_status omni_bits_resolve_cfg_from(                                   // | || [B.2.1] FN_RF1  ||
    const omnicode_bits_cfg_t *raw_cfg,                                                                              // | || [B.2.1] PF_RAW  ||
    omnicode_bits_source_t caller_src,                                                                               // | || [B.2.1] PF_CSRC ||
    omnicode_bits_cfg_t *OMNI_RESTRICT out_cfg,                                                                      // | || [B.2.1] PF_OUT  ||
    omnicode_bits_source_t *OMNI_RESTRICT out_src                                                                    // | || [B.2.1] PF_SRC  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FNF_BDY ||
  const omnicode_bits_cfg_t def_cfg = OMNI_BITS_DEFAULT_CFG;                                                         // | || [B.2.1] DEF_CFG ||
  const bool injected = (OMNI_BITS_CFG_INJECTED > 0);                                                                // | || [B.2.1] INJ_FLG ||
  const unsigned int full_m = (unsigned int)OMNI_BITS_MODE_ALL;                                                      // | || [B.2.1] FULL_M  ||
  enum omnicode_bits_status v_st;                                                                                    // | || [B.2.1] VAR_VST ||
  omnicode_bits_source_t eff_src;                                                                                    // | || [B.2.1] EFF_SRC ||
  unsigned int req_m;                                                                                                // | || [B.2.1] VAR_RM  ||
  bool full_aln;                                                                                                     // | || [B.2.1] VAR_FAL ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [B.2.1] SNK_W1  ||
      (raw_cfg == OMNI_NULL) || (omni_bits_validate_cfg(raw_cfg) != OMNI_BITS_HALT),                                 // | || [B.2.1] SNK_W2  ||
      OMNI_BITS_HALT);                                                                                               // | || [B.2.1] SNK_W3  ||
  OMNI_THROW_IF((out_cfg == OMNI_NULL) || !omni_bits_source_is_valid(caller_src),                                    // | || [B.2.1] SINK_R1 ||
      OMNI_BITS_ROLLBACK);                                                                                           // | || [B.2.1] SINK_RB ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.2.1] FLB_IF  ||
    *out_cfg = def_cfg;                                                                                              // | || [B.2.1] FLB_WR  ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [B.2.1] FLB_SR1 ||
      *out_src = OMNI_CATCH_OR(injected, OMNI_BITS_SRC_CONFIG, OMNI_BITS_SRC_FALLBACK);                              // | || [B.2.1] FLB_SR2 ||
    }                                                                                                                // | || [B.2.1] FLB_SR3 ||
    return OMNI_BITS_AWAIT;                                                                                        // ==| || [B.2.1] FLB_AWT ||
  }                                                                                                                  // | || [B.2.1] FLB_EN  ||
  v_st = omni_bits_validate_cfg(raw_cfg);                                                                            // | || [B.2.1] RUN_VAL ||
  OMNI_TRIPWIRE_GATE(v_st != OMNI_BITS_HALT, OMNI_BITS_HALT);                                                        // | || [B.2.1] VAL_HLT ||
  OMNI_THROW_IF(v_st != OMNI_BITS_PROCEED, v_st);                                                                    // | || [B.2.1] VAL_THW ||
  req_m = (unsigned int)raw_cfg->mode_mask;                                                                          // | || [B.2.1] GET_RM  ||
  OMNI_THROW_IF(req_m > full_m, OMNI_BITS_ROLLBACK);                                                                 // | || [B.2.1] OVR_M   ||
  eff_src = omni_bits_source_is_fallback(caller_src) ? OMNI_BITS_SRC_DATA : caller_src;                              // | || [B.2.1] NRM_SRC ||
  *out_cfg = *raw_cfg;                                                                                               // | || [B.2.1] WRT_CFG ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [B.2.1] SRC_IF  ||
    *out_src = eff_src;                                                                                              // | || [B.2.1] SRC_DAT ||
  }                                                                                                                  // | || [B.2.1] SRC_EN  ||
  if (omni_bits_source_has_config(eff_src)) {                                                                        // | || [B.2.1] CFG_IF  ||
    return OMNI_BITS_AWAIT;                                                                                          // | || [B.2.1] CFG_AWT ||
  }                                                                                                                  // | || [B.2.1] CFG_EN  ||
  full_aln = (raw_cfg->max_align_pow2 == (uint16_t)OMNI_BITS_MAX_ALIGN_POW2);                                        // | || [B.2.1] CHK_ALN ||
  OMNI_CLEAR_IF(full_aln && (req_m == full_m), OMNI_BITS_PROCEED);                                                   // | || [B.2.1] CLR_OUT ||
  return OMNI_BITS_AWAIT;                                                                                          // ==| || [B.2.1] T4_AWT  ||
}                                                                                                                    // | || [B.2.1] END_RF  ||
/** @brief Resolve Leaf 4A bit-primitive policy card assuming SRC_DATA for raw_cfg. */                               // | || [B.2.1] DOC_RES ||
OMNI_NODISCARD static inline enum omnicode_bits_status omni_bits_resolve_cfg(                                        // | || [B.2.1] FN_RES1 ||
    const omnicode_bits_cfg_t *raw_cfg,                                                                              // | || [B.2.1] P_RAW   ||
    omnicode_bits_cfg_t *OMNI_RESTRICT out_cfg,                                                                      // | || [B.2.1] P_OUT   ||
    omnicode_bits_source_t *OMNI_RESTRICT out_src                                                                    // | || [B.2.1] P_SRC   ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_BODY ||
  return omni_bits_resolve_cfg_from(raw_cfg, OMNI_BITS_SRC_DATA, out_cfg, out_src);                                // ==| || [B.2.1] RES_DLG ||
}                                                                                                                    // | || [B.2.1] END_RES ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Monotone T4 Meet, Bounded Align Gate & Protocol Selector | Z=0 DISPATCH SURFACE ]-------------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Exposes monotone t4_meet, bounded eval_align gate & pure stack-only protocol_status selector.       | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates clean pow2 align (+1) from non-pow2, >4096B ceiling, or size_t overflow (-1) cleanly.     | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 composes B.1 omni_align_up_size & B.2 resolver into pure header-only inline helpers.          | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: T4 Meet Semilattice, Bounded Pow2 Align Evaluator & Pure Protocol Selector ]----------------------- | || [B.3.1] SELECT  ||
/** @brief Combine two T4 bit states via meet-semilattice (-2 < -1 < 0 < +1). */                                     // | || [B.3.1] DOC_MET ||
OMNI_NODISCARD static inline enum omnicode_bits_status                                                               // | || [B.3.1] RET_MET ||
omni_bits_t4_meet(enum omnicode_bits_status a, enum omnicode_bits_status b) OMNI_NOEXCEPT {                          // | || [B.3.1] FN_MET  ||
  if (((int)a <= (int)OMNI_BITS_HALT) || ((int)b <= (int)OMNI_BITS_HALT)) {                                          // | || [B.3.1] MT_HLT  ||
    return OMNI_BITS_HALT;                                                                                           // | || [B.3.1] MT_RH   ||
  }                                                                                                                  // | || [B.3.1] MT_EH   ||
  if (((int)a == (int)OMNI_BITS_ROLLBACK) || ((int)b == (int)OMNI_BITS_ROLLBACK)) {                                  // | || [B.3.1] MT_RBK  ||
    return OMNI_BITS_ROLLBACK;                                                                                       // | || [B.3.1] MT_RR   ||
  }                                                                                                                  // | || [B.3.1] MT_ER   ||
  if (((int)a == (int)OMNI_BITS_AWAIT) || ((int)b == (int)OMNI_BITS_AWAIT)) {                                        // | || [B.3.1] MT_AWT  ||
    return OMNI_BITS_AWAIT;                                                                                          // | || [B.3.1] MT_RA   ||
  }                                                                                                                  // | || [B.3.1] MT_EA   ||
  return OMNI_BITS_PROCEED;                                                                                        // ==| || [B.3.1] MET_MIN ||
}                                                                                                                    // | || [B.3.1] END_MET ||
/** @brief Evaluate pow2 align inside 1..MAX_ALIGN_POW2: +1 aligned, -1 non-pow2/cap/overflow. */                    // | || [B.3.1] DOC_EVL ||
OMNI_NODISCARD static inline enum omnicode_bits_status                                                               // | || [B.3.1] RET_EVL ||
omni_bits_eval_align(size_t val, size_t align) OMNI_NOEXCEPT {                                                       // | || [B.3.1] FN_EVL  ||
  size_t aligned = 0U;                                                                                               // | || [B.3.1] EVL_OUT ||
  OMNI_THROW_IF(                                                                                                     // | || [B.3.1] EVL_TH1 ||
      (align == 0U) || (align > (size_t)OMNI_BITS_MAX_ALIGN_POW2), OMNI_BITS_ROLLBACK);                              // | || [B.3.1] EVL_TH2 ||
  return omni_align_up_size(val, align, &aligned);                                                                 // ==| || [B.3.1] EVL_RUN ||
}                                                                                                                    // | || [B.3.1] END_EVL ||
/** @brief Evaluate pure quad-state T4 bits status (+1/0/-1/-2) over optional policy cfg card. */                    // | || [B.3.1] DOC_PRO ||
OMNI_NODISCARD static inline enum omnicode_bits_status                                                               // | || [B.3.1] RET_PRO ||
omni_bits_protocol_status(const omnicode_bits_cfg_t *cfg) OMNI_NOEXCEPT {                                            // | || [B.3.1] FN_PRO  ||
  omnicode_bits_cfg_t resolved;                                                                                      // | || [B.3.1] CFG_LOC ||
  omnicode_bits_source_t src;                                                                                        // | || [B.3.1] SRC_LOC ||
  return omni_bits_resolve_cfg(cfg, &resolved, &src);                                                              // ==| || [B.3.1] COMPOSE ||
}                                                                                                                    // | || [B.3.1] END_PRO ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Swaps byte orders cleanly, counts bits safely even on zero, slices bitfields without   : || [B.4] HUMAN     ||
// ||   :   undefined shifts, and aligns addresses up or down without silent wraparound bugs.                           : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure Y-Space lowering bswap16/32/64, LE/BE converters, zero-safe        : || [B.4] ENGINE    ||
// ||   :   clz/ctz/popcount, constant-expression zero-UB bitfields, overflow-checked pow2 align & policy over width.h. : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | archetype=operational | subsystems=3 | zero_heap=true | omni_null=true        : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Bits 4x4 State Bench      | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Bits 4x4 State Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]---+ || [A.0] QA_INDEX  ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 4A T4 bench (domain=prelude | subsystems=3). | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   Always Pass   : 9 OMNI_STATIC_ASSERT pins & sec1_always_pass (0x0F over width.h).         | || [A.0] ITEM_1    ||
// || | - [A.2]    [VALIDATE] Never Fail    : Fault-inversion (-1 vs -2 no-trap), bswap/bitscan/align & self_audit.     | || [A.0] ITEM_2    ||
// || | - [A.3]    [TRIAD]    Live Relations: OMNI_TRIPWIRE & single-pass triad_gate_core_ over bit policy provenance.  | || [A.0] ITEM_3    ||
// || | - [A.4]    [EMERGE]   1-Layer Up    : width/attrs pow2 cross-check, shift/wrap edges, trit_lift seam & DAR_MAP. | || [A.0] ITEM_4    ||
// || | - [A.5]    [PROOF]    Proof Sheet   : CPI-<->-SI transducers, macro_clarity(), audit_verdict() & Proof Sheet.   | || [A.0] ITEM_5    ||
// || | - [A.6]    [WHY]      WHY/Contract  : Z=-1 dual WHY & honest 22-key @audit_contract (`AUDIT --> CLOSING`).      | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static ABI, Endian, Shift & Pow2 Pins) | Z=0 ALWAYS_PASS ]-----------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 9 zero-cost OMNI_STATIC_ASSERT calipers + sec1_always_pass() over 0x0F baton & 0x08 trap.     | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Any broken Rev 5, endian parity, non-pow2 ceiling, or disarmed 0x08 SHIFT_TRAP halts at compile/t0. | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 lowers across C99..C23 & C++11..23; A.1.2 checks 0x0F (never order.h) to preserve 0x2F DAG.   | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (9 static pins + Leaf 0..3 batons + 0x08 trap lock) | 0=AWAIT (O.4.1 injected hold)     | || [A.1] T4_COND1  ||
// || | T4_COND A.1+ -1=ROLLBACK (align/mode corridor skew) | NULL=HALT (Leaf 0..3 unready, Rev 5 or disarmed 0x08)     | || [A.1] T4_COND2  ||
// || | ---[ A.1.1: Nine Compile-Time Rev 5, Endian, Shift/Align Walls, Modes, Baton, POD & Lattice Calipers ]--------- | || [A.1.1] PINS    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] REV_OPN ||
    (OMNI_BITS_INTERFACE_REV == OMNI_U_CONST(5)) && (OMNI_PRELUDE_BITS_REV == OMNI_U_CONST(5)),                      // | || [A.1.1] REV_A   ||
    prelude_bits_rev_pin, "Floor 0 Leaf 4A bits must preserve Rev 5 ABI parity"                                      // | || [A.1.1] REV_MSG ||
);                                                                                                                 // ==| || [A.1.1] REV_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] END_OPN ||
    ((OMNI_ENDIAN_LITTLE + OMNI_ENDIAN_BIG) == OMNI_U_CONST(1))                                                      // | || [A.1.1] END_A   ||
        && (OMNI_HOST_IS_BIG_ENDIAN == OMNI_ENDIAN_BIG),                                                             // | || [A.1.1] END_B   ||
    prelude_bits_endian_pin, "Endian latches OMNI_ENDIAN_LITTLE and OMNI_ENDIAN_BIG must sum to 1"                   // | || [A.1.1] END_MSG ||
);                                                                                                                 // ==| || [A.1.1] END_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] WLL_OPN ||
    (OMNI_BITS_ALIGN_ABS_MIN == OMNI_U_CONST(1)) && (OMNI_BITS_ALIGN_ABS_MAX == OMNI_U_CONST(4096))                  // | || [A.1.1] WLL_A   ||
        && (OMNI_BITS_MAX_SHIFT32 == OMNI_U_CONST(32))                                                               // | || [A.1.1] WLL_B   ||
        && (OMNI_BITS_MAX_SHIFT64 == OMNI_U_CONST(64)),                                                              // | || [A.1.1] WLL_C   ||
    prelude_bits_walls_pin, "Bit walls 1B..4096B align and 32/64-bit shift traps must stay pinned"                   // | || [A.1.1] WLL_MSG ||
);                                                                                                                 // ==| || [A.1.1] WLL_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] MOD_OPN ||
    (OMNI_BITS_MODE_POW2_ALIGN == OMNI_U_CONST(1)) && (OMNI_BITS_MODE_BITSCAN == OMNI_U_CONST(2))                    // | || [A.1.1] MOD_A   ||
        && (OMNI_BITS_MODE_ENDIAN_SWAP == OMNI_U_CONST(4))                                                           // | || [A.1.1] MOD_B   ||
        && (OMNI_BITS_MODE_SHIFT_TRAP == OMNI_U_CONST(8))                                                            // | || [A.1.1] MOD_C   ||
        && (OMNI_BITS_MODE_ALL == OMNI_U_CONST(15)),                                                                 // | || [A.1.1] MOD_D   ||
    prelude_bits_modes_pin, "Bit primitive mode bits 0x01..0x08 and 0x0F mask must stay pinned"                      // | || [A.1.1] MOD_MSG ||
);                                                                                                                 // ==| || [A.1.1] MOD_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] DFM_OPN ||
    ((OMNI_BITS_DEF_MODE & OMNI_BITS_MODE_SHIFT_TRAP) != OMNI_U_CONST(0))                                            // | || [A.1.1] DFM_A   ||
        && (OMNI_BITS_DEF_MODE <= OMNI_BITS_MODE_ALL),                                                               // | || [A.1.1] DFM_B   ||
    prelude_bits_def_mode_pin, "OMNI_BITS_DEF_MODE must keep 0x08 SHIFT_TRAP inside 0x0F"                            // | || [A.1.1] DFM_MSG ||
);                                                                                                                 // ==| || [A.1.1] DFM_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] ALN_OPN ||
    OMNI_IS_POW2_U64(OMNI_BITS_MAX_ALIGN_POW2)                                                                       // | || [A.1.1] ALN_A   ||
        && (OMNI_BITS_MAX_ALIGN_POW2 >= OMNI_BITS_ALIGN_ABS_MIN)                                                     // | || [A.1.1] ALN_B   ||
        && (OMNI_BITS_MAX_ALIGN_POW2 <= OMNI_BITS_ALIGN_ABS_MAX)                                                     // | || [A.1.1] ALN_C   ||
        && (OMNI_BITS_EXTRACT_U8(0xD5U, 3U, 3U) == 2U)                                                               // | || [A.1.1] ALN_D   ||
        && (OMNI_BITS_INSERT_U8(0x00U, 5U, 5U, 3U) == 0xA0U)                                                         // | || [A.1.1] ALN_E   ||
        && (OMNI_BITS_EXTRACT_U16(0x1234U, 4U, 8U) == 0x23U)                                                         // | || [A.1.1] ALN_F   ||
        && (OMNI_BITS_INSERT_U16(0x1234U, 0xABU, 4U, 8U) == 0x1AB4U),                                                // | || [A.1.1] ALN_G   ||
    prelude_bits_align_ce_pin, "MAX_ALIGN_POW2 and constant-expr U8/U16 bitfield macros must hold"                   // | || [A.1.1] ALN_MSG ||
);                                                                                                                 // ==| || [A.1.1] ALN_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] POD_OPN ||
    (OMNI_BITS_BATON_BIT == OMNI_U_CONST(32)) && (OMNI_BITS_UPSTREAM_MASK == OMNI_U_CONST(15))                       // | || [A.1.1] POD_A   ||
        && (OMNI_BITS_CUMULATIVE_MASK == OMNI_U_CONST(47))                                                           // | || [A.1.1] POD_B   ||
        && (sizeof(omnicode_bits_cfg_t) == OMNI_BITS_CFG_BYTES)                                                      // | || [A.1.1] POD_C   ||
        && (sizeof(omnicode_bits_flight_card_t) == OMNI_BITS_FLIGHT_CARD_BYTES),                                     // | || [A.1.1] POD_D   ||
    bits_pod_baton_pin, "Leaf 4A baton 0x20 over 0x0F=0x2F and 8B/20B POD sizes must hold"                           // | || [A.1.1] POD_MSG ||
);                                                                                                                 // ==| || [A.1.1] POD_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SI_OPN  ||
    (OMNI_BITS_HALT == -2) && (OMNI_BITS_ROLLBACK == -1)                                                             // | || [A.1.1] SI_NEG  ||
        && (OMNI_BITS_AWAIT == 0) && (OMNI_BITS_PROCEED == 1),                                                       // | || [A.1.1] SI_POS  ||
    prelude_bits_si_lattice_pin, "-SI T4 lattice order (-2 < -1 < 0 < +1) must stay pinned"                          // | || [A.1.1] SI_MSG  ||
);                                                                                                                 // ==| || [A.1.1] SI_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] CPI_OPN ||
    (OMNI_BITS_CPI_TRIP == -2) && (OMNI_BITS_CPI_THROW == -1)                                                        // | || [A.1.1] CPI_NEG ||
        && (OMNI_BITS_CPI_CATCH == 0) && (OMNI_BITS_CPI_CLEAR == 1),                                                 // | || [A.1.1] CPI_POS ||
    prelude_bits_cpi_lattice_pin, "CPI- quad lattice order (-2 < -1 < 0 < +1) must stay pinned"                      // | || [A.1.1] CPI_MSG ||
);                                                                                                                 // ==| || [A.1.1] CPI_PIN ||
// || | ---[ A.1.2: Section 1 Always-Pass Intake & Upstream Leaf 0..3 Baton Evaluator (0x2F Branch) ]------------------ | || [A.1.2] SEC1_EV ||
/** @brief Check Section 1 Leaf 4A health, 0x0F batons (no order dep) & 0x08 SHIFT_TRAP lock. */                     // | || [A.1.2] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_bits_status                                                               // | || [A.1.2] RET_S1  ||
omni_bits_sec1_always_pass(bool allow_injected_proceed) OMNI_NOEXCEPT {                                              // | || [A.1.2] FN_S1   ||
  const uint32_t rev = (uint32_t)OMNI_PRELUDE_BITS_REV;                                                              // | || [A.1.2] S1_REV  ||
  const uint32_t dia_seal = (uint32_t)OMNI_PRELUDE_DIALECT_SEALED;                                                   // | || [A.1.2] S1_DIA  ||
  const uint32_t atr_seal = (uint32_t)OMNI_PRELUDE_ATTRS_SEALED;                                                     // | || [A.1.2] S1_ATR  ||
  const uint32_t trd_seal = (uint32_t)OMNI_PRELUDE_TRIAD_SEALED;                                                     // | || [A.1.2] S1_TRD  ||
  const uint32_t wid_seal = (uint32_t)OMNI_PRELUDE_WIDTH_SEALED;                                                     // | || [A.1.2] S1_WID  ||
  const uint16_t max_a = (uint16_t)OMNI_BITS_MAX_ALIGN_POW2;                                                         // | || [A.1.2] S1_AMX  ||
  const unsigned int def_m = (unsigned int)OMNI_BITS_DEF_MODE;                                                       // | || [A.1.2] S1_DFM  ||
  const unsigned int trp_b = (unsigned int)OMNI_BITS_MODE_SHIFT_TRAP;                                                // | || [A.1.2] S1_TRP  ||
  const bool injected = (OMNI_BITS_CFG_INJECTED > 0);                                                                // | || [A.1.2] S1_INJ  ||
  const bool base_ok = (dia_seal != 0U) && (atr_seal != 0U) && (trd_seal != 0U) && (wid_seal != 0U)                  // | || [A.1.2] S1_BS1  ||
      && (rev == (uint32_t)OMNI_BITS_AXIOM_REV) && ((def_m & trp_b) != 0U);                                          // | || [A.1.2] S1_BS2  ||
  const bool ord_bad = !omni_is_pow2_u32((uint32_t)max_a)                                                            // | || [A.1.2] S1_OR1  ||
      || (max_a > (uint16_t)OMNI_BITS_ALIGN_ABS_MAX) || (def_m > (unsigned int)OMNI_BITS_MODE_ALL);                  // | || [A.1.2] S1_OR2  ||
  OMNI_TRIPWIRE_GATE(base_ok, OMNI_BITS_HALT);                                                                       // | || [A.1.2] S1_HLT  ||
  OMNI_THROW_IF(ord_bad, OMNI_BITS_ROLLBACK);                                                                        // | || [A.1.2] S1_RBK  ||
  OMNI_CLEAR_IF(!injected || allow_injected_proceed, OMNI_BITS_PROCEED);                                             // | || [A.1.2] S1_CLR  ||
  return OMNI_BITS_AWAIT;                                                                                          // ==| || [A.1.2] S1_AWT  ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Fault Inversion, Bswap, Bitscan & Align Audit) | Z=0 NEVER_FAIL ]---+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Injects void/no-trap/poison (-2) & null/rev/non-pow2/8192/5-bit/shift64/wrap (-1) + tests all ops.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves disarming 0x08 SHIFT_TRAP halts, clz/ctz(0) never UBs, wrap/shift traps rollback cleanly.    | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 runs stack-only sec2_never_fail(), self_audit() & legacy omni_prelude_bits_self_audit().      | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (HALT==-2, ROLLBACK==-1, bswap/scan/align & sinks clean) | 0=AWAIT (OMNI_NULL -> 0)     | || [A.2] T4_COND1  ||
// || | T4_COND A.2+ -1=ROLLBACK (fault class or helper skew) | NULL=HALT (no-trap/poison passed >=0 or mutated sink)   | || [A.2] T4_COND2  ||
// || | ---[ A.2.1: Stack-Only Fault Inversion, Bswap/Bitscan/Bitfield/Align Verification & Legacy Bridge ]------------ | || [A.2.1] AUDIT   ||
/** @brief Probe -2 HALT vs -1 ROLLBACK, bswap, clz/ctz/popcnt, bitfields & align. @return T4. */                    // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_bits_status                                                               // | || [A.2.1] RET_S2  ||
omni_bits_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                      // | || [A.2.1] FN_S2   ||
  const omnicode_bits_cfg_t seed = OMNI_BITS_DEFAULT_CFG;                                                            // | || [A.2.1] SEED    ||
  const uint32_t rev5 = (uint32_t)OMNI_BITS_AXIOM_REV;                                                               // | || [A.2.1] REV5    ||
  const uint64_t vec64 = (OMNI_BITS_VEC_SW64_HI << OMNI_BITS_SH_32) | OMNI_BITS_VEC_SW64_LO;                         // | || [A.2.1] VEC64   ||
  const uint64_t exp64 = (OMNI_BITS_EXP_SW64_HI << OMNI_BITS_SH_32) | OMNI_BITS_EXP_SW64_LO;                         // | || [A.2.1] EXP64   ||
  omnicode_bits_cfg_t guard_cfg = seed;                                                                              // | || [A.2.1] GRD_CF  ||
  omnicode_bits_cfg_t tmp_cfg = seed;                                                                                // | || [A.2.1] TMP_CF  ||
  omnicode_bits_source_t guard_src = OMNI_BITS_SRC_DATA;                                                             // | || [A.2.1] GRD_SR  ||
  omnicode_bits_cfg_t zero_void;                                                                                     // | || [A.2.1] ZV_DCL  ||
  omnicode_bits_cfg_t no_trap;                                                                                       // | || [A.2.1] NT_DCL  ||
  omnicode_bits_cfg_t poison_cfg;                                                                                    // | || [A.2.1] PS_DCL  ||
  omnicode_bits_cfg_t stale_cfg;                                                                                     // | || [A.2.1] ST_DCL  ||
  omnicode_bits_cfg_t non_pow2;                                                                                      // | || [A.2.1] NP_DCL  ||
  omnicode_bits_cfg_t over_aln;                                                                                      // | || [A.2.1] OA_DCL  ||
  omnicode_bits_cfg_t over_mode;                                                                                     // | || [A.2.1] OM_DCL  ||
  uint64_t sh_out = 0U;                                                                                              // | || [A.2.1] SH_OUT  ||
  size_t aln_out = 0U;                                                                                               // | || [A.2.1] AL_OUT  ||
  uint64_t aligned_slot = 0U;                                                                                        // | || [A.2.1] AL_SLT  ||
  enum omnicode_bits_status h1;                                                                                      // | || [A.2.1] H1_VAR  ||
  enum omnicode_bits_status h2;                                                                                      // | || [A.2.1] H2_VAR  ||
  enum omnicode_bits_status h3;                                                                                      // | || [A.2.1] H3_VAR  ||
  enum omnicode_bits_status h4;                                                                                      // | || [A.2.1] H4_VAR  ||
  bool rbk_ok;                                                                                                       // | || [A.2.1] RBK_OK  ||
  bool opt_ok;                                                                                                       // | || [A.2.1] OPT_OK  ||
  bool swap_ok;                                                                                                      // | || [A.2.1] SWP_OK  ||
  bool scan_ok;                                                                                                      // | || [A.2.1] SCN_OK  ||
  bool aln_ok;                                                                                                       // | || [A.2.1] ALN_OK  ||
  bool sink_ok;                                                                                                      // | || [A.2.1] SNK_OK  ||
  zero_void.version_tag = 0U; zero_void.max_align_pow2 = 0U; zero_void.mode_mask = 0U;                               // | || [A.2.1] ZV_SET  ||
  no_trap.version_tag = rev5;                                                                                        // | || [A.2.1] NT_V    ||
  no_trap.max_align_pow2 = seed.max_align_pow2; no_trap.mode_mask = OMNI_BITS_NO_TRAP_MASK7;                         // | || [A.2.1] NT_AM   ||
  poison_cfg.version_tag = rev5;                                                                                     // | || [A.2.1] PS_V    ||
  poison_cfg.max_align_pow2 = OMNI_BITS_VOID_U16; poison_cfg.mode_mask = seed.mode_mask;                             // | || [A.2.1] PS_AM   ||
  stale_cfg.version_tag = OMNI_BITS_STALE_REV4;                                                                      // | || [A.2.1] ST_V    ||
  stale_cfg.max_align_pow2 = seed.max_align_pow2; stale_cfg.mode_mask = seed.mode_mask;                              // | || [A.2.1] ST_AM   ||
  non_pow2.version_tag = rev5;                                                                                       // | || [A.2.1] NP_V    ||
  non_pow2.max_align_pow2 = OMNI_BITS_NON_POW2_3; non_pow2.mode_mask = seed.mode_mask;                               // | || [A.2.1] NP_AM   ||
  over_aln.version_tag = rev5;                                                                                       // | || [A.2.1] OA_V    ||
  over_aln.max_align_pow2 = OMNI_BITS_OVER_ALIGN8192; over_aln.mode_mask = seed.mode_mask;                           // | || [A.2.1] OA_AM   ||
  over_mode.version_tag = rev5;                                                                                      // | || [A.2.1] OM_V    ||
  over_mode.max_align_pow2 = seed.max_align_pow2; over_mode.mode_mask = OMNI_BITS_OVER_MODE31;                       // | || [A.2.1] OM_AM   ||
  h1 = omni_bits_validate_cfg(&zero_void);                                                                           // | || [A.2.1] RUN_H1  ||
  h2 = omni_bits_resolve_cfg(&no_trap, &guard_cfg, &guard_src);                                                      // | || [A.2.1] RUN_H2  ||
  h3 = omni_bits_protocol_status(&poison_cfg);                                                                       // | || [A.2.1] RUN_H3  ||
  h4 = omni_bits_resolve_cfg(&no_trap, OMNI_NULL, &guard_src);                                                       // | || [A.2.1] RUN_H4  ||
  rbk_ok = (omni_bits_validate_cfg(OMNI_NULL) == OMNI_BITS_ROLLBACK)                                                 // | || [A.2.1] RBK_1   ||
      && (omni_bits_resolve_cfg(OMNI_NULL, OMNI_NULL, &guard_src) == OMNI_BITS_ROLLBACK)                             // | || [A.2.1] RBK_2   ||
      && (omni_bits_resolve_cfg(&stale_cfg, &guard_cfg, &guard_src) == OMNI_BITS_ROLLBACK)                           // | || [A.2.1] RBK_3   ||
      && (omni_bits_resolve_cfg(&non_pow2, &guard_cfg, &guard_src) == OMNI_BITS_ROLLBACK)                            // | || [A.2.1] RBK_4   ||
      && (omni_bits_resolve_cfg(&over_aln, &guard_cfg, &guard_src) == OMNI_BITS_ROLLBACK)                            // | || [A.2.1] RBK_5   ||
      && (omni_bits_resolve_cfg(&over_mode, &guard_cfg, &guard_src) == OMNI_BITS_ROLLBACK)                           // | || [A.2.1] RBK_6   ||
      && (omni_bits_shl64_checked(1U, (uint8_t)OMNI_BITS_MAX_SHIFT64, &sh_out)                                       // | || [A.2.1] RBK_7A  ||
          == OMNI_BITS_ROLLBACK)                                                                                     // | || [A.2.1] RBK_7B  ||
      && (omni_bits_shl64_checked(1U, 1U, (uint64_t *)OMNI_NULL) == OMNI_BITS_ROLLBACK)                              // | || [A.2.1] RBK_8   ||
      && (omni_bits_shr64_checked(1U, (uint8_t)OMNI_BITS_MAX_SHIFT64, &sh_out)                                       // | || [A.2.1] RBK_8A  ||
          == OMNI_BITS_ROLLBACK)                                                                                     // | || [A.2.1] RBK_8B  ||
      && (omni_bits_shr64_checked(1U, 1U, (uint64_t *)OMNI_NULL) == OMNI_BITS_ROLLBACK)                              // | || [A.2.1] RBK_8C  ||
      && (omni_align_up_size(OMNI_B_SIZE_MAX_, (size_t)OMNI_BITS_SH_8, &aln_out)                                     // | || [A.2.1] RBK_9A  ||
          == OMNI_BITS_ROLLBACK)                                                                                     // | || [A.2.1] RBK_9B  ||
      && (omni_bits_eval_align(1U, (size_t)OMNI_BITS_NON_POW2_3) == OMNI_BITS_ROLLBACK)                              // | || [A.2.1] RBK_10  ||
      && (omni_bits_eval_align(1U, (size_t)OMNI_BITS_OVER_ALIGN8192) == OMNI_BITS_ROLLBACK);                         // | || [A.2.1] RBK_11  ||
  opt_ok = (omni_bits_protocol_status(OMNI_NULL) == OMNI_BITS_AWAIT)                                                 // | || [A.2.1] OPT_1   ||
      && (omni_bits_resolve_cfg(OMNI_NULL, &tmp_cfg, OMNI_NULL) == OMNI_BITS_AWAIT)                                  // | || [A.2.1] OPT_2   ||
      && (tmp_cfg.max_align_pow2 == seed.max_align_pow2) && (tmp_cfg.mode_mask == seed.mode_mask);                   // | || [A.2.1] OPT_3   ||
  swap_ok = (omni_bswap16(OMNI_BITS_VEC_SW16) == OMNI_BITS_EXP_SW16)                                                 // | || [A.2.1] SW_16   ||
      && (omni_bswap16(omni_bswap16(OMNI_BITS_VEC_SW16)) == OMNI_BITS_VEC_SW16)                                      // | || [A.2.1] SW_16I  ||
      && (omni_bswap32(OMNI_BITS_VEC_SW32) == OMNI_BITS_EXP_SW32)                                                    // | || [A.2.1] SW_32   ||
      && (omni_bswap64(vec64) == exp64) && (omni_bswap64(exp64) == vec64)                                            // | || [A.2.1] SW_64   ||
      && (omni_le16_to_cpu(omni_cpu_to_le16(OMNI_BITS_VEC_SW16)) == OMNI_BITS_VEC_SW16)                              // | || [A.2.1] SW_LE6  ||
      && (omni_be32_to_cpu(omni_cpu_to_be32(OMNI_BITS_VEC_SW32)) == OMNI_BITS_VEC_SW32)                              // | || [A.2.1] SW_BE3  ||
      && (omni_be64_to_cpu(omni_cpu_to_be64(vec64)) == vec64);                                                       // | || [A.2.1] SW_BE6  ||
  scan_ok = (omni_clz32(0U) == (uint8_t)OMNI_BITS_MAX_SHIFT32)                                                       // | || [A.2.1] SC_LZ30 ||
      && (omni_ctz32(0U) == (uint8_t)OMNI_BITS_MAX_SHIFT32) && (omni_popcount32(0U) == 0U)                           // | || [A.2.1] SC_TZ30 ||
      && (omni_clz64(0U) == (uint8_t)OMNI_BITS_MAX_SHIFT64)                                                          // | || [A.2.1] SC_LZ60 ||
      && (omni_ctz64(0U) == (uint8_t)OMNI_BITS_MAX_SHIFT64) && (omni_popcount64(0U) == 0U)                           // | || [A.2.1] SC_TZ60 ||
      && (omni_clz32(1U) == (uint8_t)OMNI_BITS_SH_MASK31) && (omni_ctz32(1U) == 0U)                                  // | || [A.2.1] SC_1_32 ||
      && (omni_clz64(1U) == (uint8_t)OMNI_BITS_SH_MASK63) && (omni_ctz64(1U) == 0U)                                  // | || [A.2.1] SC_1_64 ||
      && (omni_popcount32(OMNI_B_F32_) == (uint8_t)OMNI_BITS_MAX_SHIFT32)                                            // | || [A.2.1] SC_P32  ||
      && (omni_popcount64(OMNI_B_F64_) == (uint8_t)OMNI_BITS_MAX_SHIFT64)                                            // | || [A.2.1] SC_P64  ||
      && (omni_bits_shl64_checked(1U, (uint8_t)OMNI_BITS_SH_8, &sh_out) == OMNI_BITS_PROCEED)                        // | || [A.2.1] SC_SHL  ||
      && (sh_out == (uint64_t)256U)                                                                                  // | || [A.2.1] SC_SHLV ||
      && (omni_bits_shr64_checked(sh_out, (uint8_t)OMNI_BITS_SH_8, &sh_out) == OMNI_BITS_PROCEED)                    // | || [A.2.1] SC_SHR  ||
      && (sh_out == (uint64_t)1U)                                                                                    // | || [A.2.1] SC_SHRV ||
      && (omni_rotl32(OMNI_BITS_VEC_SW32, 0U) == OMNI_BITS_VEC_SW32)                                                 // | || [A.2.1] SC_RL30 ||
      && (omni_rotr32(omni_rotl32(OMNI_BITS_VEC_SW32, (uint8_t)OMNI_BITS_SH_8),                                      // | || [A.2.1] SC_RR3A ||
              (uint8_t)OMNI_BITS_SH_8)                                                                               // | || [A.2.1] SC_RR3B ||
          == OMNI_BITS_VEC_SW32)                                                                                     // | || [A.2.1] SC_RR3C ||
      && (omni_rotl64(vec64, 0U) == vec64)                                                                           // | || [A.2.1] SC_RL60 ||
      && (omni_rotr64(omni_rotl64(vec64, (uint8_t)OMNI_BITS_SH_8),                                                   // | || [A.2.1] SC_RR6A ||
              (uint8_t)OMNI_BITS_SH_8)                                                                               // | || [A.2.1] SC_RR6B ||
          == vec64)                                                                                                  // | || [A.2.1] SC_RR6C ||
      && (omni_parity32(0U) == 0U) && (omni_parity32(1U) == 1U) && (omni_parity32(3U) == 0U)                         // | || [A.2.1] SC_PR3  ||
      && (omni_parity64(0U) == 0U) && (omni_parity64(OMNI_B_MSB64_) == 1U)                                           // | || [A.2.1] SC_PR6  ||
      && (OMNI_BITS_EXTRACT_U8(0xFFU, 8U, 3U) == 0U)                                                                 // | || [A.2.1] SC_EX8  ||
      && (OMNI_BITS_EXTRACT_U16(OMNI_BITS_VEC_SW16, 4U, 8U) == 0x23U)                                                // | || [A.2.1] SC_EX16 ||
      && (OMNI_BITS_INSERT_U16(OMNI_BITS_VEC_SW16, 0xAAU, 4U, 8U) == 0x1AA4U)                                        // | || [A.2.1] SC_IN16 ||
      && (OMNI_BITS_EXTRACT_U32(OMNI_BITS_VEC_SW32, 8U, 8U) == 0x56U)                                                // | || [A.2.1] SC_EX32 ||
      && (OMNI_BITS_INSERT_U32(OMNI_BITS_VEC_SW32, 0xAAU, 8U, 8U) == 0x1234AA78U)                                    // | || [A.2.1] SC_IN32 ||
      && (OMNI_BITS_EXTRACT_U64(OMNI_BITS_INSERT_U64(vec64, 0xAAU, 40U, 8U), 40U, 8U) == 0xAAU);                     // | || [A.2.1] SC_IN64 ||
  aln_ok = !omni_is_pow2_u32(0U) && !omni_is_pow2_u64(0U) && !omni_is_pow2_size(3U)                                  // | || [A.2.1] AL_NP2  ||
      && (omni_align_down_size(13U, 8U) == 8U) && (omni_align_down_size(13U, 3U) == 0U)                              // | || [A.2.1] AL_DN   ||
      && (omni_align_up_size(13U, 8U, &aln_out) == OMNI_BITS_PROCEED) && (aln_out == 16U)                            // | || [A.2.1] AL_UP   ||
      && omni_is_aligned_ptr(&aligned_slot, 1U) && !omni_is_aligned_ptr(OMNI_NULL, 1U);                              // | || [A.2.1] AL_PTR  ||
  {                                                                                                                  // | || [A.2.1] EXT_OPN ||
    uint8_t ub[9];                                                                                                   // | || [A.2.1] EX_UB   ||
    uint64_t u_out = 42U;                                                                                            // | || [A.2.1] EX_U64  ||
    size_t s_out = 42U;                                                                                              // | || [A.2.1] EX_SZ   ||
    const uint64_t pa_4g = ((uint64_t)1U << OMNI_BITS_SH_32) + 17U;                                                  // | || [A.2.1] EX_PA   ||
    const uint64_t pa_exp = ((uint64_t)1U << OMNI_BITS_SH_32) + 4096U;                                               // | || [A.2.1] EX_PE   ||
    omni_store_le64_unaligned(&ub[1], vec64);                                                                        // | || [A.2.1] EX_SL8  ||
    swap_ok = swap_ok && (omni_load_le64_unaligned(&ub[1]) == vec64)                                                 // | || [A.2.1] EX_LL8  ||
        && (omni_load_be64_unaligned(&ub[1]) == exp64)                                                               // | || [A.2.1] EX_LB8  ||
        && (omni_load_le64_unaligned(OMNI_NULL) == 0U);                                                              // | || [A.2.1] EX_LN8  ||
    omni_store_be32_unaligned(&ub[1], OMNI_BITS_VEC_SW32);                                                           // | || [A.2.1] EX_SB4  ||
    swap_ok = swap_ok && (omni_load_be32_unaligned(&ub[1]) == OMNI_BITS_VEC_SW32)                                    // | || [A.2.1] EX_LB4  ||
        && (omni_load_le32_unaligned(&ub[1]) == OMNI_BITS_EXP_SW32);                                                 // | || [A.2.1] EX_LL4  ||
    omni_store_be16_unaligned(&ub[1], OMNI_BITS_VEC_SW16);                                                           // | || [A.2.1] EX_SB2  ||
    swap_ok = swap_ok && (omni_load_be16_unaligned(&ub[1]) == OMNI_BITS_VEC_SW16)                                    // | || [A.2.1] EX_LB2  ||
        && (omni_load_le16_unaligned(&ub[1]) == OMNI_BITS_EXP_SW16);                                                 // | || [A.2.1] EX_LL2  ||
    aln_ok = aln_ok && (omni_add_u64_checked(OMNI_B_F64_, 1U, &u_out) == OMNI_BITS_ROLLBACK)                         // | || [A.2.1] EX_AO   ||
        && (u_out == 42U)                                                                                            // | || [A.2.1] EX_AO2  ||
        && (omni_sub_u64_checked(1U, 2U, &u_out) == OMNI_BITS_ROLLBACK) && (u_out == 42U)                            // | || [A.2.1] EX_SO   ||
        && (omni_mul_u64_checked(OMNI_B_F64_, 2U, &u_out) == OMNI_BITS_ROLLBACK) && (u_out == 42U)                   // | || [A.2.1] EX_MO   ||
        && (omni_div_ceil_u64(10U, 0U, &u_out) == OMNI_BITS_ROLLBACK) && (u_out == 42U)                              // | || [A.2.1] EX_D0   ||
        && (omni_add_u64_checked(10U, 20U, &u_out) == OMNI_BITS_PROCEED) && (u_out == 30U)                           // | || [A.2.1] EX_AOK  ||
        && (omni_sub_u64_checked(30U, 12U, &u_out) == OMNI_BITS_PROCEED) && (u_out == 18U)                           // | || [A.2.1] EX_SOK  ||
        && (omni_mul_u64_checked(70000U, 70000U, &u_out) == OMNI_BITS_PROCEED)                                       // | || [A.2.1] EX_MOK1 ||
        && (u_out == ((uint64_t)70000U * (uint64_t)70000U))                                                          // | || [A.2.1] EX_MOK2 ||
        && (omni_div_ceil_u64(OMNI_B_F64_, OMNI_B_F64_, &u_out) == OMNI_BITS_PROCEED)                                // | || [A.2.1] EX_DOK1 ||
        && (u_out == 1U)                                                                                             // | || [A.2.1] EX_DOK2 ||
        && (omni_add_u64_sat(OMNI_B_F64_, 9U) == OMNI_B_F64_) && (omni_sub_u64_sat(3U, 9U) == 0U)                    // | || [A.2.1] EX_SAT  ||
        && (omni_add_size_checked(OMNI_B_SIZE_MAX_, 1U, &s_out) == OMNI_BITS_ROLLBACK)                               // | || [A.2.1] EX_ASZ1 ||
        && (s_out == 42U)                                                                                            // | || [A.2.1] EX_ASZ2 ||
        && (omni_mul_size_checked(OMNI_B_SIZE_MAX_, 2U, &s_out) == OMNI_BITS_ROLLBACK)                               // | || [A.2.1] EX_MSZ1 ||
        && (s_out == 42U)                                                                                            // | || [A.2.1] EX_MSZ2 ||
        && (omni_align_up_u64(pa_4g, 4096U, &u_out) == OMNI_BITS_PROCEED) && (u_out == pa_exp)                       // | || [A.2.1] EX_AU6  ||
        && omni_is_aligned_u64(pa_exp, 4096U)                                                                        // | || [A.2.1] EX_AD61 ||
        && (omni_align_down_u64(pa_4g, 4096U) == (pa_exp - 4096U));                                                  // | || [A.2.1] EX_AD62 ||
    {                                                                                                                // | || [A.2.1] WD_OPN  ||
      uint64_t w_hi = 7U;                                                                                            // | || [A.2.1] WD_HI   ||
      uint64_t w_lo = 7U;                                                                                            // | || [A.2.1] WD_LO   ||
      uint64_t q_out = 7U;                                                                                           // | || [A.2.1] WD_QO   ||
      uint64_t r_out = 7U;                                                                                           // | || [A.2.1] WD_RO   ||
      int64_t i_out = 7;                                                                                             // | || [A.2.1] WD_IO   ||
      int64_t eq_out = 7;                                                                                            // | || [A.2.1] WD_EQ   ||
      int64_t er_out = 7;                                                                                            // | || [A.2.1] WD_ER   ||
      aln_ok = aln_ok                                                                                                // | || [A.2.1] WD_CK0  ||
          && (omni_mul_u64_wide(OMNI_B_F64_, OMNI_B_F64_, &w_hi, &w_lo) == OMNI_BITS_PROCEED)                        // | || [A.2.1] WD_MW1  ||
          && (w_hi == (OMNI_B_F64_ - (uint64_t)1U)) && (w_lo == (uint64_t)1U)                                        // | || [A.2.1] WD_MW2  ||
          && (omni_div_u128_by_u64(w_hi, w_lo, OMNI_B_F64_, &q_out, &r_out) == OMNI_BITS_PROCEED)                    // | || [A.2.1] WD_DV1  ||
          && (q_out == OMNI_B_F64_) && (r_out == 0U)                                                                 // | || [A.2.1] WD_DV2  ||
          && (omni_div_u128_by_u64(5U, 0U, 5U, &q_out, &r_out) == OMNI_BITS_ROLLBACK)                                // | || [A.2.1] WD_DVO  ||
          && (omni_div_u128_by_u64(0U, 10U, 0U, &q_out, &r_out) == OMNI_BITS_ROLLBACK)                               // | || [A.2.1] WD_DVZ  ||
          && (omni_add_i64_checked(OMNI_B_I64_MAX_, 1, &i_out) == OMNI_BITS_ROLLBACK)                                // | || [A.2.1] WD_AO1  ||
          && (omni_add_i64_checked(OMNI_B_I64_MIN_, -1, &i_out) == OMNI_BITS_ROLLBACK)                               // | || [A.2.1] WD_AO2  ||
          && (omni_sub_i64_checked(OMNI_B_I64_MIN_, 1, &i_out) == OMNI_BITS_ROLLBACK)                                // | || [A.2.1] WD_SO1  ||
          && (omni_sub_i64_checked(0, OMNI_B_I64_MIN_, &i_out) == OMNI_BITS_ROLLBACK)                                // | || [A.2.1] WD_SO2  ||
          && (i_out == 7)                                                                                            // | || [A.2.1] WD_ICNY ||
          && (omni_add_i64_checked(-50, 20, &i_out) == OMNI_BITS_PROCEED) && (i_out == -30)                          // | || [A.2.1] WD_AOK  ||
          && (omni_sub_i64_checked(-1, OMNI_B_I64_MIN_, &i_out) == OMNI_BITS_PROCEED)                                // | || [A.2.1] WD_SOK1 ||
          && (i_out == OMNI_B_I64_MAX_)                                                                              // | || [A.2.1] WD_SOK2 ||
          && (omni_divmod_floor_i64(-1, 7, &eq_out, &er_out) == OMNI_BITS_PROCEED)                                   // | || [A.2.1] WD_EU1  ||
          && (eq_out == -1) && (er_out == 6)                                                                         // | || [A.2.1] WD_EU2  ||
          && (omni_divmod_floor_i64(OMNI_B_I64_MIN_, 2, &eq_out, &er_out) == OMNI_BITS_PROCEED)                      // | || [A.2.1] WD_EUM1 ||
          && (er_out == 0) && (omni_divmod_floor_i64(5, 0, &eq_out, &er_out) == OMNI_BITS_ROLLBACK)                  // | || [A.2.1] WD_EUZ  ||
          && (omni_min_u64(9U, 3U) == 3U) && (omni_max_u64(9U, 3U) == 9U)                                            // | || [A.2.1] WD_MNX  ||
          && (omni_clamp_u64(20U, 5U, 10U) == 10U) && (omni_clamp_u64(2U, 5U, 10U) == 5U)                            // | || [A.2.1] WD_CLM  ||
          && (omni_add_u16_sat(OMNI_B_F16_, 1U) == OMNI_B_F16_)                                                      // | || [A.2.1] WD_S16A ||
          && (omni_add_u16_sat(10U, 5U) == 15U)                                                                      // | || [A.2.1] WD_S16B ||
          && (omni_log2_floor_u64(0U) == 0U) && (omni_log2_floor_u64(1U) == 0U)                                      // | || [A.2.1] WD_LG1  ||
          && (omni_log2_floor_u64(64U) == 6U) && (omni_log2_floor_u64(OMNI_B_MSB64_) == 63U)                         // | || [A.2.1] WD_LG2  ||
          && (omni_next_pow2_u64(0U, &u_out) == OMNI_BITS_PROCEED) && (u_out == 1U)                                  // | || [A.2.1] WD_NP0  ||
          && (omni_next_pow2_u64(5U, &u_out) == OMNI_BITS_PROCEED) && (u_out == 8U)                                  // | || [A.2.1] WD_NP5  ||
          && (omni_next_pow2_u64(OMNI_B_MSB64_ + 1U, &u_out) == OMNI_BITS_ROLLBACK) && (u_out == 8U)                 // | || [A.2.1] WD_NPO  ||
          && (omni_next_pow2_size(33U, &s_out) == OMNI_BITS_PROCEED) && (s_out == 64U)                               // | || [A.2.1] WD_NPS  ||
          && omni_range_end_u64_checked(100U, 50U, &u_out) && (u_out == 150U)                                        // | || [A.2.1] WD_RE1  ||
          && !omni_range_end_u64_checked(OMNI_B_F64_, 1U, &u_out) && (u_out == 150U)                                 // | || [A.2.1] WD_RE2  ||
          && !omni_range_end_u64_checked(0U, 1U, (uint64_t *)OMNI_NULL)                                              // | || [A.2.1] WD_RE3  ||
          && !omni_ranges_overlap_u64(10U, 0U, 10U, 10U)                                                             // | || [A.2.1] WD_RV1A ||
          && !omni_ranges_overlap_u64(10U, 10U, 20U, 10U)                                                            // | || [A.2.1] WD_RV1B ||
          && omni_ranges_overlap_u64(10U, 11U, 20U, 10U)                                                             // | || [A.2.1] WD_RV2A ||
          && omni_ranges_overlap_u64(OMNI_B_F64_, 2U, 0U, 4U)                                                        // | || [A.2.1] WD_RV2B ||
          && omni_range_contains_u64(100U, 50U, 110U, 40U)                                                           // | || [A.2.1] WD_RC1A ||
          && !omni_range_contains_u64(100U, 50U, 110U, 41U)                                                          // | || [A.2.1] WD_RC1B ||
          && !omni_range_contains_u64(OMNI_B_F64_, 2U, OMNI_B_F64_, 1U);                                             // | || [A.2.1] WD_RC2  ||
    }                                                                                                                // | || [A.2.1] WD_CLS  ||
  }                                                                                                                  // | || [A.2.1] EXT_CLS ||
  sink_ok = (guard_cfg.version_tag == seed.version_tag)                                                              // | || [A.2.1] SNK_1   ||
      && (guard_cfg.max_align_pow2 == seed.max_align_pow2)                                                           // | || [A.2.1] SNK_2   ||
      && (guard_cfg.mode_mask == seed.mode_mask) && (guard_src == OMNI_BITS_SRC_DATA);                               // | || [A.2.1] SNK_3   ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [A.2.1] HLT_OPN ||
      sink_ok && (h1 < OMNI_BITS_AWAIT) && (h2 < OMNI_BITS_AWAIT)                                                    // | || [A.2.1] HLT_C1  ||
          && (h3 < OMNI_BITS_AWAIT) && (h4 < OMNI_BITS_AWAIT),                                                       // | || [A.2.1] HLT_C2  ||
      OMNI_BITS_HALT);                                                                                               // | || [A.2.1] S2_HLT  ||
  OMNI_THROW_IF(                                                                                                     // | || [A.2.1] RBK_OPN ||
      (h1 != OMNI_BITS_HALT) || (h2 != OMNI_BITS_HALT) || (h3 != OMNI_BITS_HALT)                                     // | || [A.2.1] RBK_C1  ||
          || (h4 != OMNI_BITS_HALT) || !rbk_ok || !opt_ok || !swap_ok || !scan_ok || !aln_ok,                        // | || [A.2.1] RBK_C2  ||
      OMNI_BITS_ROLLBACK);                                                                                           // | || [A.2.1] S2_RBK  ||
  return OMNI_BITS_PROCEED;                                                                                        // ==| || [A.2.1] S2_OK   ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Run quad-state T4 bits self-audit combining Section 1 & Section 2 via T4 meet. */                         // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline enum omnicode_bits_status                                                               // | || [A.2.1] RET_SA  ||
omni_bits_self_audit(void) OMNI_NOEXCEPT {                                                                           // | || [A.2.1] FN_SA   ||
  return omni_bits_t4_meet(omni_bits_sec1_always_pass(true), omni_bits_sec2_never_fail());                         // ==| || [A.2.1] SA_MEET ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
/** @brief Legacy bool self-audit bridge for Floor 0 prelude.h & c_prelude_test.c consumers. */                      // | || [A.2.1] DOC_LEG ||
OMNI_NODISCARD static inline bool omni_prelude_bits_self_audit(void) OMNI_NOEXCEPT {                                 // | || [A.2.1] FN_LEG  ||
  return ((unsigned int)OMNI_PRELUDE_WIDTH_SEALED != 0U)                                                             // | || [A.2.1] LEG_UP  ||
      && (omni_bits_self_audit() == OMNI_BITS_PROCEED);                                                            // ==| || [A.2.1] LEG_RET ||
}                                                                                                                    // | || [A.2.1] END_LEG ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Relational Assertions & Signal Triad Gate | AUDIT --> CLOSING ]---------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks OMNI_TRIPWIRE and runs single-pass bit-policy provenance + align gate via 4-Signal Quad.      | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Active Clear/Catch/Throw/Tripwire stops shift-trap disarming, provenance drift & non-pow2 aligns.   | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 runs OMNI_TRIPWIRE + triad_gate_core_ (1x resolve) & delegates public triad_gate wrappers.    | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (0x0F mode + max pow2 + SRC_DATA parity) | 0=AWAIT (OMNI_NULL fallback or narrowed)     | || [A.3] T4_COND1  ||
// || | T4_COND A.3+ -1=ROLLBACK (provenance drift, stale rev, non-pow2/>4K) | NULL=HALT (audit!=+1 or 0x07 no-trap)    | || [A.3] T4_COND2  ||
// || | ---[ A.3.1: Compile-Time Tripwire, Single-Pass Provenance Interlock & Bounded Align Gate ]--------------------- | || [A.3.1] GATE    ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (OMNI_PRELUDE_BITS_REV == OMNI_U_CONST(5))                                                                       // | || [A.3.1] WIRE_2A ||
        && ((OMNI_BITS_DEF_MODE & OMNI_BITS_MODE_SHIFT_TRAP) != OMNI_U_CONST(0)),                                    // | || [A.3.1] WIRE_2B ||
    prelude_bits_leaf_wire,                                                                                          // | || [A.3.1] WIRE_3  ||
    "Tripwire: Floor 0 bits Rev 5 & mandatory 0x08 SHIFT_TRAP invariant must hold"                                   // | || [A.3.1] WIRE_4  ||
);                                                                                                                 // ==| || [A.3.1] WIRE_5  ||
/** @brief Single-pass core triad gate taking precomputed sec2_ok & optional resolved sinks. */                      // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_bits_status omni_bits_triad_gate_core_(                                   // | || [A.3.1] FN_TGC  ||
    const omnicode_bits_cfg_t *probe_cfg, omnicode_bits_source_t caller_src, bool sec2_ok,                           // | || [A.3.1] TGC_AG1 ||
    omnicode_bits_cfg_t *OMNI_RESTRICT out_res, omnicode_bits_source_t *OMNI_RESTRICT out_src                        // | || [A.3.1] TGC_AG2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] TGC_OPN ||
  const omnicode_bits_cfg_t def_cfg = OMNI_BITS_DEFAULT_CFG;                                                         // | || [A.3.1] DEF_CF  ||
  const bool injected = (OMNI_BITS_CFG_INJECTED > 0);                                                                // | || [A.3.1] INJ_FLG ||
  const omnicode_bits_source_t exp_flb = OMNI_CATCH_OR(                                                              // | || [A.3.1] EXP_F1  ||
      injected, OMNI_BITS_SRC_CONFIG, OMNI_BITS_SRC_FALLBACK);                                                       // | || [A.3.1] EXP_F2  ||
  const bool sec1_ok = (omni_bits_sec1_always_pass(true) == OMNI_BITS_PROCEED);                                      // | || [A.3.1] S1_OK   ||
  omnicode_bits_cfg_t resolved;                                                                                      // | || [A.3.1] RES_CF  ||
  omnicode_bits_source_t src = OMNI_BITS_SRC_FALLBACK;                                                               // | || [A.3.1] RES_SR  ||
  enum omnicode_bits_status st;                                                                                      // | || [A.3.1] ST_VAR  ||
  bool prov_ok;                                                                                                      // | || [A.3.1] PRV_OK  ||
  OMNI_TRIPWIRE_GATE(sec1_ok && sec2_ok, OMNI_BITS_HALT);                                                            // | || [A.3.1] S3_HLT  ||
  st = omni_bits_resolve_cfg_from(probe_cfg, caller_src, &resolved, &src);                                           // | || [A.3.1] RES_RUN ||
  OMNI_TRIPWIRE_GATE(st != OMNI_BITS_HALT, OMNI_BITS_HALT);                                                          // | || [A.3.1] PSN_HLT ||
  OMNI_THROW_IF(st == OMNI_BITS_ROLLBACK, OMNI_BITS_ROLLBACK);                                                       // | || [A.3.1] RBK_THW ||
  if (probe_cfg != OMNI_NULL) {                                                                                      // | || [A.3.1] EXP_IF  ||
    const omnicode_bits_source_t exp_src = omni_bits_source_is_fallback(caller_src)                                  // | || [A.3.1] PRV_S1  ||
        ? OMNI_BITS_SRC_DATA : caller_src;                                                                           // | || [A.3.1] PRV_S2  ||
    prov_ok = (src == exp_src) && (resolved.version_tag == probe_cfg->version_tag)                                   // | || [A.3.1] PRV_D1  ||
        && (resolved.max_align_pow2 == probe_cfg->max_align_pow2)                                                    // | || [A.3.1] PRV_D2  ||
        && (resolved.mode_mask == probe_cfg->mode_mask);                                                             // | || [A.3.1] PRV_D3  ||
  } else {                                                                                                           // | || [A.3.1] FLB_EL  ||
    prov_ok = (src == exp_flb) && (resolved.version_tag == def_cfg.version_tag)                                      // | || [A.3.1] PRV_F1  ||
        && (resolved.max_align_pow2 == def_cfg.max_align_pow2)                                                       // | || [A.3.1] PRV_F2  ||
        && (resolved.mode_mask == def_cfg.mode_mask);                                                                // | || [A.3.1] PRV_F3  ||
  }                                                                                                                  // | || [A.3.1] PRV_EN  ||
  OMNI_THROW_IF(!prov_ok, OMNI_BITS_ROLLBACK);                                                                       // | || [A.3.1] PRV_THW ||
  if (out_res != OMNI_NULL) { *out_res = resolved; }                                                                 // | || [A.3.1] WR_RES  ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [A.3.1] WR_SRC  ||
  OMNI_CLEAR_IF(st == OMNI_BITS_PROCEED, OMNI_BITS_PROCEED);                                                         // | || [A.3.1] CLR_RET ||
  return OMNI_CATCH_OR(st == OMNI_BITS_PROCEED, OMNI_BITS_PROCEED, OMNI_BITS_AWAIT);                               // ==| || [A.3.1] CAT_RET ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/**
 * @brief Run live relational provenance assertions through Leaf 4A's 4-Signal Quad interlock gate.
 * @param[in] probe_cfg Optional borrowed bit policy card (OMNI_NULL selects fallback rung).
 * @return PROCEED (+1 full 0x0F suite), AWAIT (0 fallback/step-down), ROLLBACK (-1), or HALT (-2).
 */                                                                                                                  // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_bits_status                                                               // | || [A.3.1] RET_TG  ||
omni_bits_triad_gate(const omnicode_bits_cfg_t *probe_cfg) OMNI_NOEXCEPT {                                           // | || [A.3.1] FN_TG   ||
  const bool sec2_ok = (omni_bits_sec2_never_fail() == OMNI_BITS_PROCEED);                                           // | || [A.3.1] TG_S2   ||
  return omni_bits_triad_gate_core_(probe_cfg, OMNI_BITS_SRC_DATA, sec2_ok,                                          // | || [A.3.1] TG_CA1  ||
      (omnicode_bits_cfg_t *)OMNI_NULL, (omnicode_bits_source_t *)OMNI_NULL);                                      // ==| || [A.3.1] TG_CA2  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
/** @brief Section 3 alias delegating live bit assertions to omni_bits_triad_gate(). */                              // | || [A.3.1] DOC_S3  ||
OMNI_NODISCARD static inline enum omnicode_bits_status                                                               // | || [A.3.1] RET_S3  ||
omni_bits_sec3_assertions(const omnicode_bits_cfg_t *probe_cfg) OMNI_NOEXCEPT {                                      // | || [A.3.1] FN_S3   ||
  return omni_bits_triad_gate(probe_cfg);                                                                          // ==| || [A.3.1] S3_CALL ||
}                                                                                                                    // | || [A.3.1] END_S3  ||
/** @brief Legacy int align triad gate delegating to omni_bits_eval_align() after self-audit. */                     // | || [A.3.1] DOC_LTG ||
OMNI_NODISCARD static inline int                                                                                     // | || [A.3.1] RET_LTG ||
omni_prelude_bits_triad_gate(size_t val, size_t align) OMNI_NOEXCEPT {                                               // | || [A.3.1] FN_LTG  ||
  OMNI_TRIPWIRE_GATE(omni_prelude_bits_self_audit(), (int)OMNI_BITS_HALT);                                           // | || [A.3.1] LTG_HLT ||
  return (int)omni_bits_eval_align(val, align);                                                                    // ==| || [A.3.1] LTG_RET ||
}                                                                                                                    // | || [A.3.1] END_LTG ||
// || | Clear (+1) / Catch (0): OMNI_CLEAR_IF + OMNI_CATCH_OR | Throw (-1): OMNI_THROW_IF | Tripwire (-2): GATE/WIRE.   | || [A.3.1] SIG_SUM ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Width/Attrs Cross-Check & DAR_MAP | Z=0 EMERGENCE ]---------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Cross-checks width.h/attrs.h pow2 invariants via popcount, align edges, meet laws & DAR_MAP rows.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Leaky bitfields or pow2 drift fractures trit_lift.h, chassis/target.h & Floor 5 address alignment.  | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 runs single-pass omni_bits_edge_probe() + legacy bridge; A.4.2 binds DAR_MAP to error_codes.  | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (width/attrs pow2 + align edges + meet + 4-state triad clear) | 0=AWAIT (step-down)     | || [A.4] T4_COND1  ||
// || | T4_COND A.4+ -1=ROLLBACK (8192/non-pow2 or 0x1F leak) | NULL=HALT (disarmed 0x07 trap passed 1-up triad_gate)   | || [A.4] T4_COND2  ||
// || | ---[ A.4.1: Upstream Width/Attrs Pow2 Cross-Check, Align Edges, Meet Laws & 1-Layer-Up Convergence Probe ]----- | || [A.4.1] EDGE    ||
/** @brief Cross-check width.h/attrs.h pow2 rungs, align edges, meet laws & 4-state triad_gate. */                   // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_bits_status                                                               // | || [A.4.1] RET_EDG ||
omni_bits_edge_probe(void) OMNI_NOEXCEPT {                                                                           // | || [A.4.1] FN_EDG  ||
  const uint32_t rev5 = (uint32_t)OMNI_BITS_AXIOM_REV;                                                               // | || [A.4.1] REV5    ||
  const uint16_t max_a = (uint16_t)OMNI_BITS_MAX_ALIGN_POW2;                                                         // | || [A.4.1] MAX_A   ||
  const unsigned int act_m = (unsigned int)OMNI_BITS_DEF_MODE;                                                       // | || [A.4.1] ACT_M   ||
  const unsigned int full_m = (unsigned int)OMNI_BITS_MODE_ALL;                                                      // | || [A.4.1] FULL_M  ||
  const omnicode_bits_cfg_t act_cfg = OMNI_BITS_DEFAULT_CFG;                                                         // | || [A.4.1] ACT_CF  ||
  const enum omnicode_bits_status exp_act = OMNI_CATCH_OR(                                                           // | || [A.4.1] EXP_A1  ||
      act_m == full_m, OMNI_BITS_PROCEED, OMNI_BITS_AWAIT);                                                          // | || [A.4.1] EXP_A2  ||
  omnicode_bits_cfg_t *const no_c = (omnicode_bits_cfg_t *)OMNI_NULL;                                                // | || [A.4.1] NO_CFG  ||
  omnicode_bits_source_t *const no_s = (omnicode_bits_source_t *)OMNI_NULL;                                          // | || [A.4.1] NO_SRC  ||
  omnicode_bits_cfg_t trap_only;                                                                                     // | || [A.4.1] TRO_CF  ||
  omnicode_bits_cfg_t over_mode;                                                                                     // | || [A.4.1] OVM_CF  ||
  omnicode_bits_cfg_t no_trap;                                                                                       // | || [A.4.1] NTR_CF  ||
  enum omnicode_bits_status ntr_st;                                                                                  // | || [A.4.1] NTR_ST  ||
  bool cross_ok;                                                                                                     // | || [A.4.1] XCH_OK  ||
  bool meet_ok;                                                                                                      // | || [A.4.1] MET_OK  ||
  bool state_ok;                                                                                                     // | || [A.4.1] STT_OK  ||
  bool all_ok;                                                                                                       // | || [A.4.1] ALL_OK  ||
  trap_only.version_tag = rev5;                                                                                      // | || [A.4.1] TRO_V   ||
  trap_only.max_align_pow2 = max_a; trap_only.mode_mask = (uint16_t)OMNI_BITS_MODE_SHIFT_TRAP;                       // | || [A.4.1] TRO_AM  ||
  over_mode.version_tag = rev5;                                                                                      // | || [A.4.1] OVM_V   ||
  over_mode.max_align_pow2 = max_a; over_mode.mode_mask = OMNI_BITS_OVER_MODE31;                                     // | || [A.4.1] OVM_AM  ||
  no_trap.version_tag = rev5;                                                                                        // | || [A.4.1] NTR_V   ||
  no_trap.max_align_pow2 = max_a; no_trap.mode_mask = OMNI_BITS_NO_TRAP_MASK7;                                       // | || [A.4.1] NTR_AM  ||
  cross_ok = (omni_popcount32((uint32_t)OMNI_WIDTH_WORD_ABS_MIN) == 1U)                                              // | || [A.4.1] XC_W16  ||
      && (omni_popcount32((uint32_t)OMNI_WIDTH_WORD_MID_BITS) == 1U)                                                 // | || [A.4.1] XC_W32  ||
      && (omni_popcount32((uint32_t)OMNI_WIDTH_WORD_ABS_MAX) == 1U)                                                  // | || [A.4.1] XC_W64  ||
      && (omni_popcount32((uint32_t)OMNI_HOST_PTR_BYTES) == 1U)                                                      // | || [A.4.1] XC_PTR  ||
      && (omni_popcount32((uint32_t)OMNI_ATTRS_MIN_ALIGN) == 1U)                                                     // | || [A.4.1] XC_AMN  ||
      && (omni_popcount32((uint32_t)OMNI_ATTRS_IDEAL_ALIGN) == 1U)                                                   // | || [A.4.1] XC_AID  ||
      && (omni_popcount32((uint32_t)OMNI_ATTRS_MAX_ALIGN) == 1U)                                                     // | || [A.4.1] XC_AMX  ||
      && (omni_bits_eval_align(0U, (size_t)OMNI_BITS_ALIGN_ABS_MIN) == OMNI_BITS_PROCEED)                            // | || [A.4.1] XC_A1   ||
      && (omni_bits_eval_align(1U, (size_t)max_a) == OMNI_BITS_PROCEED);                                             // | || [A.4.1] XC_A4K  ||
  meet_ok = (omni_bits_t4_meet(OMNI_BITS_PROCEED, OMNI_BITS_HALT) == OMNI_BITS_HALT)                                 // | || [A.4.1] M_HLT   ||
      && (omni_bits_t4_meet(OMNI_BITS_AWAIT, OMNI_BITS_ROLLBACK) == OMNI_BITS_ROLLBACK)                              // | || [A.4.1] M_RBK   ||
      && (omni_bits_t4_meet(OMNI_BITS_PROCEED, OMNI_BITS_AWAIT) == OMNI_BITS_AWAIT)                                  // | || [A.4.1] M_AWT   ||
      && (omni_bits_t4_meet(OMNI_BITS_PROCEED, OMNI_BITS_PROCEED) == OMNI_BITS_PROCEED);                             // | || [A.4.1] M_PRD   ||
  ntr_st = omni_bits_triad_gate_core_(&no_trap, OMNI_BITS_SRC_DATA, true, no_c, no_s);                               // | || [A.4.1] RUN_NTR ||
  OMNI_TRIPWIRE_GATE(ntr_st == OMNI_BITS_HALT, OMNI_BITS_HALT);                                                      // | || [A.4.1] EDG_HLT ||
  state_ok =                                                                                                         // | || [A.4.1] ST_OPN  ||
      (omni_bits_triad_gate_core_(&act_cfg, OMNI_BITS_SRC_DATA, true, no_c, no_s) == exp_act)                        // | || [A.4.1] ST_ACT  ||
      && (omni_bits_triad_gate_core_(OMNI_NULL, OMNI_BITS_SRC_DATA, true, no_c, no_s)                                // | || [A.4.1] ST_NUL1 ||
          == OMNI_BITS_AWAIT)                                                                                        // | || [A.4.1] ST_NUL2 ||
      && (omni_bits_triad_gate_core_(&trap_only, OMNI_BITS_SRC_DATA, true, no_c, no_s)                               // | || [A.4.1] ST_TRO1 ||
          == OMNI_BITS_AWAIT)                                                                                        // | || [A.4.1] ST_TRO2 ||
      && (omni_bits_triad_gate_core_(&over_mode, OMNI_BITS_SRC_DATA, true, no_c, no_s)                               // | || [A.4.1] ST_OVM1 ||
          == OMNI_BITS_ROLLBACK);                                                                                    // | || [A.4.1] ST_OVM2 ||
  all_ok = cross_ok && meet_ok && state_ok;                                                                          // | || [A.4.1] CHK_ALL ||
  return OMNI_CATCH_OR(all_ok, OMNI_BITS_PROCEED, OMNI_BITS_ROLLBACK);                                             // ==| || [A.4.1] EDG_RET ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
/** @brief Legacy bool emergence bridge for Floor 0 prelude.h omni_prelude_edge_probe(). */                          // | || [A.4.1] DOC_LEP ||
OMNI_NODISCARD static inline bool omni_prelude_bits_edge_probe(void) OMNI_NOEXCEPT {                                 // | || [A.4.1] FN_LEP  ||
  return omni_bits_edge_probe() == OMNI_BITS_PROCEED;                                                              // ==| || [A.4.1] LEP_RET ||
}                                                                                                                    // | || [A.4.1] END_LEP ||
// || | ---[ A.4.2: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 1-Layer-Up Consumer Seam) ]------------- | || [A.4.2] DAR_MAP ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF9 ROLLBACK) | NULL:TRIPWIRE (0xF3 HALT)  | || [A.4.2] SIG_QUD ||
// || | DAR_MAP 1: sec=A.1 | target=bits.h:O.3..O.4     | res=R20 | code=T0.F0.BITS.ERR_DISARMED_SHIFT_LOCK | 0xF3      | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=bits.h:B.1..B.2     | res=R10 | code=T0.F0.BITS.ERR_VOID_INTERFACE_REV | 0xFF       | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=bits.h:resolve      | res=R15 | code=T0.F0.BITS.ERR_NON_POW2_ALIGN_OOB | 0xF9       | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=trit_lift+chassis   | res=R5  | code=T0.F0.BITS.ERR_SHIFT_OR_ROTATE_OOB | 0xF9      | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Twin-Rail Clarity & Composite Arbiter (AUDIT --> CLOSING) | Z=0 PROOF ]-+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes sec1..sec4 via omni_bits_t4_meet(), CPI- Macro clarity & live VALID/SOUND Proof Sheet.  | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Macro CPI- ground clarity (CLEAR/CATCH/THROW/TRIP) distinct from Micro -SI request control.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exposes si<->cpi transducers, macro_clarity() over sec1/sec2/sec4 & 4-room audit_verdict().   | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Twin-Rail Transducers, Macro CPI- Clarity Evaluator & Composite Four-Section T4 Arbiter ]---------- | || [A.5.1] ARBITER ||
/** @brief Translate a -SI bits control state into its corresponding CPI- clarity signal. */                         // | || [A.5.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_bits_cpi_signal                                                           // | || [A.5.1] RET_S2C ||
omni_bits_si_to_cpi(enum omnicode_bits_status st) OMNI_NOEXCEPT {                                                    // | || [A.5.1] FN_S2C  ||
  OMNI_CLEAR_IF(st == OMNI_BITS_PROCEED, OMNI_BITS_CPI_CLEAR);                                                       // | || [A.5.1] S2C_CLR ||
  if (st == OMNI_BITS_AWAIT) {                                                                                       // | || [A.5.1] S2C_A   ||
    return OMNI_BITS_CPI_CATCH;                                                                                      // | || [A.5.1] S2C_CAT ||
  }                                                                                                                  // | || [A.5.1] S2C_EA  ||
  OMNI_THROW_IF(st == OMNI_BITS_ROLLBACK, OMNI_BITS_CPI_THROW);                                                      // | || [A.5.1] S2C_THW ||
  return OMNI_BITS_CPI_TRIP;                                                                                       // ==| || [A.5.1] S2C_TRP ||
}                                                                                                                    // | || [A.5.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI bits control rail value. */                         // | || [A.5.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_bits_status                                                               // | || [A.5.1] RET_C2S ||
omni_bits_cpi_to_si(enum omnicode_bits_cpi_signal sig) OMNI_NOEXCEPT {                                               // | || [A.5.1] FN_C2S  ||
  OMNI_CLEAR_IF(sig == OMNI_BITS_CPI_CLEAR, OMNI_BITS_PROCEED);                                                      // | || [A.5.1] C2S_PRD ||
  if (sig == OMNI_BITS_CPI_CATCH) {                                                                                  // | || [A.5.1] C2S_K   ||
    return OMNI_BITS_AWAIT;                                                                                          // | || [A.5.1] C2S_AWT ||
  }                                                                                                                  // | || [A.5.1] C2S_EK  ||
  OMNI_THROW_IF(sig == OMNI_BITS_CPI_THROW, OMNI_BITS_ROLLBACK);                                                     // | || [A.5.1] C2S_RBK ||
  return OMNI_BITS_HALT;                                                                                           // ==| || [A.5.1] C2S_HLT ||
}                                                                                                                    // | || [A.5.1] END_C2S ||
/** @brief Project already-computed sec1/sec2/sec4 ground meet onto Macro CPI- clarity rail. */                      // | || [A.5.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_bits_cpi_signal                                                           // | || [A.5.1] RET_MFG ||
omni_bits_macro_from_ground(enum omnicode_bits_status s_ground) OMNI_NOEXCEPT {                                      // | || [A.5.1] FN_MFG  ||
  const bool injected = (OMNI_BITS_CFG_INJECTED > 0);                                                                // | || [A.5.1] MFG_INJ ||
  if ((s_ground == OMNI_BITS_PROCEED) && injected) {                                                                 // | || [A.5.1] MFG_IF  ||
    return OMNI_BITS_CPI_CATCH;                                                                                      // | || [A.5.1] MFG_CAT ||
  }                                                                                                                  // | || [A.5.1] MFG_EIF ||
  return omni_bits_si_to_cpi(s_ground);                                                                            // ==| || [A.5.1] MFG_RET ||
}                                                                                                                    // | || [A.5.1] END_MFG ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/sec4 on CPI- rail; catches overrides. */                     // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_bits_cpi_signal                                                           // | || [A.5.1] RET_MAC ||
omni_bits_macro_clarity(void) OMNI_NOEXCEPT {                                                                        // | || [A.5.1] FN_MAC  ||
  const bool up_ok = ((uint32_t)OMNI_PRELUDE_DIALECT_SEALED != 0U)                                                   // | || [A.5.1] MAC_UP1 ||
      && ((uint32_t)OMNI_PRELUDE_ATTRS_SEALED != 0U) && ((uint32_t)OMNI_PRELUDE_TRIAD_SEALED != 0U)                  // | || [A.5.1] MAC_UP2 ||
      && ((uint32_t)OMNI_PRELUDE_WIDTH_SEALED != 0U) && omni_width_is_ready();                                       // | || [A.5.1] MAC_UP3 ||
  enum omnicode_bits_status s24;                                                                                     // | || [A.5.1] MAC_24  ||
  enum omnicode_bits_status s_ground;                                                                                // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_BITS_CPI_TRIP);                                                                     // | || [A.5.1] MAC_TRP ||
  s24 = omni_bits_t4_meet(omni_bits_sec2_never_fail(), omni_bits_edge_probe());                                      // | || [A.5.1] MAC_C24 ||
  s_ground = omni_bits_t4_meet(omni_bits_sec1_always_pass(true), s24);                                               // | || [A.5.1] MAC_CGN ||
  return omni_bits_macro_from_ground(s_ground);                                                                    // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 bit proof sections via Twin-Rail T4 meet-lattice (1x sec2). */                              // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_bits_status                                                               // | || [A.5.1] RET_VRD ||
omni_bits_audit_verdict(const omnicode_bits_cfg_t *cfg) OMNI_NOEXCEPT {                                              // | || [A.5.1] FN_VRD  ||
  const bool up_ok = ((uint32_t)OMNI_PRELUDE_DIALECT_SEALED != 0U)                                                   // | || [A.5.1] VRD_UP1 ||
      && ((uint32_t)OMNI_PRELUDE_ATTRS_SEALED != 0U) && ((uint32_t)OMNI_PRELUDE_TRIAD_SEALED != 0U)                  // | || [A.5.1] VRD_UP2 ||
      && ((uint32_t)OMNI_PRELUDE_WIDTH_SEALED != 0U) && omni_width_is_ready();                                       // | || [A.5.1] VRD_UP3 ||
  const enum omnicode_bits_status s1 =                                                                               // | || [A.5.1] VRD_S1A ||
      OMNI_CATCH_OR(up_ok, omni_bits_sec1_always_pass(true), OMNI_BITS_HALT);                                        // | || [A.5.1] VRD_S1B ||
  const enum omnicode_bits_status s2 = omni_bits_sec2_never_fail();                                                  // | || [A.5.1] VRD_S2  ||
  const bool sa_ok = (omni_bits_t4_meet(s1, s2) >= OMNI_BITS_AWAIT);                                                 // | || [A.5.1] VRD_SA  ||
  const enum omnicode_bits_status s3 = omni_bits_triad_gate_core_(cfg, OMNI_BITS_SRC_DATA, sa_ok,                    // | || [A.5.1] VRD_S3A ||
      (omnicode_bits_cfg_t *)OMNI_NULL, (omnicode_bits_source_t *)OMNI_NULL);                                        // | || [A.5.1] VRD_S3B ||
  const enum omnicode_bits_status s4 = omni_bits_edge_probe();                                                       // | || [A.5.1] VRD_S4  ||
  const enum omnicode_bits_status gnd = omni_bits_t4_meet(s1, omni_bits_t4_meet(s2, s4));                            // | || [A.5.1] VRD_GN  ||
  const enum omnicode_bits_cpi_signal mc =                                                                           // | || [A.5.1] VRD_MC1 ||
      OMNI_CATCH_OR(up_ok, omni_bits_macro_from_ground(gnd), OMNI_BITS_CPI_TRIP);                                    // | || [A.5.1] VRD_MC2 ||
  return OMNI_CATCH_OR(up_ok, omni_bits_t4_meet(omni_bits_cpi_to_si(mc), s3), OMNI_BITS_HALT);                     // ==| || [A.5.1] MEET_OK ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves byte swaps reverse cleanly, bit scans never crash on zero, bitfield shifts      : || [A.6] HUMAN     ||
// ||   :   cannot invoke undefined behavior, and page alignment traps overflow before Block 5 seals out.               : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 4A [BITS] 4x4 state-machine bench pinning 9 static asserts,   : || [A.6] ENGINE    ||
// ||   :   1 compile-time OMNI_TRIPWIRE, width/attrs pow2 cross-check, single-pass Quad gating, CPI- & DAR_MAP.        : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=prelude | subsystems=3 | archetype=c_header_abi                       : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=10 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & TWIN-RAIL GATE | AUDIT --> CLOSING | Leaf 4A Baton   | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Sandwich & Flight Card | [C.2] Safe-Stop | [C.3] Record | [C.4] Commit | [C.5]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 4A closing port (baton 0x2F -> trit_lift.h). | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Single-pass 20B Flight Card, execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Bit Primitives Execution & 20B Flight Card | Z=0 EXECUTION ]-------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes the 20B Flight Card in 1 pass, gates execute() through Block 4, & proves is_ready().    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x2F passes independently of order.h only after 0x08 SHIFT_TRAP & Leaf 0..3 ready.    | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, captures res_cfg/res_src in triad_gate_core_ & commits baton 0x2F.      | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Single-Pass 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]---------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 4A Flight Card synthesizer returning resolved cfg/src (1x resolve). */                   // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_bits_status omni_bits_flight_card_resolved_(                              // | || [C.1.1] FN_FCR1 ||
    const omnicode_bits_cfg_t *cfg,                                                                                  // | || [C.1.1] FN_FCR2 ||
    omnicode_bits_source_t caller_src,                                                                               // | || [C.1.1] FN_FCS  ||
    omnicode_bits_flight_card_t *OMNI_RESTRICT out_card,                                                             // | || [C.1.1] FN_FCR3 ||
    omnicode_bits_cfg_t *OMNI_RESTRICT out_res,                                                                      // | || [C.1.1] FN_FCR4 ||
    omnicode_bits_source_t *OMNI_RESTRICT out_src                                                                    // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_bits_cfg_t res_cfg = OMNI_BITS_DEFAULT_CFG;                                                               // | || [C.1.1] RES_CF  ||
  omnicode_bits_source_t res_src = OMNI_BITS_SRC_FALLBACK;                                                           // | || [C.1.1] RES_SR  ||
  const uint32_t dia_seal = (uint32_t)OMNI_PRELUDE_DIALECT_SEALED;                                                   // | || [C.1.1] DIA_SL  ||
  const uint32_t atr_seal = (uint32_t)OMNI_PRELUDE_ATTRS_SEALED;                                                     // | || [C.1.1] ATR_SL  ||
  const uint32_t trd_seal = (uint32_t)OMNI_PRELUDE_TRIAD_SEALED;                                                     // | || [C.1.1] TRD_SL  ||
  const uint32_t wid_seal = (uint32_t)OMNI_PRELUDE_WIDTH_SEALED;                                                     // | || [C.1.1] WID_SL  ||
  const bool wid_ok = (dia_seal != 0U) && (atr_seal != 0U) && (trd_seal != 0U) && (wid_seal != 0U)                   // | || [C.1.1] WID_OK1 ||
      && omni_width_is_ready();                                                                                      // | || [C.1.1] WID_OK2 ||
  const uint8_t up_mask = (uint8_t)OMNI_CATCH_OR(wid_ok, OMNI_BITS_UPSTREAM_MASK, 0U);                               // | || [C.1.1] UP_MSK  ||
  const bool up_ok = (up_mask == (uint8_t)OMNI_BITS_UPSTREAM_MASK);                                                  // | || [C.1.1] UP_OK   ||
  enum omnicode_bits_status s1;                                                                                      // | || [C.1.1] VAR_S1  ||
  enum omnicode_bits_status s2;                                                                                      // | || [C.1.1] VAR_S2  ||
  enum omnicode_bits_status s3;                                                                                      // | || [C.1.1] VAR_S3  ||
  enum omnicode_bits_status s4;                                                                                      // | || [C.1.1] VAR_S4  ||
  enum omnicode_bits_cpi_signal macro_cpi;                                                                           // | || [C.1.1] VAR_MC  ||
  enum omnicode_bits_status macro_st;                                                                                // | || [C.1.1] VAR_MS  ||
  enum omnicode_bits_status final_st;                                                                                // | || [C.1.1] VAR_FN  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  s1 = omni_bits_sec1_always_pass(true);                                                                             // | || [C.1.1] RUN_S1  ||
  s2 = omni_bits_sec2_never_fail();                                                                                  // | || [C.1.1] RUN_S2  ||
  s3 = omni_bits_triad_gate_core_(cfg, caller_src, s2 == OMNI_BITS_PROCEED, &res_cfg, &res_src);                     // | || [C.1.1] RUN_S3  ||
  s4 = omni_bits_edge_probe();                                                                                       // | || [C.1.1] RUN_S4  ||
  macro_cpi = OMNI_CATCH_OR(                                                                                         // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_bits_macro_from_ground(omni_bits_t4_meet(s1, omni_bits_t4_meet(s2, s4))),                          // | || [C.1.1] RUN_MC2 ||
      OMNI_BITS_CPI_TRIP);                                                                                           // | || [C.1.1] RUN_MC3 ||
  if (!up_ok) {                                                                                                      // | || [C.1.1] UP_CL1  ||
    s1 = OMNI_BITS_HALT;                                                                                             // | || [C.1.1] UP_CL2  ||
  }                                                                                                                  // | || [C.1.1] UP_CLE  ||
  macro_st = omni_bits_cpi_to_si(macro_cpi);                                                                         // | || [C.1.1] C2S_MC  ||
  final_st = OMNI_CATCH_OR(up_ok, omni_bits_t4_meet(macro_st, s3), OMNI_BITS_HALT);                                  // | || [C.1.1] TWIN_MT ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_bits_t4_meet(final_st, OMNI_BITS_ROLLBACK);                                                          // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_BITS_AWAIT)) {                                                                      // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_BITS_CUMULATIVE_MASK;                                                                 // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_BITS_INTERFACE_REV;                                                       // | || [C.1.1] ST_REV  ||
  out_card->max_align_pow2 = res_cfg.max_align_pow2;                                                                 // | || [C.1.1] ST_ALN  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->endian_little = (uint8_t)OMNI_ENDIAN_LITTLE;                                                             // | || [C.1.1] ST_END  ||
  out_card->upstream_mask = up_mask;                                                                                 // | || [C.1.1] ST_UPM  ||
  out_card->source = (uint8_t)res_src;                                                                               // | || [C.1.1] ST_SRC  ||
  out_card->commit_ok = commit_ok;                                                                                   // | || [C.1.1] ST_CMT  ||
  out_card->sec1_verify = (int8_t)s1;                                                                                // | || [C.1.1] ST_S1   ||
  out_card->sec2_validate = (int8_t)s2;                                                                              // | || [C.1.1] ST_S2   ||
  out_card->sec3_triad = (int8_t)s3;                                                                                 // | || [C.1.1] ST_S3   ||
  out_card->sec4_emerge = (int8_t)s4;                                                                                // | || [C.1.1] ST_S4   ||
  out_card->macro_cpi = (int8_t)macro_cpi;                                                                           // | || [C.1.1] ST_MAC  ||
  out_card->micro_si = (int8_t)s3;                                                                                   // | || [C.1.1] ST_MIC  ||
  out_card->final_t4 = (int8_t)final_st;                                                                             // | || [C.1.1] ST_FIN  ||
  out_card->baton_mask = baton_mask;                                                                                 // | || [C.1.1] ST_BTN  ||
  return final_st;                                                                                                 // ==| || [C.1.1] FC_RET  ||
}                                                                                                                    // | || [C.1.1] END_FCR ||
/** @brief Populate Leaf 4A 20B Flight Card preserving caller 2-bit provenance (0..3). */                            // | || [C.1.1] DOC_FF  ||
OMNI_NODISCARD static inline enum omnicode_bits_status                                                               // | || [C.1.1] RET_FF  ||
omni_bits_flight_card_from(                                                                                          // | || [C.1.1] FN_FF1  ||
    const omnicode_bits_cfg_t *cfg,                                                                                  // | || [C.1.1] FN_FF2  ||
    omnicode_bits_source_t caller_src,                                                                               // | || [C.1.1] FN_FF3  ||
    omnicode_bits_flight_card_t *OMNI_RESTRICT out_card                                                              // | || [C.1.1] FN_FF4  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FF5  ||
  return omni_bits_flight_card_resolved_(cfg, caller_src, out_card,                                                  // | || [C.1.1] FF_DL1  ||
      (omnicode_bits_cfg_t *)OMNI_NULL, (omnicode_bits_source_t *)OMNI_NULL);                                      // ==| || [C.1.1] FF_DL2  ||
}                                                                                                                    // | || [C.1.1] END_FF  ||
/** @brief Populate Leaf 4A 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0x0F batons. */                  // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_bits_status                                                               // | || [C.1.1] RET_FC  ||
omni_bits_flight_card(                                                                                               // | || [C.1.1] FN_FC1  ||
    const omnicode_bits_cfg_t *cfg,                                                                                  // | || [C.1.1] FN_FC2  ||
    omnicode_bits_flight_card_t *OMNI_RESTRICT out_card                                                              // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_bits_flight_card_from(cfg, OMNI_BITS_SRC_DATA, out_card);                                            // ==| || [C.1.1] FC_DL2  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect closing gate preserving honest caller 2-bit provenance (0..3). */                         // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_bits_status                                                               // | || [C.1.1] RET_EF  ||
omni_bits_execute_from(                                                                                              // | || [C.1.1] FN_EF1  ||
    const omnicode_bits_cfg_t *cfg,                                                                                  // | || [C.1.1] FN_EF2  ||
    omnicode_bits_source_t caller_src,                                                                               // | || [C.1.1] FN_EF3  ||
    omnicode_bits_cfg_t *OMNI_RESTRICT out_cfg,                                                                      // | || [C.1.1] FN_EF4  ||
    omnicode_bits_source_t *OMNI_RESTRICT out_src,                                                                   // | || [C.1.1] FN_EF5  ||
    omnicode_bits_flight_card_t *OMNI_RESTRICT out_card                                                              // | || [C.1.1] FN_EF6  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EF7  ||
  omnicode_bits_flight_card_t card;                                                                                  // | || [C.1.1] EX_CRD  ||
  omnicode_bits_cfg_t res_cfg = OMNI_BITS_DEFAULT_CFG;                                                               // | || [C.1.1] EX_RCF  ||
  omnicode_bits_source_t res_src = OMNI_BITS_SRC_FALLBACK;                                                           // | || [C.1.1] EX_RSR  ||
  const enum omnicode_bits_status card_st =                                                                          // | || [C.1.1] EX_BL1  ||
      omni_bits_flight_card_resolved_(cfg, caller_src, &card, &res_cfg, &res_src);                                   // | || [C.1.1] EX_BL2  ||
  enum omnicode_bits_status final_st;                                                                                // | || [C.1.1] EX_FST  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_BITS_HALT);                                                 // | || [C.1.1] EX_WHL  ||
    final_st = omni_bits_t4_meet(card_st, OMNI_BITS_ROLLBACK);                                                       // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_BITS_HALT, OMNI_BITS_ROLLBACK);                             // | || [C.1.1] EX_NMC  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    card.commit_ok = 0U;                                                                                             // | || [C.1.1] EX_NCM  ||
    card.baton_mask = 0U;                                                                                            // | || [C.1.1] EX_NBT  ||
    if (out_card != OMNI_NULL) { *out_card = card; }                                                                 // | || [C.1.1] EX_NCW  ||
    return final_st;                                                                                                 // | || [C.1.1] EX_NRT  ||
  }                                                                                                                  // | || [C.1.1] EX_NEN  ||
  if (card.commit_ok == 0U) {                                                                                        // | || [C.1.1] EX_RF1  ||
    if (out_card != OMNI_NULL) { *out_card = card; }                                                                 // | || [C.1.1] EX_RFW  ||
    return card_st;                                                                                                  // | || [C.1.1] EX_RFR  ||
  }                                                                                                                  // | || [C.1.1] EX_RFE  ||
  *out_cfg = res_cfg;                                                                                                // | || [C.1.1] EX_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                  // | || [C.1.1] EX_WSR  ||
  if (out_card != OMNI_NULL) { *out_card = card; }                                                                   // | || [C.1.1] EX_WCD  ||
  return card_st;                                                                                                  // ==| || [C.1.1] EX_RET  ||
}                                                                                                                    // | || [C.1.1] END_EXF ||
/** @brief Sandwich-Effect closing gate: routes through Block 4 Flight Card before Body commit. */                   // | || [C.1.1] DOC_EX  ||
OMNI_NODISCARD static inline enum omnicode_bits_status                                                               // | || [C.1.1] RET_EX  ||
omni_bits_execute(                                                                                                   // | || [C.1.1] FN_EX1  ||
    const omnicode_bits_cfg_t *cfg,                                                                                  // | || [C.1.1] FN_EX2  ||
    omnicode_bits_cfg_t *OMNI_RESTRICT out_cfg,                                                                      // | || [C.1.1] FN_EX3  ||
    omnicode_bits_source_t *OMNI_RESTRICT out_src,                                                                   // | || [C.1.1] FN_EX4  ||
    omnicode_bits_flight_card_t *OMNI_RESTRICT out_card                                                              // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_bits_execute_from(cfg, OMNI_BITS_SRC_DATA, out_cfg, out_src, out_card);                              // ==| || [C.1.1] EX_DLG  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 4A Flight Card commits baton 0x2F cleanly. */                   // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_bits_is_ready(void) OMNI_NOEXCEPT {                                           // | || [C.1.1] FN_RDY  ||
  const omnicode_bits_cfg_t act_cfg = OMNI_BITS_DEFAULT_CFG;                                                         // | || [C.1.1] RDY_CF  ||
  omnicode_bits_flight_card_t card;                                                                                  // | || [C.1.1] RDY_CD  ||
  const enum omnicode_bits_status st = omni_bits_flight_card(&act_cfg, &card);                                       // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_BITS_AWAIT) && (card.upstream_mask == (uint8_t)OMNI_BITS_UPSTREAM_MASK)                         // | || [C.1.1] RDY_OK1 ||
      && (card.commit_ok != 0U) && (card.baton_mask == (uint8_t)OMNI_BITS_CUMULATIVE_MASK);                        // ==| || [C.1.1] RDY_OK2 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 4A ABI) ]-------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 0x0F suite, max pow2 & 0x0F clear; pass baton 0x2F )   | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback or narrowed bit-mode; rest 0x2F )      | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> non-pow2, >4096, shift>=64, wrap; baton 0 )| || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> disarmed 0x08 SHIFT_TRAP, 0xFFFF poison or 0x0F breach )   | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 4A seal macros, and closes extern "C".  | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives downstream trit_lift.h, prelude.h, target.h & ASM TUs verifiable identity and C++ closure.    | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[prelude/trit_lift.h, prelude.h, chassis/target.h]   | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 0 Leaf 4A identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_PRELUDE_BITS_HEADER_ID "omnicode.track0.bedrock.prelude.bits.h"                                         // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 0 Leaf 4A Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_PRELUDE_BITS_SEALED OMNI_U_CONST(1)                                                                   // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x2F strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving byte swaps, zero-safe bit counts, zero-UB masks &  : || [C.5] HUMAN     ||
// ||   :   page alignment hold cleanly before handing baton 0x2F forward to trit_lift.h, prelude.h & chassis/target.h. : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes single-pass Sandwich-Effect C.1 gating (Closing->Audit->Body)  : || [C.5] ENGINE    ||
// ||   :   across 0x0F Leaf 0..3 readiness (order-free 0x2F DAG), exporting HEADER_ID/SEALED & closing extern "C".     : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F mode, max pow2 & 0x0F clear, baton 0x2F passed.         : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback or narrowed bit-mode rests safely.     : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; non-pow2, >4096, shift>=64, wrap or null refused.     : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; disarmed 0x08 SHIFT_TRAP, 0xFFFF poison or 0x0F breach locked.   : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Jeremiah 11:7 (open:WEB) [C79.40[-0000]]                                                 : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_PRELUDE_BITS_H */
