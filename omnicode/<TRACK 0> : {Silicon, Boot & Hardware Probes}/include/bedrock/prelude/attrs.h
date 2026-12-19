// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 0 Compiler Attributes    | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, stratum, ABI seams & invariants.         | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect attribute ABI summary.  | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/prelude/attrs.h                    | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.prelude.attrs.h                                                          | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 0 Prelude Leaf 1 (Compiler Attributes & Alignment)                       | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | polyglot_attribute_abstraction                                                  | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-27                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-16                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation                                                   | || [M.4] SYSTEM    ||
// || | @role          Alignment, Packed/Section/Weak/Used, Unreachable, Offsetof/Container, EFIAPI & Branch Hints      | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 0 Leaf 1 Compiler Attributes)                           | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | c99..c23 + c++11..23 | asm_safe                     | || [M.5] PROFILE   ||
// || | @scale         O(1) compile-time attribute lowering & zero-heap 8B/20B alignment/capability cards               | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       STANDARD_OS_BEDROCK                                                                              | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | compiler_attribute_abstraction | alignment_primitives                            | || [EXT] FORMAT    ||
// || | @width_ladder  C99 __extension__ -> C11 _Alignas/_Noreturn -> C23/C++23 [[...]] attribute portability           | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1B/C99 Strict | IDEAL=16B/C23+C++23 | MAX=64B..128B Stack Wall              | || [EXT] ENVELOPE  ||
// || | @tags          domain:prelude subsystem:compiler_attrs subsystems:3 class:c_header floor:0 leaf:1               | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: bedrock/prelude/dialect.h | out: triad.h, prelude.h, chassis/cells.h                         | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Zero __ASSEMBLER__ C tokens; every attribute lowers cleanly under -Werror -Wpedantic.         | || [M.6] INVAR 2   ||
// || |                3. Leaves OMNI_CACHELINE_ALIGNED (64B) hardware slab discovery on Floor 1 chassis/cells.h.       | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezekiel 40:10                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And the little chambers of the gate eastward were three on this side, and three on that side; they three   : || [Z:-1] ANCHOR   ||
// ||   :    were of one measure: and the posts had one measure on this side and on that side." [C88.103]               : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Zechariah 2:2                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "Then I asked, \"Where are you going?\" He said to me, \"To measure Jerusalem, to see what is its breadth   : || [Z:-1] LIGHT    ||
// ||   :    and what is its length.\""                                                                                 : || [Z:-1] LIGHT+   ||
// ||   :   Coordinates: [C88.103[0-+00]] (Ezekiel 40:10) | [C94.59[-+-0+]] (Zechariah 2:2)                             : || [Z:-1] COORDS   ||
// ||   : @principle     Every compiler target conforms to one consistent alignment, safety, and branch measure         : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:d788e1e6259479ea5edb0318:2fc583b4d82003897f487f084ed568b6d3384472529ea8d8      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Translates compiler keywords for memory alignment, unused parameters, and fast       : || [M.8] HUMAN     ||
// ||   :     execution paths into uniform labels that build without warnings on any toolchain.                         : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Centralizes OMNI_NODISCARD, OMNI_MAYBE_UNUSED, OMNI_FALLTHROUGH,      : || [M.8] ENGINE    ||
// ||   :     OMNI_ALIGNOF/ALIGNAS, OMNI_RESTRICT, OMNI_ABI_CALL, OMNI_LIKELY/UNLIKELY, FORCE_INLINE, COLD & NORETURN.  : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, attribute ABI bounds, W^X/zero-heap safety & V2 witness locked; yielding Static Hemisphere X to B2. : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Attr Axioms, Cap Latches & POD  | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 0 Attributes Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..C++23 + ASM Floor 0 Leaf 1 manifold.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Leaf 0 Baton & Extern-C Gate : Includes bedrock/prelude/dialect.h & opens C++ extern "C" under !ASM. | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, pow2 align walls (1..128B), baton 0x02/0x03 & enum mirrors.    | || [O.0] ITEM_3    ||
// || | - [O.4]    Corridor, Cap Latches & POD  : Config seam, pow2 clamps, feature latches, Twin-Rail T4 & 8B/20B POD. | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience attribute model + verified class=c_header posture.      | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Leaf 1 once-guard matched at EOF in Block 5.             | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents macro re-entry loops across staged prelude.h loads while giving clangd a clean doc root.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_PRELUDE_ATTRS_H cleanly outside !__ASSEMBLER__ for ASM parity.        | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 0 Leaf 1 C99..C23, C++11..23 & ASM attribute intake manifold. */                      // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_PRELUDE_ATTRS_H                                                                      // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_PRELUDE_ATTRS_H                                                                    // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0 Leaf 0 Dependency & Polyglot Extern-C Baton | Z=0 FIREWALL ]-----------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls Floor 0 Leaf 0 dialect.h latches and opens C++ extern "C" linkage inside !__ASSEMBLER__.      | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward Floor 0 DAG (attrs -> dialect) while keeping ASM TUs free of C tokens.     | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes dialect.h before !__ASSEMBLER__ so ASM inherits Rev 5 & OMNI_U_CONST cleanly.              | || [O.2] DOC_HOW   ||
#include "bedrock/prelude/dialect.h"                                                                                 // | || [O.2] DIALECT   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, Pow2 Alignment Walls & Leaf 1 Baton Axioms | Z=0 AXIOMS ]------------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks immutable Rev 5 ABI pins, power-of-two alignment walls (1..128B), baton bits & enum mirrors.  | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Hard alignment walls & fault sentinels live solely in Block 2 so Blocks 3..5 carry zero magic ints. | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe axioms + pow2 predicate; O.3.2 mirrors axioms as hoverable enums + sentinels.   | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable ABI Revision, Pow2 Alignment Walls & Leaf 1 Baton Pins ]------------------------ | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 0 Leaf 1 compiler attributes ABI revision pin (Rev 5). */                                 // | || [O.3.1] DOC_ARV ||
#define OMNI_ATTRS_INTERFACE_REV OMNI_U_CONST(5)                                                                   // ==| || [PIN] A_REV=5   ||
#ifndef OMNI_PRELUDE_ATTRS_REV                                                                                       // | || [O.3.1] PRV_IF  ||
/** @brief Backward-compatible Floor 0 attrs revision alias clamped strictly to Rev 5. */                            // | || [O.3.1] DOC_PRV ||
#define OMNI_PRELUDE_ATTRS_REV OMNI_PRELUDE_INTERFACE_REV                                                          // ==| || [PIN] ATTR_REV  ||
#endif /* OMNI_PRELUDE_ATTRS_REV */                                                                                  // | || [O.3.1] PRV_END ||
#if (OMNI_PRELUDE_ATTRS_REV != OMNI_ATTRS_INTERFACE_REV)                                                             // | || [O.3.1] CHK_REV ||
#error "O.3 OMNI_PRELUDE_ATTRS_REV diverged from Rev 5 attrs pin"                                                    // | || [O.3.1] ERR_REV ||
#endif                                                                                                               // | || [O.3.1] END_CHK ||
/** @brief Unoverrideable scalar byte alignment floor (1 byte). */                                                   // | || [O.3.1] DOC_AMN ||
#define OMNI_ATTRS_ALIGN_ABS_MIN OMNI_U_CONST(1)                                                                     // | || [PIN] ALN_MIN=1 ||
/** @brief Canonical survival SIMD / stack alignment audit slot boundary (16 bytes). */                              // | || [O.3.1] DOC_SLT ||
#define OMNI_ATTRS_ALIGN_STACK_SLOT OMNI_U_CONST(16)                                                                 // | || [PIN] SLOT=16B  ||
/** @brief Unoverrideable zero-heap portable stack/page alignment ceiling wall (4096 bytes). */                      // | || [O.3.1] DOC_AMX ||
#define OMNI_ATTRS_ALIGN_ABS_MAX OMNI_U_CONST(4096)                                                                  // | || [PIN] ALN_MAX   ||
/** @brief Compile-time predicate matching valid power-of-two alignments in [1..4096] bytes. */                      // | || [O.3.1] DOC_PW2 ||
#define OMNI_ATTRS_IS_POW2_ALIGN(n) (((n) >= 1) && (((n) & ((n) - 1)) == 0) && ((n) <= 4096))                        // | || [PIN] POW2_PRED ||
/** @brief Full 4-lane compiler attribute capability bitmask ceiling (0x0F = 15). */                                 // | || [O.3.1] DOC_CAP ||
#define OMNI_ATTRS_CAP_MASK_ALL OMNI_U_CONST(15)                                                                     // | || [PIN] CAP_0X0F  ||
/** @brief Exact stack-only byte footprint of omnicode_attrs_cfg_t (8 bytes, 0 padding). */                          // | || [O.3.1] DOC_CFB ||
#define OMNI_ATTRS_CFG_BYTES OMNI_U_CONST(8)                                                                         // | || [PIN] CFG_8B    ||
/** @brief Exact stack-only byte footprint of omnicode_attrs_flight_card_t (20 bytes, 0 pad). */                     // | || [O.3.1] DOC_FCB ||
#define OMNI_ATTRS_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                                // | || [PIN] FC_20B    ||
/** @brief Canonical Floor 0 Leaf 1 baton bit (0x02 = OMNI_PRELUDE_BIT_ATTRS). */                                    // | || [O.3.1] DOC_BTN ||
#define OMNI_ATTRS_BATON_BIT OMNI_U_CONST(2)                                                                         // | || [PIN] BATON_02  ||
/** @brief Cumulative Floor 0 relay mask through Leaf 1 (0x03 = DIALECT | ATTRS). */                                 // | || [O.3.1] DOC_CUM ||
#define OMNI_ATTRS_CUMULATIVE_MASK OMNI_U_CONST(3)                                                                   // | || [PIN] MASK_0X03 ||
// || | ---[ O.3.2: Hoverable Attribute Axiom Enum Mirrors & Fault-Probe Sentinels ]----------------------------------- | || [O.3.2] AX_MIR  ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Typed compile-time mirror of O.3.1 alignment walls, sizes & batons for clangd hovers. */                  // | || [O.3.2] DOC_AXE ||
enum omnicode_prelude_attrs_axioms {                                                                                 // | || [O.3.2] AX_ENUM ||
  OMNI_ATTRS_AXIOM_REV = 5,            /**< Immutable Rev 5 ABI pin (OMNI_ATTRS_INTERFACE_REV). */                   // | || [O.3.2] AX_REV  ||
  OMNI_ATTRS_AXIOM_ALIGN_MIN = 1,      /**< Scalar alignment floor (OMNI_ATTRS_ALIGN_ABS_MIN). */                    // | || [O.3.2] AX_AMIN ||
  OMNI_ATTRS_AXIOM_ALIGN_SLOT = 16,    /**< Stack/SIMD audit slot (OMNI_ATTRS_ALIGN_STACK_SLOT). */                  // | || [O.3.2] AX_ASLT ||
  OMNI_ATTRS_AXIOM_ALIGN_MAX = 4096,    /**< Default page-ready alignment ceiling (4096B). */                        // | || [O.3.2] AX_AMAX ||
  OMNI_ATTRS_AXIOM_ALIGN_ABS_MAX = 4096, /**< Portable alignment wall (4096B = 4KiB page). */                        // | || [O.3.2] AX_AABS ||
  OMNI_ATTRS_AXIOM_CAP_ALL = 15,       /**< Full 4-lane capability mask ceiling (0x0F). */                           // | || [O.3.2] AX_CAP  ||
  OMNI_ATTRS_AXIOM_CFG_BYTES = 8,      /**< Stack-only attrs cfg POD byte size (8B, 0 pad). */                       // | || [O.3.2] AX_CFG8 ||
  OMNI_ATTRS_AXIOM_FC_BYTES = 20,      /**< Stack-only attrs Flight Card byte size (20B, 0 pad). */                  // | || [O.3.2] AX_FC20 ||
  OMNI_ATTRS_AXIOM_BATON_BIT = 2,      /**< Leaf 1 DAG baton bit (0x02 = OMNI_PRELUDE_BIT_ATTRS). */                 // | || [O.3.2] AX_BTN2 ||
  OMNI_ATTRS_AXIOM_CUM_MASK = 3        /**< Cumulative Floor 0 baton mask through Leaf 1 (0x03). */                  // | || [O.3.2] AX_CUM3 ||
};                                                                                                                   // | || [O.3.2] AX_END  ||
/** @brief 16-bit void/poison alignment sentinel (0xFFFF = paired 0xFF TRIT_NULL_SENTINEL). */                       // | || [O.3.2] DOC_V16 ||
#define OMNI_ATTRS_VOID_ALIGN16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                     // | || [PIN] VOID16    ||
/** @brief 32-bit void/poison ABI revision tag sentinel (0xFFFFFFFF). */                                             // | || [O.3.2] DOC_V32 ||
#define OMNI_ATTRS_VOID_REV32 ((uint32_t)OMNI_U_CONST(0xFFFFFFFF))                                                   // | || [PIN] VOID32    ||
/** @brief Canonical stale ABI revision probe constant (Rev 4 != Rev 5) for fault tests. */                          // | || [O.3.2] DOC_RV4 ||
#define OMNI_ATTRS_STALE_REV4 ((uint32_t)OMNI_U_CONST(4))                                                            // | || [PIN] STALE_RV4 ||
/** @brief Canonical non-power-of-two alignment probe constant (12B) for bounds fault tests. */                      // | || [O.3.2] DOC_B12 ||
#define OMNI_ATTRS_BAD_ALIGN12 ((uint16_t)OMNI_U_CONST(12))                                                          // | || [PIN] BAD_ALN12 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Pow2 Corridor, Capability Latches & 8B/20B POD Ontology | Z=0 FALLBACK ]------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes config, clamps pow2 alignment rungs, normalizes compiler latches & defines 8B/20B PODs.      | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Fixes C++11/14 [[nodiscard]] gating, centralizes __has_* probes & makes Leaf 1 a T4 state machine.  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps MIN/IDEAL/MAX pow2; O.4.3 emits cap mask, Twin-Rail T4 & PODs.    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Alignment Override Latch) ]--------------------------- | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_ATTRS_HAS_GEN_CONFIG 1                                                                                  // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_ATTRS_HAS_GEN_CONFIG                                                                                    // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_ATTRS_HAS_GEN_CONFIG 0                                                                                  // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 0 Leaf 1 O.4.1 intake seam. */                              // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_ATTRS_HAS_GEN_CONFIG                                                        // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if (OMNI_ATTRS_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                             // | || [O.4.1] CHK_IN0 ||
/** @brief Compile-time provenance: 1 when generated config header override applied. */                              // | || [O.4.1] DOC_IN0 ||
#define OMNI_ATTRS_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON0 ||
#elif defined(OMNI_ATTRS_MIN_ALIGN)                                                                                  // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated config or -D MIN_ALIGN override applied. */                     // | || [O.4.1] DOC_IN1 ||
#define OMNI_ATTRS_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_ATTRS_IDEAL_ALIGN) || defined(OMNI_ATTRS_MAX_ALIGN)                                               // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D IDEAL_ALIGN or MAX_ALIGN override applied. */                          // | || [O.4.1] DOC_IN2 ||
#define OMNI_ATTRS_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON2 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 alignment fallback rungs apply. */                     // | || [O.4.1] DOC_IN0 ||
#define OMNI_ATTRS_CFG_INJECTED 0                                                                                    // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Power-of-Two Alignment Rungs (MIN / IDEAL / MAX) & O.3 Axiom Clamps ]------------------ | || [O.4.2] RUNGS   ||
#ifndef OMNI_ATTRS_MIN_ALIGN                                                                                         // | || [O.4.2] IF_MIN  ||
/** @brief Quarantined minimum byte alignment fallback (default 1B scalar floor). */                                 // | || [O.4.2] DOC_MIN ||
#define OMNI_ATTRS_MIN_ALIGN OMNI_U_CONST(1)                                                                         // | || [PIN] MIN_ALN   ||
#endif /* OMNI_ATTRS_MIN_ALIGN */                                                                                    // | || [O.4.2] END_MIN ||
#ifndef OMNI_ATTRS_IDEAL_ALIGN                                                                                       // | || [O.4.2] IF_IDL  ||
/** @brief Quarantined ideal stack/SIMD alignment fallback (default 16B; overridable via -D). */                     // | || [O.4.2] DOC_IDL ||
#define OMNI_ATTRS_IDEAL_ALIGN OMNI_U_CONST(16)                                                                      // | || [DFLT] IDEAL16  ||
#endif /* OMNI_ATTRS_IDEAL_ALIGN */                                                                                  // | || [O.4.2] END_IDL ||
#ifndef OMNI_ATTRS_MAX_ALIGN                                                                                         // | || [O.4.2] IF_MAX  ||
/** @brief Quarantined upper alignment fallback (default 4096B; clamped by O.3 4096B page wall). */                  // | || [O.4.2] DOC_MAX ||
#define OMNI_ATTRS_MAX_ALIGN OMNI_U_CONST(4096)                                                                      // | || [PIN] MAX_ALN   ||
#endif /* OMNI_ATTRS_MAX_ALIGN */                                                                                    // | || [O.4.2] END_MAX ||
#if !OMNI_ATTRS_IS_POW2_ALIGN(OMNI_ATTRS_MIN_ALIGN)                                                                  // | || [O.4.2] CLM_MN  ||
#error "O.4 OMNI_ATTRS_MIN_ALIGN must be a power of two within [1..4096]"                                            // | || [O.4.2] ERR_MN  ||
#endif                                                                                                               // | || [O.4.2] END_CMN ||
#if !OMNI_ATTRS_IS_POW2_ALIGN(OMNI_ATTRS_IDEAL_ALIGN)                                                                // | || [O.4.2] CLM_ID  ||
#error "O.4 OMNI_ATTRS_IDEAL_ALIGN must be a power of two within [1..4096]"                                          // | || [O.4.2] ERR_ID  ||
#endif                                                                                                               // | || [O.4.2] END_CID ||
#if !OMNI_ATTRS_IS_POW2_ALIGN(OMNI_ATTRS_MAX_ALIGN)                                                                  // | || [O.4.2] CLM_MX  ||
#error "O.4 OMNI_ATTRS_MAX_ALIGN must be a power of two within [1..4096]"                                            // | || [O.4.2] ERR_MX  ||
#endif                                                                                                               // | || [O.4.2] END_CMX ||
#if (OMNI_ATTRS_MIN_ALIGN > OMNI_ATTRS_IDEAL_ALIGN)                                                                  // | || [O.4.2] CLM_LO  ||
#error "O.4 ordering violated: MIN_ALIGN must be <= IDEAL_ALIGN"                                                     // | || [O.4.2] ERR_LO  ||
#endif                                                                                                               // | || [O.4.2] END_CLO ||
#if (OMNI_ATTRS_IDEAL_ALIGN > OMNI_ATTRS_MAX_ALIGN)                                                                  // | || [O.4.2] CLM_HI  ||
#error "O.4 ordering violated: IDEAL_ALIGN must be <= MAX_ALIGN"                                                     // | || [O.4.2] ERR_HI  ||
#endif                                                                                                               // | || [O.4.2] END_CHI ||
// || | ---[ O.4.3: Compiler Capability Latches, Provenance, Twin-Rail T4 & 8B/20B POD Ontology ]---------------------- | || [O.4.3] ONTOLOGY||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
#if (OMNI_CXX_STD_TIER >= 17) || (OMNI_LANG_C23 > 0)                                                                 // | || [O.4.3] IF_A17  ||
/** @brief Capability latch: 1 when ISO [[nodiscard]]/[[maybe_unused]]/[[fallthrough]] apply. */                     // | || [O.4.3] DOC_A1  ||
#define OMNI_ATTRS_HAS_STD_ATTR17 1                                                                                  // | || [O.4.3] A17_ON  ||
#else                                                                                                                // | || [O.4.3] EL_A17  ||
/** @brief Capability latch: 0 on pre-C++17 / pre-C23 toolchains using GNU or empty fallbacks. */                    // | || [O.4.3] DOC_A0  ||
#define OMNI_ATTRS_HAS_STD_ATTR17 0                                                                                  // | || [O.4.3] A17_OFF ||
#endif                                                                                                               // | || [O.4.3] END_A17 ||
#if (OMNI_CXX_STD_TIER >= 14) || (OMNI_LANG_C23 > 0)                                                                 // | || [O.4.3] IF_DEP  ||
/** @brief Capability latch: 1 when standard [[deprecated(msg)]] is supported (C++14+/C23). */                       // | || [O.4.3] DOC_D1  ||
#define OMNI_ATTRS_HAS_STD_DEPRECATED 1                                                                              // | || [O.4.3] DEP_ON  ||
#else                                                                                                                // | || [O.4.3] EL_DEP  ||
/** @brief Capability latch: 0 on pre-C++14 / pre-C23 toolchains using GNU or empty fallbacks. */                    // | || [O.4.3] DOC_D0  ||
#define OMNI_ATTRS_HAS_STD_DEPRECATED 0                                                                              // | || [O.4.3] DEP_OFF ||
#endif                                                                                                               // | || [O.4.3] END_DEP ||
#if (OMNI_LANG_CPP > 0) || (OMNI_LANG_C11 > 0)                                                                       // | || [O.4.3] IF_ALN  ||
/** @brief Capability latch: 1 when ISO alignof/alignas or _Alignof/_Alignas are present. */                         // | || [O.4.3] DOC_L1  ||
#define OMNI_ATTRS_HAS_STD_ALIGN 1                                                                                   // | || [O.4.3] ALN_ON  ||
#else                                                                                                                // | || [O.4.3] EL_ALN  ||
/** @brief Capability latch: 0 on C99 survival floor falling back to GNU aligned or sizeof. */                       // | || [O.4.3] DOC_L0  ||
#define OMNI_ATTRS_HAS_STD_ALIGN 0                                                                                   // | || [O.4.3] ALN_OFF ||
#endif                                                                                                               // | || [O.4.3] END_ALN ||
#ifdef __has_builtin                                                                                                 // | || [O.4.3] HB_IF   ||
#if __has_builtin(__builtin_expect)                                                                                  // | || [O.4.3] HB_EXP  ||
/** @brief Capability latch: 1 verified via __has_builtin(__builtin_expect). */                                      // | || [O.4.3] DOC_B1  ||
#define OMNI_ATTRS_HAS_BUILTIN_EXPECT 1                                                                              // | || [O.4.3] EXP_HB  ||
#endif                                                                                                               // | || [O.4.3] HB_E2   ||
#endif                                                                                                               // | || [O.4.3] HB_END  ||
#ifndef OMNI_ATTRS_HAS_BUILTIN_EXPECT                                                                                // | || [O.4.3] EXP_NF  ||
#if (OMNI_COMPILER_GNU_LIKE > 0)                                                                                     // | || [O.4.3] EXP_GN  ||
/** @brief Capability latch: 1 inferred from GNU-like GCC/Clang toolchain support. */                                // | || [O.4.3] DOC_B2  ||
#define OMNI_ATTRS_HAS_BUILTIN_EXPECT 1                                                                              // | || [O.4.3] EXP_ON  ||
#else                                                                                                                // | || [O.4.3] EXP_EL  ||
/** @brief Capability latch: 0 when compiler lacks __builtin_expect branch hints. */                                 // | || [O.4.3] DOC_B0  ||
#define OMNI_ATTRS_HAS_BUILTIN_EXPECT 0                                                                              // | || [O.4.3] EXP_OFF ||
#endif                                                                                                               // | || [O.4.3] EXP_E2  ||
#endif /* OMNI_ATTRS_HAS_BUILTIN_EXPECT */                                                                           // | || [O.4.3] EXP_END ||
#ifdef __has_attribute                                                                                               // | || [O.4.3] HA_IF   ||
#if __has_attribute(fallthrough)                                                                                     // | || [O.4.3] HA_FT   ||
/** @brief Capability latch: 1 verified via __has_attribute(fallthrough). */                                         // | || [O.4.3] DOC_F1  ||
#define OMNI_ATTRS_HAS_GNU_FALLTHROUGH 1                                                                             // | || [O.4.3] FT_HA   ||
#endif                                                                                                               // | || [O.4.3] HA_E2   ||
#endif                                                                                                               // | || [O.4.3] HA_END  ||
#ifndef OMNI_ATTRS_HAS_GNU_FALLTHROUGH                                                                               // | || [O.4.3] FT_NF   ||
#if (defined(__GNUC__) && (__GNUC__ >= 7)) || defined(__clang__)                                                     // | || [O.4.3] FT_GN   ||
/** @brief Capability latch: 1 inferred from GCC 7+ or Clang fallthrough attribute support. */                       // | || [O.4.3] DOC_F2  ||
#define OMNI_ATTRS_HAS_GNU_FALLTHROUGH 1                                                                             // | || [O.4.3] FT_ON   ||
#else                                                                                                                // | || [O.4.3] FT_EL   ||
/** @brief Capability latch: 0 when compiler lacks GNU fallthrough attribute extension. */                           // | || [O.4.3] DOC_F0  ||
#define OMNI_ATTRS_HAS_GNU_FALLTHROUGH 0                                                                             // | || [O.4.3] FT_OFF  ||
#endif                                                                                                               // | || [O.4.3] FT_E2   ||
#endif /* OMNI_ATTRS_HAS_GNU_FALLTHROUGH */                                                                          // | || [O.4.3] FT_END  ||
#if defined(_MSC_VER) && !defined(__clang__)                                                                         // | || [O.4.3] MS_IF   ||
/** @brief Compiler latch: 1 under native Microsoft Visual C++ (excluding clang-cl). */                              // | || [O.4.3] DOC_MS1 ||
#define OMNI_ATTRS_COMPILER_MSVC 1                                                                                   // | || [O.4.3] MSVC_1  ||
#else                                                                                                                // | || [O.4.3] MS_EL   ||
/** @brief Compiler latch: 0 under non-MSVC C/C++ toolchains. */                                                     // | || [O.4.3] DOC_MS0 ||
#define OMNI_ATTRS_COMPILER_MSVC 0                                                                                   // | || [O.4.3] MSVC_0  ||
#endif                                                                                                               // | || [O.4.3] MS_END  ||
#if (OMNI_COMPILER_GNU_LIKE > 0)                                                                                     // | || [O.4.3] SEC_IF  ||
/** @brief Capability latch: 1 when linker section placement attribute is supported. */                              // | || [O.4.3] DOC_SC1 ||
#define OMNI_ATTRS_HAS_SECTION_ATTR 1                                                                                // | || [O.4.3] SEC_1   ||
#else                                                                                                                // | || [O.4.3] SEC_EL  ||
/** @brief Capability latch: 0 when compiler lacks linker section placement attribute. */                            // | || [O.4.3] DOC_SC0 ||
#define OMNI_ATTRS_HAS_SECTION_ATTR 0                                                                                // | || [O.4.3] SEC_0   ||
#endif                                                                                                               // | || [O.4.3] SEC_END ||
/** @brief Public alias of OMNI_ATTRS_HAS_SECTION_ATTR for linker-section callers. */                                // | || [O.4.3] DOC_HSA ||
#define OMNI_HAS_SECTION_ATTR OMNI_ATTRS_HAS_SECTION_ATTR                                                            // | || [O.4.3] HSA_AL  ||
#ifdef __has_builtin                                                                                                 // | || [O.4.3] HBU_IF  ||
#if __has_builtin(__builtin_unreachable)                                                                             // | || [O.4.3] HBU_UN  ||
/** @brief Capability latch: 1 verified via __has_builtin(__builtin_unreachable). */                                 // | || [O.4.3] DOC_U1  ||
#define OMNI_ATTRS_HAS_BUILTIN_UNREACHABLE 1                                                                         // | || [O.4.3] UNR_HB  ||
#endif                                                                                                               // | || [O.4.3] HBU_E2  ||
#if __has_builtin(__builtin_offsetof)                                                                                // | || [O.4.3] HBO_OF  ||
/** @brief Capability latch: 1 verified via __has_builtin(__builtin_offsetof). */                                    // | || [O.4.3] DOC_O1  ||
#define OMNI_ATTRS_HAS_BUILTIN_OFFSETOF 1                                                                            // | || [O.4.3] OFF_HB  ||
#endif                                                                                                               // | || [O.4.3] HBO_E2  ||
#endif                                                                                                               // | || [O.4.3] HBU_END ||
#ifndef OMNI_ATTRS_HAS_BUILTIN_UNREACHABLE                                                                           // | || [O.4.3] UNR_NF  ||
#if (OMNI_COMPILER_GNU_LIKE > 0)                                                                                     // | || [O.4.3] UNR_GN  ||
/** @brief Capability latch: 1 inferred from GNU/Clang __builtin_unreachable support. */                             // | || [O.4.3] DOC_U2  ||
#define OMNI_ATTRS_HAS_BUILTIN_UNREACHABLE 1                                                                         // | || [O.4.3] UNR_ON  ||
#else                                                                                                                // | || [O.4.3] UNR_EL  ||
/** @brief Capability latch: 0 when compiler lacks __builtin_unreachable intrinsic. */                               // | || [O.4.3] DOC_U0  ||
#define OMNI_ATTRS_HAS_BUILTIN_UNREACHABLE 0                                                                         // | || [O.4.3] UNR_OFF ||
#endif                                                                                                               // | || [O.4.3] UNR_E2  ||
#endif /* OMNI_ATTRS_HAS_BUILTIN_UNREACHABLE */                                                                      // | || [O.4.3] UNR_END ||
#ifndef OMNI_ATTRS_HAS_BUILTIN_OFFSETOF                                                                              // | || [O.4.3] OFF_NF  ||
#if (OMNI_COMPILER_GNU_LIKE > 0)                                                                                     // | || [O.4.3] OFF_GN  ||
/** @brief Capability latch: 1 inferred from GNU/Clang __builtin_offsetof support. */                                // | || [O.4.3] DOC_O2  ||
#define OMNI_ATTRS_HAS_BUILTIN_OFFSETOF 1                                                                            // | || [O.4.3] OFF_ON  ||
#else                                                                                                                // | || [O.4.3] OFF_EL  ||
/** @brief Capability latch: 0 when falling back to freestanding <stddef.h> offsetof. */                             // | || [O.4.3] DOC_O0  ||
#define OMNI_ATTRS_HAS_BUILTIN_OFFSETOF 0                                                                            // | || [O.4.3] OFF_OFF ||
#endif                                                                                                               // | || [O.4.3] OFF_E2  ||
#endif /* OMNI_ATTRS_HAS_BUILTIN_OFFSETOF */                                                                         // | || [O.4.3] OFF_END ||
#if (OMNI_COMPILER_GNU_LIKE > 0) && defined(__x86_64__) && !defined(_WIN32) && !defined(__CYGWIN__)                  // | || [O.4.3] MSA_IF  ||
/** @brief Target latch: 1 on non-Windows x86_64 GCC/Clang needing explicit ms_abi for UEFI. */                      // | || [O.4.3] DOC_MA1 ||
#define OMNI_ATTRS_HAS_MS_ABI_ATTR 1                                                                                 // | || [O.4.3] MSA_ON  ||
#else                                                                                                                // | || [O.4.3] MSA_EL  ||
/** @brief Target latch: 0 when host ABI is already Win64 or non-x86_64 (ARM64/RV64/32-bit). */                      // | || [O.4.3] DOC_MA0 ||
#define OMNI_ATTRS_HAS_MS_ABI_ATTR 0                                                                                 // | || [O.4.3] MSA_OFF ||
#endif                                                                                                               // | || [O.4.3] MSA_END ||
/** @brief Capability mask bit 0 (0x01): standard C++17/C23 [[...]] attributes active. */                            // | || [O.4.3] DOC_C0  ||
#define OMNI_ATTRS_CAP_BIT0 (OMNI_ATTRS_HAS_STD_ATTR17 ? OMNI_U_CONST(1) : OMNI_U_CONST(0))                          // | || [O.4.3] CAP_B0  ||
/** @brief Capability mask bit 1 (0x02): native ISO alignof/alignas or _Alignof/_Alignas active. */                  // | || [O.4.3] DOC_C1  ||
#define OMNI_ATTRS_CAP_BIT1 (OMNI_ATTRS_HAS_STD_ALIGN ? OMNI_U_CONST(2) : OMNI_U_CONST(0))                           // | || [O.4.3] CAP_B1  ||
/** @brief Capability mask bit 2 (0x04): GNU/Clang extension attributes active. */                                   // | || [O.4.3] DOC_C2  ||
#define OMNI_ATTRS_CAP_BIT2 (OMNI_COMPILER_GNU_LIKE ? OMNI_U_CONST(4) : OMNI_U_CONST(0))                             // | || [O.4.3] CAP_B2  ||
/** @brief Capability mask bit 3 (0x08): __builtin_expect branch prediction hints active. */                         // | || [O.4.3] DOC_C3  ||
#define OMNI_ATTRS_CAP_BIT3 (OMNI_ATTRS_HAS_BUILTIN_EXPECT ? OMNI_U_CONST(8) : OMNI_U_CONST(0))                      // | || [O.4.3] CAP_B3  ||
/** @brief Lower two compiler capability bits (STD_ATTR | STD_ALIGN). */                                             // | || [O.4.3] DOC_LO  ||
#define OMNI_ATTRS_CAP_LO (OMNI_ATTRS_CAP_BIT0 | OMNI_ATTRS_CAP_BIT1)                                                // | || [O.4.3] CAP_LO  ||
/** @brief Upper two compiler capability bits (GNU_EXT | BRANCH_HINT). */                                            // | || [O.4.3] DOC_HI  ||
#define OMNI_ATTRS_CAP_HI (OMNI_ATTRS_CAP_BIT2 | OMNI_ATTRS_CAP_BIT3)                                                // | || [O.4.3] CAP_HI  ||
/** @brief Active 4-lane compiler attribute capability bitmask (0x00..0x0F). */                                      // | || [O.4.3] DOC_MK  ||
#define OMNI_ATTRS_TIER_MASK ((uint16_t)(OMNI_ATTRS_CAP_LO | OMNI_ATTRS_CAP_HI))                                   // ==| || [O.4.3] CAP_MSK ||
/** @brief 2-bit provenance bitmask: 0=fallback, 1=config/, 2=data/, 3=config/+data/. */                             // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_attrs_source {                                                                                 // | || [O.4.3] SRC_ENM ||
  OMNI_ATTRS_SRC_FALLBACK = 0,    /**< Pure in-file survival fallback (bit 0=0, bit 1=0). */                         // | || [O.4.3] SRC_FLB ||
  OMNI_ATTRS_SRC_CONFIG = 1,      /**< Loaded from config/ or -D override (bit 0=1). */                              // | || [O.4.3] SRC_CFG ||
  OMNI_ATTRS_SRC_DATA = 2,        /**< Loaded from data/ or explicit caller card (bit 1=1). */                       // | || [O.4.3] SRC_DAT ||
  OMNI_ATTRS_SRC_CONFIG_DATA = 3  /**< Merged config/ + data/ provenance (SRC_CONFIG|SRC_DATA). */                   // | || [O.4.3] SRC_BTH ||
} omnicode_attrs_source_t;                                                                                           // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI control status for attribute validation and triad gates (+1/0/-1/-2). */                   // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_attrs_status {                                                                                 // | || [O.4.3] ST_ENUM ||
  OMNI_ATTRS_PROCEED = 1,   /**< Nominal +1:PROCEED: alignment, capability mask & Rev 5 clear. */                    // | || [+1] PROCEED    ||
  OMNI_ATTRS_AWAIT = 0,     /**< Balanced 0:AWAIT: fallback or valid downward step-down mode. */                     // | || [0] AWAIT       ||
  OMNI_ATTRS_ROLLBACK = -1, /**< Reject -1:ROLLBACK: non-pow2 align, over-cap, or Rev 4 skew. */                     // | || [-1] ROLLBACK   ||
  OMNI_ATTRS_HALT = -2      /**< Fail-closed NULL:HALT (-2): 0/0xFFFF poison or Leaf 0 fault. */                     // | || [NULL] HALT     ||
} omnicode_attrs_status_t;                                                                                           // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual clarity rail paired with -SI T4 control (+1/0/-1/-2). */                       // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_attrs_cpi_signal {                                                                             // | || [O.4.3] CPI_ENM ||
  OMNI_ATTRS_CPI_CLEAR = 1,  /**< +1:CLEAR: Macro Leaf 1 foundation & Leaf 0 baton unobstructed. */                  // | || [+1] CPI_CLEAR  ||
  OMNI_ATTRS_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on injected O.4.1 align override/rest. */                  // | || [0] CPI_CATCH   ||
  OMNI_ATTRS_CPI_THROW = -1, /**< -1:THROW: Structured perceptual alignment/capability fault. */                     // | || [-1] CPI_THROW  ||
  OMNI_ATTRS_CPI_TRIP = -2   /**< NULL:TRIP (-2): Hard ontological or Leaf 0 foundation breach. */                   // | || [NULL] CPI_TRIP ||
} omnicode_attrs_cpi_signal_t;                                                                                       // | || [O.4.3] CPI_END ||
/** @brief Stack-only 8B POD attribute descriptor (4B align, 0 padding, #[repr(C)] ABI ready). */                    // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_attrs_cfg {                                                                                  // | || [O.4.3] CFG_STR ||
  uint32_t version_tag; /**< Interface rev matching OMNI_ATTRS_INTERFACE_REV (bytes 0..3). */                        // | || [POD] VERSION   ||
  uint16_t req_align;   /**< Requested power-of-two byte alignment in [1..MAX_ALIGN] (b4..5). */                     // | || [POD] REQ_ALN   ||
  uint16_t cap_mask;    /**< Requested 4-lane compiler capability mask in 0x00..0x0F (b6..7). */                     // | || [POD] CAP_MASK  ||
} omnicode_attrs_cfg_t;                                                                                            // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 1 alignment, caps, proofs & twin rails. */                   // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_attrs_flight_card {                                                                          // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev; /**< Interface rev matching OMNI_ATTRS_INTERFACE_REV (bytes 0..3). */                      // | || [FC] INTF_REV   ||
  uint16_t active_align;  /**< Resolved power-of-two byte alignment in [1..128] (bytes 4..5). */                     // | || [FC] ACT_ALN    ||
  uint16_t cap_mask;      /**< Active 4-lane compiler capability mask 0x00..0x0F (bytes 6..7). */                    // | || [FC] CAP_MASK   ||
  uint8_t dialect_baton;  /**< Upstream Leaf 0 OMNI_PRELUDE_DIALECT_SEALED latch (0/1, byte 8). */                   // | || [FC] DIA_BTN    ||
  uint8_t cfg_injected;   /**< External O.4.1 config override latch (0=probed, 1=injected, b9). */                   // | || [FC] CFG_INJ    ||
  uint8_t source;         /**< Provenance omnicode_attrs_source_t (0..3, byte 10). */                                // | || [FC] SOURCE     ||
  uint8_t commit_ok;      /**< Closing commit latch (1=pass_on/rest, 0=refused/locked, byte 11). */                  // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;     /**< Block 4 A.1 static/alignment caliber verdict in {-2,+1} (byte 12). */                 // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;   /**< Block 4 A.2 self-audit fault-inversion verdict (byte 13). */                          // | || [FC] SEC2_VAL   ||
  int8_t sec3_assert;     /**< Block 4 A.3 live descriptor relation verdict (byte 14). */                            // | || [FC] SEC3_ASR   ||
  int8_t sec4_emerge;     /**< Block 4 A.4 corridor/triad seam emergence verdict (byte 15). */                       // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;       /**< Macro CPI- perceptual ground clarity (+1/0/-1/-2, byte 16). */                        // | || [FC] MACRO_CPI  ||
  int8_t micro_si;        /**< Micro -SI execution control state (+1/0/-1/-2, byte 17). */                           // | || [FC] MICRO_SI   ||
  int8_t final_t4;        /**< Twin-rail composite gate meet(macro_cpi, micro_si) (byte 18). */                      // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;     /**< Cumulative Floor 0 baton (0x03 on commit_ok=1, else 0x00, b19). */                    // | || [FC] BATON_MSK  ||
} omnicode_attrs_flight_card_t;                                                                                    // ==| || [FC] END_FC     ||
/** @brief Compiled default POD initializer built from O.3 rev, O.4 ideal align & cap mask. */                       // | || [O.4.3] DOC_INI ||
#define OMNI_ATTRS_DEFAULT_CFG {OMNI_ATTRS_AXIOM_REV, OMNI_ATTRS_IDEAL_ALIGN, OMNI_ATTRS_TIER_MASK}                  // | || [O.4.3] DFLT_CF ||
/** @brief Pure in-file fallback POD initializer (Rev 5, 16B align, active cap mask). */                             // | || [O.4.3] DOC_FLB ||
#define OMNI_ATTRS_FALLBACK_CFG {OMNI_ATTRS_AXIOM_REV, OMNI_U_CONST(16), OMNI_ATTRS_TIER_MASK}                       // | || [O.4.3] FLBK_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Locks safe power-of-two memory alignment walls and detects what warning/hint features  : || [O.5] HUMAN     ||
// ||   :   this compiler supports once upfront so every higher file compiles cleanly without surprise warnings.        : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Completes Static Hemisphere X for Floor 0 Leaf 1 (dialect.h baton,      : || [O.5] ENGINE    ||
// ||   :   pow2 1..128B clamps, nested __has_* capability latches, Twin-Rail T4 enums & 8B/20B POD cards).             : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Static Hemisphere X settled (Floor 0 Leaf 1); yielding across OPENING --> BODY to compiler attribute cogs.    : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Compiler Attributes & T4 Alignment Cogs   | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Diag+Val | [B.2] Align+Resolve | [B.3] Hints+Meet | [B.4] Dual WHY & Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cognitive Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4) | Z=0 NAVIGATION ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 attribute macros & 4-state T4 alignment protocols.      | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Diagnostic Attrs & Guard : NODISCARD/MAYBE_UNUSED/FALLTHROUGH/UNUSED & validate_cfg (T4).    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Align/Alias & Resolver   : ALIGNOF/ALIGNAS/RESTRICT/ABI_CALL & atomic resolve_cfg (T4).      | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Target Hints & T4 Meet   : LIKELY..DEPRECATED, monotone t4_meet() & protocol_status().       | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY & Contract      : Y=Body attribute boundary before Z=(Audit+Closing) verification.  | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Diagnostic Attributes & Structural Config Validation | Z=0 PROTOCOL SURFACE ]-----------------+ || [B.1] DIAG_VAL  ||
// || | DOC: WHAT - Lowers diagnostic/control attributes from O.4.3 latches and validates 8B POD alignment descriptors. | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Fixes C++11/14 [[nodiscard]] gating, stops raw vendor #ifs & separates -1 rollback from -2 halt.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 lowers 4 warning/flow macros; B.1.2 runs pow2 align & 4-state validate_cfg with 0 heap alloc. | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Diagnostic & Control Flow Attributes (NODISCARD, MAYBE_UNUSED, FALLTHROUGH, UNUSED) ]-------------- | || [B.1.1] DIAG    ||
#ifndef OMNI_NODISCARD                                                                                               // | || [B.1.1] ND_IF   ||
#if (OMNI_ATTRS_HAS_STD_ATTR17 > 0)                                                                                  // | || [B.1.1] ND_17   ||
/** @brief Mark return value nodiscard via ISO C++17+/C23 [[nodiscard]] attribute. */                                // | || [B.1.1] DOC_ND1 ||
#define OMNI_NODISCARD [[nodiscard]]                                                                               // ==| || [C23/C++] ATTR  ||
#elif (OMNI_COMPILER_GNU_LIKE > 0)                                                                                   // | || [B.1.1] ND_GNU  ||
/** @brief Mark return value nodiscard via GNU/Clang warn_unused_result attribute. */                                // | || [B.1.1] DOC_ND2 ||
#define OMNI_NODISCARD __attribute__((warn_unused_result))                                                           // | || [GNU/CLG] ATTR  ||
#else                                                                                                                // | || [B.1.1] ND_ELS  ||
/** @brief Fallback empty return-value check attribute on minimal non-GNU C99 compilers. */                          // | || [B.1.1] DOC_ND3 ||
#define OMNI_NODISCARD                                                                                               // | || [FALLBK] EMPTY  ||
#endif                                                                                                               // | || [B.1.1] ND_E1   ||
#endif /* OMNI_NODISCARD */                                                                                          // | || [B.1.1] ND_END  ||
#ifndef OMNI_MAYBE_UNUSED                                                                                            // | || [B.1.1] MU_IF   ||
#if (OMNI_ATTRS_HAS_STD_ATTR17 > 0)                                                                                  // | || [B.1.1] MU_17   ||
/** @brief Mark declaration intentionally unused via ISO C++17+/C23 [[maybe_unused]]. */                             // | || [B.1.1] DOC_MU1 ||
#define OMNI_MAYBE_UNUSED [[maybe_unused]]                                                                           // | || [B.1.1] MU_STD  ||
#elif (OMNI_COMPILER_GNU_LIKE > 0)                                                                                   // | || [B.1.1] MU_GNU  ||
/** @brief Mark declaration intentionally unused via GNU/Clang unused attribute. */                                  // | || [B.1.1] DOC_MU2 ||
#define OMNI_MAYBE_UNUSED __attribute__((unused))                                                                    // | || [B.1.1] MU_GN   ||
#else                                                                                                                // | || [B.1.1] MU_ELS  ||
/** @brief Fallback empty maybe-unused marker on minimal non-GNU C99 compilers. */                                   // | || [B.1.1] DOC_MU3 ||
#define OMNI_MAYBE_UNUSED                                                                                            // | || [B.1.1] MU_OFF  ||
#endif                                                                                                               // | || [B.1.1] MU_E1   ||
#endif /* OMNI_MAYBE_UNUSED */                                                                                       // | || [B.1.1] MU_END  ||
#ifndef OMNI_FALLTHROUGH                                                                                             // | || [B.1.1] FT_IF   ||
#if (OMNI_ATTRS_HAS_STD_ATTR17 > 0)                                                                                  // | || [B.1.1] FT_17   ||
/** @brief Mark deliberate switch fallthrough via ISO C++17+/C23 [[fallthrough]]. */                                 // | || [B.1.1] DOC_FT1 ||
#define OMNI_FALLTHROUGH [[fallthrough]]                                                                             // | || [B.1.1] FT_STD  ||
#elif (OMNI_ATTRS_HAS_GNU_FALLTHROUGH > 0)                                                                           // | || [B.1.1] FT_GNU  ||
/** @brief Mark deliberate switch fallthrough via GNU/Clang fallthrough attribute. */                                // | || [B.1.1] DOC_FT2 ||
#define OMNI_FALLTHROUGH __attribute__((fallthrough))                                                                // | || [B.1.1] FT_GN   ||
#else                                                                                                                // | || [B.1.1] FT_ELS  ||
/** @brief Fallback void no-op marking deliberate switch fallthrough cleanly. */                                     // | || [B.1.1] DOC_FT3 ||
#define OMNI_FALLTHROUGH ((void)0)                                                                                   // | || [B.1.1] FT_OFF  ||
#endif                                                                                                               // | || [B.1.1] FT_E1   ||
#endif /* OMNI_FALLTHROUGH */                                                                                        // | || [B.1.1] FT_END  ||
#ifndef OMNI_UNUSED                                                                                                  // | || [B.1.1] UN_IF   ||
#if (OMNI_COMPILER_GNU_LIKE > 0)                                                                                     // | || [B.1.1] UN_GNU  ||
/** @brief Mark internal helper or parameter unused via GNU/Clang unused attribute. */                               // | || [B.1.1] DOC_UN1 ||
#define OMNI_UNUSED __attribute__((unused))                                                                          // | || [B.1.1] UNUSED  ||
#else                                                                                                                // | || [B.1.1] UN_ELS  ||
/** @brief Fallback empty unused marker on non-GNU freestanding C/C++ toolchains. */                                 // | || [B.1.1] DOC_UN2 ||
#define OMNI_UNUSED                                                                                                  // | || [B.1.1] UN_OFF  ||
#endif                                                                                                               // | || [B.1.1] UN_E1   ||
#endif /* OMNI_UNUSED */                                                                                             // | || [B.1.1] UN_END  ||
// || | ---[ B.1.2: Power-of-Two Alignment Predicate & Quad-State Config Validator ]----------------------------------- | || [B.1.2] VALID   ||
/** @brief Return true iff align is a power of two within O.3 [1..128] bytes (single-eval). */                       // | || [B.1.2] DOC_PW2 ||
OMNI_NODISCARD static inline bool omni_attrs_is_valid_align(uint16_t align) OMNI_NOEXCEPT {                          // | || [B.1.2] FN_PW2  ||
  const unsigned int a = (unsigned int)align;                                                                        // | || [B.1.2] PW2_A   ||
  const unsigned int lo = (unsigned int)OMNI_ATTRS_AXIOM_ALIGN_MIN;                                                  // | || [B.1.2] PW2_LO  ||
  const unsigned int hi = (unsigned int)OMNI_ATTRS_AXIOM_ALIGN_ABS_MAX;                                              // | || [B.1.2] PW2_HI  ||
  return (a >= lo) && (a <= hi) && ((a & (a - 1U)) == 0U);                                                         // ==| || [B.1.2] PW2_RET ||
}                                                                                                                    // | || [B.1.2] END_PW2 ||
/** @brief Validate 8B attrs POD card: +1 PROCEED, -1 ROLLBACK (skew/range), -2 HALT (poison). */                    // | || [B.1.2] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_attrs_status                                                              // | || [B.1.2] RET_VAL ||
omni_attrs_validate_cfg(const omnicode_attrs_cfg_t *cfg) OMNI_NOEXCEPT {                                             // | || [B.1.2] FN_VAL  ||
  const bool bad_void = (cfg != OMNI_NULL)                                                                           // | || [B.1.2] V_CHK0  ||
      && ((cfg->version_tag == 0U) || (cfg->version_tag == OMNI_ATTRS_VOID_REV32)                                    // | || [B.1.2] V_CHK1  ||
          || (cfg->req_align == 0U) || (cfg->req_align == OMNI_ATTRS_VOID_ALIGN16)                                   // | || [B.1.2] V_CHK2  ||
          || (cfg->cap_mask == OMNI_ATTRS_VOID_ALIGN16));                                                            // | || [B.1.2] V_CHK3  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.1.2] NUL_IF  ||
    return OMNI_ATTRS_ROLLBACK;                                                                                      // | || [B.1.2] NUL_RB  ||
  }                                                                                                                  // | || [B.1.2] NUL_EN  ||
  if (bad_void) {                                                                                                    // | || [B.1.2] HLT_IF  ||
    return OMNI_ATTRS_HALT;                                                                                        // ==| || [B.1.2] HLT_RET ||
  }                                                                                                                  // | || [B.1.2] HLT_EN  ||
  if ((cfg->version_tag != (uint32_t)OMNI_ATTRS_INTERFACE_REV)                                                       // | || [B.1.2] REV_CHK ||
      || !omni_attrs_is_valid_align(cfg->req_align)                                                                  // | || [B.1.2] ALN_CHK ||
      || (cfg->req_align < (uint16_t)OMNI_ATTRS_MIN_ALIGN)                                                           // | || [B.1.2] MIN_CHK ||
      || (cfg->req_align > (uint16_t)OMNI_ATTRS_MAX_ALIGN)                                                           // | || [B.1.2] MAX_CHK ||
      || (cfg->cap_mask > (uint16_t)OMNI_ATTRS_CAP_MASK_ALL)) {                                                      // | || [B.1.2] CAP_CHK ||
    return OMNI_ATTRS_ROLLBACK;                                                                                      // | || [B.1.2] BAD_RB  ||
  }                                                                                                                  // | || [B.1.2] BAD_EN  ||
  return OMNI_ATTRS_PROCEED;                                                                                       // ==| || [B.1.2] OK_RET  ||
}                                                                                                                    // | || [B.1.2] END_VAL ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Hardware Alignment, Pointer Aliasing & Atomic Config Resolver | Z=0 ALIGN SURFACE ]---------+ || [B.2] ALN_RES   ||
// || | DOC: WHAT - Lowers ALIGNOF/ALIGNAS/RESTRICT/ABI_CALL from Block 2 latches and resolves 8B POD cards atomically. | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Validate-before-write guarantees -1/-2 faults never mutate caller sinks while step-downs emit AWAIT.| || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 lowers 4 alignment/ABI primitives; B.2.2 commits OMNI_RESTRICT sinks strictly after checks.   | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Alignment, Pointer Alias & ABI Call Hooks (ALIGNOF, ALIGNAS, RESTRICT, ABI_CALL) ]----------------- | || [B.2.1] ALIGN   ||
#ifndef OMNI_ALIGNOF                                                                                                 // | || [B.2.1] ALN_IF  ||
#if (OMNI_LANG_CPP > 0) || (OMNI_LANG_C23 > 0)                                                                       // | || [B.2.1] ALN_STD ||
/** @brief Query byte alignment of type T via ISO C++11+/C23 alignof(T). */                                          // | || [B.2.1] DOC_AO1 ||
#define OMNI_ALIGNOF(T) alignof(T)                                                                                   // | || [B.2.1] ALN_23  ||
#elif (OMNI_LANG_C11 > 0)                                                                                            // | || [B.2.1] ALN_11I ||
/** @brief Query byte alignment of type T via ISO C11 _Alignof(T). */                                                // | || [B.2.1] DOC_AO2 ||
#define OMNI_ALIGNOF(T) _Alignof(T)                                                                                  // | || [B.2.1] ALN_11  ||
#elif (OMNI_COMPILER_GNU_LIKE > 0)                                                                                   // | || [B.2.1] ALN_99I ||
/** @brief Query byte alignment of type T via GNU/Clang __extension__ __alignof__(T). */                             // | || [B.2.1] DOC_AO3 ||
#define OMNI_ALIGNOF(T) __extension__ __alignof__(T)                                                                 // | || [B.2.1] ALN_99  ||
#else                                                                                                                // | || [B.2.1] ALN_ELS ||
/** @brief Conservative byte alignment fallback returning sizeof(T) on strict non-GNU C99. */                        // | || [B.2.1] DOC_AO4 ||
#define OMNI_ALIGNOF(T) sizeof(T)                                                                                    // | || [B.2.1] ALN_SZ  ||
#endif                                                                                                               // | || [B.2.1] ALN_E1  ||
#endif /* OMNI_ALIGNOF */                                                                                            // | || [B.2.1] ALN_END ||
#ifndef OMNI_ALIGNAS                                                                                                 // | || [B.2.1] ALA_IF  ||
#if (OMNI_LANG_CPP > 0) || (OMNI_LANG_C23 > 0)                                                                       // | || [B.2.1] ALA_STD ||
/** @brief Specify minimum pow2 byte alignment n via ISO C++11+/C23 alignas(n). */                                   // | || [B.2.1] DOC_AA1 ||
#define OMNI_ALIGNAS(n) alignas(n)                                                                                   // | || [B.2.1] ALA_23  ||
#elif (OMNI_LANG_C11 > 0)                                                                                            // | || [B.2.1] ALA_11I ||
/** @brief Specify minimum pow2 byte alignment n via ISO C11 _Alignas(n). */                                         // | || [B.2.1] DOC_AA2 ||
#define OMNI_ALIGNAS(n) _Alignas(n)                                                                                  // | || [B.2.1] ALA_11  ||
#elif (OMNI_COMPILER_GNU_LIKE > 0)                                                                                   // | || [B.2.1] ALA_99I ||
/** @brief Specify minimum pow2 byte alignment n via GNU/Clang aligned(n) attribute. */                              // | || [B.2.1] DOC_AA3 ||
#define OMNI_ALIGNAS(n) __attribute__((aligned(n)))                                                                  // | || [B.2.1] ALA_99  ||
#else                                                                                                                // | || [B.2.1] ALA_ELS ||
/** @brief Empty alignment specifier fallback on minimal non-GNU C99 compilers. */                                   // | || [B.2.1] DOC_AA4 ||
#define OMNI_ALIGNAS(n)                                                                                              // | || [B.2.1] ALA_FB  ||
#endif                                                                                                               // | || [B.2.1] ALA_E1  ||
#endif /* OMNI_ALIGNAS */                                                                                            // | || [B.2.1] ALA_END ||
#ifndef OMNI_RESTRICT                                                                                                // | || [B.2.1] RST_IF  ||
#if (OMNI_LANG_CPP > 0)                                                                                              // | || [B.2.1] RST_CPP ||
/** @brief Empty pointer aliasing hint in standard C++ (where restrict is not a keyword). */                         // | || [B.2.1] DOC_RS1 ||
#define OMNI_RESTRICT                                                                                                // | || [B.2.1] RST_OFF ||
#else                                                                                                                // | || [B.2.1] RST_EL  ||
/** @brief ISO C99..C23 restrict pointer aliasing qualifier for non-overlapping sinks. */                            // | || [B.2.1] DOC_RS2 ||
#define OMNI_RESTRICT restrict                                                                                       // | || [B.2.1] RST_ON  ||
#endif                                                                                                               // | || [B.2.1] RST_E1  ||
#endif /* OMNI_RESTRICT */                                                                                           // | || [B.2.1] RST_END ||
#ifndef OMNI_ABI_CALL                                                                                                // | || [B.2.1] ABI_IF  ||
/** @brief Overridable ABI calling convention specifier for cross-language FFI boundaries. */                        // | || [B.2.1] DOC_ABI ||
#define OMNI_ABI_CALL                                                                                                // | || [B.2.1] ABI_DEF ||
#endif /* OMNI_ABI_CALL */                                                                                           // | || [B.2.1] ABI_END ||
#ifndef OMNI_ABI_MS                                                                                                  // | || [B.2.1] AMS_IF  ||
#if (OMNI_ATTRS_HAS_MS_ABI_ATTR > 0)                                                                                 // | || [B.2.1] AMS_ON  ||
/** @brief Microsoft x64 calling convention attribute on SysV x86_64 toolchains (UEFI seam). */                      // | || [B.2.1] DOC_AM1 ||
#define OMNI_ABI_MS __attribute__((ms_abi))                                                                          // | || [B.2.1] AMS_GN  ||
#else                                                                                                                // | || [B.2.1] AMS_EL  ||
/** @brief Empty MS ABI specifier on native Win64, ARM64, RISC-V, and 32-bit targets. */                             // | || [B.2.1] DOC_AM0 ||
#define OMNI_ABI_MS                                                                                                  // | || [B.2.1] AMS_FB  ||
#endif                                                                                                               // | || [B.2.1] AMS_E1  ||
#endif /* OMNI_ABI_MS */                                                                                             // | || [B.2.1] AMS_END ||
#ifndef OMNI_EFIAPI                                                                                                  // | || [B.2.1] EFI_IF  ||
/** @brief UEFI firmware ABI calling convention alias (ms_abi on SysV x86_64, empty elsewhere). */                   // | || [B.2.1] DOC_EFI ||
#define OMNI_EFIAPI OMNI_ABI_MS                                                                                      // | || [B.2.1] EFI_DEF ||
#endif /* OMNI_EFIAPI */                                                                                             // | || [B.2.1] EFI_END ||
#ifndef OMNI_PACKED                                                                                                  // | || [B.2.1] PKD_IF  ||
#if (OMNI_COMPILER_GNU_LIKE > 0)                                                                                     // | || [B.2.1] PKD_GN  ||
/** @brief Pack wire/firmware struct without internal padding under GNU/Clang compilers. */                          // | || [B.2.1] DOC_PK1 ||
#define OMNI_PACKED __attribute__((packed))                                                                          // | || [B.2.1] PKD_DEF ||
#else                                                                                                                // | || [B.2.1] PKD_EL  ||
/** @brief Empty packed suffix on MSVC/non-GNU compilers (paired with OMNI_PACKED_BEGIN/END). */                     // | || [B.2.1] DOC_PK0 ||
#define OMNI_PACKED                                                                                                  // | || [B.2.1] PKD_FB  ||
#endif                                                                                                               // | || [B.2.1] PKD_E1  ||
#endif /* OMNI_PACKED */                                                                                             // | || [B.2.1] PKD_END ||
#ifndef OMNI_PACKED_BEGIN                                                                                            // | || [B.2.1] PKB_IF  ||
#if (OMNI_ATTRS_COMPILER_MSVC > 0)                                                                                   // | || [B.2.1] PKB_MS  ||
/** @brief Begin 1-byte packed layout region under native MSVC via __pragma(pack(push, 1)). */                       // | || [B.2.1] DOC_PB1 ||
#define OMNI_PACKED_BEGIN __pragma(pack(push, 1))                                                                    // | || [B.2.1] PKB_DEF ||
#else                                                                                                                // | || [B.2.1] PKB_EL  ||
/** @brief Empty packed-region opener on GNU/Clang (packing carried by OMNI_PACKED attribute). */                    // | || [B.2.1] DOC_PB0 ||
#define OMNI_PACKED_BEGIN                                                                                            // | || [B.2.1] PKB_FB  ||
#endif                                                                                                               // | || [B.2.1] PKB_E1  ||
#endif /* OMNI_PACKED_BEGIN */                                                                                       // | || [B.2.1] PKB_END ||
#ifndef OMNI_PACKED_END                                                                                              // | || [B.2.1] PKE_IF  ||
#if (OMNI_ATTRS_COMPILER_MSVC > 0)                                                                                   // | || [B.2.1] PKE_MS  ||
/** @brief Close 1-byte packed layout region under native MSVC via __pragma(pack(pop)). */                           // | || [B.2.1] DOC_PE1 ||
#define OMNI_PACKED_END __pragma(pack(pop))                                                                          // | || [B.2.1] PKE_DEF ||
#else                                                                                                                // | || [B.2.1] PKE_EL  ||
/** @brief Empty packed-region closer on GNU/Clang toolchains. */                                                    // | || [B.2.1] DOC_PE0 ||
#define OMNI_PACKED_END                                                                                              // | || [B.2.1] PKE_FB  ||
#endif                                                                                                               // | || [B.2.1] PKE_E1  ||
#endif /* OMNI_PACKED_END */                                                                                         // | || [B.2.1] PKE_END ||
#ifndef OMNI_OFFSETOF                                                                                                // | || [B.2.1] OFF_IF  ||
#if (OMNI_ATTRS_HAS_BUILTIN_OFFSETOF > 0)                                                                            // | || [B.2.1] OFF_BI  ||
/** @brief Zero-UB compile-time byte offset of member within struct type via __builtin_offsetof. */                  // | || [B.2.1] DOC_OF1 ||
#define OMNI_OFFSETOF(type, member) __builtin_offsetof(type, member)                                                 // | || [B.2.1] OFF_GN  ||
#else                                                                                                                // | || [B.2.1] OFF_EL  ||
/** @brief Compile-time byte offset of member within struct type via <stddef.h> offsetof. */                         // | || [B.2.1] DOC_OF0 ||
#define OMNI_OFFSETOF(type, member) offsetof(type, member)                                                           // | || [B.2.1] OFF_STD ||
#endif                                                                                                               // | || [B.2.1] OFF_E1  ||
#endif /* OMNI_OFFSETOF */                                                                                           // | || [B.2.1] OFF_END ||
#ifndef OMNI_CONTAINER_OF                                                                                            // | || [B.2.1] CNT_IF  ||
/** @brief Recover enclosing struct pointer from member pointer without heap allocation. */                          // | || [B.2.1] DOC_CNT ||
#define OMNI_CONTAINER_OF(p, T, m) ((T *)(void *)((uint8_t *)(void *)(p) - OMNI_OFFSETOF(T, m)))                     // | || [B.2.1] CNT_DEF ||
#endif /* OMNI_CONTAINER_OF */                                                                                       // | || [B.2.1] CNT_END ||
#ifndef OMNI_ARRAY_LEN                                                                                               // | || [B.2.1] ARL_IF  ||
/** @brief Compile-time element count of a fixed static C/C++ array. */                                              // | || [B.2.1] DOC_ARL ||
#define OMNI_ARRAY_LEN(arr) (sizeof(arr) / sizeof((arr)[0]))                                                         // | || [B.2.1] ARL_DEF ||
#endif /* OMNI_ARRAY_LEN */                                                                                          // | || [B.2.1] ARL_END ||
// || | ---[ B.2.2: Validate-Before-Write Alignment & Capability Resolver ]-------------------------------------------- | || [B.2.2] RESOLVE ||
/** @brief Return true iff src is a legal 2-bit attrs provenance tag in {0,1,2,3}. */                                // | || [B.2.2] DOC_SVL ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.2] RT_SVL  ||
omni_attrs_source_is_valid(omnicode_attrs_source_t src) OMNI_NOEXCEPT {                                              // | || [B.2.2] FN_SVL  ||
  return ((unsigned int)src <= (unsigned int)OMNI_ATTRS_SRC_CONFIG_DATA);                                          // ==| || [B.2.2] SVL_RET ||
}                                                                                                                    // | || [B.2.2] END_SVL ||
/** @brief Return true iff src is pure in-file fallback (SRC_FALLBACK == 0). */                                      // | || [B.2.2] DOC_SFB ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.2] RT_SFB  ||
omni_attrs_source_is_fallback(omnicode_attrs_source_t src) OMNI_NOEXCEPT {                                           // | || [B.2.2] FN_SFB  ||
  return (src == OMNI_ATTRS_SRC_FALLBACK);                                                                         // ==| || [B.2.2] SFB_RET ||
}                                                                                                                    // | || [B.2.2] END_SFB ||
/** @brief Return true iff src carries config/ provenance (bit 0: SRC_CONFIG or SRC_CONFIG_DATA). */                 // | || [B.2.2] DOC_SCG ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.2] RT_SCG  ||
omni_attrs_source_has_config(omnicode_attrs_source_t src) OMNI_NOEXCEPT {                                            // | || [B.2.2] FN_SCG  ||
  return omni_attrs_source_is_valid(src)                                                                             // | || [B.2.2] SCG_VLD ||
      && ((((unsigned int)src) & ((unsigned int)OMNI_ATTRS_SRC_CONFIG)) != 0U);                                    // ==| || [B.2.2] SCG_RET ||
}                                                                                                                    // | || [B.2.2] END_SCG ||
/** @brief Return true iff src carries data/ provenance (bit 1: SRC_DATA or SRC_CONFIG_DATA). */                     // | || [B.2.2] DOC_SDT ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.2] RT_SDT  ||
omni_attrs_source_has_data(omnicode_attrs_source_t src) OMNI_NOEXCEPT {                                              // | || [B.2.2] FN_SDT  ||
  return omni_attrs_source_is_valid(src)                                                                             // | || [B.2.2] SDT_VLD ||
      && ((((unsigned int)src) & ((unsigned int)OMNI_ATTRS_SRC_DATA)) != 0U);                                      // ==| || [B.2.2] SDT_RET ||
}                                                                                                                    // | || [B.2.2] END_SDT ||
/** @brief Return active compiled default Leaf 1 policy card reflecting O.4.1/O.4.2 valves. */                       // | || [B.2.2] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_attrs_cfg_t omni_attrs_default_cfg(void) OMNI_NOEXCEPT {                       // | || [B.2.2] FN_DCF  ||
  const omnicode_attrs_cfg_t cfg = OMNI_ATTRS_DEFAULT_CFG;                                                           // | || [B.2.2] DCF_VAL ||
  return cfg;                                                                                                      // ==| || [B.2.2] DCF_RET ||
}                                                                                                                    // | || [B.2.2] END_DCF ||
/** @brief Return pure in-file fallback Leaf 1 policy card (16B align, active caps). */                              // | || [B.2.2] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_attrs_cfg_t omni_attrs_fallback_cfg(void) OMNI_NOEXCEPT {                      // | || [B.2.2] FN_FCF  ||
  const omnicode_attrs_cfg_t cfg = OMNI_ATTRS_FALLBACK_CFG;                                                          // | || [B.2.2] FCF_VAL ||
  return cfg;                                                                                                      // ==| || [B.2.2] FCF_RET ||
}                                                                                                                    // | || [B.2.2] END_FCF ||
/**
 * @brief Resolve Leaf 1 alignment/capability POD config and explicit provenance into stack sinks.
 * @param[in] raw_cfg Optional caller attribute descriptor (OMNI_NULL selects Block 2 fallback).
 * @param[in] caller_src Honest 2-bit provenance of raw_cfg (0=fallback..3=config+data).
 * @param[out] out_cfg Non-null, non-aliasing sink written ONLY after validation clears.
 * @param[out] out_src Optional non-aliasing sink for resolved 2-bit provenance.
 * @return PROCEED (+1) full active parity, AWAIT (0) fallback/step-down, ROLLBACK (-1), HALT (-2).
 */                                                                                                                  // | || [B.2.2] DOC_RSF ||
