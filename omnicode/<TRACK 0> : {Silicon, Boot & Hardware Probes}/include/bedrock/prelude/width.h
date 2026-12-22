// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 0 Width Ladder           | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, stratum, width ladder, seams & laws.     | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect 2:1 ladder & POD brief. | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/prelude/width.h                    | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.prelude.width.h                                                          | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 0 Prelude Leaf 3A (Width Ladder & Pointer Envelope)                      | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | elastic_width_ladder                                                            | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-27                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-06                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation                                                   | || [M.4] SYSTEM    ||
// || | @role          ASM-Safe Byte/Word/Trit Constants, Host Width Latch, Pointer Corridor & 8B/20B Width PODs        | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 0 Leaf 3A Width Ladder)                                 | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | c99..c23 + c++11..23 | asm_safe                     | || [M.5] PROFILE   ||
// || | @scale         O(1) compile-time ladder pins & inline bounds probes over 16b..64b host targets                  | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       OMNICODE_ENHANCEMENT                                                                             | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | asm_safe_pins | pointer_corridor                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> 16-bit..64-bit (2:1 dual-rail)                            | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT | MIN=16b/8t | IDEAL=64b/32t | MAX=64b/32t (ptr 2B..16B CHERI)                         | || [EXT] ENVELOPE  ||
// || | @tags          domain:prelude subsystem:width_ladder subsystems:3 class:c_header floor:0 leaf:3a                | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: bedrock/prelude/triad.h | out: trit_lift.h, prelude.h, chassis/target.h                      | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Every word/trit/pointer constant emits pure OMNI_U_CONST tokens under __ASSEMBLER__.          | || [M.6] INVAR 2   ||
// || |                3. Hosts 16-bit, 32-bit, 64-bit & 128-bit CHERI pointer widths cleanly in [2B..16B].             | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezekiel 4:16                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "Moreover he said unto me, Son of man, behold, I will break the staff of bread in Jerusalem: and they shall : || [Z:-1] ANCHOR   ||
// ||   :    eat bread by weight, and with care; and they shall drink water by measure, and with astonishment:"         : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Genesis 28:12                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "He dreamed. Behold, a stairway set upon the earth, and the top of it reached to heaven. Behold, the angels : || [Z:-1] LIGHT    ||
// ||   :    of God ascending and descending on it."                                                                    : || [Z:-1] LIGHT+   ||
// ||   :   Coordinates: [C84.133[00++0]] (Ezekiel 4:16) | [C3.56[-+--+]] (Genesis 28:12)                               : || [Z:-1] COORDS   ||
// ||   : @principle     Word bits and ternary trit lanes weigh cleanly in exact 2:1 measure across hardware ladders    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:dc382ccea11d282a09bfd953:ad791a9a9569da69736bf0df19e036e0c175db66d01b74fc      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Measures computer word sizes from tiny 16-bit controllers up to 64-bit machines      : || [M.8] HUMAN     ||
// ||   :     and keeps pointer bounds verified cleanly.                                                                : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Owns ASM-safe width pins, OMNI_HOST_WORD_BITS, OMNI_BITS_TO_TRITS,    : || [M.8] ENGINE    ||
// ||   :     OMNI_TRITS_TO_BITS, 8B/20B width POD cards & pointer corridor gates cleanly on Floor 0 Leaf 3A (0x0F).    : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 2:1 bit-to-trit ladder, W^X/zero-heap safety & V2 witness locked; yielding Static Hemisphere X->B2. : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Width Ladder Axioms & PODs       | [Z:+1] THRESHOLD|| [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 0 Width Ladder Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..C++23 + ASM Floor 0 Leaf 3A manifold.  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Leaf 2 Baton & Extern-C Gate : Includes bedrock/prelude/triad.h & opens C++ extern "C" under !ASM.   | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, 8b byte, 16..64b/8..32t walls, 2..16B ptr, baton 0x0F & enums. | || [O.0] ITEM_3    ||
// || | - [O.4]    Corridor, Host Latch & PODs  : Config seam, width/ptr clamps, host width latch & 8B/20B width PODs.  | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience width ladder model + verified class=c_header posture.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Leaf 3A once-guard matched at EOF in Block 5.            | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents macro re-entry loops across staged prelude.h loads while giving clangd a clean doc root.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_PRELUDE_WIDTH_H cleanly outside !__ASSEMBLER__ for ASM parity.        | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 0 Leaf 3A hardware word, pointer corridor & 2:1 trit manifold. */                     // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_PRELUDE_WIDTH_H                                                                      // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_PRELUDE_WIDTH_H                                                                    // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0 Leaf 2 Dependency & Polyglot Extern-C Baton | Z=0 FIREWALL ]-----------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls Floor 0 Leaf 2 triad.h (0x07 baton) and opens C++ extern "C" cleanly inside !__ASSEMBLER__.   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (width -> triad; orthogonal to bytes.h) while keeping ASM clean.       | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes triad.h before !__ASSEMBLER__ so ASM inherits Rev 5, OMNI_U_CONST & Leaf 0..2 baton pins.  | || [O.2] DOC_HOW   ||
#include "bedrock/prelude/triad.h"                                                                                   // | || [O.2] TRIAD     ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, Byte/Word/Trit Ladder Walls, Pointer Corridor & Baton Axioms | Z=0 AXIOMS ]------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks immutable Rev 5, 8b byte, 2b/trit, 16..64b/8..32t walls, 2..16B ptr, baton 0x0F & enum mirror.| || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees hardware word & pointer corridor bounds with zero magic literals left in Blocks 3..5.    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe axioms & rung predicates; O.3.2 mirrors axioms as hoverable enums + sentinels.  | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Byte/Word/Trit Walls, Rung Predicates & Baton Pins ]------------------ | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 0 Leaf 3A Width Ladder interface ABI revision pin (Rev 5). */                             // | || [O.3.1] DOC_WRV ||
#define OMNI_WIDTH_INTERFACE_REV OMNI_U_CONST(5)                                                                   // ==| || [PIN] W_REV=5   ||
#ifndef OMNI_PRELUDE_WIDTH_REV                                                                                       // | || [O.3.1] PRV_IF  ||
/** @brief Backward-compatible Floor 0 width revision alias clamped strictly to Rev 5. */                            // | || [O.3.1] DOC_PRV ||
#define OMNI_PRELUDE_WIDTH_REV OMNI_PRELUDE_INTERFACE_REV                                                          // ==| || [PIN] WIDTH_REV ||
#endif /* OMNI_PRELUDE_WIDTH_REV */                                                                                  // | || [O.3.1] PRV_END ||
#if (OMNI_PRELUDE_WIDTH_REV != OMNI_WIDTH_INTERFACE_REV)                                                             // | || [O.3.1] CHK_REV ||
#error "O.3 OMNI_PRELUDE_WIDTH_REV diverged from Rev 5 width pin"                                                    // | || [O.3.1] ERR_REV ||
#endif                                                                                                               // | || [O.3.1] END_CHK ||
/** @brief Fixed bit count per addressable Track 0 byte (8 bits). */                                                 // | || [O.3.1] DOC_BYT ||
#define OMNI_PRELUDE_BYTE_BITS OMNI_U_CONST(8)                                                                       // | || [PIN] BYTE=8b   ||
/** @brief Binary bits consumed by one live dual-rail T4 ternary trit lane (2 bits). */                              // | || [O.3.1] DOC_T2B ||
#define OMNI_WIDTH_TRIT_BITS OMNI_U_CONST(2)                                                                         // | || [PIN] TRIT=2b   ||
/** @brief Unoverrideable survival-floor scalar register bit width (16-bit MCU/real-mode). */                        // | || [O.3.1] DOC_WMN ||
#define OMNI_WIDTH_WORD_ABS_MIN OMNI_U_CONST(16)                                                                     // | || [PIN] W_MIN=16b ||
/** @brief Canonical intermediate 32-bit scalar word ladder rung (32 bits). */                                       // | || [O.3.1] DOC_WMD ||
#define OMNI_WIDTH_WORD_MID_BITS OMNI_U_CONST(32)                                                                    // | || [PIN] W_MID=32b ||
/** @brief Unoverrideable maximum native scalar CPU word bit ceiling on host targets (64 bits). */                   // | || [O.3.1] DOC_WMX ||
#define OMNI_WIDTH_WORD_ABS_MAX OMNI_U_CONST(64)                                                                     // | || [PIN] W_MAX=64b ||
/** @brief Dual-rail live T4 trit lane count at 16-bit MIN floor (8 trits). */                                       // | || [O.3.1] DOC_TMN ||
#define OMNI_TRIT_MIN_LANES OMNI_U_CONST(8)                                                                          // | || [PIN] T_MIN=8t  ||
/** @brief Dual-rail live T4 trit lane count at 32-bit intermediate rung (16 trits). */                              // | || [O.3.1] DOC_TMD ||
#define OMNI_TRIT_MID_LANES OMNI_U_CONST(16)                                                                         // | || [PIN] T_MID=16t ||
/** @brief Dual-rail live T4 trit lane count at 64-bit MAX ceiling (32 trits). */                                    // | || [O.3.1] DOC_TMX ||
#define OMNI_TRIT_MAX_LANES OMNI_U_CONST(32)                                                                         // | || [PIN] T_MAX=32t ||
/** @brief Sub-word minimum 2:1 dual-rail lane bit width (4b nibble / QSPI / LUT4 floor). */                         // | || [O.3.1] DOC_LMN ||
#define OMNI_WIDTH_LANE_MIN_BITS OMNI_U_CONST(4)                                                                     // | || [PIN] L_MIN=4b  ||
/** @brief Sub-word 8-bit MCU ALU / byte-pack dual-rail lane bit width (8 bits). */                                  // | || [O.3.1] DOC_L8B ||
#define OMNI_WIDTH_LANE_SUB8_BITS OMNI_U_CONST(8)                                                                    // | || [PIN] L_SUB=8b  ||
/** @brief Wide vector / CHERI maximum 2:1 dual-rail lane bit ceiling (128 bits). */                                 // | || [O.3.1] DOC_LMX ||
#define OMNI_WIDTH_LANE_MAX_BITS OMNI_U_CONST(128)                                                                   // | || [PIN] L_MAX=128 ||
/** @brief Minimum dual-rail T4 trit lane count at 4-bit nibble floor (2 trits). */                                  // | || [O.3.1] DOC_TLN ||
#define OMNI_TRIT_LANE_ABS_MIN OMNI_U_CONST(2)                                                                       // | || [PIN] TL_MIN=2t ||
/** @brief Sub-word dual-rail T4 trit lane count at 8-bit byte rung (4 trits). */                                    // | || [O.3.1] DOC_TL4 ||
#define OMNI_TRIT_LANE_SUB4 OMNI_U_CONST(4)                                                                          // | || [PIN] TL_SUB=4t ||
/** @brief Wide vector dual-rail T4 trit lane ceiling at 128-bit lane (64 trits). */                                 // | || [O.3.1] DOC_TLX ||
#define OMNI_TRIT_LANE_ABS_MAX OMNI_U_CONST(64)                                                                      // | || [PIN] TL_MAX=64 ||
/** @brief Unoverrideable minimum addressable pointer byte floor (2 B = 16-bit survival target). */                  // | || [O.3.1] DOC_PMN ||
#define OMNI_WIDTH_PTR_ABS_MIN OMNI_U_CONST(2)                                                                       // | || [PIN] PTR>=2B   ||
/** @brief Unoverrideable max pointer byte ceiling including 128-bit CHERI capabilities (16B). */                    // | || [O.3.1] DOC_PMX ||
#define OMNI_WIDTH_PTR_ABS_MAX OMNI_U_CONST(16)                                                                      // | || [PIN] PTR<=16B  ||
/** @brief Compile-time helper predicate matching 16-bit or 32-bit scalar word rungs. */                             // | || [O.3.1] DOC_W12 ||
#define OMNI_WIDTH_IS_W16_32(b) (((b) == OMNI_U_CONST(16)) || ((b) == OMNI_U_CONST(32)))                             // | || [PIN] W16_32    ||
/** @brief Compile-time predicate matching canonical Track 0 scalar word rungs {16, 32, 64}. */                      // | || [O.3.1] DOC_WRG ||
#define OMNI_WIDTH_IS_RUNG_BITS(b) (OMNI_WIDTH_IS_W16_32(b) || ((b) == OMNI_U_CONST(64)))                            // | || [PIN] RUNG_BITS ||
/** @brief Compile-time predicate matching sub-word 4-bit or 8-bit dual-rail lane rungs. */                          // | || [O.3.1] DOC_SWB ||
#define OMNI_WIDTH_IS_SUBWORD_BITS(b) (((b) == OMNI_U_CONST(4)) || ((b) == OMNI_U_CONST(8)))                         // | || [PIN] SUBW_BITS ||
/** @brief Compile-time predicate matching 128-bit wide vector / CHERI dual-rail lane rung. */                       // | || [O.3.1] DOC_V12 ||
#define OMNI_WIDTH_IS_VEC128_BITS(b) ((b) == OMNI_U_CONST(128))                                                      // | || [PIN] VEC128_B  ||
/** @brief Compile-time helper matching 4..64-bit sub-word & scalar dual-rail lane rungs. */                         // | || [O.3.1] DOC_B46 ||
#define OMNI_WIDTH_IS_B4_64(b) (OMNI_WIDTH_IS_SUBWORD_BITS(b) || OMNI_WIDTH_IS_RUNG_BITS(b))                         // | || [PIN] B4_64     ||
/** @brief Compile-time predicate matching full 2:1 bit lane manifold {4,8,16,32,64,128}. */                         // | || [O.3.1] DOC_LNB ||
#define OMNI_WIDTH_IS_LANE_BITS(b) (OMNI_WIDTH_IS_B4_64(b) || OMNI_WIDTH_IS_VEC128_BITS(b))                          // | || [PIN] LANE_BITS ||
/** @brief Compile-time helper predicate matching 2-trit or 4-trit sub-word lane counts. */                          // | || [O.3.1] DOC_T24 ||
#define OMNI_WIDTH_IS_T2_4(t) (((t) == OMNI_U_CONST(2)) || ((t) == OMNI_U_CONST(4)))                                 // | || [PIN] T2_4      ||
/** @brief Compile-time helper predicate matching 8-trit or 16-trit word lane counts. */                             // | || [O.3.1] DOC_T86 ||
#define OMNI_WIDTH_IS_T8_16(t) (((t) == OMNI_U_CONST(8)) || ((t) == OMNI_U_CONST(16)))                               // | || [PIN] T8_16     ||
/** @brief Compile-time helper predicate matching 32-trit or 64-trit wide lane counts. */                            // | || [O.3.1] DOC_T36 ||
#define OMNI_WIDTH_IS_T32_64(t) (((t) == OMNI_U_CONST(32)) || ((t) == OMNI_U_CONST(64)))                             // | || [PIN] T32_64    ||
/** @brief Compile-time helper predicate matching 2..16-trit dual-rail lane counts. */                               // | || [O.3.1] DOC_T26 ||
#define OMNI_WIDTH_IS_T2_16(t) (OMNI_WIDTH_IS_T2_4(t) || OMNI_WIDTH_IS_T8_16(t))                                     // | || [PIN] T2_16     ||
/** @brief Compile-time predicate matching full 2:1 trit lane manifold {2,4,8,16,32,64}. */                          // | || [O.3.1] DOC_LNT ||
#define OMNI_WIDTH_IS_LANE_TRITS(t) (OMNI_WIDTH_IS_T2_16(t) || OMNI_WIDTH_IS_T32_64(t))                              // | || [PIN] LANE_TRIT ||
/** @brief Compile-time helper predicate matching 2B or 4B pointer envelope rungs. */                                // | || [O.3.1] DOC_P24 ||
#define OMNI_WIDTH_IS_P2_4(p) (((p) == OMNI_U_CONST(2)) || ((p) == OMNI_U_CONST(4)))                                 // | || [PIN] P2_4      ||
/** @brief Compile-time helper predicate matching 8B or 16B CHERI pointer envelope rungs. */                         // | || [O.3.1] DOC_P86 ||
#define OMNI_WIDTH_IS_P8_16(p) (((p) == OMNI_U_CONST(8)) || ((p) == OMNI_U_CONST(16)))                               // | || [PIN] P8_16     ||
/** @brief Compile-time predicate matching canonical Track 0 pointer rungs {2, 4, 8, 16} bytes. */                   // | || [O.3.1] DOC_PRG ||
#define OMNI_WIDTH_IS_RUNG_PTR(p) (OMNI_WIDTH_IS_P2_4(p) || OMNI_WIDTH_IS_P8_16(p))                                  // | || [PIN] RUNG_PTR  ||
/** @brief Exact stack-only byte footprint of omnicode_width_cfg_t (8 bytes, 0 padding). */                          // | || [O.3.1] DOC_CFB ||
#define OMNI_WIDTH_CFG_BYTES OMNI_U_CONST(8)                                                                         // | || [PIN] CFG_8B    ||
/** @brief Exact stack-only byte footprint of omnicode_width_flight_card_t (20 bytes, 0 pad). */                     // | || [O.3.1] DOC_FCB ||
#define OMNI_WIDTH_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                                // | || [PIN] FC_20B    ||
/** @brief Canonical Floor 0 Leaf 3A baton bit (0x08 = OMNI_PRELUDE_BIT_WIDTH). */                                   // | || [O.3.1] DOC_BTN ||
#define OMNI_WIDTH_BATON_BIT OMNI_U_CONST(8)                                                                         // | || [PIN] BATON_08  ||
/** @brief Required upstream Floor 0 relay mask beneath Leaf 3A (0x07 = DIA | ATTRS | TRIAD). */                     // | || [O.3.1] DOC_UPM ||
#define OMNI_WIDTH_UPSTREAM_MASK OMNI_U_CONST(7)                                                                     // | || [PIN] UP_0X07   ||
/** @brief Cumulative Floor 0 branch mask through Leaf 3A (0x0F = 0x07|WIDTH; indep of 0x10). */                     // | || [O.3.1] DOC_CUM ||
#define OMNI_WIDTH_CUMULATIVE_MASK OMNI_U_CONST(15)                                                                  // | || [PIN] MASK_0X0F ||
// || | ---[ O.3.2: Hoverable Width Ladder Axiom Enum Mirrors & Fault-Probe Sentinels ]-------------------------------- | || [O.3.2] AX_MIR  ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Typed compile-time mirror of O.3.1 width ladder pins, ptr rungs & batons for clangd. */                   // | || [O.3.2] DOC_AXE ||
enum omnicode_prelude_width_axioms {                                                                                 // | || [O.3.2] AX_ENUM ||
  OMNI_WIDTH_AXIOM_REV = 5,        /**< Immutable Rev 5 ABI pin (OMNI_WIDTH_INTERFACE_REV). */                       // | || [O.3.2] AX_REV  ||
  OMNI_WIDTH_AXIOM_BYTE_BITS = 8,  /**< Fixed addressable byte width (OMNI_PRELUDE_BYTE_BITS). */                    // | || [O.3.2] AX_BYT8 ||
  OMNI_WIDTH_AXIOM_TRIT_BITS = 2,  /**< Binary bits per dual-rail T4 trit lane (2:1 ratio). */                       // | || [O.3.2] AX_TRT2 ||
  OMNI_WIDTH_AXIOM_WORD_MIN = 16,  /**< Survival scalar word floor (16 bits). */                                     // | || [O.3.2] AX_WMIN ||
  OMNI_WIDTH_AXIOM_WORD_MID = 32,  /**< Intermediate scalar word rung (32 bits). */                                  // | || [O.3.2] AX_WMID ||
  OMNI_WIDTH_AXIOM_WORD_MAX = 64,  /**< Native scalar word ceiling (64 bits). */                                     // | || [O.3.2] AX_WMAX ||
  OMNI_WIDTH_AXIOM_TRIT_MIN = 8,   /**< Dual-rail T4 trit lanes at 16-bit MIN floor (8 trits). */                    // | || [O.3.2] AX_TMIN ||
  OMNI_WIDTH_AXIOM_TRIT_MID = 16,  /**< Dual-rail T4 trit lanes at 32-bit rung (16 trits). */                        // | || [O.3.2] AX_TMID ||
  OMNI_WIDTH_AXIOM_TRIT_MAX = 32,  /**< Dual-rail T4 trit lanes at 64-bit ceiling (32 trits). */                     // | || [O.3.2] AX_TMAX ||
  OMNI_WIDTH_AXIOM_LANE_MIN_B = 4, /**< Sub-word 2:1 lane minimum floor (4-bit nibble / LUT4). */                    // | || [O.3.2] AX_LMNB ||
  OMNI_WIDTH_AXIOM_LANE_SUB8_B = 8,/**< Sub-word 2:1 byte/ALU lane rung (8 bits). */                                 // | || [O.3.2] AX_LS8B ||
  OMNI_WIDTH_AXIOM_LANE_MAX_B = 128,/**< Wide vector / CHERI 2:1 lane ceiling (128 bits). */                         // | || [O.3.2] AX_LMXB ||
  OMNI_WIDTH_AXIOM_LANE_MIN_T = 2, /**< Dual-rail T4 trit lanes at 4-bit nibble floor (2 trits). */                  // | || [O.3.2] AX_LMNT ||
  OMNI_WIDTH_AXIOM_LANE_SUB4_T = 4,/**< Dual-rail T4 trit lanes at 8-bit byte rung (4 trits). */                     // | || [O.3.2] AX_LS4T ||
  OMNI_WIDTH_AXIOM_LANE_MAX_T = 64,/**< Dual-rail T4 trit lanes at 128-bit ceiling (64 trits). */                    // | || [O.3.2] AX_LMXT ||
  OMNI_WIDTH_AXIOM_PTR_MIN = 2,    /**< Minimum pointer byte floor (2B = 16-bit target). */                          // | || [O.3.2] AX_PMIN ||
  OMNI_WIDTH_AXIOM_PTR_MID = 4,    /**< Intermediate pointer byte rung (4B = 32-bit target). */                      // | || [O.3.2] AX_PMID ||
  OMNI_WIDTH_AXIOM_PTR_IDL = 8,    /**< Default workstation pointer byte rung (8B = 64-bit). */                      // | || [O.3.2] AX_PIDL ||
  OMNI_WIDTH_AXIOM_PTR_MAX = 16,   /**< Maximum pointer byte ceiling (16B = 128-bit CHERI). */                       // | || [O.3.2] AX_PMAX ||
  OMNI_WIDTH_AXIOM_CFG_BYTES = 8,  /**< Stack-only width cfg POD byte size (8B, 0 pad). */                           // | || [O.3.2] AX_CFG8 ||
  OMNI_WIDTH_AXIOM_FC_BYTES = 20,  /**< Stack-only width Flight Card byte size (20B, 0 pad). */                      // | || [O.3.2] AX_FC20 ||
  OMNI_WIDTH_AXIOM_BATON_BIT = 8,  /**< Leaf 3A DAG baton bit (0x08 = OMNI_PRELUDE_BIT_WIDTH). */                    // | || [O.3.2] AX_BTN8 ||
  OMNI_WIDTH_AXIOM_UP_MASK = 7,    /**< Required upstream Floor 0 mask (0x07 = DIA|ATR|TRD). */                      // | || [O.3.2] AX_UPM7 ||
  OMNI_WIDTH_AXIOM_CUM_MASK = 15   /**< Cumulative Floor 0 branch mask through Leaf 3A (0x0F). */                    // | || [O.3.2] AX_CM15 ||
};                                                                                                                   // | || [O.3.2] AX_END  ||
/** @brief 16-bit void/poison sentinel (0xFFFF = paired 0xFF TRIT_NULL_SENTINEL). */                                 // | || [O.3.2] DOC_V16 ||
#define OMNI_WIDTH_VOID_U16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                         // | || [PIN] VOID16    ||
/** @brief 32-bit void/poison ABI revision tag sentinel (0xFFFFFFFF). */                                             // | || [O.3.2] DOC_V32 ||
#define OMNI_WIDTH_VOID_REV32 ((uint32_t)OMNI_U_CONST(0xFFFFFFFF))                                                   // | || [PIN] VOID32    ||
/** @brief Canonical stale ABI revision probe constant (Rev 4 != Rev 5) for fault tests. */                          // | || [O.3.2] DOC_RV4 ||
#define OMNI_WIDTH_STALE_REV4 ((uint32_t)OMNI_U_CONST(4))                                                            // | || [PIN] STALE_RV4 ||
/** @brief Canonical non-rung word bit probe constant (12 bits not in {16, 32, 64}). */                              // | || [O.3.2] DOC_B12 ||
#define OMNI_WIDTH_BAD_ODD_BITS ((uint16_t)OMNI_U_CONST(12))                                                         // | || [PIN] BAD_W12   ||
/** @brief Canonical over-ceiling scalar word bit probe constant (128 bits > 64-bit wall). */                        // | || [O.3.2] DOC_O12 ||
#define OMNI_WIDTH_OVER_BITS128 ((uint16_t)OMNI_U_CONST(128))                                                        // | || [PIN] OVER_W128 ||
/** @brief Canonical under-floor pointer byte probe constant (1B < 2B survival floor). */                            // | || [O.3.2] DOC_SP1 ||
#define OMNI_WIDTH_SUB_PTR1 ((uint16_t)OMNI_U_CONST(1))                                                              // | || [PIN] SUB_PTR1  ||
/** @brief Canonical non-power-of-two pointer byte probe constant (6B inside 2..16B non-rung). */                    // | || [O.3.2] DOC_BP6 ||
#define OMNI_WIDTH_BAD_PTR6 ((uint16_t)OMNI_U_CONST(6))                                                              // | || [PIN] BAD_PTR6  ||
/** @brief Canonical over-ceiling pointer byte probe constant (32B > 16B CHERI ceiling). */                          // | || [O.3.2] DOC_O32 ||
#define OMNI_WIDTH_OVER_PTR32 ((uint16_t)OMNI_U_CONST(32))                                                           // | || [PIN] OVER_P32  ||
/** @brief Non-lane bit probe constant (6 bits not in {4,8,16,32,64,128}). */                                        // | || [O.3.2] DOC_LB6 ||
#define OMNI_WIDTH_BAD_LANE_BITS6 ((uint16_t)OMNI_U_CONST(6))                                                        // | || [PIN] BAD_LB6   ||
/** @brief Non-lane trit probe constant (3 trits not in {2,4,8,16,32,64}). */                                        // | || [O.3.2] DOC_LT3 ||
#define OMNI_WIDTH_BAD_LANE_TRITS3 ((uint8_t)OMNI_U_CONST(3))                                                        // | || [PIN] BAD_LT3   ||
/** @brief Over-ceiling bit lane probe constant (256 bits > 128-bit lane ceiling). */                                // | || [O.3.2] DOC_256 ||
#define OMNI_WIDTH_OVER_LANE_BITS256 ((uint16_t)OMNI_U_CONST(256))                                                   // | || [PIN] OVER_256B ||
/** @brief Over-ceiling trit lane probe constant (128 trits > 64-trit lane ceiling). */                              // | || [O.3.2] DOC_128 ||
#define OMNI_WIDTH_OVER_LANE_TRITS128 ((uint8_t)OMNI_U_CONST(128))                                                   // | || [PIN] OVER_128T ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Word/Pointer Corridor, Host Width Latch & Width POD Ontology | Z=0 FALLBACK ]-------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes config, clamps word/ptr rungs, latches host bit/ptr width & defines 8B/20B Twin-Rail PODs.   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Anchors 16..64b <=> 8..32t and 2..16B pointer bounds cleanly before Block 3 ladder math executes.   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps ASM-safe rungs; O.4.3 latches host widths & emits 8B/20B PODs.    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Width Override Latch) ]------------------------------- | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_WIDTH_HAS_GEN_CONFIG 1                                                                                  // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_WIDTH_HAS_GEN_CONFIG                                                                                    // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_WIDTH_HAS_GEN_CONFIG 0                                                                                  // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 0 Leaf 3A O.4.1 intake seam. */                             // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_WIDTH_HAS_GEN_CONFIG                                                        // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if (OMNI_WIDTH_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                             // | || [O.4.1] CHK_IN0 ||
/** @brief Compile-time provenance: 1 when generated config header override applied. */                              // | || [O.4.1] DOC_IN0 ||
#define OMNI_WIDTH_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON0 ||
#elif defined(OMNI_WORD_MIN_BITS)                                                                                    // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated config or -D WORD_MIN override applied. */                      // | || [O.4.1] DOC_IN1 ||
#define OMNI_WIDTH_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_WORD_IDEAL_BITS) || defined(OMNI_WORD_MAX_BITS)                                                   // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D WORD_IDEAL or WORD_MAX override applied. */                            // | || [O.4.1] DOC_IN2 ||
#define OMNI_WIDTH_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_PRELUDE_PTR_MIN_BYTES) || defined(OMNI_PRELUDE_PTR_IDEAL_BYTES)                                   // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D PTR_MIN or PTR_IDEAL override applied. */                              // | || [O.4.1] DOC_IN3 ||
#define OMNI_WIDTH_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON3 ||
#elif defined(OMNI_PRELUDE_PTR_MAX_BYTES) || defined(OMNI_HOST_WORD_BITS)                                            // | || [O.4.1] CHK_IN4 ||
/** @brief Compile-time provenance: 1 when -D PTR_MAX or HOST_WORD_BITS override applied. */                         // | || [O.4.1] DOC_IN4 ||
#define OMNI_WIDTH_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON4 ||
#elif defined(OMNI_TRIT_IDEAL_LANES) || defined(OMNI_HOST_PTR_BYTES)                                                 // | || [O.4.1] CHK_IN5 ||
/** @brief Compile-time provenance: 1 when -D TRIT_IDEAL_LANES or HOST_PTR_BYTES applied. */                         // | || [O.4.1] DOC_IN5 ||
#define OMNI_WIDTH_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON5 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 width/pointer fallback rungs apply. */                 // | || [O.4.1] DOC_IN0 ||
#define OMNI_WIDTH_CFG_INJECTED 0                                                                                    // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Word & Pointer Corridor Rungs (MIN / IDEAL / MAX) & O.3 Axiom Clamps ]----------------- | || [O.4.2] RUNGS   ||
#ifndef OMNI_WORD_MIN_BITS                                                                                           // | || [O.4.2] IF_WMN  ||
/** @brief Quarantined survival-floor scalar word bit width (default 16b; O.3 clamped). */                           // | || [O.4.2] DOC_WMN ||
#define OMNI_WORD_MIN_BITS OMNI_U_CONST(16)                                                                          // | || [PIN] W_MIN=16b ||
#endif /* OMNI_WORD_MIN_BITS */                                                                                      // | || [O.4.2] END_WMN ||
#ifndef OMNI_WORD_IDEAL_BITS                                                                                         // | || [O.4.2] IF_WID  ||
/** @brief Quarantined ideal workstation scalar word bit width (default 64b; overridable -D). */                     // | || [O.4.2] DOC_WID ||
#define OMNI_WORD_IDEAL_BITS OMNI_U_CONST(64)                                                                        // | || [DFLT] W_IDL=64 ||
#endif /* OMNI_WORD_IDEAL_BITS */                                                                                    // | || [O.4.2] END_WID ||
#ifndef OMNI_WORD_MAX_BITS                                                                                           // | || [O.4.2] IF_WMX  ||
/** @brief Quarantined upper native scalar CPU word ceiling (default 64b; O.3 clamped). */                           // | || [O.4.2] DOC_WMX ||
#define OMNI_WORD_MAX_BITS OMNI_U_CONST(64)                                                                          // | || [PIN] W_MAX=64b ||
#endif /* OMNI_WORD_MAX_BITS */                                                                                      // | || [O.4.2] END_WMX ||
#ifndef OMNI_TRIT_IDEAL_LANES                                                                                        // | || [O.4.2] IF_TID  ||
/** @brief Dual-rail live T4 trit lane count matching OMNI_WORD_IDEAL_BITS (default 32 trits). */                    // | || [O.4.2] DOC_TID ||
#define OMNI_TRIT_IDEAL_LANES (OMNI_WORD_IDEAL_BITS / OMNI_WIDTH_TRIT_BITS)                                          // | || [DFLT] T_IDL=32 ||
#endif /* OMNI_TRIT_IDEAL_LANES */                                                                                   // | || [O.4.2] END_TID ||
#ifndef OMNI_PRELUDE_PTR_MIN_BYTES                                                                                   // | || [O.4.2] IF_PMN  ||
/** @brief Quarantined minimum addressable pointer byte floor (default 2B = 16-bit target). */                       // | || [O.4.2] DOC_PMN ||
#define OMNI_PRELUDE_PTR_MIN_BYTES OMNI_U_CONST(2)                                                                   // | || [PIN] PTR_MIN=2 ||
#endif /* OMNI_PRELUDE_PTR_MIN_BYTES */                                                                              // | || [O.4.2] END_PMN ||
#ifndef OMNI_PRELUDE_PTR_IDEAL_BYTES                                                                                 // | || [O.4.2] IF_PID  ||
/** @brief Quarantined ideal pointer byte width (default 8B = 64-bit workstation; -D tunable). */                    // | || [O.4.2] DOC_PID ||
#define OMNI_PRELUDE_PTR_IDEAL_BYTES OMNI_U_CONST(8)                                                                 // | || [DFLT] PTR_ID=8 ||
#endif /* OMNI_PRELUDE_PTR_IDEAL_BYTES */                                                                            // | || [O.4.2] END_PID ||
#ifndef OMNI_PRELUDE_PTR_MAX_BYTES                                                                                   // | || [O.4.2] IF_PMX  ||
/** @brief Quarantined maximum pointer byte ceiling (default 16B = 128-bit CHERI cap ceiling). */                    // | || [O.4.2] DOC_PMX ||
#define OMNI_PRELUDE_PTR_MAX_BYTES OMNI_U_CONST(16)                                                                  // | || [PIN] PTR_MX=16 ||
#endif /* OMNI_PRELUDE_PTR_MAX_BYTES */                                                                              // | || [O.4.2] END_PMX ||
#if (OMNI_WORD_MIN_BITS < OMNI_WIDTH_WORD_ABS_MIN) || !OMNI_WIDTH_IS_RUNG_BITS(OMNI_WORD_MIN_BITS)                   // | || [O.4.2] CLM_WMN ||
#error "O.4 OMNI_WORD_MIN_BITS must be a valid rung in {16, 32, 64}"                                                 // | || [O.4.2] ERR_WMN ||
#endif                                                                                                               // | || [O.4.2] END_CWN ||
#if (OMNI_WORD_IDEAL_BITS < OMNI_WORD_MIN_BITS) || !OMNI_WIDTH_IS_RUNG_BITS(OMNI_WORD_IDEAL_BITS)                    // | || [O.4.2] CLM_WID ||
#error "O.4 OMNI_WORD_IDEAL_BITS must be a valid rung >= OMNI_WORD_MIN_BITS"                                         // | || [O.4.2] ERR_WID ||
#endif                                                                                                               // | || [O.4.2] END_CWI ||
#if (OMNI_WORD_MAX_BITS < OMNI_WORD_IDEAL_BITS) || (OMNI_WORD_MAX_BITS > OMNI_WIDTH_WORD_ABS_MAX)                    // | || [O.4.2] CLM_WMX ||
#error "O.4 ordering violated: WORD_IDEAL_BITS <= WORD_MAX_BITS <= 64"                                               // | || [O.4.2] ERR_WMX ||
#endif                                                                                                               // | || [O.4.2] END_CWX ||
#if !OMNI_WIDTH_IS_RUNG_BITS(OMNI_WORD_MAX_BITS)                                                                     // | || [O.4.2] CLM_WRG ||
#error "O.4 OMNI_WORD_MAX_BITS must be a valid scalar rung in {16, 32, 64}"                                          // | || [O.4.2] ERR_WRG ||
#endif                                                                                                               // | || [O.4.2] END_CWR ||
#if ((OMNI_TRIT_IDEAL_LANES * OMNI_WIDTH_TRIT_BITS) != OMNI_WORD_IDEAL_BITS)                                         // | || [O.4.2] CLM_T21 ||
#error "O.4 OMNI_TRIT_IDEAL_LANES * 2 must equal OMNI_WORD_IDEAL_BITS"                                               // | || [O.4.2] ERR_T21 ||
#endif                                                                                                               // | || [O.4.2] END_CT2 ||
#if (OMNI_PRELUDE_PTR_MIN_BYTES < OMNI_WIDTH_PTR_ABS_MIN)                                                            // | || [O.4.2] CLM_PMN ||
#error "O.4 OMNI_PRELUDE_PTR_MIN_BYTES breached O.3 2B survival floor"                                               // | || [O.4.2] ERR_PMN ||
#endif                                                                                                               // | || [O.4.2] END_CPN ||
#if !OMNI_WIDTH_IS_RUNG_PTR(OMNI_PRELUDE_PTR_MIN_BYTES)                                                              // | || [O.4.2] CLM_PNR ||
#error "O.4 OMNI_PRELUDE_PTR_MIN_BYTES must be a valid pointer rung in {2, 4, 8, 16}"                                // | || [O.4.2] ERR_PNR ||
#endif                                                                                                               // | || [O.4.2] END_CPR ||
#if (OMNI_PRELUDE_PTR_IDEAL_BYTES < OMNI_PRELUDE_PTR_MIN_BYTES)                                                      // | || [O.4.2] CLM_PID ||
#error "O.4 ordering violated: PTR_MIN_BYTES must be <= PTR_IDEAL_BYTES"                                             // | || [O.4.2] ERR_PID ||
#endif                                                                                                               // | || [O.4.2] END_CPI ||
#if !OMNI_WIDTH_IS_RUNG_PTR(OMNI_PRELUDE_PTR_IDEAL_BYTES)                                                            // | || [O.4.2] CLM_PIR ||
#error "O.4 OMNI_PRELUDE_PTR_IDEAL_BYTES must be a valid pointer rung in {2, 4, 8, 16}"                              // | || [O.4.2] ERR_PIR ||
#endif                                                                                                               // | || [O.4.2] END_CIR ||
#if (OMNI_PRELUDE_PTR_MAX_BYTES < OMNI_PRELUDE_PTR_IDEAL_BYTES)                                                      // | || [O.4.2] CLM_PMX ||
#error "O.4 ordering violated: PTR_IDEAL_BYTES must be <= PTR_MAX_BYTES"                                             // | || [O.4.2] ERR_PMX ||
#endif                                                                                                               // | || [O.4.2] END_CPX ||
#if (OMNI_PRELUDE_PTR_MAX_BYTES > OMNI_WIDTH_PTR_ABS_MAX)                                                            // | || [O.4.2] CLM_PAX ||
#error "O.4 OMNI_PRELUDE_PTR_MAX_BYTES breached O.3 16B CHERI ceiling"                                               // | || [O.4.2] ERR_PAX ||
#endif                                                                                                               // | || [O.4.2] END_CAX ||
#if !OMNI_WIDTH_IS_RUNG_PTR(OMNI_PRELUDE_PTR_MAX_BYTES)                                                              // | || [O.4.2] CLM_PXR ||
#error "O.4 OMNI_PRELUDE_PTR_MAX_BYTES must be a valid pointer rung in {2, 4, 8, 16}"                                // | || [O.4.2] ERR_PXR ||
#endif                                                                                                               // | || [O.4.2] END_CXR ||
// || | ---[ O.4.3: Active Host Word/Pointer Latch, Provenance, Twin-Rail & 8B/20B Width POD Ontology ]---------------- | || [O.4.3] ONTOLOGY||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
#ifndef OMNI_HOST_WORD_BITS                                                                                          // | || [O.4.3] IF_HWB  ||
#if defined(__SIZEOF_POINTER__) && (__SIZEOF_POINTER__ == 2)                                                         // | || [O.4.3] HW_P16  ||
/** @brief Active host scalar CPU word bit width latched at 16 bits from pointer size. */                            // | || [O.4.3] DOC_H16 ||
#define OMNI_HOST_WORD_BITS OMNI_U_CONST(16)                                                                         // | || [O.4.3] HOST=16 ||
#elif defined(__SIZEOF_POINTER__) && (__SIZEOF_POINTER__ == 4)                                                       // | || [O.4.3] HW_P32  ||
/** @brief Active host scalar CPU word bit width latched at 32 bits from pointer size. */                            // | || [O.4.3] DOC_H32 ||
#define OMNI_HOST_WORD_BITS OMNI_U_CONST(32)                                                                         // | || [O.4.3] HOST=32 ||
#elif defined(__SIZEOF_POINTER__) && (__SIZEOF_POINTER__ >= 8)                                                       // | || [O.4.3] HW_P64  ||
/** @brief Active host scalar CPU word bit width latched at 64 bits from pointer size. */                            // | || [O.4.3] DOC_H64 ||
#define OMNI_HOST_WORD_BITS OMNI_U_CONST(64)                                                                         // | || [O.4.3] HOST=64 ||
#elif defined(UINTPTR_MAX) && (UINTPTR_MAX <= 0xFFFFU)                                                               // | || [O.4.3] HW_U16  ||
/** @brief Active host scalar CPU word bit width latched at 16 bits from UINTPTR_MAX. */                             // | || [O.4.3] DOC_U16 ||
#define OMNI_HOST_WORD_BITS OMNI_U_CONST(16)                                                                         // | || [O.4.3] HOST=16 ||
#elif defined(UINTPTR_MAX) && (UINTPTR_MAX <= 0xFFFFFFFFUL)                                                          // | || [O.4.3] HW_U32  ||
/** @brief Active host scalar CPU word bit width latched at 32 bits from UINTPTR_MAX. */                             // | || [O.4.3] DOC_U32 ||
#define OMNI_HOST_WORD_BITS OMNI_U_CONST(32)                                                                         // | || [O.4.3] HOST=32 ||
#else                                                                                                                // | || [O.4.3] HW_ELS  ||
/** @brief Active host scalar CPU word bit width defaulted cleanly to 64-bit workstation rung. */                    // | || [O.4.3] DOC_HDL ||
#define OMNI_HOST_WORD_BITS OMNI_U_CONST(64)                                                                         // | || [O.4.3] HOST=64 ||
#endif                                                                                                               // | || [O.4.3] HW_END  ||
#endif /* OMNI_HOST_WORD_BITS */                                                                                     // | || [O.4.3] END_HWB ||
#if !OMNI_WIDTH_IS_RUNG_BITS(OMNI_HOST_WORD_BITS)                                                                    // | || [O.4.3] CLM_HWB ||
#error "O.4 OMNI_HOST_WORD_BITS must sit on a valid scalar rung in {16, 32, 64}"                                     // | || [O.4.3] ERR_HWB ||
#endif                                                                                                               // | || [O.4.3] END_CHW ||
#if (OMNI_HOST_WORD_BITS < OMNI_WORD_MIN_BITS) || (OMNI_HOST_WORD_BITS > OMNI_WORD_MAX_BITS)                         // | || [O.4.3] CLM_HWC ||
#error "O.4 OMNI_HOST_WORD_BITS must sit inside [OMNI_WORD_MIN_BITS..OMNI_WORD_MAX_BITS]"                            // | || [O.4.3] ERR_HWC ||
#endif                                                                                                               // | || [O.4.3] END_CWC ||
/** @brief Native live dual-rail T4 trit lane count matching active host scalar word width. */                       // | || [O.4.3] DOC_HTL ||
#define OMNI_HOST_TRIT_LANES (OMNI_HOST_WORD_BITS / OMNI_WIDTH_TRIT_BITS)                                            // | || [O.4.3] HT_LANE ||
#ifndef OMNI_HOST_PTR_BYTES                                                                                          // | || [O.4.3] IF_HPB  ||
#if defined(__SIZEOF_POINTER__) && (__SIZEOF_POINTER__ == 2)                                                         // | || [O.4.3] HP_2    ||
/** @brief Native host pointer byte width latched from compiler (2B = 16-bit target). */                             // | || [O.4.3] DOC_P2  ||
#define OMNI_HOST_PTR_BYTES OMNI_U_CONST(2)                                                                          // | || [O.4.3] HPTR=2B ||
#elif defined(__SIZEOF_POINTER__) && (__SIZEOF_POINTER__ == 4)                                                       // | || [O.4.3] HP_4    ||
/** @brief Native host pointer byte width latched from compiler (4B = 32-bit target). */                             // | || [O.4.3] DOC_P4  ||
#define OMNI_HOST_PTR_BYTES OMNI_U_CONST(4)                                                                          // | || [O.4.3] HPTR=4B ||
#elif defined(__SIZEOF_POINTER__) && (__SIZEOF_POINTER__ == 8)                                                       // | || [O.4.3] HP_8    ||
/** @brief Native host pointer byte width latched from compiler (8B = 64-bit target). */                             // | || [O.4.3] DOC_P8  ||
#define OMNI_HOST_PTR_BYTES OMNI_U_CONST(8)                                                                          // | || [O.4.3] HPTR=8B ||
#elif defined(__SIZEOF_POINTER__) && (__SIZEOF_POINTER__ == 16)                                                      // | || [O.4.3] HP_16   ||
/** @brief Native host pointer byte width latched from compiler (16B = 128-bit CHERI target). */                     // | || [O.4.3] DOC_P16 ||
#define OMNI_HOST_PTR_BYTES OMNI_U_CONST(16)                                                                         // | || [O.4.3] HPTR=16 ||
#else                                                                                                                // | || [O.4.3] HP_ELS  ||
/** @brief Native host pointer byte width derived cleanly from OMNI_HOST_WORD_BITS / 8. */                           // | || [O.4.3] DOC_PDL ||
#define OMNI_HOST_PTR_BYTES (OMNI_HOST_WORD_BITS / OMNI_PRELUDE_BYTE_BITS)                                           // | || [O.4.3] HPTR_DF ||
#endif                                                                                                               // | || [O.4.3] HP_END  ||
#endif /* OMNI_HOST_PTR_BYTES */                                                                                     // | || [O.4.3] END_HPB ||
#if !OMNI_WIDTH_IS_RUNG_PTR(OMNI_HOST_PTR_BYTES)                                                                     // | || [O.4.3] CLM_HPB ||
#error "O.4 OMNI_HOST_PTR_BYTES must sit on a valid pointer rung in {2, 4, 8, 16}"                                   // | || [O.4.3] ERR_HPB ||
#endif                                                                                                               // | || [O.4.3] END_CHP ||
#if (OMNI_HOST_PTR_BYTES < OMNI_PRELUDE_PTR_MIN_BYTES)                                                               // | || [O.4.3] CLM_HPL ||
#error "O.4 OMNI_HOST_PTR_BYTES fell below OMNI_PRELUDE_PTR_MIN_BYTES"                                               // | || [O.4.3] ERR_HPL ||
#endif                                                                                                               // | || [O.4.3] END_CPL ||
#if (OMNI_HOST_PTR_BYTES > OMNI_PRELUDE_PTR_MAX_BYTES)                                                               // | || [O.4.3] CLM_HPH ||
#error "O.4 OMNI_HOST_PTR_BYTES exceeded OMNI_PRELUDE_PTR_MAX_BYTES"                                                 // | || [O.4.3] ERR_HPH ||
#endif                                                                                                               // | || [O.4.3] END_CPH ||
/** @brief 2-bit provenance bitmask: 0=fallback, 1=config/, 2=data/, 3=config/+data/. */                             // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_width_source OMNI_ENUM_U32 {                                                                   // | || [O.4.3] SRC_ENM ||
  OMNI_WIDTH_SRC_FALLBACK = 0,    /**< Pure in-file survival fallback (bit 0=0, bit 1=0). */                         // | || [O.4.3] SRC_FLB ||
  OMNI_WIDTH_SRC_CONFIG = 1,      /**< Loaded from config/ or -D override (bit 0=1). */                              // | || [O.4.3] SRC_CFG ||
  OMNI_WIDTH_SRC_DATA = 2,        /**< Loaded from data/ or explicit caller card (bit 1=1). */                       // | || [O.4.3] SRC_DAT ||
  OMNI_WIDTH_SRC_CONFIG_DATA = 3  /**< Merged config/ + data/ provenance (SRC_CONFIG|SRC_DATA). */                   // | || [O.4.3] SRC_BTH ||
} omnicode_width_source_t;                                                                                           // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI control status for Width Ladder resolution and gates (+1/0/-1/-2). */                      // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_width_status {                                                                                 // | || [O.4.3] ST_ENUM ||
  OMNI_WIDTH_PROCEED = 1,   /**< Nominal +1:PROCEED: native host rung & 2:1 parity verified. */                      // | || [+1] PROCEED    ||
  OMNI_WIDTH_AWAIT = 0,     /**< Balanced 0:AWAIT: fallback or valid cross-width step-down. */                       // | || [0] AWAIT       ||
  OMNI_WIDTH_ROLLBACK = -1, /**< Reject -1:ROLLBACK: stale rev, non-rung bit/ptr or over-cap. */                     // | || [-1] ROLLBACK   ||
  OMNI_WIDTH_HALT = -2      /**< Fail-closed NULL:HALT (-2): 0/0xFFFF void or 2:1 invariant fail. */                 // | || [NULL] HALT     ||
} omnicode_width_status_t;                                                                                           // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_width_cpi_signal {                                                                             // | || [O.4.3] CPI_ENM ||
  OMNI_WIDTH_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed ladder ground & upstream 0x07 clear. */                     // | || [+1] CPI_CLEAR  ||
  OMNI_WIDTH_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on injected override or step-down. */                      // | || [0] CPI_CATCH   ||
  OMNI_WIDTH_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary signal on invalid width/ptr probe. */                   // | || [-1] CPI_THROW  ||
  OMNI_WIDTH_CPI_TRIP = -2   /**< NULL:TRIP (-2): Mandatory fail-closed breaker or baton breach. */                  // | || [NULL] CPI_TRIP ||
} omnicode_width_cpi_signal_t;                                                                                       // | || [O.4.3] CPI_END ||
/** @brief Stack-only 8B POD Width Ladder policy card (4B align, 0 pad, #[repr(C)] ABI ready). */                    // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_width_cfg {                                                                                  // | || [O.4.3] CFG_STR ||
  uint32_t version_tag; /**< Interface rev matching OMNI_WIDTH_INTERFACE_REV (bytes 0..3). */                        // | || [POD] VERSION   ||
  uint16_t word_bits;   /**< Scalar word bit rung in {16, 32, 64} (bytes 4..5). */                                   // | || [POD] WORD_BITS ||
  uint16_t ptr_bytes;   /**< Addressable pointer byte rung in {2, 4, 8, 16} (bytes 6..7). */                         // | || [POD] PTR_BYTES ||
} omnicode_width_cfg_t;                                                                                            // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 3A width/ptr rungs, trits & 0x0F baton. */                   // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_width_flight_card {                                                                          // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev; /**< Interface rev matching OMNI_WIDTH_INTERFACE_REV (bytes 0..3). */                      // | || [FC] INTF_REV   ||
  uint16_t word_bits;     /**< Resolved scalar word width in {16, 32, 64} (bytes 4..5). */                           // | || [FC] WORD_BITS  ||
  uint16_t ptr_bytes;     /**< Resolved pointer envelope width in {2, 4, 8, 16} (bytes 6..7). */                     // | || [FC] PTR_BYTES  ||
  uint8_t trit_lanes;     /**< Resolved dual-rail T4 trit lanes (word_bits / 2 in {8,16,32}, b8). */                 // | || [FC] TRIT_LANES ||
  uint8_t cfg_injected;   /**< External O.4.1 config override latch (0=probed, 1=injected, b9). */                   // | || [FC] CFG_INJ    ||
  uint8_t source;         /**< Provenance omnicode_width_source_t (0..3, byte 10). */                                // | || [FC] SOURCE     ||
  uint8_t commit_ok;      /**< Closing commit latch (1=pass_on/rest, 0=refused/locked, byte 11). */                  // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;     /**< Block 4 A.1 static/ladder caliber verdict in {-2,+1} (byte 12). */                    // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;   /**< Block 4 A.2 fault-inversion & sink-guard verdict (byte 13). */                        // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;      /**< Block 4 A.3 live 4-Signal Quad triad_gate verdict (byte 14). */                       // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;     /**< Block 4 A.4 boundary-edge & Floor 0/1 seam emergence (byte 15). */                    // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;       /**< Macro CPI- perceptual ground clarity (+1/0/-1/-2, byte 16). */                        // | || [FC] MACRO_CPI  ||
  int8_t micro_si;        /**< Micro -SI execution control state (+1/0/-1/-2, byte 17). */                           // | || [FC] MICRO_SI   ||
  int8_t final_t4;        /**< Twin-rail composite gate meet(macro_cpi, micro_si) (byte 18). */                      // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;     /**< Cumulative Floor 0 branch baton (0x0F on commit_ok=1, else 0). */                     // | || [FC] BATON_MSK  ||
} omnicode_width_flight_card_t;                                                                                    // ==| || [FC] END_FC     ||
/** @brief Compiled default POD initializer built from O.3 rev & O.4 latched host widths. */                         // | || [O.4.3] DOC_INI ||
#define OMNI_WIDTH_DEFAULT_CFG {OMNI_WIDTH_AXIOM_REV, OMNI_HOST_WORD_BITS, OMNI_HOST_PTR_BYTES}                      // | || [O.4.3] DFLT_CF ||
/** @brief Short internal alias for 64b word & 8B ptr inside OMNI_WIDTH_FALLBACK_CFG. */                             // | || [O.4.3] DOC_FA  ||
#define OMNI_WID_FB_W OMNI_WIDTH_AXIOM_WORD_MAX                                                                      // | || [O.4.3] FB_W    ||
/** @brief Short internal alias for 8B pointer ceiling inside OMNI_WIDTH_FALLBACK_CFG. */                            // | || [O.4.3] DOC_FP  ||
#define OMNI_WID_FB_P OMNI_WIDTH_AXIOM_PTR_IDL                                                                       // | || [O.4.3] FB_P    ||
/** @brief Pure un-overridden in-file fallback POD initializer (Rev 5, 64b word, 8B ptr ideal). */                   // | || [O.4.3] DOC_FLB ||
#define OMNI_WIDTH_FALLBACK_CFG {OMNI_WIDTH_AXIOM_REV, OMNI_WID_FB_W, OMNI_WID_FB_P}                                 // | || [O.4.3] FLBK_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Sets one steady hardware ruler mapping 16/32/64-bit machine words to 8/16/32 ternary   : || [O.5] HUMAN     ||
// ||   :   trit lanes and bounding pointers from tiny 2-byte MCUs up to 16-byte CHERI capabilities with zero heap.     : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Completes Static Hemisphere X for Floor 0 Leaf 3A (Rung 3 sibling to    : || [O.5] ENGINE    ||
// ||   :   bytes.h over triad.h 0x07): ASM-safe 16..64b/2..16B clamps, host width latch & 8B/20B Twin-Rail POD cards.  : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Static Hemisphere X settled (Floor 0 Leaf 3A); yielding across OPENING --> BODY to 2:1 ladder conversion cogs.: || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Dual-Rail Width Bridge & Policy Cogs      | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] 2:1 Bridge & Rungs | [B.2] Policy & Resolve | [B.3] Meet & Bus | [B.4] Contract || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cognitive Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4) | Z=0 NAVIGATION ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header : Freestanding Floor 0 Leaf 3A 2:1 bit/trit bridge, rung classifiers & width policy cogs.   | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   2:1 Bridge & Rungs : BITS<=>TRITS / BITS<=>BYTES macros (B.1.1) & rung classifiers (B.1.2).  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Guard & Resolver   : 8B width cfg validator (B.2.1) & atomic OMNI_RESTRICT resolver (B.2.2). | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Meet & Corridor    : Monotone t4_meet, ptr corridor evaluator & protocol_status (B.3.1).     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY & Contract: Pure Y-Space boundary yielding cleanly to Block 4 live width QA bench.  | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Dual-Rail 2:1 Width Bridge Macros & Rung Classifiers | Z=0 WIDTH PROTOCOL ]-------------------+ || [B.1] WIDTH_MAC ||
// || | DOC: WHAT - Lowers 2:1 bit<=>trit & 8:1 bit<=>byte bridge macros (B.1.1) plus inline rung predicates (B.1.2).   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps 16..64b <=> 8..32t and 2..16B pointer math zero-magic and strictly typed across C99..C++23.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 binds O.3 pins (OMNI_WIDTH_TRIT_BITS/BYTE_BITS); B.1.2 widens uint16_t safely before compare. | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Dual-Rail Bits <=> Trits (2:1) & Bits <=> Bytes (8:1) Bridge Macros ]------------------------------ | || [B.1.1] BRIDGE  ||
#ifndef OMNI_BITS_TO_TRITS                                                                                           // | || [B.1.1] B2T_IF  ||
/** @brief Convert binary bit width into 2-bit dual-rail T4 trit lane count (bits / 2). */                           // | || [B.1.1] DOC_B2T ||
#define OMNI_BITS_TO_TRITS(bits) ((bits) / OMNI_WIDTH_TRIT_BITS)                                                   // ==| || [LADDER] B2T    ||
#endif /* OMNI_BITS_TO_TRITS */                                                                                      // | || [B.1.1] B2T_END ||
#ifndef OMNI_TRITS_TO_BITS                                                                                           // | || [B.1.1] T2B_IF  ||
/** @brief Convert dual-rail T4 trit lane count back into binary hardware bits (trits * 2). */                       // | || [B.1.1] DOC_T2B ||
#define OMNI_TRITS_TO_BITS(trits) ((trits) * OMNI_WIDTH_TRIT_BITS)                                                 // ==| || [LADDER] T2B    ||
#endif /* OMNI_TRITS_TO_BITS */                                                                                      // | || [B.1.1] T2B_END ||
#ifndef OMNI_BITS_TO_BYTES                                                                                           // | || [B.1.1] B2Y_IF  ||
/** @brief Convert binary bit width into 8-bit addressable byte count (bits / 8). */                                 // | || [B.1.1] DOC_B2Y ||
#define OMNI_BITS_TO_BYTES(bits) ((bits) / OMNI_PRELUDE_BYTE_BITS)                                                   // | || [LADDER] B2Y    ||
#endif /* OMNI_BITS_TO_BYTES */                                                                                      // | || [B.1.1] B2Y_END ||
#ifndef OMNI_BYTES_TO_BITS                                                                                           // | || [B.1.1] Y2B_IF  ||
/** @brief Convert addressable byte count into binary bit span (bytes * 8). */                                       // | || [B.1.1] DOC_Y2B ||
#define OMNI_BYTES_TO_BITS(bytes) ((bytes) * OMNI_PRELUDE_BYTE_BITS)                                                 // | || [LADDER] Y2B    ||
#endif /* OMNI_BYTES_TO_BITS */                                                                                      // | || [B.1.1] Y2B_END ||
// || | ---[ B.1.2: Inline Scalar Word Rung, Pointer Rung & Dual-Rail Trit Lane Classifiers ]-------------------------- | || [B.1.2] CLASSIF ||
/** @brief Return true iff bits sits on a canonical Track 0 scalar word rung {16, 32, 64}. */                        // | || [B.1.2] DOC_WRG ||
OMNI_NODISCARD static inline bool omni_width_is_word_rung(uint16_t bits) OMNI_NOEXCEPT {                             // | || [B.1.2] FN_WRG  ||
  const unsigned int u = (unsigned int)bits;                                                                         // | || [B.1.2] WRG_U   ||
  return OMNI_WIDTH_IS_RUNG_BITS(u);                                                                               // ==| || [B.1.2] WRG_RET ||
}                                                                                                                    // | || [B.1.2] END_WRG ||
/** @brief Return true iff ptr_bytes sits on a canonical pointer rung {2, 4, 8, 16} bytes. */                        // | || [B.1.2] DOC_PRG ||
OMNI_NODISCARD static inline bool omni_width_is_ptr_rung(uint16_t ptr_bytes) OMNI_NOEXCEPT {                         // | || [B.1.2] FN_PRG  ||
  const unsigned int u = (unsigned int)ptr_bytes;                                                                    // | || [B.1.2] PRG_U   ||
  return OMNI_WIDTH_IS_RUNG_PTR(u);                                                                                // ==| || [B.1.2] PRG_RET ||
}                                                                                                                    // | || [B.1.2] END_PRG ||
/** @brief Map valid scalar word rung {16,32,64} to dual-rail trit lanes {8,16,32}, else 0. */                       // | || [B.1.2] DOC_TLN ||
OMNI_NODISCARD static inline uint8_t omni_width_trit_lanes_for_bits(uint16_t bits) OMNI_NOEXCEPT {                   // | || [B.1.2] FN_TLN  ||
  const uint16_t div = (uint16_t)OMNI_WIDTH_TRIT_BITS;                                                               // | || [B.1.2] TLN_DIV ||
  return (uint8_t)OMNI_CATCH_OR(omni_width_is_word_rung(bits), (uint8_t)(bits / div), (uint8_t)0U);                // ==| || [B.1.2] TLN_RET ||
}                                                                                                                    // | || [B.1.2] END_TLN ||
/** @brief Return true iff bits sits on a 2:1 bit lane rung {4, 8, 16, 32, 64, 128}. */                              // | || [B.1.2] DOC_LNB ||
OMNI_NODISCARD static inline bool omni_width_is_lane_bits(uint16_t bits) OMNI_NOEXCEPT {                             // | || [B.1.2] FN_LNB  ||
  const unsigned int u = (unsigned int)bits;                                                                         // | || [B.1.2] LNB_U   ||
  return OMNI_WIDTH_IS_LANE_BITS(u);                                                                               // ==| || [B.1.2] LNB_RET ||
}                                                                                                                    // | || [B.1.2] END_LNB ||
/** @brief Return true iff trits sits on a 2:1 trit lane rung {2, 4, 8, 16, 32, 64}. */                              // | || [B.1.2] DOC_LNT ||
OMNI_NODISCARD static inline bool omni_width_is_lane_trits(uint8_t trits) OMNI_NOEXCEPT {                            // | || [B.1.2] FN_LNT  ||
  const unsigned int u = (unsigned int)trits;                                                                        // | || [B.1.2] LNT_U   ||
  return OMNI_WIDTH_IS_LANE_TRITS(u);                                                                              // ==| || [B.1.2] LNT_RET ||
}                                                                                                                    // | || [B.1.2] END_LNT ||
/** @brief Map 2:1 bit lane {4,8,16,32,64,128} to dual-rail trits {2,4,8,16,32,64}, else 0. */                       // | || [B.1.2] DOC_LTB ||
OMNI_NODISCARD static inline uint8_t omni_width_lane_trits_for_bits(uint16_t bits) OMNI_NOEXCEPT {                   // | || [B.1.2] FN_LTB  ||
  const uint16_t div = (uint16_t)OMNI_WIDTH_TRIT_BITS;                                                               // | || [B.1.2] LTB_DIV ||
  return (uint8_t)OMNI_CATCH_OR(omni_width_is_lane_bits(bits), (uint8_t)(bits / div), (uint8_t)0U);                // ==| || [B.1.2] LTB_RET ||
}                                                                                                                    // | || [B.1.2] END_LTB ||
/** @brief Map 2:1 trit lane {2,4,8,16,32,64} back to binary bits {4,8,16,32,64,128}, else 0. */                     // | || [B.1.2] DOC_BTL ||
OMNI_NODISCARD static inline uint16_t omni_width_bits_for_lane_trits(uint8_t trits) OMNI_NOEXCEPT {                  // | || [B.1.2] FN_BTL  ||
  const uint16_t mul = (uint16_t)OMNI_WIDTH_TRIT_BITS;                                                               // | || [B.1.2] BTL_MUL ||
  const uint16_t bits = (uint16_t)((uint16_t)trits * mul);                                                           // | || [B.1.2] BTL_VAL ||
  return (uint16_t)OMNI_CATCH_OR(omni_width_is_lane_trits(trits), bits, (uint16_t)0U);                             // ==| || [B.1.2] BTL_RET ||
}                                                                                                                    // | || [B.1.2] END_BTL ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Width Policy Validator & Atomic Non-Mutating Resolver | Z=0 RESOLVE SURFACE ]---------------+ || [B.2] RESOLVE   ||
// || | DOC: WHAT - Validates 8B width/pointer policy cards (B.2.1) and resolves stack sinks atomically (B.2.2).        | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Dogfoods triad.h 4-Signal Quad: 0/0xFFFF poison halts (-2) while faults never mutate caller memory. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 checks Rev 5 + discrete rungs + corridor walls; B.2.2 writes OMNI_RESTRICT sinks post-check.  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Stack-Only 8B Width Policy Card Validator ]-------------------------------------------------------- | || [B.2.1] VALID   ||
/** @brief Validate 8B width cfg card: +1 PROCEED, -1 ROLLBACK (skew/rung), -2 HALT (poison). */                     // | || [B.2.1] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_width_status                                                              // | || [B.2.1] RET_VAL ||
omni_width_validate_cfg(const omnicode_width_cfg_t *cfg) OMNI_NOEXCEPT {                                             // | || [B.2.1] FN_VAL  ||
  bool healthy;                                                                                                      // | || [B.2.1] VAR_HL  ||
  OMNI_THROW_IF(cfg == OMNI_NULL, OMNI_WIDTH_ROLLBACK);                                                              // | || [B.2.1] NUL_THW ||
  healthy = (cfg->version_tag != 0U) && (cfg->version_tag != OMNI_WIDTH_VOID_REV32)                                  // | || [B.2.1] HL_1    ||
      && (cfg->word_bits != 0U) && (cfg->word_bits != OMNI_WIDTH_VOID_U16)                                           // | || [B.2.1] HL_2    ||
      && (cfg->ptr_bytes != 0U) && (cfg->ptr_bytes != OMNI_WIDTH_VOID_U16);                                          // | || [B.2.1] HL_3    ||
  OMNI_TRIPWIRE_GATE(healthy, OMNI_WIDTH_HALT);                                                                      // | || [B.2.1] HLT_GT  ||
  OMNI_THROW_IF(                                                                                                     // | || [B.2.1] BAD_OPN ||
      (cfg->version_tag != (uint32_t)OMNI_WIDTH_INTERFACE_REV)                                                       // | || [B.2.1] REV_CHK ||
          || !omni_width_is_word_rung(cfg->word_bits)                                                                // | || [B.2.1] WRG_CHK ||
          || !omni_width_is_ptr_rung(cfg->ptr_bytes)                                                                 // | || [B.2.1] PRG_CHK ||
          || (cfg->word_bits < (uint16_t)OMNI_WORD_MIN_BITS)                                                         // | || [B.2.1] WMN_CHK ||
          || (cfg->word_bits > (uint16_t)OMNI_WORD_MAX_BITS)                                                         // | || [B.2.1] WMX_CHK ||
          || (cfg->ptr_bytes < (uint16_t)OMNI_PRELUDE_PTR_MIN_BYTES)                                                 // | || [B.2.1] PMN_CHK ||
          || (cfg->ptr_bytes > (uint16_t)OMNI_PRELUDE_PTR_MAX_BYTES),                                                // | || [B.2.1] PMX_CHK ||
      OMNI_WIDTH_ROLLBACK);                                                                                          // | || [B.2.1] BAD_THW ||
  return OMNI_WIDTH_PROCEED;                                                                                       // ==| || [B.2.1] OK_RET  ||
}                                                                                                                    // | || [B.2.1] END_VAL ||
// || | ---[ B.2.2: Validate-Before-Write Width Ladder Policy & Provenance Resolver ]---------------------------------- | || [B.2.2] RESOLVE ||
/** @brief Return true iff src is a legal 2-bit width provenance tag in {0,1,2,3}. */                                // | || [B.2.2] DOC_SVL ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.2] RT_SVL  ||
omni_width_source_is_valid(omnicode_width_source_t src) OMNI_NOEXCEPT {                                              // | || [B.2.2] FN_SVL  ||
  return ((unsigned int)src <= (unsigned int)OMNI_WIDTH_SRC_CONFIG_DATA);                                          // ==| || [B.2.2] SVL_RET ||
}                                                                                                                    // | || [B.2.2] END_SVL ||
/** @brief Return true iff src is pure in-file fallback (SRC_FALLBACK == 0). */                                      // | || [B.2.2] DOC_SFB ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.2] RT_SFB  ||
omni_width_source_is_fallback(omnicode_width_source_t src) OMNI_NOEXCEPT {                                           // | || [B.2.2] FN_SFB  ||
  return (src == OMNI_WIDTH_SRC_FALLBACK);                                                                         // ==| || [B.2.2] SFB_RET ||
}                                                                                                                    // | || [B.2.2] END_SFB ||
/** @brief Return true iff src carries config/ provenance (bit 0: SRC_CONFIG or SRC_CONFIG_DATA). */                 // | || [B.2.2] DOC_SCG ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.2] RT_SCG  ||
omni_width_source_has_config(omnicode_width_source_t src) OMNI_NOEXCEPT {                                            // | || [B.2.2] FN_SCG  ||
  return omni_width_source_is_valid(src)                                                                             // | || [B.2.2] SCG_VLD ||
      && ((((unsigned int)src) & ((unsigned int)OMNI_WIDTH_SRC_CONFIG)) != 0U);                                    // ==| || [B.2.2] SCG_RET ||
}                                                                                                                    // | || [B.2.2] END_SCG ||
/** @brief Return true iff src carries data/ provenance (bit 1: SRC_DATA or SRC_CONFIG_DATA). */                     // | || [B.2.2] DOC_SDT ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.2] RT_SDT  ||
omni_width_source_has_data(omnicode_width_source_t src) OMNI_NOEXCEPT {                                              // | || [B.2.2] FN_SDT  ||
  return omni_width_source_is_valid(src)                                                                             // | || [B.2.2] SDT_VLD ||
      && ((((unsigned int)src) & ((unsigned int)OMNI_WIDTH_SRC_DATA)) != 0U);                                      // ==| || [B.2.2] SDT_RET ||
}                                                                                                                    // | || [B.2.2] END_SDT ||
/** @brief Return active compiled default Leaf 3A policy card reflecting O.4.1/O.4.2 host widths. */                 // | || [B.2.2] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_width_cfg_t omni_width_default_cfg(void) OMNI_NOEXCEPT {                       // | || [B.2.2] FN_DCF  ||
  const omnicode_width_cfg_t cfg = OMNI_WIDTH_DEFAULT_CFG;                                                           // | || [B.2.2] DCF_VAL ||
  return cfg;                                                                                                      // ==| || [B.2.2] DCF_RET ||
}                                                                                                                    // | || [B.2.2] END_DCF ||
/** @brief Return pure un-overridden in-file fallback Leaf 3A policy card (64b word, 8B ptr). */                     // | || [B.2.2] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_width_cfg_t omni_width_fallback_cfg(void) OMNI_NOEXCEPT {                      // | || [B.2.2] FN_FCF  ||
  const omnicode_width_cfg_t cfg = OMNI_WIDTH_FALLBACK_CFG;                                                          // | || [B.2.2] FCF_VAL ||
  return cfg;                                                                                                      // ==| || [B.2.2] FCF_RET ||
}                                                                                                                    // | || [B.2.2] END_FCF ||
/** @brief Resolve Leaf 3A policy card and explicit 2-bit provenance atomically into stack sinks. */                 // | || [B.2.2] DOC_RSF ||
OMNI_NODISCARD static inline enum omnicode_width_status omni_width_resolve_cfg_from(                                 // | || [B.2.2] FN_RF1  ||
    const omnicode_width_cfg_t *raw_cfg,                                                                             // | || [B.2.2] PF_RAW  ||
    omnicode_width_source_t caller_src,                                                                              // | || [B.2.2] PF_CSRC ||
    omnicode_width_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [B.2.2] PF_OUT  ||
    omnicode_width_source_t *OMNI_RESTRICT out_src                                                                   // | || [B.2.2] PF_SRC  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FNF_BDY ||
  const omnicode_width_cfg_t def_cfg = OMNI_WIDTH_DEFAULT_CFG;                                                       // | || [B.2.2] DEF_CFG ||
  const bool injected = (OMNI_WIDTH_CFG_INJECTED > 0);                                                               // | || [B.2.2] INJ_FLG ||
  enum omnicode_width_status v_st;                                                                                   // | || [B.2.2] VAR_VST ||
  omnicode_width_source_t eff_src;                                                                                   // | || [B.2.2] EFF_SRC ||
  bool ideal_w;                                                                                                      // | || [B.2.2] VAR_IW  ||
  bool ideal_p;                                                                                                      // | || [B.2.2] VAR_IP  ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [B.2.2] SNK_W1  ||
      (raw_cfg == OMNI_NULL) || (omni_width_validate_cfg(raw_cfg) != OMNI_WIDTH_HALT),                               // | || [B.2.2] SNK_W2  ||
      OMNI_WIDTH_HALT);                                                                                              // | || [B.2.2] SNK_W3  ||
  OMNI_THROW_IF((out_cfg == OMNI_NULL) || !omni_width_source_is_valid(caller_src),                                   // | || [B.2.2] SINK_R1 ||
      OMNI_WIDTH_ROLLBACK);                                                                                          // | || [B.2.2] SINK_RB ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.2.2] FLB_IF  ||
    *out_cfg = def_cfg;                                                                                              // | || [B.2.2] FLB_WR  ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [B.2.2] FLB_SR1 ||
      *out_src = OMNI_CATCH_OR(injected, OMNI_WIDTH_SRC_CONFIG, OMNI_WIDTH_SRC_FALLBACK);                            // | || [B.2.2] FLB_SR2 ||
    }                                                                                                                // | || [B.2.2] FLB_SR3 ||
    return OMNI_WIDTH_AWAIT;                                                                                       // ==| || [B.2.2] FLB_AWT ||
  }                                                                                                                  // | || [B.2.2] FLB_EN  ||
  v_st = omni_width_validate_cfg(raw_cfg);                                                                           // | || [B.2.2] RUN_VAL ||
  OMNI_TRIPWIRE_GATE(v_st != OMNI_WIDTH_HALT, OMNI_WIDTH_HALT);                                                      // | || [B.2.2] VAL_HLT ||
  OMNI_THROW_IF(v_st != OMNI_WIDTH_PROCEED, v_st);                                                                   // | || [B.2.2] VAL_THW ||
  eff_src = omni_width_source_is_fallback(caller_src) ? OMNI_WIDTH_SRC_DATA : caller_src;                            // | || [B.2.2] NRM_SRC ||
  *out_cfg = *raw_cfg;                                                                                               // | || [B.2.2] WRT_CFG ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [B.2.2] SRC_IF  ||
    *out_src = eff_src;                                                                                              // | || [B.2.2] SRC_DAT ||
  }                                                                                                                  // | || [B.2.2] SRC_EN  ||
  if (omni_width_source_has_config(eff_src)) {                                                                       // | || [B.2.2] CFG_IF  ||
    return OMNI_WIDTH_AWAIT;                                                                                         // | || [B.2.2] CFG_AWT ||
  }                                                                                                                  // | || [B.2.2] CFG_EN  ||
  ideal_w = (raw_cfg->word_bits >= (uint16_t)OMNI_WORD_IDEAL_BITS);                                                  // | || [B.2.2] CHK_IW  ||
  ideal_p = (raw_cfg->ptr_bytes >= (uint16_t)OMNI_PRELUDE_PTR_IDEAL_BYTES);                                          // | || [B.2.2] CHK_IP  ||
  OMNI_CLEAR_IF(ideal_w && ideal_p, OMNI_WIDTH_PROCEED);                                                             // | || [B.2.2] CLR_OUT ||
  return OMNI_WIDTH_AWAIT;                                                                                         // ==| || [B.2.2] T4_AWT  ||
}                                                                                                                    // | || [B.2.2] END_RF  ||
/** @brief Resolve Leaf 3A width/pointer policy card assuming SRC_DATA for raw_cfg. */                               // | || [B.2.2] DOC_RES ||
OMNI_NODISCARD static inline enum omnicode_width_status omni_width_resolve_cfg(                                      // | || [B.2.2] FN_RES1 ||
    const omnicode_width_cfg_t *raw_cfg,                                                                             // | || [B.2.2] P_RAW   ||
    omnicode_width_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [B.2.2] P_OUT   ||
    omnicode_width_source_t *OMNI_RESTRICT out_src                                                                   // | || [B.2.2] P_SRC   ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_BODY ||
  return omni_width_resolve_cfg_from(raw_cfg, OMNI_WIDTH_SRC_DATA, out_cfg, out_src);                              // ==| || [B.2.2] RES_DLG ||
}                                                                                                                    // | || [B.2.2] END_RES ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Monotone T4 Meet, Pointer Corridor Gate & Protocol Selector | Z=0 DISPATCH SURFACE ]----------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Exposes monotone t4_meet, pointer-corridor evaluator & pure stack-only protocol_status selector.    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates native host (+1), cross-width step-down (0) & invalid ptr (-1) cleanly with zero heap.    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 composes B.1 classifiers & B.2 resolver into pure header-only helpers for Block 4..Floor 7.   | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: T4 Meet Semilattice, Pointer Corridor Evaluator & Pure Protocol Selector ]------------------------- | || [B.3.1] SELECT  ||
/** @brief Combine two T4 width states via meet-semilattice (-2 < -1 < 0 < +1). */                                   // | || [B.3.1] DOC_MET ||
OMNI_NODISCARD static inline enum omnicode_width_status                                                              // | || [B.3.1] RET_MET ||
omni_width_t4_meet(enum omnicode_width_status a, enum omnicode_width_status b) OMNI_NOEXCEPT {                       // | || [B.3.1] FN_MET  ||
  if (((int)a <= (int)OMNI_WIDTH_HALT) || ((int)b <= (int)OMNI_WIDTH_HALT)) {                                        // | || [B.3.1] MT_HLT  ||
    return OMNI_WIDTH_HALT;                                                                                          // | || [B.3.1] MT_RH   ||
  }                                                                                                                  // | || [B.3.1] MT_EH   ||
  if (((int)a == (int)OMNI_WIDTH_ROLLBACK) || ((int)b == (int)OMNI_WIDTH_ROLLBACK)) {                                // | || [B.3.1] MT_RBK  ||
    return OMNI_WIDTH_ROLLBACK;                                                                                      // | || [B.3.1] MT_RR   ||
  }                                                                                                                  // | || [B.3.1] MT_ER   ||
  if (((int)a == (int)OMNI_WIDTH_AWAIT) || ((int)b == (int)OMNI_WIDTH_AWAIT)) {                                      // | || [B.3.1] MT_AWT  ||
    return OMNI_WIDTH_AWAIT;                                                                                         // | || [B.3.1] MT_RA   ||
  }                                                                                                                  // | || [B.3.1] MT_EA   ||
  return OMNI_WIDTH_PROCEED;                                                                                       // ==| || [B.3.1] MET_MIN ||
}                                                                                                                    // | || [B.3.1] END_MET ||
/** @brief Classify ptr width: +1 native, 0 valid cross-width rung, -1 out-of-corridor. */                           // | || [B.3.1] DOC_EVL ||
OMNI_NODISCARD static inline enum omnicode_width_status                                                              // | || [B.3.1] RET_EVL ||
omni_width_eval_ptr_corridor(size_t ptr_bytes) OMNI_NOEXCEPT {                                                       // | || [B.3.1] FN_EVL  ||
  const bool in_band = (ptr_bytes >= (size_t)OMNI_PRELUDE_PTR_MIN_BYTES)                                             // | || [B.3.1] EVL_LO  ||
      && (ptr_bytes <= (size_t)OMNI_PRELUDE_PTR_MAX_BYTES);                                                          // | || [B.3.1] EVL_HI  ||
  OMNI_THROW_IF(!in_band || !omni_width_is_ptr_rung((uint16_t)ptr_bytes), OMNI_WIDTH_ROLLBACK);                      // | || [B.3.1] EVL_THW ||
  OMNI_CLEAR_IF(ptr_bytes == sizeof(void *), OMNI_WIDTH_PROCEED);                                                    // | || [B.3.1] EVL_CLR ||
  return OMNI_WIDTH_AWAIT;                                                                                         // ==| || [B.3.1] EVL_AWT ||
}                                                                                                                    // | || [B.3.1] END_EVL ||
/** @brief Evaluate pure quad-state T4 width status (+1/0/-1/-2) over optional policy cfg card. */                   // | || [B.3.1] DOC_PRO ||
OMNI_NODISCARD static inline enum omnicode_width_status                                                              // | || [B.3.1] RET_PRO ||
omni_width_protocol_status(const omnicode_width_cfg_t *cfg) OMNI_NOEXCEPT {                                          // | || [B.3.1] FN_PRO  ||
  omnicode_width_cfg_t resolved;                                                                                     // | || [B.3.1] CFG_LOC ||
  omnicode_width_source_t src;                                                                                       // | || [B.3.1] SRC_LOC ||
  return omni_width_resolve_cfg(cfg, &resolved, &src);                                                             // ==| || [B.3.1] COMPOSE ||
}                                                                                                                    // | || [B.3.1] END_PRO ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Translates cleanly between 16/32/64-bit words and 8/16/32 ternary trit lanes while     : || [B.4] HUMAN     ||
// ||   :   checking every pointer width safely before caller memory is touched.                                        : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure Y-Space lowering 2:1/8:1 ladder macros, rung classifiers, atomic   : || [B.4] ENGINE    ||
// ||   :   OMNI_RESTRICT policy resolution, monotone t4_meet & pointer-corridor evaluation cleanly atop triad.h.       : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | archetype=operational | subsystems=3 | zero_heap=true | omni_null=true        : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Width 4x4 State Bench     | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Width 4x4 State Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]--+ || [A.0] QA_INDEX  ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 3A T4 bench (domain=prelude | subsystems=3). | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   Always Pass   : 9 OMNI_STATIC_ASSERT pins & sec1_always_pass (+1/0/-1/NULL intake gate).  | || [A.0] ITEM_1    ||
// || | - [A.2]    [VALIDATE] Never Fail    : Fault-inversion (-1 rollback vs -2 halt), atomic sinks & self_audit().    | || [A.0] ITEM_2    ||
// || | - [A.3]    [TRIAD]    Live Relations: OMNI_TRIPWIRE & triad_gate check width provenance & ptr rung (+1/0/-1/-2).| || [A.0] ITEM_3    ||
// || | - [A.4]    [EMERGE]   1-Layer Up    : 16..64b & 1..32B ptr edges, t4_meet laws, Floor 0/1 seams & DAR_MAP table.| || [A.0] ITEM_4    ||
// || | - [A.5]    [PROOF]    Proof Sheet   : CPI-<->-SI transducers, macro_clarity(), audit_verdict() & Proof Sheet.   | || [A.0] ITEM_5    ||
// || | - [A.6]    [WHY]      WHY/Contract  : Z=-1 dual WHY & honest 22-key @audit_contract (`AUDIT --> CLOSING`).      | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static ABI, 2:1 Ladder & Twin-Rail Pins) | Z=0 ALWAYS_PASS ]---------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 9 zero-cost OMNI_STATIC_ASSERT calipers + sec1_always_pass() over O.3..O.4 walls & 0x07 baton.| || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Any broken Rev 5, 2:1 bit/trit parity, pointer envelope, or Leaf 0..2 fracture halts at compile/t0. | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 lowers across C99..C23 & C++11..23; A.1.2 verifies Leaf 0..2 readiness & corridor ordering.   | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (9 static pins + Leaf 0..2 batons + 2:1 host parity) | 0=AWAIT (O.4.1 injected hold)    | || [A.1] T4_COND1  ||
// || | T4_COND A.1+ -1=ROLLBACK (word/ptr corridor ordering skew) | NULL=HALT (Leaf 0..2 unready, Rev 5 or 2:1 break)  | || [A.1] T4_COND2  ||
// || | ---[ A.1.1: Nine Compile-Time Rev 5, 2:1 Ladder, Ptr Corridor, Baton, POD & Twin-Rail Lattice Calipers ]------- | || [A.1.1] PINS    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] REV_OPN ||
    (OMNI_WIDTH_INTERFACE_REV == OMNI_U_CONST(5)) && (OMNI_PRELUDE_WIDTH_REV == OMNI_U_CONST(5)),                    // | || [A.1.1] REV_A   ||
    prelude_width_rev_pin, "Floor 0 Leaf 3A width must preserve Rev 5 ABI parity"                                    // | || [A.1.1] REV_MSG ||
);                                                                                                                 // ==| || [A.1.1] REV_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] BYT_OPN ||
    (OMNI_PRELUDE_BYTE_BITS == OMNI_U_CONST(8)) && (OMNI_WIDTH_TRIT_BITS == OMNI_U_CONST(2)),                        // | || [A.1.1] BYT_A   ||
    prelude_width_byte_trit_pin, "Track 0 byte=8b and dual-rail trit=2b must stay pinned"                            // | || [A.1.1] BYT_MSG ||
);                                                                                                                 // ==| || [A.1.1] BYT_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] PTR_OPN ||
    (sizeof(void *) >= OMNI_PRELUDE_PTR_MIN_BYTES)                                                                   // | || [A.1.1] PTR_A   ||
        && (sizeof(void *) <= OMNI_PRELUDE_PTR_MAX_BYTES)                                                            // | || [A.1.1] PTR_B   ||
        && (OMNI_HOST_PTR_BYTES == sizeof(void *)),                                                                  // | || [A.1.1] PTR_C   ||
    prelude_width_ptr_pin, "Host pointers must sit in [2B..16B] and match OMNI_HOST_PTR_BYTES"                       // | || [A.1.1] PTR_MSG ||
);                                                                                                                 // ==| || [A.1.1] PTR_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] LAD_OPN ||
    (OMNI_BITS_TO_TRITS(OMNI_WIDTH_WORD_ABS_MIN) == OMNI_TRIT_MIN_LANES)                                             // | || [A.1.1] LAD_A   ||
        && (OMNI_TRITS_TO_BITS(OMNI_TRIT_MAX_LANES) == OMNI_WIDTH_WORD_ABS_MAX)                                      // | || [A.1.1] LAD_B   ||
        && (OMNI_BITS_TO_TRITS(OMNI_WIDTH_LANE_MIN_BITS) == OMNI_TRIT_LANE_ABS_MIN)                                  // | || [A.1.1] LAD_E   ||
        && (OMNI_TRITS_TO_BITS(OMNI_TRIT_LANE_ABS_MAX) == OMNI_WIDTH_LANE_MAX_BITS)                                  // | || [A.1.1] LAD_F   ||
        && (OMNI_BITS_TO_BYTES(OMNI_WIDTH_WORD_ABS_MIN) == OMNI_WIDTH_PTR_ABS_MIN)                                   // | || [A.1.1] LAD_C   ||
        && (OMNI_BYTES_TO_BITS(OMNI_WIDTH_AXIOM_PTR_IDL) == OMNI_WIDTH_WORD_ABS_MAX),                                // | || [A.1.1] LAD_D   ||
    prelude_width_ladder_pin, "4..128b <=> 2..64t lane & 8:1 bit<=>byte round-trip must hold"                        // | || [A.1.1] LAD_MSG ||
);                                                                                                                 // ==| || [A.1.1] LAD_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] COR_OPN ||
    (OMNI_WIDTH_WORD_ABS_MIN <= OMNI_WORD_MIN_BITS)                                                                  // | || [A.1.1] COR_A   ||
        && (OMNI_WORD_MIN_BITS <= OMNI_WORD_IDEAL_BITS)                                                              // | || [A.1.1] COR_B   ||
        && (OMNI_WORD_IDEAL_BITS <= OMNI_WORD_MAX_BITS)                                                              // | || [A.1.1] COR_C   ||
        && (OMNI_WORD_MAX_BITS <= OMNI_WIDTH_WORD_ABS_MAX)                                                           // | || [A.1.1] COR_D   ||
        && (OMNI_BITS_TO_TRITS(OMNI_HOST_WORD_BITS) == OMNI_HOST_TRIT_LANES),                                        // | || [A.1.1] COR_E   ||
    prelude_width_corridor_pin, "Word corridor ABS_MIN..ABS_MAX and host 2:1 parity must hold"                       // | || [A.1.1] COR_MSG ||
);                                                                                                                 // ==| || [A.1.1] COR_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] BTN_OPN ||
    (OMNI_WIDTH_BATON_BIT == OMNI_U_CONST(8)) && (OMNI_WIDTH_UPSTREAM_MASK == OMNI_U_CONST(7))                       // | || [A.1.1] BTN_A   ||
        && (OMNI_WIDTH_CUMULATIVE_MASK == OMNI_U_CONST(15)),                                                         // | || [A.1.1] BTN_B   ||
    prelude_width_baton_pin, "Leaf 3A baton 0x08 over upstream 0x07 must sum to 0x0F"                                // | || [A.1.1] BTN_MSG ||
);                                                                                                                 // ==| || [A.1.1] BTN_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] POD_OPN ||
    (sizeof(omnicode_width_cfg_t) == OMNI_WIDTH_CFG_BYTES)                                                           // | || [A.1.1] POD_A   ||
        && (sizeof(omnicode_width_flight_card_t) == OMNI_WIDTH_FLIGHT_CARD_BYTES),                                   // | || [A.1.1] POD_B   ||
    width_pod_sizes_pin, "Width cfg (8B) and Flight Card (20B) POD layouts must carry zero pad"                      // | || [A.1.1] POD_MSG ||
);                                                                                                                 // ==| || [A.1.1] POD_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SI_OPN  ||
    (OMNI_WIDTH_HALT == -2) && (OMNI_WIDTH_ROLLBACK == -1)                                                           // | || [A.1.1] SI_NEG  ||
        && (OMNI_WIDTH_AWAIT == 0) && (OMNI_WIDTH_PROCEED == 1),                                                     // | || [A.1.1] SI_POS  ||
    prelude_width_si_lattice_pin, "-SI T4 lattice order (-2 < -1 < 0 < +1) must stay pinned"                         // | || [A.1.1] SI_MSG  ||
);                                                                                                                 // ==| || [A.1.1] SI_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] CPI_OPN ||
    (OMNI_WIDTH_CPI_TRIP == -2) && (OMNI_WIDTH_CPI_THROW == -1)                                                      // | || [A.1.1] CPI_NEG ||
        && (OMNI_WIDTH_CPI_CATCH == 0) && (OMNI_WIDTH_CPI_CLEAR == 1),                                               // | || [A.1.1] CPI_POS ||
    prelude_width_cpi_lattice_pin, "CPI- quad lattice order (-2 < -1 < 0 < +1) must stay pinned"                     // | || [A.1.1] CPI_MSG ||
);                                                                                                                 // ==| || [A.1.1] CPI_PIN ||
// || | ---[ A.1.2: Section 1 Always-Pass Intake & Upstream Leaf 0..2 Baton Evaluator ]-------------------------------- | || [A.1.2] SEC1_EV ||
/** @brief Check Section 1 Leaf 3A health, Leaf 0..2 batons & 2:1 host parity. @return T4 status. */                 // | || [A.1.2] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_width_status                                                              // | || [A.1.2] RET_S1  ||
omni_width_sec1_always_pass(bool allow_injected_proceed) OMNI_NOEXCEPT {                                             // | || [A.1.2] FN_S1   ||
  const uint32_t rev = (uint32_t)OMNI_PRELUDE_WIDTH_REV;                                                             // | || [A.1.2] S1_REV  ||
  const uint32_t dia_seal = (uint32_t)OMNI_PRELUDE_DIALECT_SEALED;                                                   // | || [A.1.2] S1_DIA  ||
  const uint32_t atr_seal = (uint32_t)OMNI_PRELUDE_ATTRS_SEALED;                                                     // | || [A.1.2] S1_ATR  ||
  const uint32_t trd_seal = (uint32_t)OMNI_PRELUDE_TRIAD_SEALED;                                                     // | || [A.1.2] S1_TRD  ||
  const uint16_t w_min = (uint16_t)OMNI_WORD_MIN_BITS;                                                               // | || [A.1.2] S1_WMN  ||
  const uint16_t w_idl = (uint16_t)OMNI_WORD_IDEAL_BITS;                                                             // | || [A.1.2] S1_WID  ||
  const uint16_t w_max = (uint16_t)OMNI_WORD_MAX_BITS;                                                               // | || [A.1.2] S1_WMX  ||
  const uint16_t p_min = (uint16_t)OMNI_PRELUDE_PTR_MIN_BYTES;                                                       // | || [A.1.2] S1_PMN  ||
  const uint16_t p_idl = (uint16_t)OMNI_PRELUDE_PTR_IDEAL_BYTES;                                                     // | || [A.1.2] S1_PID  ||
  const uint16_t p_max = (uint16_t)OMNI_PRELUDE_PTR_MAX_BYTES;                                                       // | || [A.1.2] S1_PMX  ||
  const bool injected = (OMNI_WIDTH_CFG_INJECTED > 0);                                                               // | || [A.1.2] S1_INJ  ||
  const bool host_ok = (sizeof(void *) == (size_t)OMNI_HOST_PTR_BYTES)                                               // | || [A.1.2] S1_HP   ||
      && (OMNI_BITS_TO_TRITS(OMNI_HOST_WORD_BITS) == OMNI_HOST_TRIT_LANES)                                           // | || [A.1.2] S1_HT   ||
      && omni_width_is_word_rung((uint16_t)OMNI_HOST_WORD_BITS);                                                     // | || [A.1.2] S1_HW   ||
  const bool base_ok = (dia_seal != 0U) && (atr_seal != 0U) && (trd_seal != 0U)                                      // | || [A.1.2] S1_BS1  ||
      && (rev == (uint32_t)OMNI_WIDTH_AXIOM_REV) && host_ok;                                                         // | || [A.1.2] S1_BS4  ||
  const bool ord_bad = (w_min > w_idl) || (w_idl > w_max) || (p_min > p_idl) || (p_idl > p_max);                     // | || [A.1.2] S1_ORD  ||
  OMNI_TRIPWIRE_GATE(base_ok, OMNI_WIDTH_HALT);                                                                      // | || [A.1.2] S1_HLT  ||
  OMNI_THROW_IF(ord_bad, OMNI_WIDTH_ROLLBACK);                                                                       // | || [A.1.2] S1_RBK  ||
  OMNI_CLEAR_IF(!injected || allow_injected_proceed, OMNI_WIDTH_PROCEED);                                            // | || [A.1.2] S1_CLR  ||
  return OMNI_WIDTH_AWAIT;                                                                                         // ==| || [A.1.2] S1_AWT  ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Fault Inversion, Atomic Sinks & Ladder Probes) | Z=0 NEVER_FAIL ]---+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Injects void/poison (-2) & null/rev/non-rung/over-cap (-1) cards + proves sink non-mutation & 2:1.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves Block 3 separates unrecoverable HALT from recoverable ROLLBACK without mutating caller RAM.  | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 runs stack-only sec2_never_fail(), self_audit() & zero-magic legacy bounds/roundtrip bridges. | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (HALT traps==-2, ROLLBACK traps==-1, 2:1 & sinks clean) | 0=AWAIT (OMNI_NULL -> 0)      | || [A.2] T4_COND1  ||
// || | T4_COND A.2+ -1=ROLLBACK (fault class skew) | NULL=HALT (void/poison trap passed >=0 or mutated stack sink)     | || [A.2] T4_COND2  ||
// || | ---[ A.2.1: Stack-Only Fault Inversion, Atomic Sink Guard, Rung Map & Legacy Self-Audit Bridges ]-------------- | || [A.2.1] AUDIT   ||
/** @brief Probe -2 HALT vs -1 ROLLBACK inversion, 2:1 lane map & sink guard. @return T4 status. */                  // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_width_status                                                              // | || [A.2.1] RET_S2  ||
omni_width_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                     // | || [A.2.1] FN_S2   ||
  const omnicode_width_cfg_t seed = OMNI_WIDTH_DEFAULT_CFG;                                                          // | || [A.2.1] SEED    ||
  const uint32_t rev5 = (uint32_t)OMNI_WIDTH_AXIOM_REV;                                                              // | || [A.2.1] REV5    ||
  const uint16_t w16 = (uint16_t)OMNI_WIDTH_AXIOM_WORD_MIN;                                                          // | || [A.2.1] W16     ||
  const uint16_t w32 = (uint16_t)OMNI_WIDTH_AXIOM_WORD_MID;                                                          // | || [A.2.1] W32     ||
  const uint16_t w64 = (uint16_t)OMNI_WIDTH_AXIOM_WORD_MAX;                                                          // | || [A.2.1] W64     ||
  const uint16_t l04 = (uint16_t)OMNI_WIDTH_LANE_MIN_BITS;                                                           // | || [A.2.1] L04     ||
  const uint16_t l08 = (uint16_t)OMNI_WIDTH_LANE_SUB8_BITS;                                                          // | || [A.2.1] L08     ||
  const uint16_t l128 = (uint16_t)OMNI_WIDTH_LANE_MAX_BITS;                                                          // | || [A.2.1] L128    ||
  const uint8_t t02 = (uint8_t)OMNI_TRIT_LANE_ABS_MIN;                                                               // | || [A.2.1] T02     ||
  const uint8_t t04 = (uint8_t)OMNI_TRIT_LANE_SUB4;                                                                  // | || [A.2.1] T04     ||
  const uint8_t t64 = (uint8_t)OMNI_TRIT_LANE_ABS_MAX;                                                               // | || [A.2.1] T64     ||
  omnicode_width_cfg_t guard_cfg = seed;                                                                             // | || [A.2.1] GRD_CF  ||
  omnicode_width_cfg_t tmp_cfg = seed;                                                                               // | || [A.2.1] TMP_CF  ||
  omnicode_width_source_t guard_src = OMNI_WIDTH_SRC_DATA;                                                           // | || [A.2.1] GRD_SR  ||
  omnicode_width_cfg_t zero_void;                                                                                    // | || [A.2.1] ZV_DCL  ||
  omnicode_width_cfg_t poison_w;                                                                                     // | || [A.2.1] PW_DCL  ||
  omnicode_width_cfg_t poison_p;                                                                                     // | || [A.2.1] PP_DCL  ||
  omnicode_width_cfg_t stale_cfg;                                                                                    // | || [A.2.1] ST_DCL  ||
  omnicode_width_cfg_t odd_bits;                                                                                     // | || [A.2.1] OB_DCL  ||
  omnicode_width_cfg_t over_bits;                                                                                    // | || [A.2.1] OV_DCL  ||
  omnicode_width_cfg_t sub_ptr;                                                                                      // | || [A.2.1] SP_DCL  ||
  omnicode_width_cfg_t bad_ptr6;                                                                                     // | || [A.2.1] BP_DCL  ||
  omnicode_width_cfg_t over_ptr;                                                                                     // | || [A.2.1] OP_DCL  ||
  enum omnicode_width_status h1;                                                                                     // | || [A.2.1] H1_VAR  ||
  enum omnicode_width_status h2;                                                                                     // | || [A.2.1] H2_VAR  ||
  enum omnicode_width_status h3;                                                                                     // | || [A.2.1] H3_VAR  ||
  enum omnicode_width_status h4;                                                                                     // | || [A.2.1] H4_VAR  ||
  bool rbk_a;                                                                                                        // | || [A.2.1] RBK_A   ||
  bool rbk_b;                                                                                                        // | || [A.2.1] RBK_B   ||
  bool opt_ok;                                                                                                       // | || [A.2.1] OPT_OK  ||
  bool map_ok;                                                                                                       // | || [A.2.1] MAP_OK  ||
  bool sink_ok;                                                                                                      // | || [A.2.1] SNK_OK  ||
  zero_void.version_tag = 0U; zero_void.word_bits = 0U; zero_void.ptr_bytes = 0U;                                    // | || [A.2.1] ZV_SET  ||
  poison_w.version_tag = rev5;                                                                                       // | || [A.2.1] PW_V    ||
  poison_w.word_bits = OMNI_WIDTH_VOID_U16; poison_w.ptr_bytes = seed.ptr_bytes;                                     // | || [A.2.1] PW_WP   ||
  poison_p.version_tag = rev5;                                                                                       // | || [A.2.1] PP_V    ||
  poison_p.word_bits = seed.word_bits; poison_p.ptr_bytes = OMNI_WIDTH_VOID_U16;                                     // | || [A.2.1] PP_WP   ||
  stale_cfg.version_tag = OMNI_WIDTH_STALE_REV4;                                                                     // | || [A.2.1] ST_V    ||
  stale_cfg.word_bits = seed.word_bits; stale_cfg.ptr_bytes = seed.ptr_bytes;                                        // | || [A.2.1] ST_WP   ||
  odd_bits.version_tag = rev5;                                                                                       // | || [A.2.1] OB_V    ||
  odd_bits.word_bits = OMNI_WIDTH_BAD_ODD_BITS; odd_bits.ptr_bytes = seed.ptr_bytes;                                 // | || [A.2.1] OB_WP   ||
  over_bits.version_tag = rev5;                                                                                      // | || [A.2.1] OV_V    ||
  over_bits.word_bits = OMNI_WIDTH_OVER_BITS128; over_bits.ptr_bytes = seed.ptr_bytes;                               // | || [A.2.1] OV_WP   ||
  sub_ptr.version_tag = rev5;                                                                                        // | || [A.2.1] SP_V    ||
  sub_ptr.word_bits = seed.word_bits; sub_ptr.ptr_bytes = OMNI_WIDTH_SUB_PTR1;                                       // | || [A.2.1] SP_WP   ||
  bad_ptr6.version_tag = rev5;                                                                                       // | || [A.2.1] BP_V    ||
  bad_ptr6.word_bits = seed.word_bits; bad_ptr6.ptr_bytes = OMNI_WIDTH_BAD_PTR6;                                     // | || [A.2.1] BP_WP   ||
  over_ptr.version_tag = rev5;                                                                                       // | || [A.2.1] OP_V    ||
  over_ptr.word_bits = seed.word_bits; over_ptr.ptr_bytes = OMNI_WIDTH_OVER_PTR32;                                   // | || [A.2.1] OP_WP   ||
  h1 = omni_width_validate_cfg(&zero_void);                                                                          // | || [A.2.1] RUN_H1  ||
  h2 = omni_width_resolve_cfg(&poison_w, &guard_cfg, &guard_src);                                                    // | || [A.2.1] RUN_H2  ||
  h3 = omni_width_protocol_status(&poison_p);                                                                        // | || [A.2.1] RUN_H3  ||
  h4 = omni_width_resolve_cfg(&poison_w, OMNI_NULL, &guard_src);                                                     // | || [A.2.1] RUN_H4  ||
  rbk_a = (omni_width_validate_cfg(OMNI_NULL) == OMNI_WIDTH_ROLLBACK)                                                // | || [A.2.1] RBK_1   ||
      && (omni_width_resolve_cfg(OMNI_NULL, OMNI_NULL, &guard_src) == OMNI_WIDTH_ROLLBACK)                           // | || [A.2.1] RBK_2   ||
      && (omni_width_resolve_cfg(&stale_cfg, &guard_cfg, &guard_src) == OMNI_WIDTH_ROLLBACK)                         // | || [A.2.1] RBK_3   ||
      && (omni_width_resolve_cfg(&odd_bits, &guard_cfg, &guard_src) == OMNI_WIDTH_ROLLBACK);                         // | || [A.2.1] RBK_4   ||
  rbk_b = (omni_width_resolve_cfg(&over_bits, &guard_cfg, &guard_src) == OMNI_WIDTH_ROLLBACK)                        // | || [A.2.1] RBK_5   ||
      && (omni_width_resolve_cfg(&sub_ptr, &guard_cfg, &guard_src) == OMNI_WIDTH_ROLLBACK)                           // | || [A.2.1] RBK_6   ||
      && (omni_width_resolve_cfg(&bad_ptr6, &guard_cfg, &guard_src) == OMNI_WIDTH_ROLLBACK)                          // | || [A.2.1] RBK_7   ||
      && (omni_width_resolve_cfg(&over_ptr, &guard_cfg, &guard_src) == OMNI_WIDTH_ROLLBACK);                         // | || [A.2.1] RBK_8   ||
  opt_ok = (omni_width_protocol_status(OMNI_NULL) == OMNI_WIDTH_AWAIT)                                               // | || [A.2.1] OPT_1   ||
      && (omni_width_resolve_cfg(OMNI_NULL, &tmp_cfg, OMNI_NULL) == OMNI_WIDTH_AWAIT)                                // | || [A.2.1] OPT_2   ||
      && (tmp_cfg.word_bits == seed.word_bits) && (tmp_cfg.ptr_bytes == seed.ptr_bytes);                             // | || [A.2.1] OPT_3   ||
  map_ok = (omni_width_trit_lanes_for_bits(w16) == (uint8_t)OMNI_TRIT_MIN_LANES)                                     // | || [A.2.1] MAP_16  ||
      && (omni_width_trit_lanes_for_bits(w32) == (uint8_t)OMNI_TRIT_MID_LANES)                                       // | || [A.2.1] MAP_32  ||
      && (omni_width_trit_lanes_for_bits(w64) == (uint8_t)OMNI_TRIT_MAX_LANES)                                       // | || [A.2.1] MAP_64  ||
      && (omni_width_trit_lanes_for_bits(OMNI_WIDTH_BAD_ODD_BITS) == (uint8_t)0U)                                    // | || [A.2.1] MAP_12  ||
      && !omni_width_is_word_rung(l04) && !omni_width_is_word_rung(l08)                                              // | || [A.2.1] MAP_NW4 ||
      && !omni_width_is_word_rung(l128) && (omni_width_lane_trits_for_bits(l04) == t02)                              // | || [A.2.1] MAP_L04 ||
      && (omni_width_lane_trits_for_bits(l08) == t04)                                                                // | || [A.2.1] MAP_L08 ||
      && (omni_width_lane_trits_for_bits(w16) == (uint8_t)OMNI_TRIT_MIN_LANES)                                       // | || [A.2.1] MAP_L16 ||
      && (omni_width_lane_trits_for_bits(w32) == (uint8_t)OMNI_TRIT_MID_LANES)                                       // | || [A.2.1] MAP_L32 ||
      && (omni_width_lane_trits_for_bits(w64) == (uint8_t)OMNI_TRIT_MAX_LANES)                                       // | || [A.2.1] MAP_L64 ||
      && (omni_width_lane_trits_for_bits(l128) == t64)                                                               // | || [A.2.1] MAP_128 ||
      && (omni_width_lane_trits_for_bits((uint16_t)0U) == (uint8_t)0U)                                               // | || [A.2.1] MAP_B00 ||
      && (omni_width_lane_trits_for_bits(OMNI_WIDTH_BAD_LANE_BITS6) == (uint8_t)0U)                                  // | || [A.2.1] MAP_B06 ||
      && (omni_width_lane_trits_for_bits(OMNI_WIDTH_BAD_ODD_BITS) == (uint8_t)0U)                                    // | || [A.2.1] MAP_B12 ||
      && (omni_width_lane_trits_for_bits(OMNI_WIDTH_OVER_LANE_BITS256) == (uint8_t)0U)                               // | || [A.2.1] MAP_B25 ||
      && (omni_width_bits_for_lane_trits(t02) == l04)                                                                // | || [A.2.1] MAP_T02 ||
      && (omni_width_bits_for_lane_trits(t04) == l08)                                                                // | || [A.2.1] MAP_T04 ||
      && (omni_width_bits_for_lane_trits(t64) == l128)                                                               // | || [A.2.1] MAP_T64 ||
      && (omni_width_bits_for_lane_trits((uint8_t)0U) == (uint16_t)0U)                                               // | || [A.2.1] MAP_T00 ||
      && (omni_width_bits_for_lane_trits(OMNI_WIDTH_BAD_LANE_TRITS3) == (uint16_t)0U)                                // | || [A.2.1] MAP_T03 ||
      && (omni_width_bits_for_lane_trits(OMNI_WIDTH_OVER_LANE_TRITS128) == (uint16_t)0U);                            // | || [A.2.1] MAP_T12 ||
  sink_ok = (guard_cfg.version_tag == seed.version_tag)                                                              // | || [A.2.1] SNK_1   ||
      && (guard_cfg.word_bits == seed.word_bits)                                                                     // | || [A.2.1] SNK_2   ||
      && (guard_cfg.ptr_bytes == seed.ptr_bytes) && (guard_src == OMNI_WIDTH_SRC_DATA);                              // | || [A.2.1] SNK_3   ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [A.2.1] HLT_OPN ||
      sink_ok && (h1 < OMNI_WIDTH_AWAIT) && (h2 < OMNI_WIDTH_AWAIT)                                                  // | || [A.2.1] HLT_C1  ||
          && (h3 < OMNI_WIDTH_AWAIT) && (h4 < OMNI_WIDTH_AWAIT),                                                     // | || [A.2.1] HLT_C2  ||
      OMNI_WIDTH_HALT);                                                                                              // | || [A.2.1] S2_HLT  ||
  OMNI_THROW_IF(                                                                                                     // | || [A.2.1] RBK_OPN ||
      (h1 != OMNI_WIDTH_HALT) || (h2 != OMNI_WIDTH_HALT) || (h3 != OMNI_WIDTH_HALT)                                  // | || [A.2.1] RBK_C1  ||
          || (h4 != OMNI_WIDTH_HALT) || !rbk_a || !rbk_b || !opt_ok || !map_ok,                                      // | || [A.2.1] RBK_C2  ||
      OMNI_WIDTH_ROLLBACK);                                                                                          // | || [A.2.1] S2_RBK  ||
  return OMNI_WIDTH_PROCEED;                                                                                       // ==| || [A.2.1] S2_OK   ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Run quad-state T4 width self-audit combining Section 1 & Section 2 via T4 meet. */                        // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline enum omnicode_width_status                                                              // | || [A.2.1] RET_SA  ||