OMNI_NODISCARD static inline enum omnicode_attrs_status omni_attrs_resolve_cfg_from(                                 // | || [B.2.2] FN_RF1  ||
    const omnicode_attrs_cfg_t *raw_cfg,                                                                             // | || [B.2.2] PF_RAW  ||
    omnicode_attrs_source_t caller_src,                                                                              // | || [B.2.2] PF_CSRC ||
    omnicode_attrs_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [B.2.2] PF_OUT  ||
    omnicode_attrs_source_t *OMNI_RESTRICT out_src                                                                   // | || [B.2.2] PF_SRC  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FNF_BDY ||
  const omnicode_attrs_cfg_t def_cfg = OMNI_ATTRS_DEFAULT_CFG;                                                       // | || [B.2.2] DEF_CFG ||
  const bool injected = (OMNI_ATTRS_CFG_INJECTED > 0);                                                               // | || [B.2.2] INJ_FLG ||
  const unsigned int act_cap = (unsigned int)OMNI_ATTRS_TIER_MASK;                                                   // | || [B.2.2] ACT_CAP ||
  enum omnicode_attrs_status v_st;                                                                                   // | || [B.2.2] VAR_VST ||
  omnicode_attrs_source_t eff_src;                                                                                   // | || [B.2.2] EFF_SRC ||
  unsigned int req_cap;                                                                                              // | || [B.2.2] VAR_RCP ||
  bool req_ideal;                                                                                                    // | || [B.2.2] VAR_IDL ||
  if ((raw_cfg != OMNI_NULL) && (omni_attrs_validate_cfg(raw_cfg) == OMNI_ATTRS_HALT)) {                             // | || [B.2.2] SINK_HL ||
    return OMNI_ATTRS_HALT;                                                                                        // ==| || [B.2.2] RET_SHL ||
  }                                                                                                                  // | || [B.2.2] SINK_E1 ||
  if ((out_cfg == OMNI_NULL) || !omni_attrs_source_is_valid(caller_src)) {                                           // | || [B.2.2] SINK_IF ||
    return OMNI_ATTRS_ROLLBACK;                                                                                      // | || [B.2.2] SINK_RB ||
  }                                                                                                                  // | || [B.2.2] SINK_EN ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.2.2] FLB_IF  ||
    *out_cfg = def_cfg;                                                                                              // | || [B.2.2] FLB_WR  ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [B.2.2] FLB_SR1 ||
      *out_src = injected ? OMNI_ATTRS_SRC_CONFIG : OMNI_ATTRS_SRC_FALLBACK;                                         // | || [B.2.2] FLB_SR2 ||
    }                                                                                                                // | || [B.2.2] FLB_SR3 ||
    return OMNI_ATTRS_AWAIT;                                                                                       // ==| || [B.2.2] FLB_AWT ||
  }                                                                                                                  // | || [B.2.2] FLB_EN  ||
  v_st = omni_attrs_validate_cfg(raw_cfg);                                                                           // | || [B.2.2] RUN_VAL ||
  if (v_st != OMNI_ATTRS_PROCEED) {                                                                                  // | || [B.2.2] BAD_IF  ||
    return v_st;                                                                                                     // | || [B.2.2] BAD_RET ||
  }                                                                                                                  // | || [B.2.2] BAD_EN  ||
  req_cap = (unsigned int)raw_cfg->cap_mask;                                                                         // | || [B.2.2] GET_RCP ||
  if ((req_cap & (~act_cap)) != 0U) {                                                                                // | || [B.2.2] OVR_CAP ||
    return OMNI_ATTRS_ROLLBACK;                                                                                      // | || [B.2.2] OVR_RB  ||
  }                                                                                                                  // | || [B.2.2] OVR_EN  ||
  eff_src = omni_attrs_source_is_fallback(caller_src) ? OMNI_ATTRS_SRC_DATA : caller_src;                            // | || [B.2.2] NRM_SRC ||
  *out_cfg = *raw_cfg;                                                                                               // | || [B.2.2] WRT_CFG ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [B.2.2] SRC_IF  ||
    *out_src = eff_src;                                                                                              // | || [B.2.2] SRC_DAT ||
  }                                                                                                                  // | || [B.2.2] SRC_EN  ||
  if (omni_attrs_source_has_config(eff_src)) {                                                                       // | || [B.2.2] CFG_IF  ||
    return OMNI_ATTRS_AWAIT;                                                                                         // | || [B.2.2] CFG_AWT ||
  }                                                                                                                  // | || [B.2.2] CFG_EN  ||
  req_ideal = (raw_cfg->req_align >= (uint16_t)OMNI_ATTRS_IDEAL_ALIGN);                                              // | || [B.2.2] CHK_IDL ||
  return (req_ideal && (req_cap == act_cap)) ? OMNI_ATTRS_PROCEED : OMNI_ATTRS_AWAIT;                              // ==| || [B.2.2] T4_OUT  ||
}                                                                                                                    // | || [B.2.2] END_RF  ||
/** @brief Resolve Leaf 1 alignment/capability POD config assuming SRC_DATA for raw_cfg. */                          // | || [B.2.2] DOC_RES ||
OMNI_NODISCARD static inline enum omnicode_attrs_status omni_attrs_resolve_cfg(                                      // | || [B.2.2] FN_RES1 ||
    const omnicode_attrs_cfg_t *raw_cfg,                                                                             // | || [B.2.2] P_RAW   ||
    omnicode_attrs_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [B.2.2] P_OUT   ||
    omnicode_attrs_source_t *OMNI_RESTRICT out_src                                                                   // | || [B.2.2] P_SRC   ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_BODY ||
  return omni_attrs_resolve_cfg_from(raw_cfg, OMNI_ATTRS_SRC_DATA, out_cfg, out_src);                              // ==| || [B.2.2] RES_DLG ||
}                                                                                                                    // | || [B.2.2] END_RES ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Branch Hints, Target Placement Specifiers & T4 Meet Selector | Z=0 TARGET HINTS ]-------------+ || [B.3] TARGET    ||
// || | DOC: WHAT - Lowers branch/placement attributes from Block 2 latches and exposes T4 meet + protocol_status.      | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Zero vendor #ifs remain in Body; monotone meet(a,b) prevents -2 HALT from being masked by -1.       | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 lowers LIKELY..DEPRECATED; B.3.2 defines omni_attrs_t4_meet() & omni_attrs_protocol_status(). | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Branch Prediction & Code-Placement Specifiers (LIKELY..DEPRECATED) ]------------------------------- | || [B.3.1] HINTS   ||
#ifndef OMNI_LIKELY                                                                                                  // | || [B.3.1] LK_IF   ||
#if (OMNI_ATTRS_HAS_BUILTIN_EXPECT > 0)                                                                              // | || [B.3.1] LK_EXP  ||
/** @brief Hint branch predictor that condition x is expected true via __builtin_expect. */                          // | || [B.3.1] DOC_LK1 ||
#define OMNI_LIKELY(x) __builtin_expect(!!(x), 1)                                                                    // | || [B.3.1] LIKELY  ||
#else                                                                                                                // | || [B.3.1] LK_ELS  ||
/** @brief Identity branch-hint fallback when compiler lacks __builtin_expect. */                                    // | || [B.3.1] DOC_LK2 ||
#define OMNI_LIKELY(x) (x)                                                                                           // | || [B.3.1] LK_FB   ||
#endif                                                                                                               // | || [B.3.1] LK_E1   ||
#endif /* OMNI_LIKELY */                                                                                             // | || [B.3.1] LK_END  ||
#ifndef OMNI_UNLIKELY                                                                                                // | || [B.3.1] UL_IF   ||
#if (OMNI_ATTRS_HAS_BUILTIN_EXPECT > 0)                                                                              // | || [B.3.1] UL_EXP  ||
/** @brief Hint branch predictor that condition x is expected false via __builtin_expect. */                         // | || [B.3.1] DOC_UL1 ||
#define OMNI_UNLIKELY(x) __builtin_expect(!!(x), 0)                                                                  // | || [B.3.1] UNLIKEL ||
#else                                                                                                                // | || [B.3.1] UL_ELS  ||
/** @brief Identity fault-branch fallback when compiler lacks __builtin_expect. */                                   // | || [B.3.1] DOC_UL2 ||
#define OMNI_UNLIKELY(x) (x)                                                                                         // | || [B.3.1] UL_FB   ||
#endif                                                                                                               // | || [B.3.1] UL_E1   ||
#endif /* OMNI_UNLIKELY */                                                                                           // | || [B.3.1] UL_END  ||
#ifndef OMNI_FORCE_INLINE                                                                                            // | || [B.3.1] FI_IF   ||
#if (OMNI_ATTRS_COMPILER_MSVC > 0)                                                                                   // | || [B.3.1] FI_MSVC ||
/** @brief Request forced inline expansion under native MSVC via __forceinline. */                                   // | || [B.3.1] DOC_FI1 ||
#define OMNI_FORCE_INLINE __forceinline                                                                              // | || [B.3.1] FI_MS   ||
#elif (OMNI_COMPILER_GNU_LIKE > 0)                                                                                   // | || [B.3.1] FI_GNU  ||
/** @brief Request forced inline expansion under GNU/Clang via always_inline. */                                     // | || [B.3.1] DOC_FI2 ||
#define OMNI_FORCE_INLINE inline __attribute__((always_inline))                                                      // | || [B.3.1] FI_GN   ||
#else                                                                                                                // | || [B.3.1] FI_ELS  ||
/** @brief Standard inline fallback specifier on non-GNU/non-MSVC toolchains. */                                     // | || [B.3.1] DOC_FI3 ||
#define OMNI_FORCE_INLINE inline                                                                                     // | || [B.3.1] FI_FB   ||
#endif                                                                                                               // | || [B.3.1] FI_E1   ||
#endif /* OMNI_FORCE_INLINE */                                                                                       // | || [B.3.1] FI_END  ||
#ifndef OMNI_NOINLINE                                                                                                // | || [B.3.1] NI_IF   ||
#if (OMNI_ATTRS_COMPILER_MSVC > 0)                                                                                   // | || [B.3.1] NI_MSVC ||
/** @brief Prevent call-site inlining under native MSVC via __declspec(noinline). */                                 // | || [B.3.1] DOC_NI1 ||
#define OMNI_NOINLINE __declspec(noinline)                                                                           // | || [B.3.1] NI_MS   ||
#elif (OMNI_COMPILER_GNU_LIKE > 0)                                                                                   // | || [B.3.1] NI_GNU  ||
/** @brief Prevent call-site inlining under GNU/Clang via noinline attribute. */                                     // | || [B.3.1] DOC_NI2 ||
#define OMNI_NOINLINE __attribute__((noinline))                                                                      // | || [B.3.1] NI_GN   ||
#else                                                                                                                // | || [B.3.1] NI_ELS  ||
/** @brief Empty noinline fallback on minimal freestanding toolchains. */                                            // | || [B.3.1] DOC_NI3 ||
#define OMNI_NOINLINE                                                                                                // | || [B.3.1] NI_FB   ||
#endif                                                                                                               // | || [B.3.1] NI_E1   ||
#endif /* OMNI_NOINLINE */                                                                                           // | || [B.3.1] NI_END  ||
#ifndef OMNI_COLD                                                                                                    // | || [B.3.1] CD_IF   ||
#if (OMNI_COMPILER_GNU_LIKE > 0)                                                                                     // | || [B.3.1] CD_GNU  ||
/** @brief Mark rare fault handler cold under GNU/Clang so codegen optimizes hot paths. */                           // | || [B.3.1] DOC_CD1 ||
#define OMNI_COLD __attribute__((cold))                                                                              // | || [B.3.1] CD_GN   ||
#else                                                                                                                // | || [B.3.1] CD_ELS  ||
/** @brief Empty cold-section fallback on non-GNU toolchains. */                                                     // | || [B.3.1] DOC_CD2 ||
#define OMNI_COLD                                                                                                    // | || [B.3.1] CD_FB   ||
#endif                                                                                                               // | || [B.3.1] CD_E1   ||
#endif /* OMNI_COLD */                                                                                               // | || [B.3.1] CD_END  ||
#ifndef OMNI_NORETURN                                                                                                // | || [B.3.1] NR_IF   ||
#if (OMNI_LANG_CPP > 0) || (OMNI_LANG_C23 > 0)                                                                       // | || [B.3.1] NR_STD  ||
/** @brief Annotate non-returning halt/park function via ISO C++11+/C23 [[noreturn]]. */                             // | || [B.3.1] DOC_NR1 ||
#define OMNI_NORETURN [[noreturn]]                                                                                   // | || [B.3.1] NR_23   ||
#elif (OMNI_LANG_C11 > 0)                                                                                            // | || [B.3.1] NR_11I  ||
/** @brief Annotate non-returning halt/park function via ISO C11 _Noreturn. */                                       // | || [B.3.1] DOC_NR2 ||
#define OMNI_NORETURN _Noreturn                                                                                      // | || [B.3.1] NR_11   ||
#elif (OMNI_COMPILER_GNU_LIKE > 0)                                                                                   // | || [B.3.1] NR_GNU  ||
/** @brief Annotate non-returning halt/park function via GNU/Clang noreturn attribute. */                            // | || [B.3.1] DOC_NR3 ||
#define OMNI_NORETURN __attribute__((noreturn))                                                                      // | || [B.3.1] NR_GN   ||
#else                                                                                                                // | || [B.3.1] NR_ELS  ||
/** @brief Empty noreturn fallback on strict non-GNU C99 compilers. */                                               // | || [B.3.1] DOC_NR4 ||
#define OMNI_NORETURN                                                                                                // | || [B.3.1] NR_FB   ||
#endif                                                                                                               // | || [B.3.1] NR_E1   ||
#endif /* OMNI_NORETURN */                                                                                           // | || [B.3.1] NR_END  ||
#ifndef OMNI_DEPRECATED                                                                                              // | || [B.3.1] DP_IF   ||
#if (OMNI_ATTRS_HAS_STD_DEPRECATED > 0)                                                                              // | || [B.3.1] DP_STD  ||
/** @brief Mark superseded API with migration notice via ISO C++14+/C23 [[deprecated(msg)]]. */                      // | || [B.3.1] DOC_DP1 ||
#define OMNI_DEPRECATED(msg) [[deprecated(msg)]]                                                                     // | || [B.3.1] DP_23   ||
#elif (OMNI_COMPILER_GNU_LIKE > 0)                                                                                   // | || [B.3.1] DP_GNU  ||
/** @brief Mark superseded API with migration notice via GNU/Clang deprecated attribute. */                          // | || [B.3.1] DOC_DP2 ||
#define OMNI_DEPRECATED(msg) __attribute__((deprecated(msg)))                                                        // | || [B.3.1] DP_GN   ||
#else                                                                                                                // | || [B.3.1] DP_ELS  ||
/** @brief Empty deprecation fallback on minimal pre-C++14/non-GNU compilers. */                                     // | || [B.3.1] DOC_DP3 ||
#define OMNI_DEPRECATED(msg)                                                                                         // | || [B.3.1] DP_FB   ||
#endif                                                                                                               // | || [B.3.1] DP_E1   ||
#endif /* OMNI_DEPRECATED */                                                                                         // | || [B.3.1] DP_END  ||
#ifndef OMNI_SECTION                                                                                                 // | || [B.3.1] SC_IF   ||
#if (OMNI_ATTRS_HAS_SECTION_ATTR > 0)                                                                                // | || [B.3.1] SC_GNU  ||
/** @brief Place symbol into named ELF/PE/Mach-O linker section under GNU/Clang toolchains. */                       // | || [B.3.1] DOC_SC1 ||
#define OMNI_SECTION(name) __attribute__((section(name)))                                                            // | || [B.3.1] SC_GN   ||
#else                                                                                                                // | || [B.3.1] SC_EL   ||
/** @brief Empty linker section fallback when compiler lacks section placement attribute. */                         // | || [B.3.1] DOC_SC0 ||
#define OMNI_SECTION(name)                                                                                           // | || [B.3.1] SC_FB   ||
#endif                                                                                                               // | || [B.3.1] SC_E1   ||
#endif /* OMNI_SECTION */                                                                                            // | || [B.3.1] SC_END  ||
#ifndef OMNI_WEAK                                                                                                    // | || [B.3.1] WK_IF   ||
#if (OMNI_COMPILER_GNU_LIKE > 0)                                                                                     // | || [B.3.1] WK_GNU  ||
/** @brief Mark overridable hook symbol weak under GNU/Clang (for bare-metal BSP overrides). */                      // | || [B.3.1] DOC_WK1 ||
#define OMNI_WEAK __attribute__((weak))                                                                              // | || [B.3.1] WK_GN   ||
#else                                                                                                                // | || [B.3.1] WK_EL   ||
/** @brief Empty weak-symbol fallback on non-GNU toolchains. */                                                      // | || [B.3.1] DOC_WK0 ||
#define OMNI_WEAK                                                                                                    // | || [B.3.1] WK_FB   ||
#endif                                                                                                               // | || [B.3.1] WK_E1   ||
#endif /* OMNI_WEAK */                                                                                               // | || [B.3.1] WK_END  ||
#ifndef OMNI_USED                                                                                                    // | || [B.3.1] US_IF   ||
#if (OMNI_COMPILER_GNU_LIKE > 0)                                                                                     // | || [B.3.1] US_GNU  ||
/** @brief Pin linker-retained table or boot entry symbol against dead-code elimination. */                          // | || [B.3.1] DOC_US1 ||
#define OMNI_USED __attribute__((used))                                                                              // | || [B.3.1] US_GN   ||
#else                                                                                                                // | || [B.3.1] US_EL   ||
/** @brief Empty used-symbol fallback on non-GNU toolchains. */                                                      // | || [B.3.1] DOC_US0 ||
#define OMNI_USED                                                                                                    // | || [B.3.1] US_FB   ||
#endif                                                                                                               // | || [B.3.1] US_E1   ||
#endif /* OMNI_USED */                                                                                               // | || [B.3.1] US_END  ||
#ifndef OMNI_UNREACHABLE                                                                                             // | || [B.3.1] UR_IF   ||
#if (OMNI_ATTRS_HAS_BUILTIN_UNREACHABLE > 0)                                                                         // | || [B.3.1] UR_BI   ||
/** @brief Mark statically unreachable control-flow point via __builtin_unreachable(). */                            // | || [B.3.1] DOC_UR1 ||
#define OMNI_UNREACHABLE() __builtin_unreachable()                                                                   // | || [B.3.1] UR_GN   ||
#elif (OMNI_ATTRS_COMPILER_MSVC > 0)                                                                                 // | || [B.3.1] UR_MS   ||
/** @brief Mark statically unreachable control-flow point under MSVC via __assume(0). */                             // | || [B.3.1] DOC_UR2 ||
#define OMNI_UNREACHABLE() __assume(0)                                                                               // | || [B.3.1] UR_MV   ||
#else                                                                                                                // | || [B.3.1] UR_EL   ||
/** @brief Portable infinite trap loop fallback for unreachable control-flow endpoints. */                           // | || [B.3.1] DOC_UR0 ||
#define OMNI_UNREACHABLE() for (;;) {}                                                                               // | || [B.3.1] UR_FB   ||
#endif                                                                                                               // | || [B.3.1] UR_E1   ||
#endif /* OMNI_UNREACHABLE */                                                                                        // | || [B.3.1] UR_END  ||
// || | ---[ B.3.2: Monotone T4 Meet Operator & Pure Protocol Status Selector ]---------------------------------------- | || [B.3.2] SELECT  ||
/** @brief Combine two T4 attribute states via meet-semilattice (-2 < -1 < 0 < +1). */                               // | || [B.3.2] DOC_MET ||
OMNI_NODISCARD static inline enum omnicode_attrs_status                                                              // | || [B.3.2] RET_MET ||
omni_attrs_t4_meet(enum omnicode_attrs_status a, enum omnicode_attrs_status b) OMNI_NOEXCEPT {                       // | || [B.3.2] FN_MET  ||
  if (((int)a <= (int)OMNI_ATTRS_HALT) || ((int)b <= (int)OMNI_ATTRS_HALT)) {                                        // | || [B.3.2] MT_HLT  ||
    return OMNI_ATTRS_HALT;                                                                                          // | || [B.3.2] MT_RH   ||
  }                                                                                                                  // | || [B.3.2] MT_EH   ||
  if (((int)a == (int)OMNI_ATTRS_ROLLBACK) || ((int)b == (int)OMNI_ATTRS_ROLLBACK)) {                                // | || [B.3.2] MT_RBK  ||
    return OMNI_ATTRS_ROLLBACK;                                                                                      // | || [B.3.2] MT_RR   ||
  }                                                                                                                  // | || [B.3.2] MT_ER   ||
  if (((int)a == (int)OMNI_ATTRS_AWAIT) || ((int)b == (int)OMNI_ATTRS_AWAIT)) {                                      // | || [B.3.2] MT_AWT  ||
    return OMNI_ATTRS_AWAIT;                                                                                         // | || [B.3.2] MT_RA   ||
  }                                                                                                                  // | || [B.3.2] MT_EA   ||
  return OMNI_ATTRS_PROCEED;                                                                                       // ==| || [B.3.2] MET_MIN ||
}                                                                                                                    // | || [B.3.2] END_MET ||
/** @brief Evaluate pure quad-state T4 attribute status (+1/0/-1/-2) over optional cfg card. */                      // | || [B.3.2] DOC_PRO ||
OMNI_NODISCARD static inline enum omnicode_attrs_status                                                              // | || [B.3.2] RET_PRO ||
omni_attrs_protocol_status(const omnicode_attrs_cfg_t *cfg) OMNI_NOEXCEPT {                                          // | || [B.3.2] FN_PRO  ||
  omnicode_attrs_cfg_t resolved;                                                                                     // | || [B.3.2] CFG_LOC ||
  omnicode_attrs_source_t src;                                                                                       // | || [B.3.2] SRC_LOC ||
  return omni_attrs_resolve_cfg(cfg, &resolved, &src);                                                             // ==| || [B.3.2] COMPOSE ||
}                                                                                                                    // | || [B.3.2] END_PRO ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Gives every compiler one consistent set of alignment, warning, and branch hints while  : || [B.4] HUMAN     ||
// ||   :   checking requested alignment sizes safely before touching caller memory.                                    : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure Y-Space lowering all 15 Leaf 1 attributes solely from Block 2      : || [B.4] ENGINE    ||
// ||   :   latches (zero raw vendor #ifs), paired with atomic OMNI_RESTRICT T4 alignment/capability resolvers.         : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | archetype=operational | subsystems=3 | zero_heap=true | omni_null=true        : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Attrs 4x4 State Bench     | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Assert | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Attributes 4x4 State Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ]---+ || [A.0] QA_INDEX  ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 1 T4 bench (domain=prelude | subsystems=3).  | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   Always Pass   : 9 OMNI_STATIC_ASSERT pins & sec1_always_pass (+1/0/-1/NULL intake gate).  | || [A.0] ITEM_1    ||
// || | - [A.2]    [VALIDATE] Never Fail    : Fault-inversion (-1 rollback vs -2 halt), atomic sinks & self_audit().    | || [A.0] ITEM_2    ||
// || | - [A.3]    [ASSERT]   Live Relations: Live O.4.3 latch-to-mask parity, provenance & step-down assertions.       | || [A.0] ITEM_3    ||
// || | - [A.4]    [EMERGE]   1-Layer Up    : Pow2 0..129 edges, elasticity, triad/cells seam, 4-Signal Quad & DAR_MAP. | || [A.0] ITEM_4    ||
// || | - [A.5]    [PROOF]    Proof Sheet   : CPI-<->-SI transducers, macro_clarity(), audit_verdict() & Proof Sheet.   | || [A.0] ITEM_5    ||
// || | - [A.6]    [WHY]      WHY/Contract  : Z=-1 dual WHY & honest 21-key @audit_contract (`AUDIT --> CLOSING`).      | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static ABI, Pow2 Corridor & T4 Lattice Pins) | Z=0 ALWAYS_PASS ]-----+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 9 zero-cost OMNI_STATIC_ASSERT calipers + sec1_always_pass() over O.3..O.4 walls & 15 macros. | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Any broken ALIGNOF, pow2 corridor, Rev 5 skew, or Leaf 0 baton fracture must halt at compile/t0.    | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 lowers across C99..C23 & C++11..23; A.1.2 dogfoods ALIGNAS/FALLTHROUGH/LIKELY/MAYBE_UNUSED.   | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (9 static pins + 16B stack slot + Leaf 0 baton clean) | 0=AWAIT (O.4.1 injected hold)   | || [A.1] T4_COND1  ||
// || | T4_COND A.1+ -1=ROLLBACK (corridor ordering skew) | NULL=HALT (Leaf 0 unready, Rev 5, slot align, or fall break)| || [A.1] T4_COND2  ||
// || | ---[ A.1.1: Nine Compile-Time Attribute, Corridor, Cap Mask, 8B/20B POD & Twin-Rail Lattice Calipers ]--------- | || [A.1.1] PINS    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] ALN_OPN ||
    (OMNI_ALIGNOF(uint8_t) == 1U) && (OMNI_ALIGNOF(uint32_t) >= 1U)                                                  // | || [A.1.1] ALN_A   ||
        && (OMNI_ALIGNOF(uint64_t) <= sizeof(uint64_t))                                                              // | || [A.1.1] ALN_B   ||
        && (OMNI_OFFSETOF(omnicode_attrs_cfg_t, req_align) == 4U)                                                    // | || [A.1.1] ALN_OF1 ||
        && (OMNI_OFFSETOF(omnicode_attrs_cfg_t, cap_mask) == 6U),                                                    // | || [A.1.1] ALN_OF2 ||
    prelude_attrs_alignof_pin, "OMNI_ALIGNOF and OMNI_OFFSETOF scalar/POD bounds must hold"                          // | || [A.1.1] ALN_MSG ||
);                                                                                                                 // ==| || [A.1.1] ALN_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] LKL_OPN ||
    (OMNI_LIKELY(1) == 1) && (OMNI_UNLIKELY(0) == 0),                                                                // | || [A.1.1] LKL_A   ||
    prelude_attrs_likely_pin, "OMNI_LIKELY and OMNI_UNLIKELY must preserve truth polarity cleanly"                   // | || [A.1.1] LKL_MSG ||
);                                                                                                                 // ==| || [A.1.1] LKL_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] REV_OPN ||
    (OMNI_ATTRS_INTERFACE_REV == OMNI_U_CONST(5)) && (OMNI_PRELUDE_ATTRS_REV == OMNI_U_CONST(5)),                    // | || [A.1.1] REV_A   ||
    prelude_attrs_rev_pin, "Floor 0 Leaf 1 attrs must preserve Rev 5 ABI parity"                                     // | || [A.1.1] REV_MSG ||
);                                                                                                                 // ==| || [A.1.1] REV_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] PW2_OPN ||
    OMNI_ATTRS_IS_POW2_ALIGN((int)OMNI_ATTRS_MIN_ALIGN)                                                              // | || [A.1.1] PW2_A   ||
        && OMNI_ATTRS_IS_POW2_ALIGN((int)OMNI_ATTRS_IDEAL_ALIGN)                                                     // | || [A.1.1] PW2_B   ||
        && OMNI_ATTRS_IS_POW2_ALIGN((int)OMNI_ATTRS_MAX_ALIGN)                                                       // | || [A.1.1] PW2_C   ||
        && OMNI_ATTRS_IS_POW2_ALIGN((int)OMNI_ATTRS_AXIOM_ALIGN_SLOT)                                                // | || [A.1.1] PW2_SL  ||
        && (OMNI_ATTRS_MIN_ALIGN <= OMNI_ATTRS_IDEAL_ALIGN)                                                          // | || [A.1.1] PW2_D   ||
        && (OMNI_ATTRS_IDEAL_ALIGN <= OMNI_ATTRS_MAX_ALIGN),                                                         // | || [A.1.1] PW2_E   ||
    prelude_attrs_rungs_pow2_pin, "Alignment rungs must be ordered powers of two within [1..4096]"                   // | || [A.1.1] PW2_MSG ||
);                                                                                                                 // ==| || [A.1.1] PW2_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] CAP_OPN ||
    ((unsigned int)OMNI_ATTRS_TIER_MASK <= (unsigned int)OMNI_ATTRS_CAP_MASK_ALL)                                    // | || [A.1.1] CAP_A   ||
        && (OMNI_ATTRS_BATON_BIT == OMNI_U_CONST(2))                                                                 // | || [A.1.1] CAP_B   ||
        && (OMNI_ATTRS_CUMULATIVE_MASK == OMNI_U_CONST(3)),                                                          // | || [A.1.1] CAP_C   ||
    prelude_attrs_cap_baton_pin, "4-lane capability mask and Floor 0 baton mask 0x03 must hold"                      // | || [A.1.1] CAP_MSG ||
);                                                                                                                 // ==| || [A.1.1] CAP_PIN ||
OMNI_STATIC_ASSERT(sizeof(omnicode_attrs_cfg_t) == OMNI_ATTRS_CFG_BYTES, attrs_pod_cfg_8b, "8B");                    // | || [A.1.1] POD_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] FC_OPN  ||
    sizeof(omnicode_attrs_flight_card_t) == OMNI_ATTRS_FLIGHT_CARD_BYTES,                                            // | || [A.1.1] FC_SZ   ||
    attrs_flight_card_20b, "Attrs Flight Card POD must equal 20B with zero padding"                                  // | || [A.1.1] FC_MSG  ||
);                                                                                                                 // ==| || [A.1.1] FC_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SI_OPN  ||
    (OMNI_ATTRS_HALT == -2) && (OMNI_ATTRS_ROLLBACK == -1)                                                           // | || [A.1.1] SI_NEG  ||
        && (OMNI_ATTRS_AWAIT == 0) && (OMNI_ATTRS_PROCEED == 1),                                                     // | || [A.1.1] SI_POS  ||
    prelude_attrs_si_lattice_pin, "-SI T4 lattice order (-2 < -1 < 0 < +1) must stay pinned"                         // | || [A.1.1] SI_MSG  ||
);                                                                                                                 // ==| || [A.1.1] SI_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] CPI_OPN ||
    (OMNI_ATTRS_CPI_TRIP == -2) && (OMNI_ATTRS_CPI_THROW == -1)                                                      // | || [A.1.1] CPI_NEG ||
        && (OMNI_ATTRS_CPI_CATCH == 0) && (OMNI_ATTRS_CPI_CLEAR == 1),                                               // | || [A.1.1] CPI_POS ||
    prelude_attrs_cpi_lattice_pin, "CPI- clarity lattice order (-2 < -1 < 0 < +1) must stay pinned"                  // | || [A.1.1] CPI_MSG ||
);                                                                                                                 // ==| || [A.1.1] CPI_PIN ||
// || | ---[ A.1.2: Section 1 Always-Pass Intake & Live Attribute Dogfood Evaluator ]---------------------------------- | || [A.1.2] SEC1_EV ||
/** @brief Evaluate Section 1 Leaf 1 health, 16B stack ALIGNAS & Leaf 0 baton. @return T4 status. */                 // | || [A.1.2] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_attrs_status                                                              // | || [A.1.2] RET_S1  ||
omni_attrs_sec1_always_pass(bool allow_injected_proceed) OMNI_NOEXCEPT {                                             // | || [A.1.2] FN_S1   ||
  OMNI_ALIGNAS(OMNI_ATTRS_AXIOM_ALIGN_SLOT) uint8_t slot[OMNI_ATTRS_AXIOM_ALIGN_SLOT];                               // | || [A.1.2] ALN_SLT ||
  OMNI_MAYBE_UNUSED uint32_t mu_probe = 0U;                                                                          // | || [A.1.2] MU_PRB  ||
  OMNI_UNUSED uint32_t un_probe = 1U;                                                                                // | || [A.1.2] UN_PRB  ||
  uint32_t acc = 0U;                                                                                                 // | || [A.1.2] ACC_VAR ||
  const uintptr_t addr = (uintptr_t)&slot[0];                                                                        // | || [A.1.2] ADR_VAR ||
  const uint32_t rev = (uint32_t)OMNI_PRELUDE_ATTRS_REV;                                                             // | || [A.1.2] S1_REV  ||
  const uint32_t dia_seal = (uint32_t)OMNI_PRELUDE_DIALECT_SEALED;                                                   // | || [A.1.2] S1_DIA  ||
  const uint16_t min_a = (uint16_t)OMNI_ATTRS_MIN_ALIGN;                                                             // | || [A.1.2] S1_MIN  ||
  const uint16_t idl_a = (uint16_t)OMNI_ATTRS_IDEAL_ALIGN;                                                           // | || [A.1.2] S1_IDL  ||
  const uint16_t max_a = (uint16_t)OMNI_ATTRS_MAX_ALIGN;                                                             // | || [A.1.2] S1_MAX  ||
  const bool injected = (OMNI_ATTRS_CFG_INJECTED > 0);                                                               // | || [A.1.2] S1_INJ  ||
  const bool enforced_aln = (OMNI_ATTRS_HAS_STD_ALIGN > 0) || (OMNI_COMPILER_GNU_LIKE > 0);                          // | || [A.1.2] S1_ENF  ||
  const uintptr_t aln_mask = (uintptr_t)OMNI_ATTRS_AXIOM_ALIGN_SLOT - (uintptr_t)1U;                                 // | || [A.1.2] S1_AMK  ||
  const bool aln_ok = ((addr & aln_mask) == (uintptr_t)0U);                                                          // | || [A.1.2] S1_ALN  ||
  bool bad_base;                                                                                                     // | || [A.1.2] S1_BAD  ||
  slot[0] = (uint8_t)0xA5U;                                                                                          // | || [A.1.2] SLT_IN  ||
  slot[OMNI_ATTRS_AXIOM_ALIGN_SLOT - 1] = (uint8_t)0x5AU;                                                            // | || [A.1.2] SLT_TL  ||
  switch (slot[0] & 1U) {                                                                                            // | || [A.1.2] SW_OPN  ||
    case 1U:                                                                                                         // | || [A.1.2] SW_C1   ||
      acc += 1U;                                                                                                     // | || [A.1.2] SW_AD1  ||
      OMNI_FALLTHROUGH;                                                                                              // | || [A.1.2] SW_FT   ||
    default:                                                                                                         // | || [A.1.2] SW_DEF  ||
      acc += 2U;                                                                                                     // | || [A.1.2] SW_AD2  ||
      break;                                                                                                         // | || [A.1.2] SW_BRK  ||
  }                                                                                                                  // | || [A.1.2] SW_END  ||
  bad_base = (dia_seal == 0U) || (rev != (uint32_t)OMNI_ATTRS_AXIOM_REV)                                             // | || [A.1.2] S1_HB1  ||
      || (acc != 3U) || (slot[OMNI_ATTRS_AXIOM_ALIGN_SLOT - 1] != (uint8_t)0x5AU)                                    // | || [A.1.2] S1_HB2  ||
      || (OMNI_ARRAY_LEN(slot) != (size_t)OMNI_ATTRS_AXIOM_ALIGN_SLOT)                                               // | || [A.1.2] S1_ARL  ||
      || (OMNI_LIKELY(1) == 0) || (OMNI_UNLIKELY(0) != 0) || (enforced_aln && !aln_ok);                              // | || [A.1.2] S1_HB3  ||
  if (bad_base) {                                                                                                    // | || [A.1.2] S1_HIF  ||
    return OMNI_ATTRS_HALT;                                                                                        // ==| || [A.1.2] S1_HLT  ||
  }                                                                                                                  // | || [A.1.2] S1_HEN  ||
  if (!omni_attrs_is_valid_align(idl_a) || (idl_a < min_a) || (idl_a > max_a)) {                                     // | || [A.1.2] S1_RIF  ||
    return OMNI_ATTRS_ROLLBACK;                                                                                      // | || [A.1.2] S1_RBK  ||
  }                                                                                                                  // | || [A.1.2] S1_REN  ||
  if ((!enforced_aln && !aln_ok) || (injected && !allow_injected_proceed)) {                                         // | || [A.1.2] S1_AIF  ||
    return OMNI_ATTRS_AWAIT;                                                                                         // | || [A.1.2] S1_AWT  ||
  }                                                                                                                  // | || [A.1.2] S1_AEN  ||
  return OMNI_ATTRS_PROCEED;                                                                                       // ==| || [A.1.2] S1_OK   ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Fault Inversion & Atomic Sink Guard) | Z=0 NEVER_FAIL ]-------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Injects hostile void/poison (-2) & null/rev/pow2/bounds/cap (-1) cards and checks sink immutability.| || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves Block 3 separates unrecoverable HALT from recoverable ROLLBACK without mutating caller RAM.  | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 runs stack-only sec2_never_fail(), T4 self_audit() & legacy bool omni_prelude_attrs_self.     | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (HALT traps==-2, ROLLBACK traps==-1, sinks untouched) | 0=AWAIT (OMNI_NULL yields 0)    | || [A.2] T4_COND1  ||
// || | T4_COND A.2+ -1=ROLLBACK (fault class skew) | NULL=HALT (poison trap passed >=0 or mutated caller stack sink)   | || [A.2] T4_COND2  ||
// || | ---[ A.2.1: Stack-Only Fault Inversion, Atomic Sink Non-Mutation & Self-Audit Bridge ]------------------------- | || [A.2.1] AUDIT   ||
/** @brief Probe -2 HALT vs -1 ROLLBACK inversion & atomic sink immutability. @return T4 verdict. */                 // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_attrs_status                                                              // | || [A.2.1] RET_S2  ||
omni_attrs_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                     // | || [A.2.1] FN_S2   ||
  const omnicode_attrs_cfg_t seed = OMNI_ATTRS_DEFAULT_CFG;                                                          // | || [A.2.1] SEED    ||
  const uint16_t max_a = (uint16_t)OMNI_ATTRS_MAX_ALIGN;                                                             // | || [A.2.1] MAX_A   ||
  const uint16_t abs_max = (uint16_t)OMNI_ATTRS_AXIOM_ALIGN_ABS_MAX;                                                 // | || [A.2.1] ABS_MX  ||
  const uint16_t one16 = (uint16_t)OMNI_U_CONST(1);                                                                  // | || [A.2.1] ONE16   ||
  omnicode_attrs_cfg_t guard_cfg = seed;                                                                             // | || [A.2.1] GRD_CF  ||
  omnicode_attrs_cfg_t tmp_cfg = seed;                                                                               // | || [A.2.1] TMP_CF  ||
  omnicode_attrs_source_t guard_src = OMNI_ATTRS_SRC_DATA;                                                           // | || [A.2.1] GRD_SR  ||
  omnicode_attrs_cfg_t zero_void;                                                                                    // | || [A.2.1] ZV_DCL  ||
  omnicode_attrs_cfg_t poison_aln;                                                                                   // | || [A.2.1] PA_DCL  ||
  omnicode_attrs_cfg_t poison_cap;                                                                                   // | || [A.2.1] PC_DCL  ||
  omnicode_attrs_cfg_t stale_cfg;                                                                                    // | || [A.2.1] ST_DCL  ||
  omnicode_attrs_cfg_t bad_pow2;                                                                                     // | || [A.2.1] BP_DCL  ||
  omnicode_attrs_cfg_t over_aln;                                                                                     // | || [A.2.1] OA_DCL  ||
  omnicode_attrs_cfg_t bad_cap;                                                                                      // | || [A.2.1] BC_DCL  ||
  enum omnicode_attrs_status h1;                                                                                     // | || [A.2.1] H1_VAR  ||
  enum omnicode_attrs_status h2;                                                                                     // | || [A.2.1] H2_VAR  ||
  enum omnicode_attrs_status h3;                                                                                     // | || [A.2.1] H3_VAR  ||
  enum omnicode_attrs_status h4;                                                                                     // | || [A.2.1] H4_VAR  ||
  bool rbk_ok;                                                                                                       // | || [A.2.1] RBK_OK  ||
  bool opt_ok;                                                                                                       // | || [A.2.1] OPT_OK  ||
  bool sink_ok;                                                                                                      // | || [A.2.1] SNK_OK  ||
  zero_void.version_tag = 0U;                                                                                        // | || [A.2.1] ZV_V    ||
  zero_void.req_align = 0U;                                                                                          // | || [A.2.1] ZV_A    ||
  zero_void.cap_mask = 0U;                                                                                           // | || [A.2.1] ZV_C    ||
  poison_aln.version_tag = (uint32_t)OMNI_ATTRS_AXIOM_REV;                                                           // | || [A.2.1] PA_V    ||
  poison_aln.req_align = OMNI_ATTRS_VOID_ALIGN16;                                                                    // | || [A.2.1] PA_A    ||
  poison_aln.cap_mask = 0U;                                                                                          // | || [A.2.1] PA_C    ||
  poison_cap.version_tag = (uint32_t)OMNI_ATTRS_AXIOM_REV;                                                           // | || [A.2.1] PC_V    ||
  poison_cap.req_align = seed.req_align;                                                                             // | || [A.2.1] PC_A    ||
  poison_cap.cap_mask = OMNI_ATTRS_VOID_ALIGN16;                                                                     // | || [A.2.1] PC_C    ||
  stale_cfg.version_tag = OMNI_ATTRS_STALE_REV4;                                                                     // | || [A.2.1] ST_V    ||
  stale_cfg.req_align = seed.req_align;                                                                              // | || [A.2.1] ST_A    ||
  stale_cfg.cap_mask = seed.cap_mask;                                                                                // | || [A.2.1] ST_C    ||
  bad_pow2.version_tag = (uint32_t)OMNI_ATTRS_AXIOM_REV;                                                             // | || [A.2.1] BP_V    ||
  bad_pow2.req_align = OMNI_ATTRS_BAD_ALIGN12;                                                                       // | || [A.2.1] BP_A    ||
  bad_pow2.cap_mask = seed.cap_mask;                                                                                 // | || [A.2.1] BP_C    ||
  over_aln.version_tag = (uint32_t)OMNI_ATTRS_AXIOM_REV;                                                             // | || [A.2.1] OA_V    ||
  over_aln.req_align = (max_a < abs_max) ? abs_max : (uint16_t)(abs_max + one16);                                    // | || [A.2.1] OA_A    ||
  over_aln.cap_mask = seed.cap_mask;                                                                                 // | || [A.2.1] OA_C    ||
  bad_cap.version_tag = (uint32_t)OMNI_ATTRS_AXIOM_REV;                                                              // | || [A.2.1] BC_V    ||
  bad_cap.req_align = seed.req_align;                                                                                // | || [A.2.1] BC_A    ||
  bad_cap.cap_mask = (uint16_t)((unsigned int)OMNI_ATTRS_AXIOM_CAP_ALL + 1U);                                        // | || [A.2.1] BC_C    ||
  h1 = omni_attrs_validate_cfg(&zero_void);                                                                          // | || [A.2.1] RUN_H1  ||
  h2 = omni_attrs_resolve_cfg(&poison_aln, &guard_cfg, &guard_src);                                                  // | || [A.2.1] RUN_H2  ||
  h3 = omni_attrs_protocol_status(&poison_cap);                                                                      // | || [A.2.1] RUN_H3  ||
  h4 = omni_attrs_resolve_cfg(&poison_aln, OMNI_NULL, &guard_src);                                                   // | || [A.2.1] RUN_H4  ||
  rbk_ok = (omni_attrs_validate_cfg(OMNI_NULL) == OMNI_ATTRS_ROLLBACK)                                               // | || [A.2.1] RBK_1   ||
      && (omni_attrs_resolve_cfg(OMNI_NULL, OMNI_NULL, &guard_src) == OMNI_ATTRS_ROLLBACK)                           // | || [A.2.1] RBK_2   ||
      && (omni_attrs_resolve_cfg(&stale_cfg, &guard_cfg, &guard_src) == OMNI_ATTRS_ROLLBACK)                         // | || [A.2.1] RBK_3   ||
      && (omni_attrs_resolve_cfg(&bad_pow2, &guard_cfg, &guard_src) == OMNI_ATTRS_ROLLBACK)                          // | || [A.2.1] RBK_4   ||
      && (omni_attrs_resolve_cfg(&over_aln, &guard_cfg, &guard_src) == OMNI_ATTRS_ROLLBACK)                          // | || [A.2.1] RBK_5   ||
      && (omni_attrs_resolve_cfg(&bad_cap, &guard_cfg, &guard_src) == OMNI_ATTRS_ROLLBACK);                          // | || [A.2.1] RBK_6   ||
  opt_ok = (omni_attrs_protocol_status(OMNI_NULL) == OMNI_ATTRS_AWAIT)                                               // | || [A.2.1] OPT_1   ||
      && (omni_attrs_resolve_cfg(OMNI_NULL, &tmp_cfg, OMNI_NULL) == OMNI_ATTRS_AWAIT)                                // | || [A.2.1] OPT_2   ||
      && (tmp_cfg.req_align == seed.req_align);                                                                      // | || [A.2.1] OPT_3   ||
  sink_ok = (guard_cfg.version_tag == seed.version_tag) && (guard_cfg.req_align == seed.req_align)                   // | || [A.2.1] SNK_1   ||
      && (guard_cfg.cap_mask == seed.cap_mask) && (guard_src == OMNI_ATTRS_SRC_DATA);                                // | || [A.2.1] SNK_2   ||
  if (!sink_ok || (h1 >= OMNI_ATTRS_AWAIT) || (h2 >= OMNI_ATTRS_AWAIT)                                               // | || [A.2.1] HLT_CK1 ||
      || (h3 >= OMNI_ATTRS_AWAIT) || (h4 >= OMNI_ATTRS_AWAIT)) {                                                     // | || [A.2.1] HLT_CK2 ||
    return OMNI_ATTRS_HALT;                                                                                        // ==| || [A.2.1] S2_HLT  ||
  }                                                                                                                  // | || [A.2.1] HLT_EN  ||
  if ((h1 != OMNI_ATTRS_HALT) || (h2 != OMNI_ATTRS_HALT) || (h3 != OMNI_ATTRS_HALT)                                  // | || [A.2.1] RBK_IF1 ||
      || (h4 != OMNI_ATTRS_HALT) || !rbk_ok || !opt_ok) {                                                            // | || [A.2.1] RBK_IF2 ||
    return OMNI_ATTRS_ROLLBACK;                                                                                      // | || [A.2.1] S2_RBK  ||
  }                                                                                                                  // | || [A.2.1] RBK_EN  ||
  return OMNI_ATTRS_PROCEED;                                                                                       // ==| || [A.2.1] S2_OK   ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Run quad-state T4 attribute self-audit combining Section 1 & Section 2 via T4 meet. */                    // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline enum omnicode_attrs_status                                                              // | || [A.2.1] RET_SA  ||
omni_attrs_self_audit(void) OMNI_NOEXCEPT {                                                                          // | || [A.2.1] FN_SA   ||
  return omni_attrs_t4_meet(omni_attrs_sec1_always_pass(true), omni_attrs_sec2_never_fail());                      // ==| || [A.2.1] SA_MEET ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
/** @brief Legacy bool self-audit bridge for Floor 0 triad.h and prelude.h consumers. */                             // | || [A.2.1] DOC_LEG ||
OMNI_NODISCARD static inline bool                                                                                    // | || [A.2.1] RET_LEG ||
omni_prelude_attrs_self_audit(void) OMNI_NOEXCEPT {                                                                  // | || [A.2.1] FN_LEG  ||
  return omni_prelude_dialect_self_audit()                                                                           // | || [A.2.1] LEG_RT1 ||
      && (omni_attrs_self_audit() == OMNI_ATTRS_PROCEED);                                                          // ==| || [A.2.1] LEG_RT2 ||
}                                                                                                                    // | || [A.2.1] END_LEG ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Relational Assertions & State-Machine Gate | AUDIT --> CLOSING ]-------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Checks live O.4.3 latch-to-mask equations, resolve_cfg provenance & step-down/over-cap transitions. | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Dynamic relational checks stop silent -D align override drift or capability lies before Block 5.    | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 guards pre-triad Leaf 1 natively; Leaf 2 triad.h lifts these 4 exits into Catch/Throw/Wire.   | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (active match -> +1 SRC_DATA & latches==mask) | 0=AWAIT (NULL fallback or step-down)    | || [A.3] T4_COND1  ||
// || | T4_COND A.3+ -1=ROLLBACK (provenance drift, over-cap, out-of-corridor) | NULL=HALT (self_audit!=+1/latch skew)  | || [A.3] T4_COND2  ||
// || | ---[ A.3.1: Live Capability-Latch Coherence, Provenance Parity & Elasticity Gate ]----------------------------- | || [A.3.1] GATE    ||
/** @brief Single-pass core relational gate taking precomputed sec2_ok & optional sinks. */                          // | || [A.3.1] DOC_S3C ||
OMNI_NODISCARD static inline enum omnicode_attrs_status omni_attrs_sec3_core_(                                       // | || [A.3.1] FN_S3C  ||
    const omnicode_attrs_cfg_t *probe_cfg, omnicode_attrs_source_t caller_src, bool sec2_ok,                         // | || [A.3.1] S3C_P1  ||
    omnicode_attrs_cfg_t *OMNI_RESTRICT out_res, omnicode_attrs_source_t *OMNI_RESTRICT out_src                      // | || [A.3.1] S3C_P2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] S3C_OPN ||
  const uint16_t cxx_t = (uint16_t)OMNI_CXX_STD_TIER;                                                                // | || [A.3.1] CXX_T   ||
  const unsigned int tmask = (unsigned int)OMNI_ATTRS_TIER_MASK;                                                     // | || [A.3.1] TMASK   ||
  const omnicode_attrs_cfg_t def_cfg = OMNI_ATTRS_DEFAULT_CFG;                                                       // | || [A.3.1] DEF_CF  ||
  const bool latch_ok = (((tmask & 1U) != 0U) == (OMNI_ATTRS_HAS_STD_ATTR17 != 0))                                   // | || [A.3.1] LAT_1   ||
      && (((tmask & 2U) != 0U) == (OMNI_ATTRS_HAS_STD_ALIGN != 0))                                                   // | || [A.3.1] LAT_2   ||
      && (((tmask & 4U) != 0U) == (OMNI_COMPILER_GNU_LIKE != 0))                                                     // | || [A.3.1] LAT_3   ||
      && (((tmask & 8U) != 0U) == (OMNI_ATTRS_HAS_BUILTIN_EXPECT != 0))                                              // | || [A.3.1] LAT_4   ||
      && ((OMNI_ATTRS_HAS_STD_ALIGN != 0) == ((OMNI_LANG_CPP != 0) || (OMNI_LANG_C11 != 0)))                         // | || [A.3.1] LAT_5   ||
      && ((OMNI_ATTRS_HAS_STD_ATTR17 != 0)                                                                           // | || [A.3.1] LAT_6A  ||
          == ((cxx_t >= (uint16_t)OMNI_U_CONST(17)) || (OMNI_LANG_C23 != 0)))                                        // | || [A.3.1] LAT_6B  ||
      && ((OMNI_ATTRS_HAS_STD_DEPRECATED != 0)                                                                       // | || [A.3.1] LAT_7A  ||
          == ((cxx_t >= (uint16_t)OMNI_U_CONST(14)) || (OMNI_LANG_C23 != 0)));                                       // | || [A.3.1] LAT_7B  ||
  const enum omnicode_attrs_source exp_flb = (OMNI_ATTRS_CFG_INJECTED > 0)                                           // | || [A.3.1] EXP_F1  ||
      ? OMNI_ATTRS_SRC_CONFIG : OMNI_ATTRS_SRC_FALLBACK;                                                             // | || [A.3.1] EXP_F2  ||
  const bool sec1_ok = (omni_attrs_sec1_always_pass(true) == OMNI_ATTRS_PROCEED);                                    // | || [A.3.1] S1_OK   ||
  omnicode_attrs_cfg_t resolved;                                                                                     // | || [A.3.1] RES_CF  ||
  omnicode_attrs_source_t src = OMNI_ATTRS_SRC_FALLBACK;                                                             // | || [A.3.1] RES_SR  ||
  enum omnicode_attrs_status st;                                                                                     // | || [A.3.1] ST_VAR  ||
  bool prov_ok;                                                                                                      // | || [A.3.1] PRV_OK  ||
  if (!latch_ok || !sec1_ok || !sec2_ok) {                                                                           // | || [A.3.1] HLT_IF  ||
    return OMNI_ATTRS_HALT;                                                                                        // ==| || [A.3.1] S3_HLT  ||
  }                                                                                                                  // | || [A.3.1] HLT_EN  ||
  st = omni_attrs_resolve_cfg_from(probe_cfg, caller_src, &resolved, &src);                                          // | || [A.3.1] RES_RUN ||
  if ((st == OMNI_ATTRS_HALT) || (st == OMNI_ATTRS_ROLLBACK)) {                                                      // | || [A.3.1] ERR_IF  ||
    return st;                                                                                                       // | || [A.3.1] ERR_RT  ||
  }                                                                                                                  // | || [A.3.1] ERR_EN  ||
  if (probe_cfg != OMNI_NULL) {                                                                                      // | || [A.3.1] EXP_IF  ||
    const omnicode_attrs_source_t exp_src = omni_attrs_source_is_fallback(caller_src)                                // | || [A.3.1] PRV_S1  ||
        ? OMNI_ATTRS_SRC_DATA : caller_src;                                                                          // | || [A.3.1] PRV_S2  ||
    prov_ok = (src == exp_src) && (resolved.version_tag == probe_cfg->version_tag)                                   // | || [A.3.1] PRV_D1  ||
        && (resolved.req_align == probe_cfg->req_align)                                                              // | || [A.3.1] PRV_D2  ||
        && (resolved.cap_mask == probe_cfg->cap_mask);                                                               // | || [A.3.1] PRV_D3  ||
  } else {                                                                                                           // | || [A.3.1] FLB_EL  ||
    prov_ok = (src == exp_flb) && (resolved.version_tag == def_cfg.version_tag)                                      // | || [A.3.1] PRV_F1  ||
        && (resolved.req_align == def_cfg.req_align) && (resolved.cap_mask == def_cfg.cap_mask);                     // | || [A.3.1] PRV_F2  ||
  }                                                                                                                  // | || [A.3.1] PRV_EN  ||
  if (!prov_ok) {                                                                                                    // | || [A.3.1] PRV_BAD ||
    return OMNI_ATTRS_ROLLBACK;                                                                                      // | || [A.3.1] PRV_RBK ||
  }                                                                                                                  // | || [A.3.1] PRV_END ||
  if (out_res != OMNI_NULL) { *out_res = resolved; }                                                                 // | || [A.3.1] WR_RES  ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [A.3.1] WR_SRC  ||
  return st;                                                                                                       // ==| || [A.3.1] S3_RET  ||
}                                                                                                                    // | || [A.3.1] END_S3C ||
/**
 * @brief Run live relational attribute assertions returning quad-state T4 status (+1/0/-1/-2).
 * @param[in] probe_cfg Optional borrowed attribute descriptor (OMNI_NULL selects fallback rung).
 * @return PROCEED (+1 exact), AWAIT (0 fallback/step-down), ROLLBACK (-1 fault), or HALT (-2).
 */                                                                                                                  // | || [A.3.1] DOC_S3  ||
OMNI_NODISCARD static inline enum omnicode_attrs_status                                                              // | || [A.3.1] RET_S3  ||
omni_attrs_sec3_assertions(const omnicode_attrs_cfg_t *probe_cfg) OMNI_NOEXCEPT {                                    // | || [A.3.1] FN_S3   ||
  const bool sec2_ok = (omni_attrs_sec2_never_fail() == OMNI_ATTRS_PROCEED);                                         // | || [A.3.1] S3_S2   ||
  return omni_attrs_sec3_core_(probe_cfg, OMNI_ATTRS_SRC_DATA, sec2_ok,                                              // | || [A.3.1] S3_CA1  ||
      (omnicode_attrs_cfg_t *)OMNI_NULL, (omnicode_attrs_source_t *)OMNI_NULL);                                    // ==| || [A.3.1] S3_CA2  ||
}                                                                                                                    // | || [A.3.1] END_S3  ||
// || | Signal Deferral (Leaf 1 < Leaf 2 triad.h): A.3 implements exact +1/0/-1/-2 exits natively; triad.h wraps them.  | || [A.3.1] SIG_DEF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Pow2 Corridor Edges & DAR_MAP | Z=0 EMERGENCE ]-------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Probes pow2 0..129 alignment edges, elasticity step-down/over-cap/over-align & publishes DAR_MAP.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Non-pow2 leaks or bad step-down verdicts break triad.h, prelude.h & Floor 1 chassis/cells.h 1-up.   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 runs stack-only omni_attrs_edge_probe(); A.4.2 maps A.1..A.4 to O.x/B.x & error_codes.toml.   | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (pow2 edges + step-down/over-cap/over-align + seam clear) | 0=AWAIT (step-down hold)    | || [A.4] T4_COND1  ||
// || | T4_COND A.4+ -1=ROLLBACK (0/3/12/129 or over-cap leak) | NULL=HALT (poison card passed 1-up state gate)         | || [A.4] T4_COND2  ||
// || | ---[ A.4.1: Pow2 Alignment Corridor Edges, Capability Elasticity & 1-Layer-Up Probe ]-------------------------- | || [A.4.1] EDGE    ||
/** @brief Probe pow2 0..129 alignment bounds & 4-state cap convergence. @return T4 status. */                       // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_attrs_status                                                              // | || [A.4.1] RET_EDG ||
omni_attrs_edge_probe(void) OMNI_NOEXCEPT {                                                                          // | || [A.4.1] FN_EDG  ||
  const uint32_t rev5 = (uint32_t)OMNI_ATTRS_AXIOM_REV;                                                              // | || [A.4.1] REV5    ||
  const uint16_t min_a = (uint16_t)OMNI_ATTRS_MIN_ALIGN;                                                             // | || [A.4.1] MIN_A   ||
  const uint16_t idl_a = (uint16_t)OMNI_ATTRS_IDEAL_ALIGN;                                                           // | || [A.4.1] IDL_A   ||
  const uint16_t max_a = (uint16_t)OMNI_ATTRS_MAX_ALIGN;                                                             // | || [A.4.1] MAX_A   ||
  const uint16_t abs_max = (uint16_t)OMNI_ATTRS_AXIOM_ALIGN_ABS_MAX;                                                 // | || [A.4.1] ABS_MX  ||
  const unsigned int act_cap = (unsigned int)OMNI_ATTRS_TIER_MASK;                                                   // | || [A.4.1] ACT_CP  ||
  const unsigned int cap_all = (unsigned int)OMNI_ATTRS_AXIOM_CAP_ALL;                                               // | || [A.4.1] CAP_AL  ||
  const unsigned int miss_cap = (~act_cap) & cap_all;                                                                // | || [A.4.1] MIS_CP  ||
  const omnicode_attrs_cfg_t act_cfg = OMNI_ATTRS_DEFAULT_CFG;                                                       // | || [A.4.1] ACT_CF  ||
  const enum omnicode_attrs_status exp_flr = ((min_a < idl_a) || (act_cap > 0U))                                     // | || [A.4.1] EXP_F1  ||
      ? OMNI_ATTRS_AWAIT : OMNI_ATTRS_PROCEED;                                                                       // | || [A.4.1] EXP_F2  ||
  omnicode_attrs_cfg_t *const no_c = (omnicode_attrs_cfg_t *)OMNI_NULL;                                              // | || [A.4.1] NO_CFG  ||
  omnicode_attrs_source_t *const no_s = (omnicode_attrs_source_t *)OMNI_NULL;                                        // | || [A.4.1] NO_SRC  ||
  omnicode_attrs_cfg_t floor_cfg;                                                                                    // | || [A.4.1] FLR_CF  ||
  omnicode_attrs_cfg_t over_cap_cfg;                                                                                 // | || [A.4.1] OCP_CF  ||
  omnicode_attrs_cfg_t over_aln_cfg;                                                                                 // | || [A.4.1] OAL_CF  ||
  omnicode_attrs_cfg_t poison_cfg;                                                                                   // | || [A.4.1] PSN_CF  ||
  enum omnicode_attrs_status psn_st;                                                                                 // | || [A.4.1] PSN_ST  ||
  bool edges_ok;                                                                                                     // | || [A.4.1] EDG_OK  ||
  bool state_ok;                                                                                                     // | || [A.4.1] STT_OK  ||
  floor_cfg.version_tag = rev5;                                                                                      // | || [A.4.1] FLR_V   ||
  floor_cfg.req_align = min_a;                                                                                       // | || [A.4.1] FLR_A   ||
  floor_cfg.cap_mask = 0U;                                                                                           // | || [A.4.1] FLR_C   ||
  over_cap_cfg.version_tag = rev5;                                                                                   // | || [A.4.1] OCP_V   ||
  over_cap_cfg.req_align = idl_a;                                                                                    // | || [A.4.1] OCP_A   ||
  over_cap_cfg.cap_mask = (miss_cap != 0U) ? (uint16_t)miss_cap : (uint16_t)(cap_all + 1U);                          // | || [A.4.1] OCP_C   ||
  over_aln_cfg.version_tag = rev5;                                                                                   // | || [A.4.1] OAL_V   ||
  over_aln_cfg.req_align = (max_a < abs_max) ? abs_max : (uint16_t)((unsigned int)abs_max * 2U);                     // | || [A.4.1] OAL_A   ||
  over_aln_cfg.cap_mask = act_cfg.cap_mask;                                                                          // | || [A.4.1] OAL_C   ||
  poison_cfg.version_tag = rev5;                                                                                     // | || [A.4.1] PSN_V   ||
  poison_cfg.req_align = OMNI_ATTRS_VOID_ALIGN16;                                                                    // | || [A.4.1] PSN_A   ||
  poison_cfg.cap_mask = 0U;                                                                                          // | || [A.4.1] PSN_C   ||
  edges_ok = !omni_attrs_is_valid_align(0U)                                                                          // | || [A.4.1] E_ZERO  ||
      && omni_attrs_is_valid_align((uint16_t)OMNI_ATTRS_AXIOM_ALIGN_MIN)                                             // | || [A.4.1] E_MIN1  ||
      && !omni_attrs_is_valid_align((uint16_t)OMNI_U_CONST(3))                                                       // | || [A.4.1] E_ODD3  ||
      && !omni_attrs_is_valid_align(OMNI_ATTRS_BAD_ALIGN12)                                                          // | || [A.4.1] E_BAD12 ||
      && omni_attrs_is_valid_align((uint16_t)OMNI_ATTRS_AXIOM_ALIGN_SLOT)                                            // | || [A.4.1] E_SLT16 ||
      && omni_attrs_is_valid_align((uint16_t)OMNI_ATTRS_AXIOM_ALIGN_MAX)                                             // | || [A.4.1] E_MAX64 ||
      && omni_attrs_is_valid_align(abs_max)                                                                          // | || [A.4.1] E_ABS   ||
      && !omni_attrs_is_valid_align((uint16_t)(abs_max + (uint16_t)OMNI_U_CONST(1)));                                // | || [A.4.1] E_ABS1  ||
  psn_st = omni_attrs_sec3_core_(&poison_cfg, OMNI_ATTRS_SRC_DATA, true, no_c, no_s);                                // | || [A.4.1] RUN_PS  ||
  if (psn_st != OMNI_ATTRS_HALT) {                                                                                   // | || [A.4.1] PSN_IF  ||
    return OMNI_ATTRS_HALT;                                                                                        // ==| || [A.4.1] EDG_HLT ||
  }                                                                                                                  // | || [A.4.1] PSN_EN  ||
  state_ok =                                                                                                         // | || [A.4.1] ST_OPN  ||
      (omni_attrs_sec3_core_(&act_cfg, OMNI_ATTRS_SRC_DATA, true, no_c, no_s) == OMNI_ATTRS_PROCEED)                 // | || [A.4.1] ST_ACT  ||
      && (omni_attrs_sec3_core_(OMNI_NULL, OMNI_ATTRS_SRC_DATA, true, no_c, no_s)                                    // | || [A.4.1] ST_NUL1 ||
          == OMNI_ATTRS_AWAIT)                                                                                       // | || [A.4.1] ST_NUL2 ||
      && (omni_attrs_sec3_core_(&floor_cfg, OMNI_ATTRS_SRC_DATA, true, no_c, no_s) == exp_flr)                       // | || [A.4.1] ST_FLR  ||
      && (omni_attrs_sec3_core_(&over_cap_cfg, OMNI_ATTRS_SRC_DATA, true, no_c, no_s)                                // | || [A.4.1] ST_OCP1 ||
          == OMNI_ATTRS_ROLLBACK)                                                                                    // | || [A.4.1] ST_OCP2 ||
      && (omni_attrs_sec3_core_(&over_aln_cfg, OMNI_ATTRS_SRC_DATA, true, no_c, no_s)                                // | || [A.4.1] ST_OAL1 ||
          == OMNI_ATTRS_ROLLBACK);                                                                                   // | || [A.4.1] ST_OAL2 ||
  return (edges_ok && state_ok) ? OMNI_ATTRS_PROCEED : OMNI_ATTRS_ROLLBACK;                                        // ==| || [A.4.1] EDG_RET ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 1-Layer-Up Consumer Seam) ]------------- | || [A.4.2] DAR_MAP ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF9 ROLLBACK) | NULL:TRIPWIRE (0xF3 HALT)  | || [A.4.2] SIG_QUD ||
// || | DAR_MAP 1: sec=A.1 | target=attrs.h:O.3..O.4   | res=R20 | code=T0.F0.ATTRS.ERR_VOID_INTERFACE_REV | 0xFF       | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=attrs.h:B.1..B.2   | res=R10 | code=T0.F0.ATTRS.ERR_UPSTREAM_OR_SLOT16 | 0xF3       | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=attrs.h:resolve    | res=R15 | code=T0.F0.ATTRS.ERR_NON_POW2_OR_CAP_OOB | 0xF9      | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=triad.h+cells.h    | res=R5  | code=T0.F0.ATTRS.ERR_STALE_INTERFACE_REV | 0xFB      | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Twin-Rail Clarity & Composite Arbiter (AUDIT --> CLOSING) | Z=0 PROOF ]-+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes A.1..A.4 via omni_attrs_t4_meet(), CPI- Macro clarity & live VALID/SOUND Proof Sheet.   | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Macro CPI- ground clarity (CLEAR/CATCH/THROW/TRIP) distinct from Micro -SI request control.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exposes si<->cpi transducers, macro_clarity() over sec1/sec2/sec4 & 4-room audit_verdict().   | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Twin-Rail Transducers, Macro CPI- Clarity Evaluator & Composite Four-Section T4 Arbiter ]---------- | || [A.5.1] ARBITER ||
/** @brief Translate a -SI attribute control state into its corresponding CPI- clarity signal. */                    // | || [A.5.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_attrs_cpi_signal                                                          // | || [A.5.1] RET_S2C ||
omni_attrs_si_to_cpi(enum omnicode_attrs_status st) OMNI_NOEXCEPT {                                                  // | || [A.5.1] FN_S2C  ||
  if (st == OMNI_ATTRS_PROCEED) {                                                                                    // | || [A.5.1] S2C_P   ||
    return OMNI_ATTRS_CPI_CLEAR;                                                                                     // | || [A.5.1] S2C_CLR ||
  }                                                                                                                  // | || [A.5.1] S2C_EP  ||
  if (st == OMNI_ATTRS_AWAIT) {                                                                                      // | || [A.5.1] S2C_A   ||
    return OMNI_ATTRS_CPI_CATCH;                                                                                     // | || [A.5.1] S2C_CAT ||
  }                                                                                                                  // | || [A.5.1] S2C_EA  ||
  if (st == OMNI_ATTRS_ROLLBACK) {                                                                                   // | || [A.5.1] S2C_R   ||
    return OMNI_ATTRS_CPI_THROW;                                                                                     // | || [A.5.1] S2C_THW ||
  }                                                                                                                  // | || [A.5.1] S2C_ER  ||
  return OMNI_ATTRS_CPI_TRIP;                                                                                      // ==| || [A.5.1] S2C_TRP ||
}                                                                                                                    // | || [A.5.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI attribute control rail value. */                    // | || [A.5.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_attrs_status                                                              // | || [A.5.1] RET_C2S ||
omni_attrs_cpi_to_si(enum omnicode_attrs_cpi_signal sig) OMNI_NOEXCEPT {                                             // | || [A.5.1] FN_C2S  ||
  if (sig == OMNI_ATTRS_CPI_CLEAR) {                                                                                 // | || [A.5.1] C2S_C   ||
    return OMNI_ATTRS_PROCEED;                                                                                       // | || [A.5.1] C2S_PRD ||
  }                                                                                                                  // | || [A.5.1] C2S_EC  ||
  if (sig == OMNI_ATTRS_CPI_CATCH) {                                                                                 // | || [A.5.1] C2S_K   ||
    return OMNI_ATTRS_AWAIT;                                                                                         // | || [A.5.1] C2S_AWT ||
  }                                                                                                                  // | || [A.5.1] C2S_EK  ||
  if (sig == OMNI_ATTRS_CPI_THROW) {                                                                                 // | || [A.5.1] C2S_T   ||
    return OMNI_ATTRS_ROLLBACK;                                                                                      // | || [A.5.1] C2S_RBK ||
  }                                                                                                                  // | || [A.5.1] C2S_ET  ||
  return OMNI_ATTRS_HALT;                                                                                          // ==| || [A.5.1] C2S_HLT ||
}                                                                                                                    // | || [A.5.1] END_C2S ||
/** @brief Project already-computed sec1/sec2/sec4 ground meet onto Macro CPI- clarity rail. */                      // | || [A.5.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_attrs_cpi_signal                                                          // | || [A.5.1] RET_MFG ||
omni_attrs_macro_from_ground(enum omnicode_attrs_status s_ground) OMNI_NOEXCEPT {                                    // | || [A.5.1] FN_MFG  ||
  const bool injected = (OMNI_ATTRS_CFG_INJECTED > 0);                                                               // | || [A.5.1] MFG_INJ ||
  if ((s_ground == OMNI_ATTRS_PROCEED) && injected) {                                                                // | || [A.5.1] MFG_IF  ||
    return OMNI_ATTRS_CPI_CATCH;                                                                                     // | || [A.5.1] MFG_CAT ||
  }                                                                                                                  // | || [A.5.1] MFG_EIF ||
  return omni_attrs_si_to_cpi(s_ground);                                                                           // ==| || [A.5.1] MFG_RET ||
}                                                                                                                    // | || [A.5.1] END_MFG ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/sec4 on CPI- rail; catches overrides. */                     // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_attrs_cpi_signal                                                          // | || [A.5.1] RET_MAC ||
omni_attrs_macro_clarity(void) OMNI_NOEXCEPT {                                                                       // | || [A.5.1] FN_MAC  ||
  const bool dia_ok = ((uint32_t)OMNI_PRELUDE_DIALECT_SEALED != 0U) && omni_dialect_is_ready();                      // | || [A.5.1] MAC_UP  ||
  enum omnicode_attrs_status s24;                                                                                    // | || [A.5.1] MAC_24  ||
  enum omnicode_attrs_status s_ground;                                                                               // | || [A.5.1] MAC_GND ||
  if (!dia_ok) {                                                                                                     // | || [A.5.1] MAC_TR1 ||
    return OMNI_ATTRS_CPI_TRIP;                                                                                      // | || [A.5.1] MAC_TR2 ||
  }                                                                                                                  // | || [A.5.1] MAC_TR3 ||
  s24 = omni_attrs_t4_meet(omni_attrs_sec2_never_fail(), omni_attrs_edge_probe());                                   // | || [A.5.1] MAC_C24 ||
  s_ground = omni_attrs_t4_meet(omni_attrs_sec1_always_pass(true), s24);                                             // | || [A.5.1] MAC_CGN ||
  return omni_attrs_macro_from_ground(s_ground);                                                                   // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 attrs proof sections via Twin-Rail T4 meet-lattice (1x sec2). */                            // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_attrs_status                                                              // | || [A.5.1] RET_VRD ||
omni_attrs_audit_verdict(const omnicode_attrs_cfg_t *cfg) OMNI_NOEXCEPT {                                            // | || [A.5.1] FN_VRD  ||
  const bool dia_ok = ((uint32_t)OMNI_PRELUDE_DIALECT_SEALED != 0U) && omni_dialect_is_ready();                      // | || [A.5.1] VRD_UP  ||
  const enum omnicode_attrs_status s1 =                                                                              // | || [A.5.1] VRD_S1A ||
      dia_ok ? omni_attrs_sec1_always_pass(true) : OMNI_ATTRS_HALT;                                                  // | || [A.5.1] VRD_S1B ||
  const enum omnicode_attrs_status s2 = omni_attrs_sec2_never_fail();                                                // | || [A.5.1] VRD_S2  ||
  const bool sa_ok = (omni_attrs_t4_meet(s1, s2) >= OMNI_ATTRS_AWAIT);                                               // | || [A.5.1] VRD_SA  ||
  const enum omnicode_attrs_status s3 = omni_attrs_sec3_core_(cfg, OMNI_ATTRS_SRC_DATA, sa_ok,                       // | || [A.5.1] VRD_S3A ||
      (omnicode_attrs_cfg_t *)OMNI_NULL, (omnicode_attrs_source_t *)OMNI_NULL);                                      // | || [A.5.1] VRD_S3B ||
  const enum omnicode_attrs_status s4 = omni_attrs_edge_probe();                                                     // | || [A.5.1] VRD_S4  ||
  const enum omnicode_attrs_status gnd = omni_attrs_t4_meet(s1, omni_attrs_t4_meet(s2, s4));                         // | || [A.5.1] VRD_GN  ||
  const enum omnicode_attrs_cpi_signal mc =                                                                          // | || [A.5.1] VRD_MC1 ||
      dia_ok ? omni_attrs_macro_from_ground(gnd) : OMNI_ATTRS_CPI_TRIP;                                              // | || [A.5.1] VRD_MC2 ||
  return dia_ok ? omni_attrs_t4_meet(omni_attrs_cpi_to_si(mc), s3) : OMNI_ATTRS_HALT;                              // ==| || [A.5.1] MEET_OK ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves stack alignment, fallthrough tags, and warning hints work at build and run time : || [A.6] HUMAN     ||
// ||   :   while confirming bad or poisoned alignment requests never overwrite caller memory before Block 5 seals out. : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pre-triad Leaf 1 4x4 state-machine bench pinning 9 static asserts, live : || [A.6] ENGINE    ||
// ||   :   16B ALIGNAS + Leaf 0 baton verification, per-room T4_COND discernment, Macro CPI- clarity & DAR_MAP proof.  : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=prelude | subsystems=3 | archetype=c_header_abi                       : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=9 | self_audit=true             : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=false | t4_tripwires=true | t4_conditions=true | four_sections=true             : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & TWIN-RAIL GATE | AUDIT --> CLOSING | Leaf 1 Baton    | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Sandwich & Flight Card | [C.2] Safe-Stop | [C.3] Record | [C.4] Commit | [C.5]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 1 closing port (baton 0x03 -> triad.h).      | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Attribute Execution & 20B Flight Card | Z=0 EXECUTION ]------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes the 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 5 an active statement of what Leaf 1 holds before passing baton 0x03, never decoration. | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 meets Macro CPI- clarity (sec1/sec2/sec4) with Micro -SI (A.3) & Leaf 0 baton before resolve. | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 1 Flight Card synthesizer returning resolved cfg/src (1x resolve). */                    // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_attrs_status omni_attrs_flight_card_resolved_(                            // | || [C.1.1] FN_FCR1 ||
    const omnicode_attrs_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FCR2 ||
    omnicode_attrs_source_t caller_src,                                                                              // | || [C.1.1] FN_FCS  ||
    omnicode_attrs_flight_card_t *OMNI_RESTRICT out_card,                                                            // | || [C.1.1] FN_FCR3 ||
    omnicode_attrs_cfg_t *OMNI_RESTRICT out_res,                                                                     // | || [C.1.1] FN_FCR4 ||
    omnicode_attrs_source_t *OMNI_RESTRICT out_src                                                                   // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_attrs_cfg_t res_cfg = OMNI_ATTRS_DEFAULT_CFG;                                                             // | || [C.1.1] RES_CF  ||
  omnicode_attrs_source_t res_src = OMNI_ATTRS_SRC_FALLBACK;                                                         // | || [C.1.1] RES_SR  ||
  const uint32_t dia_seal = (uint32_t)OMNI_PRELUDE_DIALECT_SEALED;                                                   // | || [C.1.1] DIA_SL  ||
  const bool dia_ok = (dia_seal != 0U) && omni_dialect_is_ready();                                                   // | || [C.1.1] DIA_OK  ||
  enum omnicode_attrs_status s1;                                                                                     // | || [C.1.1] VAR_S1  ||
  enum omnicode_attrs_status s2;                                                                                     // | || [C.1.1] VAR_S2  ||
  enum omnicode_attrs_status s3;                                                                                     // | || [C.1.1] VAR_S3  ||
  enum omnicode_attrs_status s4;                                                                                     // | || [C.1.1] VAR_S4  ||
  enum omnicode_attrs_cpi_signal macro_cpi;                                                                          // | || [C.1.1] VAR_MC  ||
  enum omnicode_attrs_status macro_st;                                                                               // | || [C.1.1] VAR_MS  ||
  enum omnicode_attrs_status final_st;                                                                               // | || [C.1.1] VAR_FN  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  s1 = omni_attrs_sec1_always_pass(true);                                                                            // | || [C.1.1] RUN_S1  ||
  s2 = omni_attrs_sec2_never_fail();                                                                                 // | || [C.1.1] RUN_S2  ||
  s3 = omni_attrs_sec3_core_(cfg, caller_src, s2 == OMNI_ATTRS_PROCEED, &res_cfg, &res_src);                         // | || [C.1.1] RUN_S3  ||
  s4 = omni_attrs_edge_probe();                                                                                      // | || [C.1.1] RUN_S4  ||
  macro_cpi = omni_attrs_macro_from_ground(                                                                          // | || [C.1.1] RUN_MC1 ||
      omni_attrs_t4_meet(s1, omni_attrs_t4_meet(s2, s4)));                                                           // | || [C.1.1] RUN_MC2 ||
  if (!dia_ok) {                                                                                                     // | || [C.1.1] UP_CL1  ||
    s1 = OMNI_ATTRS_HALT;                                                                                            // | || [C.1.1] UP_CL2  ||
    macro_cpi = OMNI_ATTRS_CPI_TRIP;                                                                                 // | || [C.1.1] UP_CL3  ||
  }                                                                                                                  // | || [C.1.1] UP_CLE  ||
  macro_st = omni_attrs_cpi_to_si(macro_cpi);                                                                        // | || [C.1.1] C2S_MC  ||
  final_st = dia_ok ? omni_attrs_t4_meet(macro_st, s3) : OMNI_ATTRS_HALT;                                            // | || [C.1.1] TWIN_MT ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_attrs_t4_meet(final_st, OMNI_ATTRS_ROLLBACK);                                                        // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (dia_ok && (final_st >= OMNI_ATTRS_AWAIT)) {                                                                    // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)(OMNI_DIALECT_BATON_BIT | OMNI_ATTRS_BATON_BIT);                                           // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_ATTRS_INTERFACE_REV;                                                      // | || [C.1.1] ST_REV  ||
  out_card->active_align = res_cfg.req_align;                                                                        // | || [C.1.1] ST_ALN  ||
  out_card->cap_mask = res_cfg.cap_mask;                                                                             // | || [C.1.1] ST_CAP  ||
  out_card->dialect_baton = (uint8_t)(dia_ok ? 1U : 0U);                                                             // | || [C.1.1] ST_DIA  ||
  out_card->cfg_injected = (uint8_t)OMNI_ATTRS_CFG_INJECTED;                                                         // | || [C.1.1] ST_INJ  ||
  out_card->source = (uint8_t)res_src;                                                                               // | || [C.1.1] ST_SRC  ||
  out_card->commit_ok = commit_ok;                                                                                   // | || [C.1.1] ST_CMT  ||
  out_card->sec1_verify = (int8_t)s1;                                                                                // | || [C.1.1] ST_S1   ||
  out_card->sec2_validate = (int8_t)s2;                                                                              // | || [C.1.1] ST_S2   ||
  out_card->sec3_assert = (int8_t)s3;                                                                                // | || [C.1.1] ST_S3   ||
  out_card->sec4_emerge = (int8_t)s4;                                                                                // | || [C.1.1] ST_S4   ||
  out_card->macro_cpi = (int8_t)macro_cpi;                                                                           // | || [C.1.1] ST_MAC  ||
  out_card->micro_si = (int8_t)s3;                                                                                   // | || [C.1.1] ST_MIC  ||
  out_card->final_t4 = (int8_t)final_st;                                                                             // | || [C.1.1] ST_FIN  ||
  out_card->baton_mask = baton_mask;                                                                                 // | || [C.1.1] ST_BTN  ||
  return final_st;                                                                                                 // ==| || [C.1.1] FC_RET  ||
}                                                                                                                    // | || [C.1.1] END_FCR ||
/** @brief Populate Leaf 1 20B Flight Card preserving caller 2-bit provenance (0..3). */                             // | || [C.1.1] DOC_FCF ||
OMNI_NODISCARD static inline enum omnicode_attrs_status                                                              // | || [C.1.1] RET_FF  ||
omni_attrs_flight_card_from(                                                                                         // | || [C.1.1] FN_FF1  ||
    const omnicode_attrs_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FF2  ||
    omnicode_attrs_source_t caller_src,                                                                              // | || [C.1.1] FN_FF3  ||
    omnicode_attrs_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_FF4  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FF5  ||
  return omni_attrs_flight_card_resolved_(cfg, caller_src, out_card,                                                 // | || [C.1.1] FF_DL1  ||
      (omnicode_attrs_cfg_t *)OMNI_NULL, (omnicode_attrs_source_t *)OMNI_NULL);                                    // ==| || [C.1.1] FF_DL2  ||
}                                                                                                                    // | || [C.1.1] END_FF  ||
/** @brief Populate Leaf 1 20B Flight Card joining Macro CPI- clarity, Micro -SI & Leaf 0 baton. */                  // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_attrs_status                                                              // | || [C.1.1] RET_FC  ||
omni_attrs_flight_card(                                                                                              // | || [C.1.1] FN_FC1  ||
    const omnicode_attrs_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FC2  ||
    omnicode_attrs_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_attrs_flight_card_from(cfg, OMNI_ATTRS_SRC_DATA, out_card);                                          // ==| || [C.1.1] FC_DL2  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect closing gate preserving honest caller 2-bit provenance (0..3). */                         // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_attrs_status                                                              // | || [C.1.1] RET_EF  ||
omni_attrs_execute_from(                                                                                             // | || [C.1.1] FN_EF1  ||
    const omnicode_attrs_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_EF2  ||
    omnicode_attrs_source_t caller_src,                                                                              // | || [C.1.1] FN_EF3  ||
    omnicode_attrs_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [C.1.1] FN_EF4  ||
    omnicode_attrs_source_t *OMNI_RESTRICT out_src,                                                                  // | || [C.1.1] FN_EF5  ||
    omnicode_attrs_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_EF6  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EF7  ||
  omnicode_attrs_flight_card_t card;                                                                                 // | || [C.1.1] EX_CRD  ||
  omnicode_attrs_cfg_t res_cfg = OMNI_ATTRS_DEFAULT_CFG;                                                             // | || [C.1.1] EX_RCF  ||
  omnicode_attrs_source_t res_src = OMNI_ATTRS_SRC_FALLBACK;                                                         // | || [C.1.1] EX_RSR  ||
  const enum omnicode_attrs_status card_st =                                                                         // | || [C.1.1] EX_BL1  ||
      omni_attrs_flight_card_resolved_(cfg, caller_src, &card, &res_cfg, &res_src);                                  // | || [C.1.1] EX_BL2  ||
  enum omnicode_attrs_status final_st;                                                                               // | || [C.1.1] EX_FST  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_ATTRS_HALT);                                                // | || [C.1.1] EX_WHL  ||
    final_st = omni_attrs_t4_meet(card_st, OMNI_ATTRS_ROLLBACK);                                                     // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)(was_halt ? OMNI_ATTRS_HALT : OMNI_ATTRS_ROLLBACK);                                      // | || [C.1.1] EX_NMC  ||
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
OMNI_NODISCARD static inline enum omnicode_attrs_status                                                              // | || [C.1.1] RET_EX  ||
omni_attrs_execute(                                                                                                  // | || [C.1.1] FN_EX1  ||
    const omnicode_attrs_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_EX2  ||
    omnicode_attrs_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [C.1.1] FN_EX3  ||
    omnicode_attrs_source_t *OMNI_RESTRICT out_src,                                                                  // | || [C.1.1] FN_EX4  ||
    omnicode_attrs_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_attrs_execute_from(cfg, OMNI_ATTRS_SRC_DATA, out_cfg, out_src, out_card);                            // ==| || [C.1.1] EX_DLG  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 1 Flight Card commits baton 0x03 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_attrs_is_ready(void) OMNI_NOEXCEPT {                                          // | || [C.1.1] FN_RDY  ||
  const omnicode_attrs_cfg_t act_cfg = OMNI_ATTRS_DEFAULT_CFG;                                                       // | || [C.1.1] RDY_CF  ||
  omnicode_attrs_flight_card_t card;                                                                                 // | || [C.1.1] RDY_CD  ||
  const enum omnicode_attrs_status st = omni_attrs_flight_card(&act_cfg, &card);                                     // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_ATTRS_AWAIT) && (card.dialect_baton != 0U) && (card.commit_ok != 0U)                            // | || [C.1.1] RDY_OK1 ||
      && (card.baton_mask == (uint8_t)OMNI_ATTRS_CUMULATIVE_MASK);                                                 // ==| || [C.1.1] RDY_OK2 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 1 ABI) ]--------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> active align/caps verified; pass_on baton 0x03 )       | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback/step-down or override; rest baton 0x03)| || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> bad align/cap/rev/sink; refuse, baton 0 )  | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> Leaf 0 unready, 0xFFFF poison, or 16B slot fracture; lock )| || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 1 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives downstream floors and ASM TUs verifiable header identity and clean C++ linkage closure.       | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[triad.h, prelude.h, chassis/cells.h]                | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 0 Leaf 1 identity seal matching Block 1 @id. */                                   // | || [C.3.1] DOC_ID  ||
#define OMNI_PRELUDE_ATTRS_HEADER_ID "omnicode.track0.bedrock.prelude.attrs.h"                                       // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 0 Leaf 1 Block 5 completion latch (1 = sealed, ASM-safe). */                           // | || [C.3.1] DOC_SL  ||
#define OMNI_PRELUDE_ATTRS_SEALED OMNI_U_CONST(1)                                                                  // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x03 strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card stating active alignment, compiler capability bits, and    : || [C.5] HUMAN     ||
// ||   :   readiness status Leaf 1 holds before handing cumulative baton 0x03 forward to triad.h and prelude.h.        : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating (Closing -> Audit -> Body) across   : || [C.5] ENGINE    ||
// ||   :   Macro CPI- clarity and Micro -SI control, exporting HEADER_ID/SEALED and closing extern "C" cleanly.        : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 15 attrs, 16B slot & Leaf 0 verified, baton 0x03 passed.     : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback, step-down, or override rests safely.  : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; bad pow2, over-cap, stale rev, or null sink refused.  : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; Leaf 0 unready, 0xFFFF poison, or 16B alignment fracture locked. : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Ephesians 4:7 (open:WEB) [C120.128[00+-+]]                                               : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_PRELUDE_ATTRS_H */