omni_width_self_audit(void) OMNI_NOEXCEPT {                                                                          // | || [A.2.1] FN_SA   ||
  return omni_width_t4_meet(omni_width_sec1_always_pass(true), omni_width_sec2_never_fail());                      // ==| || [A.2.1] SA_MEET ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
/** @brief Legacy bool check verifying ptr_bytes sits inside [PTR_MIN_BYTES .. PTR_MAX_BYTES]. */                    // | || [A.2.1] DOC_BP  ||
OMNI_NODISCARD static inline bool omni_prelude_bounds_probe(size_t ptr_bytes) OMNI_NOEXCEPT {                        // | || [A.2.1] FN_BP   ||
  return (ptr_bytes >= (size_t)OMNI_PRELUDE_PTR_MIN_BYTES)                                                           // | || [A.2.1] MIN_CHK ||
      && (ptr_bytes <= (size_t)OMNI_PRELUDE_PTR_MAX_BYTES);                                                        // ==| || [A.2.1] MAX_CHK ||
}                                                                                                                    // | || [A.2.1] END_BP  ||
/** @brief Legacy bool check confirming bits is a scalar rung {16,32,64} with 2:1 round-trip. */                     // | || [A.2.1] DOC_RT  ||
OMNI_NODISCARD static inline bool omni_prelude_word_roundtrip_ok(unsigned bits) OMNI_NOEXCEPT {                      // | || [A.2.1] FN_RT   ||
  const bool in_set = OMNI_WIDTH_IS_RUNG_BITS(bits);                                                                 // | || [A.2.1] RT_SET  ||
  return in_set && (OMNI_TRITS_TO_BITS(OMNI_BITS_TO_TRITS(bits)) == bits);                                         // ==| || [A.2.1] RT_OK   ||
}                                                                                                                    // | || [A.2.1] END_RT  ||
/** @brief Legacy bool self-audit bridge for Floor 0 trit_lift.h & prelude.h consumers. */                           // | || [A.2.1] DOC_LEG ||
OMNI_NODISCARD static inline bool omni_prelude_width_self_audit(void) OMNI_NOEXCEPT {                                // | || [A.2.1] FN_LEG  ||
  return ((unsigned int)OMNI_PRELUDE_TRIAD_SEALED != 0U)                                                             // | || [A.2.1] LEG_UP  ||
      && (omni_width_self_audit() == OMNI_WIDTH_PROCEED);                                                          // ==| || [A.2.1] LEG_RET ||
}                                                                                                                    // | || [A.2.1] END_LEG ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Relational Assertions & Signal Triad Gate | AUDIT --> CLOSING ]---------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks OMNI_TRIPWIRE and runs live width provenance + pointer-corridor gating via 4-Signal Quad.     | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Active Clear/Catch/Throw/Tripwire gating stops stale config drift or non-rung pointers upfront.     | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 runs OMNI_TRIPWIRE + OMNI_TRIPWIRE_GATE -> OMNI_THROW_IF -> OMNI_CLEAR_IF -> OMNI_CATCH_OR.   | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (ideal word/ptr + SRC_DATA parity) | 0=AWAIT (OMNI_NULL fallback or valid step-down)    | || [A.3] T4_COND1  ||
// || | T4_COND A.3+ -1=ROLLBACK (provenance drift, stale rev, non-rung) | NULL=HALT (self_audit!=+1 or 0xFFFF poison)  | || [A.3] T4_COND2  ||
// || | ---[ A.3.1: Compile-Time Tripwire, Live Provenance Interlock & Pointer Corridor Gate ]------------------------- | || [A.3.1] GATE    ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (OMNI_PRELUDE_PTR_MIN_BYTES >= OMNI_WIDTH_PTR_ABS_MIN)                                                           // | || [A.3.1] WIRE_2A ||
        && (OMNI_PRELUDE_PTR_MIN_BYTES <= OMNI_PRELUDE_PTR_IDEAL_BYTES)                                              // | || [A.3.1] WIRE_2B ||
        && (OMNI_PRELUDE_PTR_IDEAL_BYTES <= OMNI_PRELUDE_PTR_MAX_BYTES)                                              // | || [A.3.1] WIRE_2C ||
        && (OMNI_WORD_MIN_BITS <= OMNI_WORD_IDEAL_BITS)                                                              // | || [A.3.1] WIRE_2D ||
        && (OMNI_WORD_IDEAL_BITS <= OMNI_WORD_MAX_BITS),                                                             // | || [A.3.1] WIRE_2E ||
    prelude_width_envelope_wire,                                                                                     // | || [A.3.1] WIRE_3  ||
    "Tripwire: Floor 0 2B..16B pointer & 16..64b word corridor MIN <= IDEAL <= MAX must hold"                        // | || [A.3.1] WIRE_4  ||
);                                                                                                                 // ==| || [A.3.1] WIRE_5  ||
/** @brief Single-pass core triad gate taking precomputed sec2_ok & optional resolved sinks. */                      // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_width_status omni_width_triad_gate_core_(                                 // | || [A.3.1] FN_TGC  ||
    const omnicode_width_cfg_t *probe_cfg, omnicode_width_source_t caller_src, bool sec2_ok,                         // | || [A.3.1] TGC_P1  ||
    omnicode_width_cfg_t *OMNI_RESTRICT out_res, omnicode_width_source_t *OMNI_RESTRICT out_src                      // | || [A.3.1] TGC_P2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] TGC_OPN ||
  const omnicode_width_cfg_t def_cfg = OMNI_WIDTH_DEFAULT_CFG;                                                       // | || [A.3.1] DEF_CF  ||
  const bool injected = (OMNI_WIDTH_CFG_INJECTED > 0);                                                               // | || [A.3.1] INJ_FLG ||
  const omnicode_width_source_t exp_flb = OMNI_CATCH_OR(                                                             // | || [A.3.1] EXP_F1  ||
      injected, OMNI_WIDTH_SRC_CONFIG, OMNI_WIDTH_SRC_FALLBACK);                                                     // | || [A.3.1] EXP_F2  ||
  const bool sec1_ok = (omni_width_sec1_always_pass(true) == OMNI_WIDTH_PROCEED);                                    // | || [A.3.1] S1_OK   ||
  omnicode_width_cfg_t resolved;                                                                                     // | || [A.3.1] RES_CF  ||
  omnicode_width_source_t src = OMNI_WIDTH_SRC_FALLBACK;                                                             // | || [A.3.1] RES_SR  ||
  enum omnicode_width_status st;                                                                                     // | || [A.3.1] ST_VAR  ||
  bool prov_ok;                                                                                                      // | || [A.3.1] PRV_OK  ||
  OMNI_TRIPWIRE_GATE(sec1_ok && sec2_ok, OMNI_WIDTH_HALT);                                                           // | || [A.3.1] S3_HLT  ||
  st = omni_width_resolve_cfg_from(probe_cfg, caller_src, &resolved, &src);                                          // | || [A.3.1] RES_RUN ||
  OMNI_TRIPWIRE_GATE(st != OMNI_WIDTH_HALT, OMNI_WIDTH_HALT);                                                        // | || [A.3.1] PSN_HLT ||
  OMNI_THROW_IF(st == OMNI_WIDTH_ROLLBACK, OMNI_WIDTH_ROLLBACK);                                                     // | || [A.3.1] RBK_THW ||
  if (probe_cfg != OMNI_NULL) {                                                                                      // | || [A.3.1] EXP_IF  ||
    const omnicode_width_source_t exp_src = omni_width_source_is_fallback(caller_src)                                // | || [A.3.1] PRV_S1  ||
        ? OMNI_WIDTH_SRC_DATA : caller_src;                                                                          // | || [A.3.1] PRV_S2  ||
    prov_ok = (src == exp_src) && (resolved.version_tag == probe_cfg->version_tag)                                   // | || [A.3.1] PRV_D1  ||
        && (resolved.word_bits == probe_cfg->word_bits)                                                              // | || [A.3.1] PRV_D2  ||
        && (resolved.ptr_bytes == probe_cfg->ptr_bytes);                                                             // | || [A.3.1] PRV_D3  ||
  } else {                                                                                                           // | || [A.3.1] FLB_EL  ||
    prov_ok = (src == exp_flb) && (resolved.version_tag == def_cfg.version_tag)                                      // | || [A.3.1] PRV_F1  ||
        && (resolved.word_bits == def_cfg.word_bits)                                                                 // | || [A.3.1] PRV_F2  ||
        && (resolved.ptr_bytes == def_cfg.ptr_bytes);                                                                // | || [A.3.1] PRV_F3  ||
  }                                                                                                                  // | || [A.3.1] PRV_EN  ||
  OMNI_THROW_IF(!prov_ok, OMNI_WIDTH_ROLLBACK);                                                                      // | || [A.3.1] PRV_THW ||
  if (out_res != OMNI_NULL) { *out_res = resolved; }                                                                 // | || [A.3.1] WR_RES  ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [A.3.1] WR_SRC  ||
  OMNI_CLEAR_IF(st == OMNI_WIDTH_PROCEED, OMNI_WIDTH_PROCEED);                                                       // | || [A.3.1] CLR_RET ||
  return OMNI_CATCH_OR(st == OMNI_WIDTH_PROCEED, OMNI_WIDTH_PROCEED, OMNI_WIDTH_AWAIT);                            // ==| || [A.3.1] CAT_RET ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/**
 * @brief Run live relational provenance assertions through Leaf 3A's 4-Signal Quad interlock gate.
 * @param[in] probe_cfg Optional borrowed width policy card (OMNI_NULL selects host fallback rung).
 * @return PROCEED (+1 ideal host rung), AWAIT (0 fallback/step-down), ROLLBACK (-1), or HALT (-2).
 */                                                                                                                  // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_width_status                                                              // | || [A.3.1] RET_TG  ||
omni_width_triad_gate(const omnicode_width_cfg_t *probe_cfg) OMNI_NOEXCEPT {                                         // | || [A.3.1] FN_TG   ||
  const bool sec2_ok = (omni_width_sec2_never_fail() == OMNI_WIDTH_PROCEED);                                         // | || [A.3.1] TG_S2   ||
  return omni_width_triad_gate_core_(probe_cfg, OMNI_WIDTH_SRC_DATA, sec2_ok,                                        // | || [A.3.1] TG_CA1  ||
      (omnicode_width_cfg_t *)OMNI_NULL, (omnicode_width_source_t *)OMNI_NULL);                                    // ==| || [A.3.1] TG_CA2  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
/** @brief Section 3 alias delegating live width assertions to omni_width_triad_gate(). */                           // | || [A.3.1] DOC_S3  ||
OMNI_NODISCARD static inline enum omnicode_width_status                                                              // | || [A.3.1] RET_S3  ||
omni_width_sec3_assertions(const omnicode_width_cfg_t *probe_cfg) OMNI_NOEXCEPT {                                    // | || [A.3.1] FN_S3   ||
  return omni_width_triad_gate(probe_cfg);                                                                         // ==| || [A.3.1] S3_CALL ||
}                                                                                                                    // | || [A.3.1] END_S3  ||
/** @brief Legacy int pointer corridor triad gate delegating to omni_width_eval_ptr_corridor(). */                   // | || [A.3.1] DOC_LTG ||
OMNI_NODISCARD static inline int omni_prelude_triad_gate(size_t ptr_bytes) OMNI_NOEXCEPT {                           // | || [A.3.1] FN_LTG  ||
  OMNI_TRIPWIRE_GATE(omni_prelude_width_self_audit(), -2);                                                           // | || [A.3.1] LTG_HLT ||
  return (int)omni_width_eval_ptr_corridor(ptr_bytes);                                                             // ==| || [A.3.1] LTG_RET ||
}                                                                                                                    // | || [A.3.1] END_LTG ||
// || | Clear (+1) / Catch (0): OMNI_CLEAR_IF + OMNI_CATCH_OR | Throw (-1): OMNI_THROW_IF | Tripwire (-2): GATE/WIRE.   | || [A.3.1] SIG_SUM ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Ladder/Ptr Edges & DAR_MAP | Z=0 EMERGENCE ]----------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Probes 16..64b/1..32B boundaries, t4_meet laws, triad_gate convergence & publishes DAR_MAP pointers.| || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Non-rung pointers or broken 2:1 parity fracture trit_lift.h, prelude.h & chassis/target.h 1-up.     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 runs stack-only omni_width_edge_probe() + legacy bridge; A.4.2 binds DAR_MAP to error_codes.  | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (word/ptr edges + meet laws + 4-state triad_gate clear) | 0=AWAIT (step-down hold)      | || [A.4] T4_COND1  ||
// || | T4_COND A.4+ -1=ROLLBACK (6B/12b/128b or 1B/32B leak) | NULL=HALT (0xFFFF poison passed 1-up triad_gate)        | || [A.4] T4_COND2  ||
// || | ---[ A.4.1: Scalar Word, Pointer Corridor Edges, Semilattice Laws & 1-Layer-Up Convergence Probe ]------------- | || [A.4.1] EDGE    ||
/** @brief Probe 16..64b & 1..32B edge bounds, t4_meet laws & 4-state triad_gate convergence. */                     // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_width_status                                                              // | || [A.4.1] RET_EDG ||
omni_width_edge_probe(void) OMNI_NOEXCEPT {                                                                          // | || [A.4.1] FN_EDG  ||
  const uint32_t rev5 = (uint32_t)OMNI_WIDTH_AXIOM_REV;                                                              // | || [A.4.1] REV5    ||
  const size_t min_w = (size_t)OMNI_PRELUDE_PTR_MIN_BYTES;                                                           // | || [A.4.1] MIN_W   ||
  const size_t max_w = (size_t)OMNI_PRELUDE_PTR_MAX_BYTES;                                                           // | || [A.4.1] MAX_W   ||
  const size_t alt_w = (sizeof(void *) == min_w) ? max_w : min_w;                                                    // | || [A.4.1] ALT_W   ||
  const enum omnicode_width_status exp_alt = OMNI_CATCH_OR(                                                          // | || [A.4.1] EXP_AL1 ||
      min_w == max_w, OMNI_WIDTH_PROCEED, OMNI_WIDTH_AWAIT);                                                         // | || [A.4.1] EXP_AL2 ||
  const omnicode_width_cfg_t act_cfg = OMNI_WIDTH_DEFAULT_CFG;                                                       // | || [A.4.1] ACT_CF  ||
  const bool act_idl = ((uint16_t)OMNI_HOST_WORD_BITS >= (uint16_t)OMNI_WORD_IDEAL_BITS)                             // | || [A.4.1] ACT_I1  ||
      && ((uint16_t)OMNI_HOST_PTR_BYTES >= (uint16_t)OMNI_PRELUDE_PTR_IDEAL_BYTES);                                  // | || [A.4.1] ACT_I2  ||
  const enum omnicode_width_status exp_act = OMNI_CATCH_OR(                                                          // | || [A.4.1] EXP_A1  ||
      act_idl, OMNI_WIDTH_PROCEED, OMNI_WIDTH_AWAIT);                                                                // | || [A.4.1] EXP_A2  ||
  omnicode_width_cfg_t *const no_c = (omnicode_width_cfg_t *)OMNI_NULL;                                              // | || [A.4.1] NO_CFG  ||
  omnicode_width_source_t *const no_s = (omnicode_width_source_t *)OMNI_NULL;                                        // | || [A.4.1] NO_SRC  ||
  const uint16_t l04 = (uint16_t)OMNI_WIDTH_LANE_MIN_BITS;                                                           // | || [A.4.1] E_L04   ||
  const uint16_t l08 = (uint16_t)OMNI_WIDTH_LANE_SUB8_BITS;                                                          // | || [A.4.1] E_L08   ||
  const uint16_t l128 = (uint16_t)OMNI_WIDTH_LANE_MAX_BITS;                                                          // | || [A.4.1] E_L128  ||
  omnicode_width_cfg_t min_cfg;                                                                                      // | || [A.4.1] MIN_CF  ||
  omnicode_width_cfg_t bad_cfg;                                                                                      // | || [A.4.1] BAD_CF  ||
  omnicode_width_cfg_t poison_cfg;                                                                                   // | || [A.4.1] PSN_CF  ||
  enum omnicode_width_status psn_st;                                                                                 // | || [A.4.1] PSN_ST  ||
  bool rt_ok;                                                                                                        // | || [A.4.1] RT_OK   ||
  bool ptr_ok;                                                                                                       // | || [A.4.1] PTR_OK  ||
  bool meet_ok;                                                                                                      // | || [A.4.1] MET_OK  ||
  bool state_ok;                                                                                                     // | || [A.4.1] STT_OK  ||
  bool all_ok;                                                                                                       // | || [A.4.1] ALL_OK  ||
  min_cfg.version_tag = rev5;                                                                                        // | || [A.4.1] MIN_V   ||
  min_cfg.word_bits = (uint16_t)OMNI_WORD_MIN_BITS;                                                                  // | || [A.4.1] MIN_WB  ||
  min_cfg.ptr_bytes = (uint16_t)OMNI_PRELUDE_PTR_MIN_BYTES;                                                          // | || [A.4.1] MIN_PB  ||
  bad_cfg.version_tag = rev5;                                                                                        // | || [A.4.1] BAD_V   ||
  bad_cfg.word_bits = OMNI_WIDTH_BAD_ODD_BITS;                                                                       // | || [A.4.1] BAD_WB  ||
  bad_cfg.ptr_bytes = OMNI_WIDTH_BAD_PTR6;                                                                           // | || [A.4.1] BAD_PB  ||
  poison_cfg.version_tag = rev5;                                                                                     // | || [A.4.1] PSN_V   ||
  poison_cfg.word_bits = OMNI_WIDTH_VOID_U16;                                                                        // | || [A.4.1] PSN_WB  ||
  poison_cfg.ptr_bytes = (uint16_t)OMNI_HOST_PTR_BYTES;                                                              // | || [A.4.1] PSN_PB  ||
  rt_ok = omni_prelude_word_roundtrip_ok((unsigned)OMNI_WIDTH_AXIOM_WORD_MIN)                                        // | || [A.4.1] RT_16   ||
      && omni_prelude_word_roundtrip_ok((unsigned)OMNI_WIDTH_AXIOM_WORD_MID)                                         // | || [A.4.1] RT_32   ||
      && omni_prelude_word_roundtrip_ok((unsigned)OMNI_WIDTH_AXIOM_WORD_MAX)                                         // | || [A.4.1] RT_64   ||
      && !omni_prelude_word_roundtrip_ok((unsigned)OMNI_WIDTH_BAD_ODD_BITS)                                          // | || [A.4.1] RT_12   ||
      && !omni_prelude_word_roundtrip_ok((unsigned)OMNI_WIDTH_OVER_BITS128)                                          // | || [A.4.1] RT_128  ||
      && (omni_width_bits_for_lane_trits(omni_width_lane_trits_for_bits(l04)) == l04)                                // | || [A.4.1] RT_L04  ||
      && (omni_width_bits_for_lane_trits(omni_width_lane_trits_for_bits(l08)) == l08)                                // | || [A.4.1] RT_L08  ||
      && (omni_width_bits_for_lane_trits(omni_width_lane_trits_for_bits(l128)) == l128)                              // | || [A.4.1] RT_L128 ||
      && !omni_width_is_lane_bits(OMNI_WIDTH_BAD_LANE_BITS6)                                                         // | || [A.4.1] RT_LB6  ||
      && !omni_width_is_lane_bits(OMNI_WIDTH_OVER_LANE_BITS256)                                                      // | || [A.4.1] RT_L256 ||
      && !omni_width_is_lane_trits(OMNI_WIDTH_BAD_LANE_TRITS3)                                                       // | || [A.4.1] RT_LT3  ||
      && !omni_width_is_lane_trits(OMNI_WIDTH_OVER_LANE_TRITS128);                                                   // | || [A.4.1] RT_LT12 ||
  ptr_ok = omni_prelude_bounds_probe(min_w) && omni_prelude_bounds_probe(max_w)                                      // | || [A.4.1] P_MM    ||
      && !omni_prelude_bounds_probe(min_w - (size_t)OMNI_U_CONST(1))                                                 // | || [A.4.1] P_LO    ||
      && !omni_prelude_bounds_probe(max_w + (size_t)OMNI_U_CONST(1))                                                 // | || [A.4.1] P_HI    ||
      && (omni_width_eval_ptr_corridor(sizeof(void *)) == OMNI_WIDTH_PROCEED)                                        // | || [A.4.1] P_TNAT  ||
      && (omni_width_eval_ptr_corridor(alt_w) == exp_alt)                                                            // | || [A.4.1] P_TALT  ||
      && (omni_width_eval_ptr_corridor((size_t)OMNI_WIDTH_BAD_PTR6) == OMNI_WIDTH_ROLLBACK)                          // | || [A.4.1] P_T6    ||
      && (omni_width_eval_ptr_corridor(min_w - (size_t)OMNI_U_CONST(1)) == OMNI_WIDTH_ROLLBACK)                      // | || [A.4.1] P_TLO   ||
      && (omni_width_eval_ptr_corridor(max_w + (size_t)OMNI_U_CONST(1)) == OMNI_WIDTH_ROLLBACK);                     // | || [A.4.1] P_THI   ||
  meet_ok = (omni_width_t4_meet(OMNI_WIDTH_PROCEED, OMNI_WIDTH_HALT) == OMNI_WIDTH_HALT)                             // | || [A.4.1] M_HLT   ||
      && (omni_width_t4_meet(OMNI_WIDTH_AWAIT, OMNI_WIDTH_ROLLBACK) == OMNI_WIDTH_ROLLBACK)                          // | || [A.4.1] M_RBK   ||
      && (omni_width_t4_meet(OMNI_WIDTH_PROCEED, OMNI_WIDTH_AWAIT) == OMNI_WIDTH_AWAIT)                              // | || [A.4.1] M_AWT   ||
      && (omni_width_t4_meet(OMNI_WIDTH_PROCEED, OMNI_WIDTH_PROCEED) == OMNI_WIDTH_PROCEED);                         // | || [A.4.1] M_PRD   ||
  psn_st = omni_width_triad_gate_core_(&poison_cfg, OMNI_WIDTH_SRC_DATA, true, no_c, no_s);                          // | || [A.4.1] RUN_PSN ||
  OMNI_TRIPWIRE_GATE(psn_st == OMNI_WIDTH_HALT, OMNI_WIDTH_HALT);                                                    // | || [A.4.1] EDG_HLT ||
  state_ok =                                                                                                         // | || [A.4.1] ST_OPN  ||
      (omni_width_triad_gate_core_(&act_cfg, OMNI_WIDTH_SRC_DATA, true, no_c, no_s) == exp_act)                      // | || [A.4.1] ST_ACT  ||
      && (omni_width_triad_gate_core_(OMNI_NULL, OMNI_WIDTH_SRC_DATA, true, no_c, no_s)                              // | || [A.4.1] ST_NUL1 ||
          == OMNI_WIDTH_AWAIT)                                                                                       // | || [A.4.1] ST_NUL2 ||
      && (omni_width_triad_gate_core_(&min_cfg, OMNI_WIDTH_SRC_DATA, true, no_c, no_s)                               // | || [A.4.1] ST_MIN1 ||
          >= OMNI_WIDTH_AWAIT)                                                                                       // | || [A.4.1] ST_MIN2 ||
      && (omni_width_triad_gate_core_(&bad_cfg, OMNI_WIDTH_SRC_DATA, true, no_c, no_s)                               // | || [A.4.1] ST_BAD1 ||
          == OMNI_WIDTH_ROLLBACK);                                                                                   // | || [A.4.1] ST_BAD2 ||
  all_ok = rt_ok && ptr_ok && meet_ok && state_ok;                                                                   // | || [A.4.1] CHK_ALL ||
  return OMNI_CATCH_OR(all_ok, OMNI_WIDTH_PROCEED, OMNI_WIDTH_ROLLBACK);                                           // ==| || [A.4.1] EDG_RET ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
/** @brief Legacy bool emergence bridge for Floor 0 prelude.h omni_prelude_edge_probe(). */                          // | || [A.4.1] DOC_LEP ||
OMNI_NODISCARD static inline bool omni_prelude_width_edge_probe(void) OMNI_NOEXCEPT {                                // | || [A.4.1] FN_LEP  ||
  return omni_width_edge_probe() == OMNI_WIDTH_PROCEED;                                                            // ==| || [A.4.1] LEP_RET ||
}                                                                                                                    // | || [A.4.1] END_LEP ||
// || | ---[ A.4.2: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 1-Layer-Up Consumer Seam) ]------------- | || [A.4.2] DAR_MAP ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF9 ROLLBACK) | NULL:TRIPWIRE (0xF3 HALT)  | || [A.4.2] SIG_QUD ||
// || | DAR_MAP 1: sec=A.1 | target=width.h:O.3..O.4    | res=R20 | code=T0.F0.WIDTH.ERR_VOID_INTERFACE_REV | 0xFF      | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=width.h:B.1..B.2    | res=R10 | code=T0.F0.WIDTH.ERR_RATIO_OR_BATON_BREACH | 0xF3   | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=width.h:resolve     | res=R15 | code=T0.F0.WIDTH.ERR_NON_LADDER_RUNG | 0xF9         | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=trit_lift+prelude   | res=R5  | code=T0.F0.WIDTH.ERR_NULL_CFG_OR_SINK | 0xF4        | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Twin-Rail Clarity & Composite Arbiter (AUDIT --> CLOSING) | Z=0 PROOF ]-+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes sec1..sec4 via omni_width_t4_meet(), CPI- Macro clarity & live VALID/SOUND Proof Sheet. | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Macro CPI- ground clarity (CLEAR/CATCH/THROW/TRIP) distinct from Micro -SI request control.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exposes si<->cpi transducers, macro_clarity() over sec1/sec2/sec4 & 4-room audit_verdict().   | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Twin-Rail Transducers, Macro CPI- Clarity Evaluator & Composite Four-Section T4 Arbiter ]---------- | || [A.5.1] ARBITER ||
/** @brief Translate a -SI width control state into its corresponding CPI- clarity signal. */                        // | || [A.5.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_width_cpi_signal                                                          // | || [A.5.1] RET_S2C ||
omni_width_si_to_cpi(enum omnicode_width_status st) OMNI_NOEXCEPT {                                                  // | || [A.5.1] FN_S2C  ||
  OMNI_CLEAR_IF(st == OMNI_WIDTH_PROCEED, OMNI_WIDTH_CPI_CLEAR);                                                     // | || [A.5.1] S2C_CLR ||
  if (st == OMNI_WIDTH_AWAIT) {                                                                                      // | || [A.5.1] S2C_A   ||
    return OMNI_WIDTH_CPI_CATCH;                                                                                     // | || [A.5.1] S2C_CAT ||
  }                                                                                                                  // | || [A.5.1] S2C_EA  ||
  OMNI_THROW_IF(st == OMNI_WIDTH_ROLLBACK, OMNI_WIDTH_CPI_THROW);                                                    // | || [A.5.1] S2C_THW ||
  return OMNI_WIDTH_CPI_TRIP;                                                                                      // ==| || [A.5.1] S2C_TRP ||
}                                                                                                                    // | || [A.5.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI width control rail value. */                        // | || [A.5.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_width_status                                                              // | || [A.5.1] RET_C2S ||
omni_width_cpi_to_si(enum omnicode_width_cpi_signal sig) OMNI_NOEXCEPT {                                             // | || [A.5.1] FN_C2S  ||
  OMNI_CLEAR_IF(sig == OMNI_WIDTH_CPI_CLEAR, OMNI_WIDTH_PROCEED);                                                    // | || [A.5.1] C2S_PRD ||
  if (sig == OMNI_WIDTH_CPI_CATCH) {                                                                                 // | || [A.5.1] C2S_K   ||
    return OMNI_WIDTH_AWAIT;                                                                                         // | || [A.5.1] C2S_AWT ||
  }                                                                                                                  // | || [A.5.1] C2S_EK  ||
  OMNI_THROW_IF(sig == OMNI_WIDTH_CPI_THROW, OMNI_WIDTH_ROLLBACK);                                                   // | || [A.5.1] C2S_RBK ||
  return OMNI_WIDTH_HALT;                                                                                          // ==| || [A.5.1] C2S_HLT ||
}                                                                                                                    // | || [A.5.1] END_C2S ||
/** @brief Project already-computed sec1/sec2/sec4 ground meet onto Macro CPI- clarity rail. */                      // | || [A.5.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_width_cpi_signal                                                          // | || [A.5.1] RET_MFG ||
omni_width_macro_from_ground(enum omnicode_width_status s_ground) OMNI_NOEXCEPT {                                    // | || [A.5.1] FN_MFG  ||
  const bool injected = (OMNI_WIDTH_CFG_INJECTED > 0);                                                               // | || [A.5.1] MFG_INJ ||
  if ((s_ground == OMNI_WIDTH_PROCEED) && injected) {                                                                // | || [A.5.1] MFG_IF  ||
    return OMNI_WIDTH_CPI_CATCH;                                                                                     // | || [A.5.1] MFG_CAT ||
  }                                                                                                                  // | || [A.5.1] MFG_EIF ||
  return omni_width_si_to_cpi(s_ground);                                                                           // ==| || [A.5.1] MFG_RET ||
}                                                                                                                    // | || [A.5.1] END_MFG ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/sec4 on CPI- rail; catches overrides. */                     // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_width_cpi_signal                                                          // | || [A.5.1] RET_MAC ||
omni_width_macro_clarity(void) OMNI_NOEXCEPT {                                                                       // | || [A.5.1] FN_MAC  ||
  const bool up_ok = ((uint32_t)OMNI_PRELUDE_DIALECT_SEALED != 0U)                                                   // | || [A.5.1] MAC_UP1 ||
      && ((uint32_t)OMNI_PRELUDE_ATTRS_SEALED != 0U) && ((uint32_t)OMNI_PRELUDE_TRIAD_SEALED != 0U)                  // | || [A.5.1] MAC_UP2 ||
      && omni_triad_is_ready();                                                                                      // | || [A.5.1] MAC_UP3 ||
  enum omnicode_width_status s24;                                                                                    // | || [A.5.1] MAC_24  ||
  enum omnicode_width_status s_ground;                                                                               // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_WIDTH_CPI_TRIP);                                                                    // | || [A.5.1] MAC_TRP ||
  s24 = omni_width_t4_meet(omni_width_sec2_never_fail(), omni_width_edge_probe());                                   // | || [A.5.1] MAC_C24 ||
  s_ground = omni_width_t4_meet(omni_width_sec1_always_pass(true), s24);                                             // | || [A.5.1] MAC_CGN ||
  return omni_width_macro_from_ground(s_ground);                                                                   // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 width proof sections via Twin-Rail T4 meet-lattice (1x sec2). */                            // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_width_status                                                              // | || [A.5.1] RET_VRD ||
omni_width_audit_verdict(const omnicode_width_cfg_t *cfg) OMNI_NOEXCEPT {                                            // | || [A.5.1] FN_VRD  ||
  const bool up_ok = ((uint32_t)OMNI_PRELUDE_DIALECT_SEALED != 0U)                                                   // | || [A.5.1] VRD_UP1 ||
      && ((uint32_t)OMNI_PRELUDE_ATTRS_SEALED != 0U) && ((uint32_t)OMNI_PRELUDE_TRIAD_SEALED != 0U)                  // | || [A.5.1] VRD_UP2 ||
      && omni_triad_is_ready();                                                                                      // | || [A.5.1] VRD_UP3 ||
  const enum omnicode_width_status s1 =                                                                              // | || [A.5.1] VRD_S1A ||
      OMNI_CATCH_OR(up_ok, omni_width_sec1_always_pass(true), OMNI_WIDTH_HALT);                                      // | || [A.5.1] VRD_S1B ||
  const enum omnicode_width_status s2 = omni_width_sec2_never_fail();                                                // | || [A.5.1] VRD_S2  ||
  const bool sa_ok = (omni_width_t4_meet(s1, s2) >= OMNI_WIDTH_AWAIT);                                               // | || [A.5.1] VRD_SA  ||
  const enum omnicode_width_status s3 = omni_width_triad_gate_core_(cfg, OMNI_WIDTH_SRC_DATA, sa_ok,                 // | || [A.5.1] VRD_S3A ||
      (omnicode_width_cfg_t *)OMNI_NULL, (omnicode_width_source_t *)OMNI_NULL);                                      // | || [A.5.1] VRD_S3B ||
  const enum omnicode_width_status s4 = omni_width_edge_probe();                                                     // | || [A.5.1] VRD_S4  ||
  const enum omnicode_width_status gnd = omni_width_t4_meet(s1, omni_width_t4_meet(s2, s4));                         // | || [A.5.1] VRD_GN  ||
  const enum omnicode_width_cpi_signal mc =                                                                          // | || [A.5.1] VRD_MC1 ||
      OMNI_CATCH_OR(up_ok, omni_width_macro_from_ground(gnd), OMNI_WIDTH_CPI_TRIP);                                  // | || [A.5.1] VRD_MC2 ||
  return OMNI_CATCH_OR(up_ok, omni_width_t4_meet(omni_width_cpi_to_si(mc), s3), OMNI_WIDTH_HALT);                  // ==| || [A.5.1] MEET_OK ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves 16/32/64-bit word math, 2:1 trit lanes, and 2..16B pointer bounds hold cleanly  : || [A.6] HUMAN     ||
// ||   :   and reject bad sizes without touching caller memory before Block 5 passes Leaf 3A's baton forward.          : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 3A [WIDTH] 4x4 state-machine bench pinning 9 static asserts,  : || [A.6] ENGINE    ||
// ||   :   1 compile-time OMNI_TRIPWIRE, active 4-Signal Quad gating, Macro CPI- clarity & DAR_MAP error pointers.     : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=prelude | subsystems=3 | archetype=c_header_abi                       : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=10 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & TWIN-RAIL GATE | AUDIT --> CLOSING | Leaf 3A Baton   | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Sandwich & Flight Card | [C.2] Safe-Stop | [C.3] Record | [C.4] Commit | [C.5]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 3A closing port (baton 0x0F -> trit_lift).   | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Width Ladder Execution & 20B Flight Card | Z=0 EXECUTION ]---------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes the 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x0F passes only after verified 2:1 bit/trit parity, 2..16B ptrs & Leaf 0..2 batons.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 meets Macro CPI- clarity (sec1/sec2/sec4) with Micro -SI (A.3) & Leaf 0..2 batons pre-resolve.| || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 3A Flight Card synthesizer returning resolved cfg/src (1x resolve). */                   // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_width_status omni_width_flight_card_resolved_(                            // | || [C.1.1] FN_FCR1 ||
    const omnicode_width_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FCR2 ||
    omnicode_width_source_t caller_src,                                                                              // | || [C.1.1] FN_FCS  ||
    omnicode_width_flight_card_t *OMNI_RESTRICT out_card,                                                            // | || [C.1.1] FN_FCR3 ||
    omnicode_width_cfg_t *OMNI_RESTRICT out_res,                                                                     // | || [C.1.1] FN_FCR4 ||
    omnicode_width_source_t *OMNI_RESTRICT out_src                                                                   // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_width_cfg_t res_cfg = OMNI_WIDTH_DEFAULT_CFG;                                                             // | || [C.1.1] RES_CF  ||
  omnicode_width_source_t res_src = OMNI_WIDTH_SRC_FALLBACK;                                                         // | || [C.1.1] RES_SR  ||
  const uint32_t dia_seal = (uint32_t)OMNI_PRELUDE_DIALECT_SEALED;                                                   // | || [C.1.1] DIA_SL  ||
  const uint32_t atr_seal = (uint32_t)OMNI_PRELUDE_ATTRS_SEALED;                                                     // | || [C.1.1] ATR_SL  ||
  const uint32_t trd_seal = (uint32_t)OMNI_PRELUDE_TRIAD_SEALED;                                                     // | || [C.1.1] TRD_SL  ||
  const bool up_ok = (dia_seal != 0U) && (atr_seal != 0U) && (trd_seal != 0U)                                        // | || [C.1.1] UP_OK1  ||
      && omni_triad_is_ready();                                                                                      // | || [C.1.1] UP_OK2  ||
  enum omnicode_width_status s1;                                                                                     // | || [C.1.1] VAR_S1  ||
  enum omnicode_width_status s2;                                                                                     // | || [C.1.1] VAR_S2  ||
  enum omnicode_width_status s3;                                                                                     // | || [C.1.1] VAR_S3  ||
  enum omnicode_width_status s4;                                                                                     // | || [C.1.1] VAR_S4  ||
  enum omnicode_width_cpi_signal macro_cpi;                                                                          // | || [C.1.1] VAR_MC  ||
  enum omnicode_width_status macro_st;                                                                               // | || [C.1.1] VAR_MS  ||
  enum omnicode_width_status final_st;                                                                               // | || [C.1.1] VAR_FN  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  s1 = omni_width_sec1_always_pass(true);                                                                            // | || [C.1.1] RUN_S1  ||
  s2 = omni_width_sec2_never_fail();                                                                                 // | || [C.1.1] RUN_S2  ||
  s3 = omni_width_triad_gate_core_(cfg, caller_src, s2 == OMNI_WIDTH_PROCEED, &res_cfg, &res_src);                   // | || [C.1.1] RUN_S3  ||
  s4 = omni_width_edge_probe();                                                                                      // | || [C.1.1] RUN_S4  ||
  macro_cpi = omni_width_macro_from_ground(                                                                          // | || [C.1.1] RUN_MC1 ||
      omni_width_t4_meet(s1, omni_width_t4_meet(s2, s4)));                                                           // | || [C.1.1] RUN_MC2 ||
  if (!up_ok) {                                                                                                      // | || [C.1.1] UP_CL1  ||
    s1 = OMNI_WIDTH_HALT;                                                                                            // | || [C.1.1] UP_CL2  ||
    macro_cpi = OMNI_WIDTH_CPI_TRIP;                                                                                 // | || [C.1.1] UP_CL3  ||
  }                                                                                                                  // | || [C.1.1] UP_CLE  ||
  macro_st = omni_width_cpi_to_si(macro_cpi);                                                                        // | || [C.1.1] C2S_MC  ||
  final_st = OMNI_CATCH_OR(up_ok, omni_width_t4_meet(macro_st, s3), OMNI_WIDTH_HALT);                                // | || [C.1.1] TWIN_MT ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_width_t4_meet(final_st, OMNI_WIDTH_ROLLBACK);                                                        // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_WIDTH_AWAIT)) {                                                                     // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_WIDTH_CUMULATIVE_MASK;                                                                // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_WIDTH_INTERFACE_REV;                                                      // | || [C.1.1] ST_REV  ||
  out_card->word_bits = res_cfg.word_bits;                                                                           // | || [C.1.1] ST_WB   ||
  out_card->ptr_bytes = res_cfg.ptr_bytes;                                                                           // | || [C.1.1] ST_PB   ||
  out_card->trit_lanes = omni_width_trit_lanes_for_bits(res_cfg.word_bits);                                          // | || [C.1.1] ST_TLN  ||
  out_card->cfg_injected = (uint8_t)OMNI_WIDTH_CFG_INJECTED;                                                         // | || [C.1.1] ST_INJ  ||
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
/** @brief Populate Leaf 3A 20B Flight Card preserving caller 2-bit provenance (0..3). */                            // | || [C.1.1] DOC_FF  ||
OMNI_NODISCARD static inline enum omnicode_width_status                                                              // | || [C.1.1] RET_FF  ||
omni_width_flight_card_from(                                                                                         // | || [C.1.1] FN_FF1  ||
    const omnicode_width_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FF2  ||
    omnicode_width_source_t caller_src,                                                                              // | || [C.1.1] FN_FF3  ||
    omnicode_width_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_FF4  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FF5  ||
  return omni_width_flight_card_resolved_(cfg, caller_src, out_card,                                                 // | || [C.1.1] FF_DL1  ||
      (omnicode_width_cfg_t *)OMNI_NULL, (omnicode_width_source_t *)OMNI_NULL);                                    // ==| || [C.1.1] FF_DL2  ||
}                                                                                                                    // | || [C.1.1] END_FF  ||
/** @brief Populate Leaf 3A 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0x07 batons. */                  // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_width_status                                                              // | || [C.1.1] RET_FC  ||
omni_width_flight_card(                                                                                              // | || [C.1.1] FN_FC1  ||
    const omnicode_width_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FC2  ||
    omnicode_width_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_width_flight_card_from(cfg, OMNI_WIDTH_SRC_DATA, out_card);                                          // ==| || [C.1.1] FC_DL2  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect closing gate preserving honest caller 2-bit provenance (0..3). */                         // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_width_status                                                              // | || [C.1.1] RET_EF  ||
omni_width_execute_from(                                                                                             // | || [C.1.1] FN_EF1  ||
    const omnicode_width_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_EF2  ||
    omnicode_width_source_t caller_src,                                                                              // | || [C.1.1] FN_EF3  ||
    omnicode_width_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [C.1.1] FN_EF4  ||
    omnicode_width_source_t *OMNI_RESTRICT out_src,                                                                  // | || [C.1.1] FN_EF5  ||
    omnicode_width_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_EF6  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EF7  ||
  omnicode_width_flight_card_t card;                                                                                 // | || [C.1.1] EX_CRD  ||
  omnicode_width_cfg_t res_cfg = OMNI_WIDTH_DEFAULT_CFG;                                                             // | || [C.1.1] EX_RCF  ||
  omnicode_width_source_t res_src = OMNI_WIDTH_SRC_FALLBACK;                                                         // | || [C.1.1] EX_RSR  ||
  const enum omnicode_width_status card_st =                                                                         // | || [C.1.1] EX_BL1  ||
      omni_width_flight_card_resolved_(cfg, caller_src, &card, &res_cfg, &res_src);                                  // | || [C.1.1] EX_BL2  ||
  enum omnicode_width_status final_st;                                                                               // | || [C.1.1] EX_FST  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_WIDTH_HALT);                                                // | || [C.1.1] EX_WHL  ||
    final_st = omni_width_t4_meet(card_st, OMNI_WIDTH_ROLLBACK);                                                     // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_WIDTH_HALT, OMNI_WIDTH_ROLLBACK);                           // | || [C.1.1] EX_NMC  ||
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
OMNI_NODISCARD static inline enum omnicode_width_status                                                              // | || [C.1.1] RET_EX  ||
omni_width_execute(                                                                                                  // | || [C.1.1] FN_EX1  ||
    const omnicode_width_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_EX2  ||
    omnicode_width_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [C.1.1] FN_EX3  ||
    omnicode_width_source_t *OMNI_RESTRICT out_src,                                                                  // | || [C.1.1] FN_EX4  ||
    omnicode_width_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_width_execute_from(cfg, OMNI_WIDTH_SRC_DATA, out_cfg, out_src, out_card);                            // ==| || [C.1.1] EX_DLG  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 3A Flight Card commits baton 0x0F cleanly. */                   // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_width_is_ready(void) OMNI_NOEXCEPT {                                          // | || [C.1.1] FN_RDY  ||
  const omnicode_width_cfg_t act_cfg = OMNI_WIDTH_DEFAULT_CFG;                                                       // | || [C.1.1] RDY_CF  ||
  omnicode_width_flight_card_t card;                                                                                 // | || [C.1.1] RDY_CD  ||
  const enum omnicode_width_status st = omni_width_flight_card(&act_cfg, &card);                                     // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_WIDTH_AWAIT) && (card.trit_lanes == (uint8_t)OMNI_HOST_TRIT_LANES)                              // | || [C.1.1] RDY_OK1 ||
      && (card.commit_ok != 0U) && (card.baton_mask == (uint8_t)OMNI_WIDTH_CUMULATIVE_MASK);                       // ==| || [C.1.1] RDY_OK2 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 3A ABI) ]-------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> native host rung, 2:1 parity & 0x07 clear; baton 0x0F) | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback/16-32b step-down or -D; rest 0x0F)     | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> stale rev, 12b/6B non-rung/null; baton 0)  | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> 0/0xFFFF poison, 2:1 fracture or 0x07 baton breach )       | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 3A seal macros, and closes extern "C".  | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives downstream floors and ASM TUs verifiable header identity and clean C++ linkage closure.       | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[trit_lift.h, prelude.h, chassis/target.h]           | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 0 Leaf 3A identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_PRELUDE_WIDTH_HEADER_ID "omnicode.track0.bedrock.prelude.width.h"                                       // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 0 Leaf 3A Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_PRELUDE_WIDTH_SEALED OMNI_U_CONST(1)                                                                  // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x0F strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving 16..64-bit words, 2:1 trit lanes & 2..16B pointers : || [C.5] HUMAN     ||
// ||   :   hold cleanly before handing cumulative baton 0x0F forward to trit_lift.h, prelude.h, and chassis/target.h.  : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating (Closing -> Audit -> Body) across   : || [C.5] ENGINE    ||
// ||   :   0x07 Leaf 0..2 readiness, exporting HEADER_ID/SEALED and closing extern "C" cleanly at floor exit.          : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; native rung, 2:1 trits & 0x07 clear, baton 0x0F passed.      : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback, 16/32b step-down or -D rests safely.  : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; stale rev, non-rung 12b/6B or null sink refused.      : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; 0/0xFFFF poison, 2:1 fracture or 0x07 baton breach locked.       : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Galatians 1:19 (open:WEB) [C119.168[+--+-]]                                              : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_PRELUDE_WIDTH_H */
